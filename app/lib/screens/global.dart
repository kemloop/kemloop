import 'package:material_ui/material_ui.dart';

import '../brand_icons.dart';
import '../l10n/generated/app_localizations.dart';
import '../settings.dart';

/// Asks once, above the chats, whether to use the global network. It is for
/// accounts from earlier versions; new ones read it when they are created.
class GlobalCard extends StatelessWidget {
  const GlobalCard({super.key, required this.settings});

  final AppSettings settings;

  @override
  Widget build(BuildContext context) {
    final l = AppLocalizations.of(context);
    final theme = Theme.of(context);
    return Card(
      margin: const EdgeInsets.all(16),
      color: theme.colorScheme.secondaryContainer,
      child: Padding(
        padding: const EdgeInsets.all(20),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Text(l.globalTitle, style: theme.textTheme.titleLarge),
            const SizedBox(height: 8),
            Text(l.globalBody),
            const SizedBox(height: 16),
            Wrap(
              spacing: 12,
              runSpacing: 8,
              children: [
                FilledButton(
                  key: const Key('global-connect'),
                  onPressed: () => settings.global = true,
                  child: Text(l.globalConnect),
                ),
                TextButton(
                  key: const Key('global-not-now'),
                  onPressed: () => settings.global = false,
                  child: Text(l.globalNotNow),
                ),
              ],
            ),
          ],
        ),
      ),
    );
  }
}

/// The same choice in Settings, for whoever does not want to show their IP address.
class GlobalSwitch extends StatelessWidget {
  const GlobalSwitch({super.key, required this.settings});

  final AppSettings settings;

  @override
  Widget build(BuildContext context) {
    final l = AppLocalizations.of(context);
    final on = settings.global ?? false;
    return SwitchListTile(
      key: const Key('global'),
      secondary: const Icon(BrandIcons.network),
      title: Text(l.globalSwitch),
      subtitle: Text(on ? l.globalOn : l.globalOff),
      value: on,
      onChanged: (v) => settings.global = v,
    );
  }
}
