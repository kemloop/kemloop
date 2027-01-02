import 'package:material_ui/material_ui.dart';

import '../backup.dart';
import '../brand_icons.dart';
import '../core.dart';
import '../invite.dart';
import '../l10n/generated/app_localizations.dart';
import '../messenger.dart';
import '../notifications.dart';
import '../settings.dart';
import '../theme.dart';
import '../update.dart';
import 'backup_screen.dart';
import 'block.dart';
import 'global.dart';
import 'my_code.dart';
import 'notices.dart';
import 'update_card.dart';

/// Settings: my code, invitations, language, text size, network, and what this app is.
class SettingsScreen extends StatelessWidget {
  const SettingsScreen({
    super.key,
    required this.core,
    required this.settings,
    required this.messenger,
    required this.updates,
    required this.notices,
    required this.account,
    required this.files,
  });

  final Core core;
  final AppSettings settings;
  final Messenger messenger;
  final UpdateController updates;
  final NotificationController notices;
  final AccountInfo account;
  final BackupFiles files;

  Future<void> _editNodes(BuildContext context) async {
    final l = AppLocalizations.of(context);
    final controller = TextEditingController(text: settings.networkNodes.join('\n'));
    final text = await showDialog<String>(
      context: context,
      builder: (context) => AlertDialog(
        title: Text(l.network),
        content: Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Text(l.networkNodesHelp),
            const SizedBox(height: 12),
            TextField(
              key: const Key('network-nodes'),
              controller: controller,
              minLines: 2,
              maxLines: 5,
              autocorrect: false,
              enableSuggestions: false,
              style: const TextStyle(fontFamily: brandMono, fontSize: 14),
              decoration: const InputDecoration(
                border: OutlineInputBorder(),
                hintText: '/ip4/203.0.113.7/udp/4100/quic-v1/p2p/12D3Koo…',
              ),
            ),
          ],
        ),
        actions: [
          TextButton(onPressed: () => Navigator.pop(context), child: Text(l.cancel)),
          FilledButton(
            onPressed: () => Navigator.pop(context, controller.text),
            child: Text(l.save),
          ),
        ],
      ),
    );
    if (text != null) settings.networkNodes = text.split('\n');
  }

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
        listenable: Listenable.merge([settings, messenger]),
        builder: (context, _) => ListView(
          children: [
            ListTile(
              leading: const Icon(BrandIcons.qrCode),
              title: Text(l.myCode),
              subtitle: Text(
                account.linkedDevice ? l.linkedDevice : account.address,
                maxLines: 1,
                overflow: TextOverflow.ellipsis,
              ),
              onTap: () => Navigator.of(context).push(
                MaterialPageRoute(
                  builder: (_) => MyCodeScreen(core: core, settings: settings, account: account),
                ),
              ),
            ),
            ListTile(
              leading: const Icon(BrandIcons.share2),
              title: Text(l.inviteFriends),
              subtitle: Text(l.inviteHelp),
              onTap: () => inviteFriends(context, account),
            ),
            BackupTile(core: core, files: files),
            ListTile(
              key: const Key('blocked'),
              leading: const Icon(BrandIcons.ban),
              title: Text(l.blockedPeople),
              onTap: () => Navigator.of(context).push(
                MaterialPageRoute(
                  builder: (_) => BlockedScreen(core: core, messenger: messenger),
                ),
              ),
            ),
            const Divider(),
            if (notices.available) ...[NoticesSettings(notices: notices), const Divider()],
            Padding(
              padding: const EdgeInsets.fromLTRB(16, 8, 16, 8),
              child: Text(l.language, style: theme.textTheme.titleMedium),
            ),
            Padding(
              padding: const EdgeInsets.fromLTRB(16, 0, 16, 16),
              child: SegmentedButton<AppLanguage>(
                key: const Key('language'),
                segments: [
                  for (final a in AppLanguage.values)
                    ButtonSegment(value: a, label: Text(a.ownName)),
                ],
                selected: {settings.language},
                onSelectionChanged: (s) => settings.language = s.first,
              ),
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
            Padding(
              padding: const EdgeInsets.fromLTRB(16, 8, 16, 8),
              child: Text(l.appearance, style: theme.textTheme.titleMedium),
            ),
            Padding(
              padding: const EdgeInsets.fromLTRB(16, 0, 16, 16),
              child: SegmentedButton<ThemeMode>(
                key: const Key('appearance'),
                segments: [
                  ButtonSegment(value: ThemeMode.system, label: Text(l.appearanceSystem)),
                  ButtonSegment(value: ThemeMode.light, label: Text(l.appearanceLight)),
                  ButtonSegment(value: ThemeMode.dark, label: Text(l.appearanceDark)),
                ],
                selected: {settings.themeMode},
                onSelectionChanged: (s) => settings.themeMode = s.first,
              ),
            ),
            const Divider(),
            ListTile(
              key: const Key('network'),
              leading: const Icon(BrandIcons.network),
              title: Text(l.network),
              subtitle: Text(switch (messenger.status) {
                NetworkStatus.online => l.networkOnline(messenger.nodeCount),
                NetworkStatus.connecting => l.networkConnecting,
                NetworkStatus.noNodes => l.networkNoNodes,
                NetworkStatus.offline => l.networkOffline,
              }),
              onTap: () => _editNodes(context),
            ),
            GlobalSwitch(settings: settings),
            const Divider(),
            if (updates.available) ...[
              UpdateSettings(updates: updates, settings: settings),
              const Divider(),
            ],
            ListTile(
              leading: const Icon(BrandIcons.info),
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
