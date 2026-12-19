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
      'Private chats with your family, protected with post-quantum encryption. Your keys stay on this phone: no phone number or email is needed.';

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
  String get chatComingSoon =>
      'Messages arrive in the next test version. For now you can collect your contacts.';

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
}
