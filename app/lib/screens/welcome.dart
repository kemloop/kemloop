import 'package:material_ui/material_ui.dart';

import '../core.dart';
import '../l10n/generated/app_localizations.dart';
import '../theme.dart';

/// First start: explains Kemloop in one paragraph and creates the account.
class WelcomeScreen extends StatefulWidget {
  const WelcomeScreen({super.key, required this.core, required this.onCreated});

  final Core core;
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
      widget.onCreated(await widget.core.createAccount());
    } catch (_) {
      if (mounted) {
        setState(() {
          _busy = false;
          _failed = true;
        });
      }
    }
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
              ],
            ),
          ),
        ),
      ),
    );
  }
}
