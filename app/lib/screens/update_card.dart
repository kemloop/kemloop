import 'package:material_ui/material_ui.dart';

import '../brand_icons.dart';
import '../l10n/generated/app_localizations.dart';
import '../settings.dart';
import '../update.dart';
import 'notice.dart';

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
    return ListenableBuilder(
      listenable: updates,
      builder: (context, _) {
        final update = updates.update;
        if (update == null) return const SizedBox.shrink();
        final state = updates.state;
        final news = update.newsIn(Localizations.localeOf(context).languageCode);
        return Notice(
          margin: margin,
          icon: BrandIcons.download,
          title: l.updateTitle(update.version),
          line: switch (state) {
            UpdateState.downloading => l.updateDownloading(updates.percent),
            UpdateState.installing => l.updateInstalling,
            UpdateState.needsPermission => l.updateAllowBody,
            UpdateState.failed => l.updateFailed,
            _ => l.updateLine,
          },
          details: [
            if (news.isNotEmpty) NoticeList(title: l.updateNews, items: news),
            Text(l.updateBody),
          ],
          working: state == UpdateState.downloading || state == UpdateState.installing,
          progress: state == UpdateState.downloading ? updates.percent / 100 : null,
          actions: [
            if (state == UpdateState.needsPermission)
              NoticeAction(l.updateAllow, updates.askToAllow)
            else
              NoticeAction(l.updateNow, updates.install),
          ],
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
