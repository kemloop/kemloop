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
  String get appearance => 'Appearance';

  @override
  String get appearanceSystem => 'Automatic';

  @override
  String get appearanceLight => 'Light';

  @override
  String get appearanceDark => 'Dark';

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
  String get networkNoNodes => 'No node found on this Wi-Fi.';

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
      'Usually empty: nodes on your Wi-Fi are found by themselves. To use others, write their addresses, one per line.';

  @override
  String get tabNode => 'Node';

  @override
  String get tabMyNode => 'My node';

  @override
  String get nodeOfferTitle => 'Turn on your node to start chatting';

  @override
  String get nodeOfferBody =>
      'Your node carries the encrypted messages of the devices on your Wi-Fi. It is already in this app: nothing else to download. Windows will ask you to allow it: answer Yes.';

  @override
  String get nodeTurnOn => 'Turn on my node';

  @override
  String get nodeTurnOff => 'Turn off my node';

  @override
  String get nodeSee => 'See';

  @override
  String get nodeOn => 'On';

  @override
  String get nodeOff => 'Off';

  @override
  String get nodeStarting => 'Turning on…';

  @override
  String get nodeFailed => 'Could not turn on';

  @override
  String get nodeOnBody =>
      'Phones and computers with Kemloop on this Wi-Fi find it by themselves.';

  @override
  String get nodeOnAloneBody =>
      'It works on this computer, but other devices cannot find it yet.';

  @override
  String get nodeOffBody =>
      'Turn it on so that the devices on this Wi-Fi can chat.';

  @override
  String get nodeStartingBody => 'If Windows asks for permission, answer Yes.';

  @override
  String get nodeFailedBody =>
      'Check that Kemloop is not open twice, and try again.';

  @override
  String get nodeFirewall =>
      'Windows is not letting other devices reach your node.';

  @override
  String get nodeFirewallAllow => 'Allow';

  @override
  String get nodePortTaken =>
      'Another program on this computer is using the port that phones search on. Close other Kemloop nodes, then turn yours off and on.';

  @override
  String get nodeDevices => 'Other devices connected';

  @override
  String get nodeOthers => 'Other nodes connected';

  @override
  String get nodeWaiting => 'Encrypted messages waiting';

  @override
  String get nodeDelivered => 'Delivered since it was turned on';

  @override
  String get nodeSpace => 'Space used';

  @override
  String get nodeSince => 'On since';

  @override
  String get nodeAddPhone => 'Add a phone';

  @override
  String get nodeAddPhoneBody =>
      'Install Kemloop on it and connect it to this same Wi-Fi. There is nothing to set up.';

  @override
  String get nodeKeepOpen => 'Keep Kemloop open';

  @override
  String get nodeKeepOpenBody =>
      'The node stops when you close the app or the computer sleeps. Waiting messages are kept, for up to 72 hours.';

  @override
  String get nodeAdvanced => 'Address of the node';

  @override
  String get nodeAddressHelp =>
      'Only if a device does not find the node by itself: paste this in Settings › Network there.';

  @override
  String get nodeCopy => 'Copy';

  @override
  String get nodeCopied => 'Address copied';

  @override
  String get nodeUsedBody => 'Your encrypted messages go through it.';

  @override
  String get nodeSearching => 'Looking for a node…';

  @override
  String get nodeSearchingBody => 'This takes a few seconds.';

  @override
  String get nodeNotFound => 'No node found';

  @override
  String get nodeNotFoundBody =>
      'Open Kemloop on a computer on this same Wi-Fi and turn on its node. This phone will find it by itself.';

  @override
  String get nodeAwayBody =>
      'No node answered. If you are away from home, check that your computer is awake, with Kemloop open and its node on. This phone keeps trying by itself.';

  @override
  String get nodeSearchAgain => 'Search again';

  @override
  String get activityTitle => 'Recent activity';

  @override
  String get activitySeeAll => 'See all';

  @override
  String get activityEmpty => 'Nothing yet.';

  @override
  String get activityNoProblems => 'No problems.';

  @override
  String get activityProblemsOnly => 'Only problems';

  @override
  String get activityPrivacy =>
      'It stays on this device. It does not include your messages or who you talk to.';

  @override
  String get activityCopy => 'Copy';

  @override
  String get activityCopied => 'Activity copied';

  @override
  String get activityClear => 'Delete the list';

  @override
  String get activityNodeStarted => 'Your node turned on';

  @override
  String get activityNodeStopped => 'Your node turned off';

  @override
  String get activityNodeFailed => 'Your node could not turn on';

  @override
  String get activityDeviceConnected => 'A device connected';

  @override
  String get activityDeviceLeft => 'A device disconnected';

  @override
  String get activityOtherNodeConnected => 'Another node connected';

  @override
  String get activityOtherNodeLeft => 'Another node disconnected';

  @override
  String get activityMessageStored => 'Encrypted message received by your node';

  @override
  String get activityMessageDelivered =>
      'Encrypted message delivered by your node';

  @override
  String activityMessagesExpired(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count messages expired without being collected',
      one: '1 message expired without being collected',
    );
    return '$_temp0';
  }

  @override
  String get activityRequestRefused => 'Your node refused a request';

  @override
  String get activityConnectionFailed => 'Could not connect to a node';

  @override
  String get activityMessageSent => 'You sent a message';

  @override
  String activityMessagesReceived(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: 'You received $count messages',
      one: 'You received 1 message',
    );
    return '$_temp0';
  }

  @override
  String get activitySendFailed => 'A message could not be sent';

  @override
  String get activityReceiveFailed => 'New messages could not be read';

  @override
  String get activityAppError => 'The app had an error';

  @override
  String updateTitle(String version) {
    return 'New version $version';
  }

  @override
  String get updateBody =>
      'Your account and messages stay as they are. Kemloop closes for a moment to update.';

  @override
  String get updateNow => 'Update';

  @override
  String updateDownloading(int percent) {
    return 'Downloading the new version… $percent%';
  }

  @override
  String get updateInstalling => 'Installing. If your device asks, accept.';

  @override
  String get updateAllowBody =>
      'Android needs your permission once for Kemloop to update itself. Turn it on for Kemloop, come back here and tap Update.';

  @override
  String get updateAllow => 'Give permission';

  @override
  String get updateFailed =>
      'The new version could not be installed. Your Kemloop has not changed. Try again.';

  @override
  String get updateCheck => 'Look for a new version';

  @override
  String get updateChecking => 'Looking…';

  @override
  String get updateUpToDate => 'You have the newest version';

  @override
  String get updateCheckFailed =>
      'Could not check. Is there an internet connection?';

  @override
  String get updateAuto => 'Tell me about new versions';

  @override
  String get updateAutoBody =>
      'Asks GitHub, where the versions are published. It does not send your account or messages.';

  @override
  String get outsideTitle => 'Chat outside this Wi-Fi too?';

  @override
  String get outsideBody =>
      'Kemloop will use a public bridge to connect you with people in other homes. Your internet address (IP) will be visible to the people you chat with, to other Kemloop nodes and to the bridge. None of them but your contact can read your messages.';

  @override
  String get outsideAllow => 'Turn on';

  @override
  String get outsideNotNow => 'Not now';

  @override
  String get outsideSwitch => 'Chat outside this Wi-Fi';

  @override
  String get outsideOff =>
      'Off: Kemloop only works on this Wi-Fi. If you turn it on, your internet address (IP) will be visible to your contacts, to other nodes and to the public bridge.';

  @override
  String get outsideOn =>
      'On. Send your code to people in other homes so that they can write to you.';

  @override
  String get outsideWaiting =>
      'Connecting to the public bridge… Without internet, your node keeps working on this Wi-Fi.';

  @override
  String get myCodeLocal =>
      'This code only works for people on your Wi-Fi. For someone in another home, turn on the chat outside this Wi-Fi and connect to a node; then share your code again.';
}
