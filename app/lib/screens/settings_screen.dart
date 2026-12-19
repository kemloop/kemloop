import 'package:material_ui/material_ui.dart';

import '../core.dart';
import '../l10n/generated/app_localizations.dart';
import '../settings.dart';
import 'my_code.dart';

/// Settings: my code, text size, and what this app is.
class SettingsScreen extends StatelessWidget {
  const SettingsScreen({
    super.key,
    required this.core,
    required this.settings,
    required this.account,
  });

  final Core core;
  final AppSettings settings;
  final AccountInfo account;

  static const appVersion = '0.1.0';

  @override
  Widget build(BuildContext context) {
    final l = AppLocalizations.of(context);
    final theme = Theme.of(context);
    String label(TextSize t) => switch (t) {
      TextSize.normal => l.textSizeNormal,
      TextSize.large => l.textSizeLarge,
      TextSize.largest => l.textSizeLargest,
    };
    return Scaffold(
      appBar: AppBar(title: Text(l.tabSettings)),
      body: ListenableBuilder(
        listenable: settings,
        builder: (context, _) => ListView(
          children: [
            ListTile(
              leading: const Icon(Icons.qr_code),
              title: Text(l.myCode),
              subtitle: Text(
                account.linkedDevice ? l.linkedDevice : account.address,
                maxLines: 1,
                overflow: TextOverflow.ellipsis,
              ),
              onTap: () =>
                  Navigator.of(context)
                      .push(MaterialPageRoute(builder: (_) => MyCodeScreen(account: account))),
            ),
            const Divider(),
            Padding(
              padding: const EdgeInsets.fromLTRB(16, 8, 16, 8),
              child: Text(l.textSize, style: theme.textTheme.titleMedium),
            ),
            Padding(
              padding: const EdgeInsets.symmetric(horizontal: 16),
              child: SegmentedButton<TextSize>(
                key: const Key('text-size'),
                segments: [
                  for (final t in TextSize.values) ButtonSegment(value: t, label: Text(label(t))),
                ],
                selected: {settings.textSize},
                onSelectionChanged: (s) => settings.textSize = s.first,
              ),
            ),
            Padding(
              padding: const EdgeInsets.all(16),
              child: Text(l.textSizePreview, style: theme.textTheme.bodyLarge),
            ),
            const Divider(),
            ListTile(
              leading: const Icon(Icons.info_outline),
              title: Text(l.about),
              subtitle: Text('${l.aboutBody}\n${l.version(appVersion, core.coreVersion)}'),
              isThreeLine: true,
            ),
          ],
        ),
      ),
    );
  }
}
