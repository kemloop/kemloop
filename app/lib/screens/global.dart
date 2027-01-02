import 'package:material_ui/material_ui.dart';

import '../brand_icons.dart';
import '../l10n/generated/app_localizations.dart';
import '../settings.dart';
import 'notice.dart';

/// Asks once, above the chats, whether to use the global network. It is for
/// accounts from earlier versions; new ones read it when they are created.
class GlobalCard extends StatelessWidget {
  const GlobalCard({super.key, required this.settings});

  final AppSettings settings;

  @override
  Widget build(BuildContext context) {
    final l = AppLocalizations.of(context);
    return Notice(
      icon: BrandIcons.network,
      title: l.globalTitle,
      line: l.globalLine,
      details: [Text(l.globalBody)],
      actions: [
        NoticeAction(
          l.globalNotNow,
          () => settings.global = false,
          key: const Key('global-not-now'),
          main: false,
        ),
        NoticeAction(
          l.globalConnect,
          () => settings.global = true,
          key: const Key('global-connect'),
        ),
      ],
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
