import 'package:material_ui/material_ui.dart';

import '../brand_icons.dart';
import '../l10n/generated/app_localizations.dart';
import '../notifications.dart';
import '../settings.dart';
import 'notice.dart';
import 'state_card.dart';

/// Asks once, above the chats, whether to tell the user about new messages.
class NoticesCard extends StatelessWidget {
  const NoticesCard({super.key, required this.notices});

  final NotificationController notices;

  @override
  Widget build(BuildContext context) {
    final l = AppLocalizations.of(context);
    return Notice(
      icon: BrandIcons.bell,
      title: l.notices,
      line: notices.canChoose ? l.noticesLinePhone : l.noticesLineComputer,
      details: [Text(notices.canChoose ? l.noticesBodyPhone : l.noticesBodyComputer)],
      actions: [
        NoticeAction(
          l.globalNotNow,
          () => notices.choose(NoticeMode.off),
          key: const Key('notices-not-now'),
          main: false,
        ),
        NoticeAction(
          l.noticesTurnOn,
          () => notices.choose(NoticeMode.instant),
          key: const Key('notices-on'),
        ),
      ],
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
