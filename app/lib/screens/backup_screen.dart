import 'package:flutter/services.dart';
import 'package:intl/intl.dart';
import 'package:material_ui/material_ui.dart';

import '../backup.dart';
import '../brand_icons.dart';
import '../core.dart';
import '../l10n/generated/app_localizations.dart';
import '../theme.dart';

/// The row of Settings that tells when the last backup was made.
class BackupTile extends StatefulWidget {
  const BackupTile({super.key, required this.core, required this.files});

  final Core core;
  final BackupFiles files;

  @override
  State<BackupTile> createState() => _BackupTileState();
}

class _BackupTileState extends State<BackupTile> {
  BackupState? _state;
  bool _loaded = false;

  @override
  void initState() {
    super.initState();
    _load();
  }

  /// Settings shows again: there may be new contacts or wallets.
  @override
  void didUpdateWidget(BackupTile old) {
    super.didUpdateWidget(old);
    _load();
  }

  Future<void> _load() async {
    try {
      final state = await widget.core.backupState();
      if (!mounted) return;
      setState(() {
        _state = state;
        _loaded = true;
      });
    } on CoreException {
      // The row stays without a date.
    }
  }

  Future<void> _open() async {
    await Navigator.of(context).push(
      MaterialPageRoute(
        builder: (_) => BackupScreen(core: widget.core, files: widget.files),
      ),
    );
    await _load();
  }

  @override
  Widget build(BuildContext context) {
    final l = AppLocalizations.of(context);
    final state = _state;
    final missing = _loaded && (state == null || state.outdated);
    final locale = Localizations.localeOf(context).toString();
    final date = state == null ? '' : DateFormat.yMMMd(locale).format(state.at);
    return ListTile(
      key: const Key('backup'),
      leading: const Icon(BrandIcons.keyRound),
      title: Text(l.backupTitle),
      subtitle: Text(
        !_loaded
            ? l.backupHelp
            : state == null
            ? l.backupNone
            : state.outdated
            ? l.backupOutdated(date)
            : l.backupLast(date),
        style: missing ? TextStyle(color: BrandColors.of(context).warning) : null,
      ),
      onTap: _open,
    );
  }
}

/// Makes a backup of the account: a file with a password.
class BackupScreen extends StatefulWidget {
  const BackupScreen({super.key, required this.core, required this.files});

  final Core core;
  final BackupFiles files;

  @override
  State<BackupScreen> createState() => _BackupScreenState();
}

class _BackupScreenState extends State<BackupScreen> {
  final _password = TextEditingController();
  final _again = TextEditingController();
  bool _hidden = true;
  bool _busy = false;
  bool _wallets = true;
  int _walletCount = 0;
  String? _passwordError;
  String? _againError;
  String? _error;

  @override
  void initState() {
    super.initState();
    widget.core.wallets().then((w) {
      if (mounted) setState(() => _walletCount = w.length);
    }, onError: (_) {});
  }

  @override
  void dispose() {
    _password.dispose();
    _again.dispose();
    super.dispose();
  }

  Future<void> _suggest() async {
    final l = AppLocalizations.of(context);
    final messenger = ScaffoldMessenger.of(context);
    try {
      final password = await widget.core.suggestPassword();
      if (!mounted) return;
      setState(() {
        _password.text = _again.text = password;
        _hidden = false;
        _passwordError = _againError = null;
      });
    } on CoreException {
      messenger.showSnackBar(SnackBar(content: Text(l.errorGeneric)));
    }
  }

  Future<void> _copy() async {
    final l = AppLocalizations.of(context);
    final messenger = ScaffoldMessenger.of(context);
    await Clipboard.setData(ClipboardData(text: _password.text.trim()));
    messenger.showSnackBar(SnackBar(content: Text(l.backupPasswordCopied)));
  }

  Future<void> _save() async {
    final l = AppLocalizations.of(context);
    final same = _password.text.trim() == _again.text.trim();
    setState(() {
      _passwordError = _error = null;
      _againError = same ? null : l.backupPasswordDifferent;
      _busy = same;
    });
    if (!same) return;
    final messenger = ScaffoldMessenger.of(context);
    final navigator = Navigator.of(context);
    final wallets = _wallets;
    try {
      final bytes = await widget.core.makeBackup(_password.text, wallets: wallets);
      if (!await widget.files.save(backupName(DateTime.now()), bytes)) return;
      await widget.core.backupSaved(wallets: wallets);
      if (!mounted) return;
      navigator.pop();
      messenger.showSnackBar(SnackBar(content: Text(l.backupSaved)));
    } on CoreException catch (e) {
      if (!mounted) return;
      setState(() {
        if (e.failure == CoreFailure.shortPassword) {
          _passwordError = l.backupPasswordShort;
        } else {
          _error = l.errorGeneric;
        }
      });
    } catch (_) {
      // The device could not save it: no space, or no permission for that folder.
      if (mounted) setState(() => _error = l.backupNotSaved);
    } finally {
      if (mounted) setState(() => _busy = false);
    }
  }

  @override
  Widget build(BuildContext context) {
    final l = AppLocalizations.of(context);
    final theme = Theme.of(context);
    return Scaffold(
      appBar: AppBar(title: Text(l.backupTitle)),
      body: SafeArea(
        child: ListView(
          padding: const EdgeInsets.all(16),
          children: [
            Text(l.backupBody, style: theme.textTheme.bodyLarge),
            const SizedBox(height: 12),
            Text(l.backupNoMessages),
            const SizedBox(height: 24),
            PasswordField(
              key: const Key('backup-password'),
              controller: _password,
              label: l.backupPassword,
              error: _passwordError,
              hidden: _hidden,
              onToggle: () => setState(() => _hidden = !_hidden),
            ),
            const SizedBox(height: 16),
            PasswordField(
              key: const Key('backup-password-again'),
              controller: _again,
              label: l.backupPasswordAgain,
              error: _againError,
              hidden: _hidden,
            ),
            const SizedBox(height: 8),
            Wrap(
              spacing: 8,
              children: [
                TextButton.icon(
                  key: const Key('backup-suggest'),
                  onPressed: _busy ? null : _suggest,
                  icon: const Icon(BrandIcons.keyRound),
                  label: Text(l.backupSuggest),
                ),
                ListenableBuilder(
                  listenable: _password,
                  builder: (context, _) => TextButton.icon(
                    onPressed: _password.text.trim().isEmpty ? null : _copy,
                    icon: const Icon(BrandIcons.copy),
                    label: Text(l.copy),
                  ),
                ),
              ],
            ),
            if (_walletCount > 0)
              SwitchListTile(
                key: const Key('backup-wallets'),
                contentPadding: EdgeInsets.zero,
                title: Text(l.backupWallets(_walletCount)),
                subtitle: Text(l.backupWalletsHelp),
                value: _wallets,
                onChanged: _busy ? null : (v) => setState(() => _wallets = v),
              ),
            const SizedBox(height: 16),
            Row(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Icon(BrandIcons.triangleAlert, color: BrandColors.of(context).warning),
                const SizedBox(width: 12),
                Expanded(child: Text(l.backupWarning)),
              ],
            ),
            const SizedBox(height: 24),
            if (_error != null) ...[
              Text(_error!, style: TextStyle(color: theme.colorScheme.error)),
              const SizedBox(height: 8),
            ],
            FilledButton.icon(
              key: const Key('backup-save'),
              onPressed: _busy ? null : _save,
              icon: const Icon(BrandIcons.download),
              label: Padding(
                padding: const EdgeInsets.symmetric(vertical: 12),
                child: Text(_busy ? l.backupMaking : l.backupSave),
              ),
            ),
          ],
        ),
      ),
    );
  }
}

/// A text field for a password, with a button to see it if [onToggle] is given.
class PasswordField extends StatelessWidget {
  const PasswordField({
    super.key,
    required this.controller,
    required this.label,
    required this.hidden,
    this.error,
    this.onToggle,
    this.onSubmitted,
  });

  final TextEditingController controller;
  final String label;
  final bool hidden;
  final String? error;
  final VoidCallback? onToggle;
  final ValueChanged<String>? onSubmitted;

  @override
  Widget build(BuildContext context) {
    final l = AppLocalizations.of(context);
    return TextField(
      controller: controller,
      obscureText: hidden,
      autocorrect: false,
      enableSuggestions: false,
      onSubmitted: onSubmitted,
      decoration: InputDecoration(
        labelText: label,
        errorText: error,
        errorMaxLines: 4,
        suffixIcon: onToggle == null
            ? null
            : TextButton(onPressed: onToggle, child: Text(hidden ? l.show : l.hide)),
      ),
    );
  }
}
