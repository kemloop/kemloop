import 'package:material_ui/material_ui.dart';

import '../brand_icons.dart';
import '../l10n/generated/app_localizations.dart';
import '../settings.dart';

/// Asks once, above the chats, whether to chat outside this Wi-Fi: it shows the
/// user's IP address to others, so it is their choice.
class OutsideCard extends StatelessWidget {
  const OutsideCard({super.key, required this.settings});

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
            Text(l.outsideTitle, style: theme.textTheme.titleLarge),
            const SizedBox(height: 8),
            Text(l.outsideBody),
            const SizedBox(height: 16),
            Wrap(
              spacing: 12,
              runSpacing: 8,
              children: [
                FilledButton(
                  key: const Key('outside-allow'),
                  onPressed: () => settings.outside = true,
                  child: Text(l.outsideAllow),
                ),
                TextButton(
                  key: const Key('outside-not-now'),
                  onPressed: () => settings.outside = false,
                  child: Text(l.outsideNotNow),
                ),
              ],
            ),
          ],
        ),
      ),
    );
  }
}

/// The same choice, to change it later.
class OutsideSwitch extends StatelessWidget {
  const OutsideSwitch({super.key, required this.settings, this.connected});

  final AppSettings settings;

  /// Whether this computer's node is connected to a bridge; null if unknown.
  final bool? connected;

  @override
  Widget build(BuildContext context) {
    final l = AppLocalizations.of(context);
    final on = settings.outside ?? false;
    return SwitchListTile(
      key: const Key('outside'),
      secondary: const Icon(BrandIcons.network),
      title: Text(l.outsideSwitch),
      subtitle: Text(switch ((on, connected)) {
        (false, _) => l.outsideOff,
        (true, false) => l.outsideWaiting,
        (true, _) => l.outsideOn,
      }),
      value: on,
      onChanged: (v) => settings.outside = v,
    );
  }
}
