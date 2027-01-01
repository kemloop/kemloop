import 'package:material_ui/material_ui.dart';

import '../backup.dart';
import '../core.dart';
import '../l10n/generated/app_localizations.dart';
import '../settings.dart';
import '../theme.dart';
import 'restore_screen.dart';

/// First start: explains Kemloop in one paragraph and creates the account.
class WelcomeScreen extends StatefulWidget {
  const WelcomeScreen({
    super.key,
    required this.core,
    required this.settings,
    required this.files,
    required this.onCreated,
  });

  final Core core;
  final AppSettings settings;
  final BackupFiles files;
  final ValueChanged<AccountInfo> onCreated;

  @override
  State<WelcomeScreen> createState() => _WelcomeScreenState();
}

class _WelcomeScreenState extends State<WelcomeScreen> {
  bool _busy = false;
  bool _failed = false;

  Future<void> _create() async {
    setState(() {
      _busy = true;
      _failed = false;
    });
    try {
      final account = await widget.core.createAccount();
      // The text above the button says so.
      widget.settings.global = true;
      widget.onCreated(account);
    } catch (_) {
      if (mounted) {
        setState(() {
          _busy = false;
          _failed = true;
        });
      }
    }
  }

  Future<void> _restore() async {
    final account = await Navigator.of(context).push<AccountInfo>(
      MaterialPageRoute(
        builder: (_) => RestoreScreen(core: widget.core, files: widget.files),
      ),
    );
    if (account == null) return;
    widget.settings.global = true;
    widget.onCreated(account);
  }

  @override
  Widget build(BuildContext context) {
    final l = AppLocalizations.of(context);
    final theme = Theme.of(context);
    return Scaffold(
      body: SafeArea(
        child: Center(
          child: SingleChildScrollView(
            padding: const EdgeInsets.all(24),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.stretch,
              children: [
                const Center(child: BrandSymbol(size: 88)),
                const SizedBox(height: 24),
                Text(
                  l.welcomeTitle,
                  style: theme.textTheme.headlineMedium,
                  textAlign: TextAlign.center,
                ),
                const SizedBox(height: 16),
                Text(l.welcomeBody, style: theme.textTheme.bodyLarge, textAlign: TextAlign.center),
                const SizedBox(height: 16),
                Text(
                  l.welcomeTestNotice,
                  style: theme.textTheme.bodyMedium?.copyWith(
                    color: BrandColors.of(context).warning,
                  ),
                  textAlign: TextAlign.center,
                ),
                const SizedBox(height: 16),
                Text(
                  l.welcomeNetwork,
                  key: const Key('welcome-network'),
                  style: theme.textTheme.bodyMedium,
                  textAlign: TextAlign.center,
                ),
                const SizedBox(height: 32),
                if (_failed) ...[
                  Text(l.errorGeneric, textAlign: TextAlign.center),
                  const SizedBox(height: 8),
                ],
                FilledButton(
                  onPressed: _busy ? null : _create,
                  child: Padding(
                    padding: const EdgeInsets.symmetric(vertical: 12),
                    child: Text(_busy ? l.creatingAccount : l.createAccount),
                  ),
                ),
                const SizedBox(height: 12),
                OutlinedButton(
                  key: const Key('have-account'),
                  onPressed: _busy ? null : _restore,
                  child: Padding(
                    padding: const EdgeInsets.symmetric(vertical: 12),
                    child: Text(l.haveAccount),
                  ),
                ),
              ],
            ),
          ),
        ),
      ),
    );
  }
}
