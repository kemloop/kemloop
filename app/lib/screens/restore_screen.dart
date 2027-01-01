import 'package:material_ui/material_ui.dart';

import '../backup.dart';
import '../brand_icons.dart';
import '../core.dart';
import '../l10n/generated/app_localizations.dart';
import '../theme.dart';
import 'backup_screen.dart';

/// Goes on with an account from its backup file. Closes with the account.
class RestoreScreen extends StatefulWidget {
  const RestoreScreen({super.key, required this.core, required this.files});

  final Core core;
  final BackupFiles files;

  @override
  State<RestoreScreen> createState() => _RestoreScreenState();
}

class _RestoreScreenState extends State<RestoreScreen> {
  final _password = TextEditingController();
  PickedBackup? _file;
  bool _hidden = true;
  bool _busy = false;
  String? _fileError;
  String? _passwordError;
  String? _error;

  @override
  void dispose() {
    _password.dispose();
    super.dispose();
  }

  Future<void> _pick() async {
    final l = AppLocalizations.of(context);
    try {
      final file = await widget.files.open();
      if (file == null || !mounted) return;
      setState(() {
        _file = file;
        _fileError = _passwordError = _error = null;
      });
    } catch (_) {
      if (mounted) setState(() => _fileError = l.restoreNotRead);
    }
  }

  Future<void> _restore() async {
    final l = AppLocalizations.of(context);
    final file = _file;
    if (file == null || _busy) return;
    setState(() {
      _busy = true;
      _fileError = _passwordError = _error = null;
    });
    try {
      final account = await widget.core.restoreAccount(file.bytes, _password.text);
      if (mounted) Navigator.of(context).pop(account);
    } on CoreException catch (e) {
      if (!mounted) return;
      setState(() {
        _busy = false;
        switch (e.failure) {
          case CoreFailure.wrongPassword:
            _passwordError = l.restoreWrongPassword;
          case CoreFailure.notABackup:
            _fileError = l.restoreNotABackup;
          default:
            _error = l.errorGeneric;
        }
      });
    }
  }

  @override
  Widget build(BuildContext context) {
    final l = AppLocalizations.of(context);
    final theme = Theme.of(context);
    final file = _file;
    return Scaffold(
      appBar: AppBar(title: Text(l.restoreTitle)),
      body: SafeArea(
        child: ListView(
          padding: const EdgeInsets.all(16),
          children: [
            Text(l.restoreBody, style: theme.textTheme.bodyLarge),
            const SizedBox(height: 24),
            OutlinedButton.icon(
              key: const Key('restore-pick'),
              onPressed: _busy ? null : _pick,
              icon: Icon(file == null ? BrandIcons.search : BrandIcons.check),
              label: Padding(
                padding: const EdgeInsets.symmetric(vertical: 12),
                child: Text(
                  file?.name ?? l.restorePick,
                  style: file == null ? null : theme.textTheme.bodyMedium,
                ),
              ),
            ),
            if (_fileError != null) ...[
              const SizedBox(height: 8),
              Text(_fileError!, style: TextStyle(color: theme.colorScheme.error)),
            ],
            const SizedBox(height: 16),
            PasswordField(
              key: const Key('restore-password'),
              controller: _password,
              label: l.backupPassword,
              error: _passwordError,
              hidden: _hidden,
              onToggle: () => setState(() => _hidden = !_hidden),
              onSubmitted: (_) => _restore(),
            ),
            const SizedBox(height: 24),
            Row(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Icon(BrandIcons.triangleAlert, color: BrandColors.of(context).warning),
                const SizedBox(width: 12),
                Expanded(child: Text(l.restoreOneDevice)),
              ],
            ),
            const SizedBox(height: 24),
            if (_error != null) ...[
              Text(_error!, style: TextStyle(color: theme.colorScheme.error)),
              const SizedBox(height: 8),
            ],
            FilledButton(
              key: const Key('restore'),
              onPressed: _busy || file == null ? null : _restore,
              child: Padding(
                padding: const EdgeInsets.symmetric(vertical: 12),
                child: Text(_busy ? l.restoring : l.restoreTitle),
              ),
            ),
          ],
        ),
      ),
    );
  }
}
