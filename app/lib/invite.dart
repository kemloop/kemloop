import 'package:flutter/services.dart';
import 'package:material_ui/material_ui.dart';
import 'package:share_plus/share_plus.dart';

import 'core.dart';
import 'l10n/generated/app_localizations.dart';

/// Opens the system's share sheet with an invitation: a text with the contact
/// link of [account], whose page offers the downloads of the app.
///
/// Invitations end up in groups, so the link does not name the user's nodes
/// (`&n=`), as the one in "My code" can: the new app finds the network by itself.
Future<void> inviteFriends(BuildContext context, AccountInfo account) async {
  final l = AppLocalizations.of(context);
  final messenger = ScaffoldMessenger.of(context);
  final text = l.inviteText(account.contactLink);
  ShareResult result;
  try {
    result = await SharePlus.instance.share(ShareParams(text: text));
  } on PlatformException {
    result = ShareResult.unavailable;
  }
  // Windows never tells whether something was shared, and its sheet does not
  // list every app, so the invitation is also left ready to paste.
  if (result.status != ShareResultStatus.unavailable) return;
  await Clipboard.setData(ClipboardData(text: text));
  messenger.showSnackBar(SnackBar(content: Text(l.inviteCopied)));
}
