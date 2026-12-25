// ignore: unused_import
import 'package:intl/intl.dart' as intl;

import 'app_localizations.dart';

// ignore_for_file: type=lint

/// The translations for English (`en`).
class AppLocalizationsEn extends AppLocalizations {
  AppLocalizationsEn([String locale = 'en']) : super(locale);

  @override
  String get appName => 'Kemloop';

  @override
  String get welcomeTitle => 'Welcome to Kemloop';

  @override
  String get welcomeBody =>
      'Private chats with your family, protected with post-quantum encryption. Your keys stay on this device: no phone number or email is needed.';

  @override
  String get welcomeTestNotice =>
      'Test version: do not use it for anything important yet.';

  @override
  String get createAccount => 'Create my account';

  @override
  String get creatingAccount => 'Creating your account…';

  @override
  String get tabChats => 'Chats';

  @override
  String get tabSettings => 'Settings';

  @override
  String get chatsEmptyTitle => 'No contacts yet';

  @override
  String get chatsEmptyBody =>
      'Add someone with their Kemloop link or code, and share yours so they can add you.';

  @override
  String get addContact => 'Add contact';

  @override
  String get myCode => 'My code';

  @override
  String get contactLinkLabel => 'Link or code';

  @override
  String get contactLinkHint => 'https://kemloop.com/add#kem1…';

  @override
  String get contactNameLabel => 'Name';

  @override
  String get contactNameHint => 'How you call this person';

  @override
  String get save => 'Save';

  @override
  String get cancel => 'Cancel';

  @override
  String get paste => 'Paste';

  @override
  String get rename => 'Rename';

  @override
  String get remove => 'Remove';

  @override
  String removeContactQuestion(String name) {
    return 'Remove $name from your contacts?';
  }

  @override
  String contactAdded(String name) {
    return '$name added';
  }

  @override
  String get myCodeTitle => 'My Kemloop code';

  @override
  String get myCodeBody =>
      'Show this code to someone, or send them the link, so they can add you.';

  @override
  String get shareLink => 'Share link';

  @override
  String get copyLink => 'Copy link';

  @override
  String get linkCopied => 'Link copied';

  @override
  String shareText(String link) {
    return 'Add me on Kemloop: $link';
  }

  @override
  String get securityCode => 'Security code';

  @override
  String get securityCodeHelp =>
      'Compare it in person to be sure it is really you.';

  @override
  String get textSize => 'Text size';

  @override
  String get textSizeNormal => 'Normal';

  @override
  String get textSizeLarge => 'Large';

  @override
  String get textSizeLargest => 'Largest';

  @override
  String get textSizePreview => 'This is how messages will look.';

  @override
  String get about => 'About';

  @override
  String get aboutBody =>
      'Kemloop is open source (Apache-2.0) and has no owner. This is a test version that has not been audited.';

  @override
  String version(String app, String core) {
    return 'Version $app · core $core';
  }

  @override
  String get linkedDevice => 'Linked device';

  @override
  String get errorInvalidContact => 'That is not a Kemloop link or code.';

  @override
  String get errorOwnAddress => 'That is your own code.';

  @override
  String get errorAlreadyAdded => 'That contact is already in your list.';

  @override
  String get errorEmptyName => 'Write a name for this contact.';

  @override
  String get errorGeneric => 'Something went wrong. Please try again.';

  @override
  String get retry => 'Try again';

  @override
  String get noMessagesYet => 'No messages yet';

  @override
  String youSaid(String text) {
    return 'You: $text';
  }

  @override
  String get notAContact => 'Not in your contacts';

  @override
  String unreadCount(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count unread messages',
      one: '1 unread message',
    );
    return '$_temp0';
  }

  @override
  String get contactInfo => 'Contact details';

  @override
  String contactVerifyHint(String name) {
    return 'To be sure this is really $name, compare this address with the one on their My code screen, in person.';
  }

  @override
  String chatEmpty(String name) {
    return 'Write your first message to $name. Only you and $name can read it.';
  }

  @override
  String get messageHint => 'Message';

  @override
  String get send => 'Send';

  @override
  String get noticeStarted =>
      'Chat started. Messages are end-to-end encrypted.';

  @override
  String noticeAdded(String who) {
    return '$who joined';
  }

  @override
  String noticeRemoved(String who) {
    return '$who left';
  }

  @override
  String get noticeRemovedMe => 'You are no longer in this chat.';

  @override
  String noticeDevicesChanged(String name) {
    return '$name linked or removed a device. If you did not expect this, check with $name in person.';
  }

  @override
  String get noticeDevicesShort => 'Devices changed: check it was them';

  @override
  String errorUnreachable(String name) {
    return '$name has not opened Kemloop yet, so the message cannot be delivered. Try again later.';
  }

  @override
  String get errorNetwork =>
      'Cannot reach the network. Check your connection and the network setting.';

  @override
  String get network => 'Network';

  @override
  String get networkConnecting => 'Connecting to the network…';

  @override
  String get networkNoNodes =>
      'No network set yet. Add a node in Settings › Network.';

  @override
  String get networkOffline => 'Not connected. Pull down to try again.';

  @override
  String networkOnline(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: 'Connected through $count nodes',
      one: 'Connected through 1 node',
    );
    return '$_temp0';
  }

  @override
  String get networkNodesHelp =>
      'Addresses of the mailbox nodes to connect through, one per line. The test network will fill this in for you once it runs.';
}
