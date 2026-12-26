import 'package:material_ui/material_ui.dart';

import '../brand_icons.dart';
import '../l10n/generated/app_localizations.dart';
import '../settings.dart';
import '../update.dart';

/// Offers the new version above the chats and in the node tab, with one button. Nothing otherwise.
class UpdateCard extends StatelessWidget {
  const UpdateCard({
    super.key,
    required this.updates,
    this.margin = const EdgeInsets.fromLTRB(16, 16, 16, 0),
  });

  final UpdateController updates;
  final EdgeInsets margin;

  @override
  Widget build(BuildContext context) {
    final l = AppLocalizations.of(context);
    final theme = Theme.of(context);
    return ListenableBuilder(
      listenable: updates,
      builder: (context, _) {
        final update = updates.update;
        if (update == null) return const SizedBox.shrink();
        final state = updates.state;
        final working = state == UpdateState.downloading || state == UpdateState.installing;
        return Card(
          margin: margin,
          color: theme.colorScheme.secondaryContainer,
          child: Padding(
            padding: const EdgeInsets.all(20),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Row(
                  children: [
                    const Icon(BrandIcons.download),
                    const SizedBox(width: 12),
                    Expanded(
                      child: Text(
                        l.updateTitle(update.version),
                        style: theme.textTheme.titleMedium,
                      ),
                    ),
                  ],
                ),
                const SizedBox(height: 8),
                Text(switch (state) {
                  UpdateState.downloading => l.updateDownloading(updates.percent),
                  UpdateState.installing => l.updateInstalling,
                  UpdateState.needsPermission => l.updateAllowBody,
                  UpdateState.failed => l.updateFailed,
                  _ => l.updateBody,
                }),
                const SizedBox(height: 16),
                if (working)
                  LinearProgressIndicator(
                    value: state == UpdateState.downloading ? updates.percent / 100 : null,
                  )
                else if (state == UpdateState.needsPermission)
                  FilledButton(onPressed: updates.askToAllow, child: Text(l.updateAllow))
                else
                  FilledButton(onPressed: updates.install, child: Text(l.updateNow)),
              ],
            ),
          ),
        );
      },
    );
  }
}

/// The part of Settings about new versions.
class UpdateSettings extends StatelessWidget {
  const UpdateSettings({super.key, required this.updates, required this.settings});

  final UpdateController updates;
  final AppSettings settings;

  @override
  Widget build(BuildContext context) {
    final l = AppLocalizations.of(context);
    return ListenableBuilder(
      listenable: updates,
      builder: (context, _) => Column(
        children: [
          UpdateCard(updates: updates),
          ListTile(
            key: const Key('check-updates'),
            leading: const Icon(BrandIcons.download),
            title: Text(l.updateCheck),
            subtitle: switch (updates.state) {
              UpdateState.checking => Text(l.updateChecking),
              UpdateState.upToDate => Text(l.updateUpToDate),
              UpdateState.checkFailed => Text(l.updateCheckFailed),
              _ => null,
            },
            onTap: updates.check,
          ),
          SwitchListTile(
            key: const Key('find-updates'),
            title: Text(l.updateAuto),
            subtitle: Text(l.updateAutoBody),
            value: settings.findUpdates,
            onChanged: (on) => settings.findUpdates = on,
          ),
        ],
      ),
    );
  }
}
