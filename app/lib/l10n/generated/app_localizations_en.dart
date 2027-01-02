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
  String get moreOptions => 'More options';

  @override
  String get chatsEmptyBody =>
      'Invite someone to chat with you, or add them with their Kemloop link or code.';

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
  String get inviteFriends => 'Invite friends';

  @override
  String get inviteHelp => 'They get a link to download the app and add you';

  @override
  String inviteText(String link) {
    return 'Let\'s chat on Kemloop, a private chat that needs no phone number. Download the app and add me: $link';
  }

  @override
  String get inviteCopied =>
      'Invitation copied. You can also paste it in any chat.';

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
  String get language => 'Language';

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
  String get block => 'Block';

  @override
  String get unblock => 'Unblock';

  @override
  String blockQuestion(String name) {
    return 'Block $name?';
  }

  @override
  String get blockExplanation =>
      'You will stop getting their messages, and this chat leaves your list. They are not told. What they write while blocked is lost, even if you unblock them later.';

  @override
  String blockDone(String name) {
    return '$name is blocked. You can undo it in Settings.';
  }

  @override
  String get blockedPeople => 'Blocked people';

  @override
  String get blockedNone => 'You have not blocked anyone.';

  @override
  String get blockedHelp =>
      'Their messages do not reach you, and they are not told. If you unblock someone, the chat comes back with what you already had.';

  @override
  String get errorBlocked =>
      'You blocked this person. To chat with them, unblock them first in Settings › Blocked people.';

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
  String get attach => 'Add a photo or a file';

  @override
  String get today => 'Today';

  @override
  String get yesterday => 'Yesterday';

  @override
  String get voiceNote => 'Voice note';

  @override
  String get voiceRecord => 'Record a voice note';

  @override
  String get voiceDiscard => 'Discard';

  @override
  String get voicePlay => 'Play';

  @override
  String get voicePause => 'Pause';

  @override
  String get voiceSpeed => 'Speed';

  @override
  String get voiceNoMicrophone =>
      'Allow the microphone in your device\'s settings to record.';

  @override
  String get voiceFailed => 'The voice note could not be recorded.';

  @override
  String get voicePlayFailed => 'This voice note cannot be played.';

  @override
  String get attachPhoto => 'Photo';

  @override
  String get attachFile => 'File';

  @override
  String get photoPrivate => 'Sent without its location or other data.';

  @override
  String get videoPlace =>
      'A video can carry the location where it was recorded.';

  @override
  String get photoUnreadable => 'This photo cannot be opened here.';

  @override
  String get photoShow => 'Show photo';

  @override
  String get fileTooLarge => 'Files can be up to 10 MB.';

  @override
  String get fileSaved => 'Saved';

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
    return '$name cannot receive messages right now. They may not have opened Kemloop yet, or not for a month. Try again later.';
  }

  @override
  String get notSent => 'Not sent';

  @override
  String get stateQueued => 'Waiting to be sent';

  @override
  String get stateSent => 'Sent';

  @override
  String get stateExpired => 'Not confirmed';

  @override
  String expiredNotice(String name) {
    return '$name has not confirmed the marked messages in 3 days, and the network no longer keeps them. If you send them again and they had arrived, they will show twice.';
  }

  @override
  String get messageCopy => 'Copy';

  @override
  String get messageEdit => 'Edit';

  @override
  String get messageDelete => 'Delete';

  @override
  String get messageEdited => 'Edited';

  @override
  String get messageDeleted => 'Message deleted';

  @override
  String get editing => 'Editing message';

  @override
  String get deleteQuestion => 'Delete this message?';

  @override
  String deleteExplanation(String name) {
    return 'It is deleted for $name too. Copies they already made cannot be removed.';
  }

  @override
  String get sendAgain => 'Send again';

  @override
  String get stateDelivered => 'Delivered';

  @override
  String get stateRead => 'Read';

  @override
  String get network => 'Network';

  @override
  String get networkConnecting => 'Connecting to the network…';

  @override
  String get networkNoNodes =>
      'No node of the network is answering. Kemloop keeps trying.';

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
      'Usually empty: Kemloop finds the nodes by itself. To use others as well, write their addresses, one per line.';

  @override
  String get tabNode => 'Network';

  @override
  String get tabMyNode => 'My node';

  @override
  String get nodeOfferTitle => 'Turn on your node to strengthen the network';

  @override
  String get nodeOfferLine =>
      'It carries other people\'s encrypted messages and keeps up to 5 GB of them.';

  @override
  String get nodeOfferBody =>
      'No other node is answering now, so you need yours to chat. It keeps messages only for a while. It is already in this app. Windows will ask you to allow it: answer Yes.';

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
      'Your node is part of the network and carries encrypted messages for you and for other people.';

  @override
  String get nodeOnAloneBody =>
      'It works, but the devices next to this computer cannot find it directly yet.';

  @override
  String get nodeOffBody =>
      'Turn it on to carry encrypted messages for you and for other people. It uses up to 5 GB of disk and your internet connection.';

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
      'Install Kemloop on it and open it. There is nothing to set up.';

  @override
  String get nodeKeepOpen => 'Keep Kemloop open';

  @override
  String get nodeKeepOpenBody =>
      'The node stops when you close the app or the computer sleeps. Waiting messages are kept, for up to 72 hours.';

  @override
  String get startup => 'Open with Windows';

  @override
  String get startupOff =>
      'If you restart the computer or quit Kemloop, your node stays off until you open it again.';

  @override
  String get startupOn =>
      'When you sign in to Windows, Kemloop opens next to the clock and turns your node on. Closing its window does not turn the node off.';

  @override
  String get startupRefused =>
      'Windows did not allow the change. Look for Kemloop in Windows Settings › Apps › Startup.';

  @override
  String get keepAwake => 'Keep the computer awake';

  @override
  String get keepAwakeOff =>
      'Your node stops when the computer goes to sleep. Waiting messages are kept, for up to 72 hours.';

  @override
  String get keepAwakeOn =>
      'While your node is on and the computer is plugged in, it does not go to sleep by itself. The screen does turn off. It uses more power and data. Closing the lid still puts it to sleep.';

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
      'No node of the network is answering. They run on computers of people who use Kemloop: open it on one and turn on its node. This device keeps trying by itself.';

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
  String get updateLine => 'Your account and messages stay.';

  @override
  String get updateBody => 'Kemloop closes for a moment to update.';

  @override
  String get updateNews => 'What is new';

  @override
  String get updateNow => 'Update';

  @override
  String updateDownloading(int percent) {
    return 'Downloading… $percent%';
  }

  @override
  String get updateInstalling => 'Installing. If your device asks, accept.';

  @override
  String get updateAllowBody =>
      'Android needs your permission, only once. Turn it on for Kemloop and come back here.';

  @override
  String get updateAllow => 'Give permission';

  @override
  String get updateFailed => 'It could not be installed. Try again.';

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
  String get myCodeLocal =>
      'The global network is off, so this code only works for people next to you, on your same network.';

  @override
  String get nodeOnLocalBody =>
      'Your node works on your own network only. To open it to everyone, turn on the global network in Settings.';

  @override
  String get nodeOnWaitingBody =>
      'It is on, and still joining the global network. Check that this computer has internet.';

  @override
  String get globalTitle => 'Connect to the global network';

  @override
  String get globalLine =>
      'A public bridge, run by another company, sees your internet address (IP). Nodes see which account writes to which.';

  @override
  String get globalBody =>
      'Kemloop connects by itself to the nodes of the global network, from any internet connection. Nodes and other people do not see your IP. Nobody but your contacts can read your messages. If you have a node, it will carry messages for other people.';

  @override
  String get globalConnect => 'Connect';

  @override
  String get globalNotNow => 'Not now';

  @override
  String get globalSwitch => 'Global network';

  @override
  String get globalOn =>
      'On: you can write to anyone, from any internet connection. The public bridge sees your internet address (IP).';

  @override
  String get globalOff =>
      'Off: Kemloop only works with devices on your same network, and your internet address (IP) is not shown to anyone.';

  @override
  String get welcomeNetwork =>
      'When you create or recover your account, Kemloop connects by itself to its global network. A public bridge, run by another company, sees your internet address (IP); nodes and other people do not. The nodes cannot read your messages, but they can see which account writes to which. You can turn this off in Settings.';

  @override
  String get mapTitle => 'The global network';

  @override
  String mapCount(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count nodes on now',
      one: '1 node on now',
    );
    return '$_temp0';
  }

  @override
  String get mapLooking => 'Looking at the network…';

  @override
  String get mapYou => 'You';

  @override
  String get mapMine => 'Your node';

  @override
  String get mapConnected => 'Connected to you';

  @override
  String get mapOthers => 'Other nodes';

  @override
  String get mapPrivacy =>
      'The drawing does not show where nodes are: Kemloop does not know.';

  @override
  String get mapOnlyOne =>
      'With only one node, messages stop while it is off. Each computer that turns on its node makes the network stronger.';

  @override
  String get tabWallet => 'Wallet';

  @override
  String coins(String amount) {
    return '$amount TKEM';
  }

  @override
  String get walletTestCoins =>
      'Test coins (TKEM): they have no value and cannot be bought or sold.';

  @override
  String get walletFirstTitle => 'Try out payments';

  @override
  String get walletFirstBody =>
      'A wallet is separate from your chat account. It is made on this device and nobody is told whose it is. You can have as many as you want.';

  @override
  String get walletCreate => 'Create a wallet';

  @override
  String walletName(int number) {
    return 'Wallet $number';
  }

  @override
  String get walletNew => 'New wallet';

  @override
  String get walletNewBody => 'Made right away, with no link to the others.';

  @override
  String get walletCollects => 'collects rewards';

  @override
  String get walletSend => 'Send';

  @override
  String get walletSending => 'Sending…';

  @override
  String get walletSent => 'Payment made';

  @override
  String get walletReceive => 'Receive';

  @override
  String get walletReceiveBody =>
      'Show this code or share the address to be paid with test coins.';

  @override
  String get walletGift => 'Get 100 test coins';

  @override
  String get walletGiftDone => 'The test coins arrived';

  @override
  String get walletGiftReceived => 'Test coins';

  @override
  String get walletPayments => 'Payments';

  @override
  String get walletNoPayments => 'No payments yet.';

  @override
  String walletFrom(String wallet) {
    return 'From $wallet';
  }

  @override
  String walletTo(String wallet) {
    return 'To $wallet';
  }

  @override
  String get walletFailed => 'not made';

  @override
  String get walletPublic =>
      'Payments are public: which wallet paid which, when and how much. They never say whose the wallets are or where people are.';

  @override
  String get walletOwnLinked =>
      'Moving coins between your own wallets is public too: anyone can see that they are related.';

  @override
  String get walletPayTo => 'Wallet to pay';

  @override
  String get walletAmount => 'Amount';

  @override
  String walletAmountError(String example) {
    return 'Write an amount, for example $example.';
  }

  @override
  String get walletInvalid => 'That is not the address of another wallet.';

  @override
  String get walletNotEnough => 'This wallet does not have enough coins.';

  @override
  String get walletNoChain =>
      'The test chain does not answer. It works while the computer that keeps it is on, with Kemloop open and its node on. Your wallets and coins are safe.';

  @override
  String get walletOtherChain =>
      'A different test chain answers. You can use your wallets on it; what they had on the earlier one stays there.';

  @override
  String get walletUseNewChain => 'Use the new chain';

  @override
  String get walletRefused =>
      'The test chain did not accept it. The computer that keeps the chain has the details in its list of errors.';

  @override
  String get walletUnconfirmed =>
      'It was sent, but the chain has not confirmed it. Look at your payments in a minute before sending it again.';

  @override
  String get walletStorage =>
      'The wallets could not be read or saved on this device. Recent activity says why.';

  @override
  String get walletShare => 'Other apps';

  @override
  String get shareInChat => 'Send in a chat';

  @override
  String get shareNoContacts =>
      'Add a contact in Chats first, and then you can send it here.';

  @override
  String get walletCopy => 'Copy address';

  @override
  String get walletCopied => 'Address copied';

  @override
  String get walletNameTitle => 'Name this wallet';

  @override
  String get walletNameHelp =>
      'Only you see it, on this device. Leave it empty to remove it.';

  @override
  String get walletPayFromChat => 'Send TKEM';

  @override
  String walletPayFromChatTo(String wallet) {
    return 'Send TKEM to $wallet';
  }

  @override
  String get scanTitle => 'Scan a code';

  @override
  String get scanWalletBody =>
      'Point the camera at the code of the wallet to pay.';

  @override
  String get scanNotWallet => 'That code is not of a wallet.';

  @override
  String get scanNoCamera => 'The camera could not start.';

  @override
  String get scanNoPermission =>
      'Kemloop needs permission to use the camera. You can give it in the phone\'s settings, or paste the address instead.';

  @override
  String get rewardsTitle => 'Rewards (test)';

  @override
  String get rewardsBody =>
      'Nodes earn test coins for being on. When the network needs more capacity, each node earns more; when there is plenty, less.';

  @override
  String rewardsPrice(int minutes) {
    return 'Each node, every $minutes minutes';
  }

  @override
  String get rewardsNodes => 'Nodes on, and needed';

  @override
  String rewardsNodesOf(int nodes, int wanted) {
    return '$nodes / $wanted';
  }

  @override
  String rewardsEarned(String wallet) {
    return 'Received in $wallet';
  }

  @override
  String rewardsUp(String start) {
    return 'The network needs capacity: the reward went up from $start.';
  }

  @override
  String rewardsDown(String start) {
    return 'The network has capacity to spare: the reward went down from $start.';
  }

  @override
  String get rewardsSteady => 'This is the reward the chain started with.';

  @override
  String get rewardsPublic =>
      'Rewards go to a wallet, and the chain shows that this wallet belongs to someone with a node. Use a separate one if you prefer.';

  @override
  String get rewardsNodeOff => 'Turn on your node to earn.';

  @override
  String get rewardsCounted =>
      'Your node was counted. The reward arrives when the period ends.';

  @override
  String get rewardsNotCounted =>
      'Your node has not been counted in this period yet.';

  @override
  String get rewardsCollect => 'Collect in my wallet';

  @override
  String get rewardsStop => 'Stop collecting';

  @override
  String get chainTitle => 'Test chain';

  @override
  String get chainFailed => 'Did not start';

  @override
  String get chainOffBody =>
      'Turn it on to try out payments and rewards. This computer keeps the chain, and your other devices use it through your node.';

  @override
  String get chainStartingBody =>
      'The test chain is starting. It takes a few seconds.';

  @override
  String get chainOnBody =>
      'Payments and rewards work while this computer is on with Kemloop open. Balances are kept when you close it.';

  @override
  String get chainFailedBody =>
      'Try again. If it keeps failing, Recent activity says why.';

  @override
  String get chainTurnOn => 'Turn on the test chain';

  @override
  String get chainTurnOff => 'Turn off the test chain';

  @override
  String get chainNeedsNode =>
      'Your node is off, so only this computer can use the chain. Turn it on in My node for your phone to pay.';

  @override
  String get chainBlock => 'Last block';

  @override
  String get chainDemand => 'Nodes the network needs';

  @override
  String get chainDemandBody =>
      'Raise it to pretend that more people use the network, and watch the reward go up every 5 minutes. In the real network this would be measured, with periods of a day.';

  @override
  String get chainLess => 'One less';

  @override
  String get chainMore => 'One more';

  @override
  String get chainErrors => 'Errors of the chain';

  @override
  String get chainErrorsBody =>
      'What goes wrong while testing. They stay on this computer; copy them if you want to send them. They name no wallets or amounts.';

  @override
  String get chainErrorsOff => 'Turn on the chain to see them.';

  @override
  String get chainErrorsNone => 'No errors.';

  @override
  String get chainErrorsCopy => 'Copy the errors';

  @override
  String get chainErrorsCopied => 'Errors copied';

  @override
  String get chainErrorsClear => 'Delete the errors';

  @override
  String get chainErrorTransaction => 'A transaction was not accepted';

  @override
  String get chainErrorTestCoins => 'Test coins could not be given';

  @override
  String get chainErrorProgram => 'The chain\'s program failed';

  @override
  String get activityChainStarted => 'Test chain on';

  @override
  String get activityChainStopped => 'Test chain off';

  @override
  String get activityChainFailed => 'The test chain failed';

  @override
  String get activityPaymentSent => 'Payment made';

  @override
  String get activityPaymentFailed => 'A payment failed';

  @override
  String get activityRewardFailed =>
      'The node could not be counted for its reward';

  @override
  String get chainOn => 'On';

  @override
  String get chainOff => 'Off';

  @override
  String get chainStarting => 'Starting…';

  @override
  String get notices => 'Message notifications';

  @override
  String get noticesLinePhone => 'Uses a fixed icon and some battery.';

  @override
  String get noticesLineComputer =>
      'When you close the window, Kemloop stays next to the clock.';

  @override
  String get noticesBodyPhone =>
      'Kemloop stays running to tell you about new messages while it is closed, so you will see a small fixed icon. It does it without Google or any other company in between. Android will ask for your permission.';

  @override
  String get noticesBodyComputer =>
      'Kemloop tells you about new messages while you do other things, and your node keeps working. To close it completely, right-click its icon.';

  @override
  String get noticesTurnOn => 'Turn on';

  @override
  String get noticesOff =>
      'Off: you only see new messages when you open Kemloop.';

  @override
  String get noticesOnPhone => 'On. They never say who wrote or what.';

  @override
  String get noticesOnComputer =>
      'On. They never say who wrote or what. When you close the window, Kemloop stays next to the clock.';

  @override
  String get noticesFast => 'Fast notifications';

  @override
  String get noticesFastOn =>
      'Kemloop looks about every 2 minutes. It shows a fixed icon and uses some more battery.';

  @override
  String get noticesFastOff =>
      'Without the fixed icon and with less battery, but they can be 15 minutes late, or hours if the phone is not being used.';

  @override
  String get noticesBlocked =>
      'Your phone is not showing Kemloop\'s notifications.';

  @override
  String get noticesLimited =>
      'Your phone limits Kemloop to save battery, so notifications can be late while it sleeps.';

  @override
  String get noticesAllow => 'Allow';

  @override
  String get noticeMore => 'More details';

  @override
  String get noticeLess => 'Fewer details';

  @override
  String newMessages(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: 'You have $count new messages',
      one: 'You have a new message',
    );
    return '$_temp0';
  }

  @override
  String get trayOpen => 'Open Kemloop';

  @override
  String get trayQuit => 'Quit Kemloop';

  @override
  String get haveAccount => 'I already have an account';

  @override
  String get backupTitle => 'Account backup';

  @override
  String get backupHelp => 'To go on with your account on another device';

  @override
  String get backupNone =>
      'You have no backup: if you lose this device, you lose the account';

  @override
  String backupLast(String date) {
    return 'Last one: $date';
  }

  @override
  String backupOutdated(String date) {
    return 'Last one: $date. It lacks your latest contacts or wallets';
  }

  @override
  String get backupBody =>
      'Save a file with your account and your contacts, locked with a password. If you lose or change this device, you open it on the new one and go on with the same account.';

  @override
  String get backupNoMessages =>
      'Messages are not in it: they stay only on this device.';

  @override
  String get backupPassword => 'Backup password';

  @override
  String get backupPasswordAgain => 'Write it again';

  @override
  String get copy => 'Copy';

  @override
  String get backupSuggest => 'Suggest one';

  @override
  String get backupPasswordCopied => 'Password copied';

  @override
  String get backupPasswordDifferent => 'The two passwords are different.';

  @override
  String get backupPasswordShort =>
      'Use at least 12 characters. Several words together work well.';

  @override
  String backupWallets(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: 'Include my $count wallets',
      one: 'Include my wallet',
    );
    return '$_temp0';
  }

  @override
  String get backupWalletsHelp =>
      'Without it, they cannot be recovered. Nobody can see which ones are yours without the password.';

  @override
  String get backupWarning =>
      'Keep the password somewhere safe, apart from the file. Nobody can recover it for you, not even Kemloop. Whoever has the file and the password can use your account.';

  @override
  String get backupSave => 'Save the backup';

  @override
  String get backupMaking => 'Preparing it…';

  @override
  String get backupSaved => 'Backup saved. Keep a copy outside this device.';

  @override
  String get backupNotSaved =>
      'It could not be saved there. Try another folder.';

  @override
  String get restoreTitle => 'Recover my account';

  @override
  String get restoreBody =>
      'Choose the backup file you saved and write its password.';

  @override
  String get restorePick => 'Choose the file';

  @override
  String get restoreNotRead => 'That file could not be read.';

  @override
  String get restoreNotABackup =>
      'That file is not a Kemloop backup, or it was made by a newer version of the app.';

  @override
  String get restoreWrongPassword =>
      'The password is not the one of this backup.';

  @override
  String get restoreOneDevice =>
      'Use the account on one device at a time. If you still have the old one, stop using Kemloop there: messages will arrive only here.';

  @override
  String get restoring => 'Recovering…';

  @override
  String noticeRenewed(String name) {
    return '$name now uses their account on a new device. If you did not expect this, check with $name in person.';
  }

  @override
  String get show => 'Show';

  @override
  String get hide => 'Hide';
}
