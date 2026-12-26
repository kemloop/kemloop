import 'dart:async';

import 'package:flutter/foundation.dart';
import 'package:flutter/widgets.dart';
import 'package:material_ui/material_ui.dart' show GlobalMaterialLocalizations;
import 'package:intl/intl.dart' as intl;

import 'app_localizations_en.dart';
import 'app_localizations_es.dart';

// ignore_for_file: type=lint

/// Callers can lookup localized strings with an instance of AppLocalizations
/// returned by `AppLocalizations.of(context)`.
///
/// Applications need to include `AppLocalizations.delegate()` in their app's
/// `localizationDelegates` list, and the locales they support in the app's
/// `supportedLocales` list. For example:
///
/// ```dart
/// import 'generated/app_localizations.dart';
///
/// return MaterialApp(
///   localizationsDelegates: AppLocalizations.localizationsDelegates,
///   supportedLocales: AppLocalizations.supportedLocales,
///   home: MyApplicationHome(),
/// );
/// ```
///
/// ## Update pubspec.yaml
///
/// Please make sure to update your pubspec.yaml to include the following
/// packages:
///
/// ```yaml
/// dependencies:
///   # Internationalization support.
///   flutter_localizations:
///     sdk: flutter
///   intl: any # Use the pinned version from flutter_localizations
///
///   # Rest of dependencies
/// ```
///
/// ## iOS Applications
///
/// iOS applications define key application metadata, including supported
/// locales, in an Info.plist file that is built into the application bundle.
/// To configure the locales supported by your app, you’ll need to edit this
/// file.
///
/// First, open your project’s ios/Runner.xcworkspace Xcode workspace file.
/// Then, in the Project Navigator, open the Info.plist file under the Runner
/// project’s Runner folder.
///
/// Next, select the Information Property List item, select Add Item from the
/// Editor menu, then select Localizations from the pop-up menu.
///
/// Select and expand the newly-created Localizations item then, for each
/// locale your application supports, add a new item and select the locale
/// you wish to add from the pop-up menu in the Value field. This list should
/// be consistent with the languages listed in the AppLocalizations.supportedLocales
/// property.
abstract class AppLocalizations {
  AppLocalizations(String locale)
    : localeName = intl.Intl.canonicalizedLocale(locale.toString());

  final String localeName;

  static AppLocalizations of(BuildContext context) {
    return Localizations.of<AppLocalizations>(context, AppLocalizations)!;
  }

  static const LocalizationsDelegate<AppLocalizations> delegate =
      _AppLocalizationsDelegate();

  /// A list of this localizations delegate along with the default localizations
  /// delegates.
  ///
  /// Returns a list of localizations delegates containing this delegate along with
  /// GlobalMaterialLocalizations.delegates.
  ///
  /// Additional delegates can be added by appending to this list in
  /// MaterialApp. This list does not have to be used at all if a custom list
  /// of delegates is preferred or required.
  static const List<LocalizationsDelegate<dynamic>> localizationsDelegates =
      <LocalizationsDelegate<dynamic>>[
        delegate,
        ...GlobalMaterialLocalizations.delegates,
      ];

  /// A list of this localizations delegate's supported locales.
  static const List<Locale> supportedLocales = <Locale>[
    Locale('en'),
    Locale('es'),
  ];

  /// No description provided for @appName.
  ///
  /// In en, this message translates to:
  /// **'Kemloop'**
  String get appName;

  /// No description provided for @welcomeTitle.
  ///
  /// In en, this message translates to:
  /// **'Welcome to Kemloop'**
  String get welcomeTitle;

  /// No description provided for @welcomeBody.
  ///
  /// In en, this message translates to:
  /// **'Private chats with your family, protected with post-quantum encryption. Your keys stay on this device: no phone number or email is needed.'**
  String get welcomeBody;

  /// No description provided for @welcomeTestNotice.
  ///
  /// In en, this message translates to:
  /// **'Test version: do not use it for anything important yet.'**
  String get welcomeTestNotice;

  /// No description provided for @createAccount.
  ///
  /// In en, this message translates to:
  /// **'Create my account'**
  String get createAccount;

  /// No description provided for @creatingAccount.
  ///
  /// In en, this message translates to:
  /// **'Creating your account…'**
  String get creatingAccount;

  /// No description provided for @tabChats.
  ///
  /// In en, this message translates to:
  /// **'Chats'**
  String get tabChats;

  /// No description provided for @tabSettings.
  ///
  /// In en, this message translates to:
  /// **'Settings'**
  String get tabSettings;

  /// No description provided for @chatsEmptyTitle.
  ///
  /// In en, this message translates to:
  /// **'No contacts yet'**
  String get chatsEmptyTitle;

  /// No description provided for @chatsEmptyBody.
  ///
  /// In en, this message translates to:
  /// **'Add someone with their Kemloop link or code, and share yours so they can add you.'**
  String get chatsEmptyBody;

  /// No description provided for @addContact.
  ///
  /// In en, this message translates to:
  /// **'Add contact'**
  String get addContact;

  /// No description provided for @myCode.
  ///
  /// In en, this message translates to:
  /// **'My code'**
  String get myCode;

  /// No description provided for @contactLinkLabel.
  ///
  /// In en, this message translates to:
  /// **'Link or code'**
  String get contactLinkLabel;

  /// No description provided for @contactLinkHint.
  ///
  /// In en, this message translates to:
  /// **'https://kemloop.com/add#kem1…'**
  String get contactLinkHint;

  /// No description provided for @contactNameLabel.
  ///
  /// In en, this message translates to:
  /// **'Name'**
  String get contactNameLabel;

  /// No description provided for @contactNameHint.
  ///
  /// In en, this message translates to:
  /// **'How you call this person'**
  String get contactNameHint;

  /// No description provided for @save.
  ///
  /// In en, this message translates to:
  /// **'Save'**
  String get save;

  /// No description provided for @cancel.
  ///
  /// In en, this message translates to:
  /// **'Cancel'**
  String get cancel;

  /// No description provided for @paste.
  ///
  /// In en, this message translates to:
  /// **'Paste'**
  String get paste;

  /// No description provided for @rename.
  ///
  /// In en, this message translates to:
  /// **'Rename'**
  String get rename;

  /// No description provided for @remove.
  ///
  /// In en, this message translates to:
  /// **'Remove'**
  String get remove;

  /// No description provided for @removeContactQuestion.
  ///
  /// In en, this message translates to:
  /// **'Remove {name} from your contacts?'**
  String removeContactQuestion(String name);

  /// No description provided for @contactAdded.
  ///
  /// In en, this message translates to:
  /// **'{name} added'**
  String contactAdded(String name);

  /// No description provided for @myCodeTitle.
  ///
  /// In en, this message translates to:
  /// **'My Kemloop code'**
  String get myCodeTitle;

  /// No description provided for @myCodeBody.
  ///
  /// In en, this message translates to:
  /// **'Show this code to someone, or send them the link, so they can add you.'**
  String get myCodeBody;

  /// No description provided for @shareLink.
  ///
  /// In en, this message translates to:
  /// **'Share link'**
  String get shareLink;

  /// No description provided for @copyLink.
  ///
  /// In en, this message translates to:
  /// **'Copy link'**
  String get copyLink;

  /// No description provided for @linkCopied.
  ///
  /// In en, this message translates to:
  /// **'Link copied'**
  String get linkCopied;

  /// No description provided for @shareText.
  ///
  /// In en, this message translates to:
  /// **'Add me on Kemloop: {link}'**
  String shareText(String link);

  /// No description provided for @securityCode.
  ///
  /// In en, this message translates to:
  /// **'Security code'**
  String get securityCode;

  /// No description provided for @securityCodeHelp.
  ///
  /// In en, this message translates to:
  /// **'Compare it in person to be sure it is really you.'**
  String get securityCodeHelp;

  /// No description provided for @textSize.
  ///
  /// In en, this message translates to:
  /// **'Text size'**
  String get textSize;

  /// No description provided for @textSizeNormal.
  ///
  /// In en, this message translates to:
  /// **'Normal'**
  String get textSizeNormal;

  /// No description provided for @textSizeLarge.
  ///
  /// In en, this message translates to:
  /// **'Large'**
  String get textSizeLarge;

  /// No description provided for @textSizeLargest.
  ///
  /// In en, this message translates to:
  /// **'Largest'**
  String get textSizeLargest;

  /// No description provided for @textSizePreview.
  ///
  /// In en, this message translates to:
  /// **'This is how messages will look.'**
  String get textSizePreview;

  /// No description provided for @appearance.
  ///
  /// In en, this message translates to:
  /// **'Appearance'**
  String get appearance;

  /// No description provided for @appearanceSystem.
  ///
  /// In en, this message translates to:
  /// **'Automatic'**
  String get appearanceSystem;

  /// No description provided for @appearanceLight.
  ///
  /// In en, this message translates to:
  /// **'Light'**
  String get appearanceLight;

  /// No description provided for @appearanceDark.
  ///
  /// In en, this message translates to:
  /// **'Dark'**
  String get appearanceDark;

  /// No description provided for @about.
  ///
  /// In en, this message translates to:
  /// **'About'**
  String get about;

  /// No description provided for @aboutBody.
  ///
  /// In en, this message translates to:
  /// **'Kemloop is open source (Apache-2.0) and has no owner. This is a test version that has not been audited.'**
  String get aboutBody;

  /// No description provided for @version.
  ///
  /// In en, this message translates to:
  /// **'Version {app} · core {core}'**
  String version(String app, String core);

  /// No description provided for @linkedDevice.
  ///
  /// In en, this message translates to:
  /// **'Linked device'**
  String get linkedDevice;

  /// No description provided for @errorInvalidContact.
  ///
  /// In en, this message translates to:
  /// **'That is not a Kemloop link or code.'**
  String get errorInvalidContact;

  /// No description provided for @errorOwnAddress.
  ///
  /// In en, this message translates to:
  /// **'That is your own code.'**
  String get errorOwnAddress;

  /// No description provided for @errorAlreadyAdded.
  ///
  /// In en, this message translates to:
  /// **'That contact is already in your list.'**
  String get errorAlreadyAdded;

  /// No description provided for @errorEmptyName.
  ///
  /// In en, this message translates to:
  /// **'Write a name for this contact.'**
  String get errorEmptyName;

  /// No description provided for @errorGeneric.
  ///
  /// In en, this message translates to:
  /// **'Something went wrong. Please try again.'**
  String get errorGeneric;

  /// No description provided for @retry.
  ///
  /// In en, this message translates to:
  /// **'Try again'**
  String get retry;

  /// No description provided for @noMessagesYet.
  ///
  /// In en, this message translates to:
  /// **'No messages yet'**
  String get noMessagesYet;

  /// No description provided for @youSaid.
  ///
  /// In en, this message translates to:
  /// **'You: {text}'**
  String youSaid(String text);

  /// No description provided for @notAContact.
  ///
  /// In en, this message translates to:
  /// **'Not in your contacts'**
  String get notAContact;

  /// No description provided for @unreadCount.
  ///
  /// In en, this message translates to:
  /// **'{count, plural, =1{1 unread message} other{{count} unread messages}}'**
  String unreadCount(int count);

  /// No description provided for @contactInfo.
  ///
  /// In en, this message translates to:
  /// **'Contact details'**
  String get contactInfo;

  /// No description provided for @contactVerifyHint.
  ///
  /// In en, this message translates to:
  /// **'To be sure this is really {name}, compare this address with the one on their My code screen, in person.'**
  String contactVerifyHint(String name);

  /// No description provided for @chatEmpty.
  ///
  /// In en, this message translates to:
  /// **'Write your first message to {name}. Only you and {name} can read it.'**
  String chatEmpty(String name);

  /// No description provided for @messageHint.
  ///
  /// In en, this message translates to:
  /// **'Message'**
  String get messageHint;

  /// No description provided for @send.
  ///
  /// In en, this message translates to:
  /// **'Send'**
  String get send;

  /// No description provided for @noticeStarted.
  ///
  /// In en, this message translates to:
  /// **'Chat started. Messages are end-to-end encrypted.'**
  String get noticeStarted;

  /// No description provided for @noticeAdded.
  ///
  /// In en, this message translates to:
  /// **'{who} joined'**
  String noticeAdded(String who);

  /// No description provided for @noticeRemoved.
  ///
  /// In en, this message translates to:
  /// **'{who} left'**
  String noticeRemoved(String who);

  /// No description provided for @noticeRemovedMe.
  ///
  /// In en, this message translates to:
  /// **'You are no longer in this chat.'**
  String get noticeRemovedMe;

  /// No description provided for @noticeDevicesChanged.
  ///
  /// In en, this message translates to:
  /// **'{name} linked or removed a device. If you did not expect this, check with {name} in person.'**
  String noticeDevicesChanged(String name);

  /// No description provided for @noticeDevicesShort.
  ///
  /// In en, this message translates to:
  /// **'Devices changed: check it was them'**
  String get noticeDevicesShort;

  /// No description provided for @errorUnreachable.
  ///
  /// In en, this message translates to:
  /// **'{name} has not opened Kemloop yet, so the message cannot be delivered. Try again later.'**
  String errorUnreachable(String name);

  /// No description provided for @notSent.
  ///
  /// In en, this message translates to:
  /// **'Not sent'**
  String get notSent;

  /// No description provided for @stateQueued.
  ///
  /// In en, this message translates to:
  /// **'Waiting to be sent'**
  String get stateQueued;

  /// No description provided for @stateSent.
  ///
  /// In en, this message translates to:
  /// **'Sent'**
  String get stateSent;

  /// No description provided for @stateDelivered.
  ///
  /// In en, this message translates to:
  /// **'Delivered'**
  String get stateDelivered;

  /// No description provided for @stateRead.
  ///
  /// In en, this message translates to:
  /// **'Read'**
  String get stateRead;

  /// No description provided for @network.
  ///
  /// In en, this message translates to:
  /// **'Network'**
  String get network;

  /// No description provided for @networkConnecting.
  ///
  /// In en, this message translates to:
  /// **'Connecting to the network…'**
  String get networkConnecting;

  /// No description provided for @networkNoNodes.
  ///
  /// In en, this message translates to:
  /// **'No node of the network is answering. Kemloop keeps trying.'**
  String get networkNoNodes;

  /// No description provided for @networkOffline.
  ///
  /// In en, this message translates to:
  /// **'Not connected. Pull down to try again.'**
  String get networkOffline;

  /// No description provided for @networkOnline.
  ///
  /// In en, this message translates to:
  /// **'{count, plural, =1{Connected through 1 node} other{Connected through {count} nodes}}'**
  String networkOnline(int count);

  /// No description provided for @networkNodesHelp.
  ///
  /// In en, this message translates to:
  /// **'Usually empty: Kemloop finds the nodes by itself. To use others as well, write their addresses, one per line.'**
  String get networkNodesHelp;

  /// No description provided for @tabNode.
  ///
  /// In en, this message translates to:
  /// **'Network'**
  String get tabNode;

  /// No description provided for @tabMyNode.
  ///
  /// In en, this message translates to:
  /// **'My node'**
  String get tabMyNode;

  /// No description provided for @nodeOfferTitle.
  ///
  /// In en, this message translates to:
  /// **'Turn on your node to strengthen the network'**
  String get nodeOfferTitle;

  /// No description provided for @nodeOfferBody.
  ///
  /// In en, this message translates to:
  /// **'No other node is answering now. Yours carries encrypted messages for you and for other people, and keeps up to 5 GB of them for a while. It is already in this app. Windows will ask you to allow it: answer Yes.'**
  String get nodeOfferBody;

  /// No description provided for @nodeTurnOn.
  ///
  /// In en, this message translates to:
  /// **'Turn on my node'**
  String get nodeTurnOn;

  /// No description provided for @nodeTurnOff.
  ///
  /// In en, this message translates to:
  /// **'Turn off my node'**
  String get nodeTurnOff;

  /// No description provided for @nodeSee.
  ///
  /// In en, this message translates to:
  /// **'See'**
  String get nodeSee;

  /// No description provided for @nodeOn.
  ///
  /// In en, this message translates to:
  /// **'On'**
  String get nodeOn;

  /// No description provided for @nodeOff.
  ///
  /// In en, this message translates to:
  /// **'Off'**
  String get nodeOff;

  /// No description provided for @nodeStarting.
  ///
  /// In en, this message translates to:
  /// **'Turning on…'**
  String get nodeStarting;

  /// No description provided for @nodeFailed.
  ///
  /// In en, this message translates to:
  /// **'Could not turn on'**
  String get nodeFailed;

  /// No description provided for @nodeOnBody.
  ///
  /// In en, this message translates to:
  /// **'Your node is part of the network and carries encrypted messages for you and for other people.'**
  String get nodeOnBody;

  /// No description provided for @nodeOnAloneBody.
  ///
  /// In en, this message translates to:
  /// **'It works, but the devices next to this computer cannot find it directly yet.'**
  String get nodeOnAloneBody;

  /// No description provided for @nodeOffBody.
  ///
  /// In en, this message translates to:
  /// **'Turn it on to carry encrypted messages for you and for other people. It uses up to 5 GB of disk and your internet connection.'**
  String get nodeOffBody;

  /// No description provided for @nodeStartingBody.
  ///
  /// In en, this message translates to:
  /// **'If Windows asks for permission, answer Yes.'**
  String get nodeStartingBody;

  /// No description provided for @nodeFailedBody.
  ///
  /// In en, this message translates to:
  /// **'Check that Kemloop is not open twice, and try again.'**
  String get nodeFailedBody;

  /// No description provided for @nodeFirewall.
  ///
  /// In en, this message translates to:
  /// **'Windows is not letting other devices reach your node.'**
  String get nodeFirewall;

  /// No description provided for @nodeFirewallAllow.
  ///
  /// In en, this message translates to:
  /// **'Allow'**
  String get nodeFirewallAllow;

  /// No description provided for @nodePortTaken.
  ///
  /// In en, this message translates to:
  /// **'Another program on this computer is using the port that phones search on. Close other Kemloop nodes, then turn yours off and on.'**
  String get nodePortTaken;

  /// No description provided for @nodeDevices.
  ///
  /// In en, this message translates to:
  /// **'Other devices connected'**
  String get nodeDevices;

  /// No description provided for @nodeOthers.
  ///
  /// In en, this message translates to:
  /// **'Other nodes connected'**
  String get nodeOthers;

  /// No description provided for @nodeWaiting.
  ///
  /// In en, this message translates to:
  /// **'Encrypted messages waiting'**
  String get nodeWaiting;

  /// No description provided for @nodeDelivered.
  ///
  /// In en, this message translates to:
  /// **'Delivered since it was turned on'**
  String get nodeDelivered;

  /// No description provided for @nodeSpace.
  ///
  /// In en, this message translates to:
  /// **'Space used'**
  String get nodeSpace;

  /// No description provided for @nodeSince.
  ///
  /// In en, this message translates to:
  /// **'On since'**
  String get nodeSince;

  /// No description provided for @nodeAddPhone.
  ///
  /// In en, this message translates to:
  /// **'Add a phone'**
  String get nodeAddPhone;

  /// No description provided for @nodeAddPhoneBody.
  ///
  /// In en, this message translates to:
  /// **'Install Kemloop on it and open it. There is nothing to set up.'**
  String get nodeAddPhoneBody;

  /// No description provided for @nodeKeepOpen.
  ///
  /// In en, this message translates to:
  /// **'Keep Kemloop open'**
  String get nodeKeepOpen;

  /// No description provided for @nodeKeepOpenBody.
  ///
  /// In en, this message translates to:
  /// **'The node stops when you close the app or the computer sleeps. Waiting messages are kept, for up to 72 hours.'**
  String get nodeKeepOpenBody;

  /// No description provided for @nodeAdvanced.
  ///
  /// In en, this message translates to:
  /// **'Address of the node'**
  String get nodeAdvanced;

  /// No description provided for @nodeAddressHelp.
  ///
  /// In en, this message translates to:
  /// **'Only if a device does not find the node by itself: paste this in Settings › Network there.'**
  String get nodeAddressHelp;

  /// No description provided for @nodeCopy.
  ///
  /// In en, this message translates to:
  /// **'Copy'**
  String get nodeCopy;

  /// No description provided for @nodeCopied.
  ///
  /// In en, this message translates to:
  /// **'Address copied'**
  String get nodeCopied;

  /// No description provided for @nodeUsedBody.
  ///
  /// In en, this message translates to:
  /// **'Your encrypted messages go through it.'**
  String get nodeUsedBody;

  /// No description provided for @nodeSearching.
  ///
  /// In en, this message translates to:
  /// **'Looking for a node…'**
  String get nodeSearching;

  /// No description provided for @nodeSearchingBody.
  ///
  /// In en, this message translates to:
  /// **'This takes a few seconds.'**
  String get nodeSearchingBody;

  /// No description provided for @nodeNotFound.
  ///
  /// In en, this message translates to:
  /// **'No node found'**
  String get nodeNotFound;

  /// No description provided for @nodeNotFoundBody.
  ///
  /// In en, this message translates to:
  /// **'No node of the network is answering. They run on computers of people who use Kemloop: open it on one and turn on its node. This device keeps trying by itself.'**
  String get nodeNotFoundBody;

  /// No description provided for @nodeSearchAgain.
  ///
  /// In en, this message translates to:
  /// **'Search again'**
  String get nodeSearchAgain;

  /// No description provided for @activityTitle.
  ///
  /// In en, this message translates to:
  /// **'Recent activity'**
  String get activityTitle;

  /// No description provided for @activitySeeAll.
  ///
  /// In en, this message translates to:
  /// **'See all'**
  String get activitySeeAll;

  /// No description provided for @activityEmpty.
  ///
  /// In en, this message translates to:
  /// **'Nothing yet.'**
  String get activityEmpty;

  /// No description provided for @activityNoProblems.
  ///
  /// In en, this message translates to:
  /// **'No problems.'**
  String get activityNoProblems;

  /// No description provided for @activityProblemsOnly.
  ///
  /// In en, this message translates to:
  /// **'Only problems'**
  String get activityProblemsOnly;

  /// No description provided for @activityPrivacy.
  ///
  /// In en, this message translates to:
  /// **'It stays on this device. It does not include your messages or who you talk to.'**
  String get activityPrivacy;

  /// No description provided for @activityCopy.
  ///
  /// In en, this message translates to:
  /// **'Copy'**
  String get activityCopy;

  /// No description provided for @activityCopied.
  ///
  /// In en, this message translates to:
  /// **'Activity copied'**
  String get activityCopied;

  /// No description provided for @activityClear.
  ///
  /// In en, this message translates to:
  /// **'Delete the list'**
  String get activityClear;

  /// No description provided for @activityNodeStarted.
  ///
  /// In en, this message translates to:
  /// **'Your node turned on'**
  String get activityNodeStarted;

  /// No description provided for @activityNodeStopped.
  ///
  /// In en, this message translates to:
  /// **'Your node turned off'**
  String get activityNodeStopped;

  /// No description provided for @activityNodeFailed.
  ///
  /// In en, this message translates to:
  /// **'Your node could not turn on'**
  String get activityNodeFailed;

  /// No description provided for @activityDeviceConnected.
  ///
  /// In en, this message translates to:
  /// **'A device connected'**
  String get activityDeviceConnected;

  /// No description provided for @activityDeviceLeft.
  ///
  /// In en, this message translates to:
  /// **'A device disconnected'**
  String get activityDeviceLeft;

  /// No description provided for @activityOtherNodeConnected.
  ///
  /// In en, this message translates to:
  /// **'Another node connected'**
  String get activityOtherNodeConnected;

  /// No description provided for @activityOtherNodeLeft.
  ///
  /// In en, this message translates to:
  /// **'Another node disconnected'**
  String get activityOtherNodeLeft;

  /// No description provided for @activityMessageStored.
  ///
  /// In en, this message translates to:
  /// **'Encrypted message received by your node'**
  String get activityMessageStored;

  /// No description provided for @activityMessageDelivered.
  ///
  /// In en, this message translates to:
  /// **'Encrypted message delivered by your node'**
  String get activityMessageDelivered;

  /// No description provided for @activityMessagesExpired.
  ///
  /// In en, this message translates to:
  /// **'{count, plural, =1{1 message expired without being collected} other{{count} messages expired without being collected}}'**
  String activityMessagesExpired(int count);

  /// No description provided for @activityRequestRefused.
  ///
  /// In en, this message translates to:
  /// **'Your node refused a request'**
  String get activityRequestRefused;

  /// No description provided for @activityConnectionFailed.
  ///
  /// In en, this message translates to:
  /// **'Could not connect to a node'**
  String get activityConnectionFailed;

  /// No description provided for @activityMessageSent.
  ///
  /// In en, this message translates to:
  /// **'You sent a message'**
  String get activityMessageSent;

  /// No description provided for @activityMessagesReceived.
  ///
  /// In en, this message translates to:
  /// **'{count, plural, =1{You received 1 message} other{You received {count} messages}}'**
  String activityMessagesReceived(int count);

  /// No description provided for @activitySendFailed.
  ///
  /// In en, this message translates to:
  /// **'A message could not be sent'**
  String get activitySendFailed;

  /// No description provided for @activityReceiveFailed.
  ///
  /// In en, this message translates to:
  /// **'New messages could not be read'**
  String get activityReceiveFailed;

  /// No description provided for @activityAppError.
  ///
  /// In en, this message translates to:
  /// **'The app had an error'**
  String get activityAppError;

  /// No description provided for @updateTitle.
  ///
  /// In en, this message translates to:
  /// **'New version {version}'**
  String updateTitle(String version);

  /// No description provided for @updateBody.
  ///
  /// In en, this message translates to:
  /// **'Your account and messages stay as they are. Kemloop closes for a moment to update.'**
  String get updateBody;

  /// No description provided for @updateNow.
  ///
  /// In en, this message translates to:
  /// **'Update'**
  String get updateNow;

  /// No description provided for @updateDownloading.
  ///
  /// In en, this message translates to:
  /// **'Downloading the new version… {percent}%'**
  String updateDownloading(int percent);

  /// No description provided for @updateInstalling.
  ///
  /// In en, this message translates to:
  /// **'Installing. If your device asks, accept.'**
  String get updateInstalling;

  /// No description provided for @updateAllowBody.
  ///
  /// In en, this message translates to:
  /// **'Android needs your permission once for Kemloop to update itself. Turn it on for Kemloop, come back here and tap Update.'**
  String get updateAllowBody;

  /// No description provided for @updateAllow.
  ///
  /// In en, this message translates to:
  /// **'Give permission'**
  String get updateAllow;

  /// No description provided for @updateFailed.
  ///
  /// In en, this message translates to:
  /// **'The new version could not be installed. Your Kemloop has not changed. Try again.'**
  String get updateFailed;

  /// No description provided for @updateCheck.
  ///
  /// In en, this message translates to:
  /// **'Look for a new version'**
  String get updateCheck;

  /// No description provided for @updateChecking.
  ///
  /// In en, this message translates to:
  /// **'Looking…'**
  String get updateChecking;

  /// No description provided for @updateUpToDate.
  ///
  /// In en, this message translates to:
  /// **'You have the newest version'**
  String get updateUpToDate;

  /// No description provided for @updateCheckFailed.
  ///
  /// In en, this message translates to:
  /// **'Could not check. Is there an internet connection?'**
  String get updateCheckFailed;

  /// No description provided for @updateAuto.
  ///
  /// In en, this message translates to:
  /// **'Tell me about new versions'**
  String get updateAuto;

  /// No description provided for @updateAutoBody.
  ///
  /// In en, this message translates to:
  /// **'Asks GitHub, where the versions are published. It does not send your account or messages.'**
  String get updateAutoBody;

  /// No description provided for @myCodeLocal.
  ///
  /// In en, this message translates to:
  /// **'The global network is off, so this code only works for people next to you, on your same network.'**
  String get myCodeLocal;

  /// No description provided for @nodeOnLocalBody.
  ///
  /// In en, this message translates to:
  /// **'Your node works on your own network only. To open it to everyone, turn on the global network in Settings.'**
  String get nodeOnLocalBody;

  /// No description provided for @nodeOnWaitingBody.
  ///
  /// In en, this message translates to:
  /// **'It is on, and still joining the global network. Check that this computer has internet.'**
  String get nodeOnWaitingBody;

  /// No description provided for @globalTitle.
  ///
  /// In en, this message translates to:
  /// **'Connect to the global network'**
  String get globalTitle;

  /// No description provided for @globalBody.
  ///
  /// In en, this message translates to:
  /// **'Kemloop connects by itself to the nodes of the global network, from any internet connection. A public bridge, run by another company, sees your internet address (IP). Nodes and other people do not. Nobody but your contacts can read your messages, but the nodes that carry them can see which account writes to which. If you have a node, it will carry messages for other people.'**
  String get globalBody;

  /// No description provided for @globalConnect.
  ///
  /// In en, this message translates to:
  /// **'Connect'**
  String get globalConnect;

  /// No description provided for @globalNotNow.
  ///
  /// In en, this message translates to:
  /// **'Not now'**
  String get globalNotNow;

  /// No description provided for @globalSwitch.
  ///
  /// In en, this message translates to:
  /// **'Global network'**
  String get globalSwitch;

  /// No description provided for @globalOn.
  ///
  /// In en, this message translates to:
  /// **'On: you can write to anyone, from any internet connection. The public bridge sees your internet address (IP).'**
  String get globalOn;

  /// No description provided for @globalOff.
  ///
  /// In en, this message translates to:
  /// **'Off: Kemloop only works with devices on your same network, and your internet address (IP) is not shown to anyone.'**
  String get globalOff;

  /// No description provided for @welcomeNetwork.
  ///
  /// In en, this message translates to:
  /// **'When you create your account, Kemloop connects by itself to its global network. A public bridge, run by another company, sees your internet address (IP); nodes and other people do not. The nodes cannot read your messages, but they can see which account writes to which. You can turn this off in Settings.'**
  String get welcomeNetwork;

  /// No description provided for @mapTitle.
  ///
  /// In en, this message translates to:
  /// **'The global network'**
  String get mapTitle;

  /// No description provided for @mapCount.
  ///
  /// In en, this message translates to:
  /// **'{count, plural, =1{1 node on now} other{{count} nodes on now}}'**
  String mapCount(int count);

  /// No description provided for @mapLooking.
  ///
  /// In en, this message translates to:
  /// **'Looking at the network…'**
  String get mapLooking;

  /// No description provided for @mapYou.
  ///
  /// In en, this message translates to:
  /// **'You'**
  String get mapYou;

  /// No description provided for @mapMine.
  ///
  /// In en, this message translates to:
  /// **'Your node'**
  String get mapMine;

  /// No description provided for @mapConnected.
  ///
  /// In en, this message translates to:
  /// **'Connected to you'**
  String get mapConnected;

  /// No description provided for @mapOthers.
  ///
  /// In en, this message translates to:
  /// **'Other nodes'**
  String get mapOthers;

  /// No description provided for @mapPrivacy.
  ///
  /// In en, this message translates to:
  /// **'The drawing does not show where nodes are: Kemloop does not know.'**
  String get mapPrivacy;

  /// No description provided for @mapOnlyOne.
  ///
  /// In en, this message translates to:
  /// **'With only one node, messages stop while it is off. Each computer that turns on its node makes the network stronger.'**
  String get mapOnlyOne;
}

class _AppLocalizationsDelegate
    extends LocalizationsDelegate<AppLocalizations> {
  const _AppLocalizationsDelegate();

  @override
  Future<AppLocalizations> load(Locale locale) {
    return SynchronousFuture<AppLocalizations>(lookupAppLocalizations(locale));
  }

  @override
  bool isSupported(Locale locale) =>
      <String>['en', 'es'].contains(locale.languageCode);

  @override
  bool shouldReload(_AppLocalizationsDelegate old) => false;
}

AppLocalizations lookupAppLocalizations(Locale locale) {
  // Lookup logic when only language code is specified.
  switch (locale.languageCode) {
    case 'en':
      return AppLocalizationsEn();
    case 'es':
      return AppLocalizationsEs();
  }

  throw FlutterError(
    'AppLocalizations.delegate failed to load unsupported locale "$locale". This is likely '
    'an issue with the localizations generation tool. Please file an issue '
    'on GitHub with a reproducible sample app and the gen-l10n configuration '
    'that was used.',
  );
}
