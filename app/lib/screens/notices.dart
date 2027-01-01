import 'package:material_ui/material_ui.dart';

import '../brand_icons.dart';
import '../l10n/generated/app_localizations.dart';
import '../notifications.dart';
import '../settings.dart';
import 'state_card.dart';

/// Asks once, above the chats, whether to tell the user about new messages.
class NoticesCard extends StatelessWidget {
  const NoticesCard({super.key, required this.notices});

  final NotificationController notices;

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
            Text(l.noticesTitle, style: theme.textTheme.titleLarge),
            const SizedBox(height: 8),
            Text(notices.canChoose ? l.noticesBodyPhone : l.noticesBodyComputer),
            const SizedBox(height: 16),
            Wrap(
              spacing: 12,
              runSpacing: 8,
              children: [
                FilledButton(
                  key: const Key('notices-on'),
                  onPressed: () => notices.choose(NoticeMode.instant),
                  child: Text(l.noticesTurnOn),
                ),
                TextButton(
                  key: const Key('notices-not-now'),
                  onPressed: () => notices.choose(NoticeMode.off),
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

/// The part of Settings about notifications.
class NoticesSettings extends StatelessWidget {
  const NoticesSettings({super.key, required this.notices});

  final NotificationController notices;

  @override
  Widget build(BuildContext context) {
    final l = AppLocalizations.of(context);
    return ListenableBuilder(
      listenable: notices,
      builder: (context, _) {
        final instant = notices.mode == NoticeMode.instant;
        return Column(
          children: [
            SwitchListTile(
              key: const Key('notices'),
              secondary: const Icon(BrandIcons.bell),
              title: Text(l.notices),
              subtitle: Text(
                !notices.on
                    ? l.noticesOff
                    : notices.canChoose
                    ? l.noticesOnPhone
                    : l.noticesOnComputer,
              ),
              value: notices.on,
              onChanged: (on) => notices.choose(on ? NoticeMode.instant : NoticeMode.off),
            ),
            if (notices.on && notices.canChoose)
              SwitchListTile(
                key: const Key('notices-fast'),
                secondary: const SizedBox(width: 24),
                title: Text(l.noticesFast),
                subtitle: Text(instant ? l.noticesFastOn : l.noticesFastOff),
                value: instant,
                onChanged: (fast) =>
                    notices.choose(fast ? NoticeMode.instant : NoticeMode.periodic),
              ),
            if (notices.blocked)
              _problem(l.noticesBlocked, l.noticesAllow, notices.openSettings)
            else if (notices.limited)
              _problem(l.noticesLimited, l.noticesAllow, notices.askUnlimited),
          ],
        );
      },
    );
  }

  Widget _problem(String text, String action, VoidCallback onPressed) => Padding(
    padding: const EdgeInsets.symmetric(horizontal: 16),
    child: NoticeCard(
      text: text,
      action: TextButton(onPressed: onPressed, child: Text(action)),
    ),
  );
}
