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

  /// No description provided for @moreOptions.
  ///
  /// In en, this message translates to:
  /// **'More options'**
  String get moreOptions;

  /// No description provided for @chatsEmptyBody.
  ///
  /// In en, this message translates to:
  /// **'Invite someone to chat with you, or add them with their Kemloop link or code.'**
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

  /// No description provided for @inviteFriends.
  ///
  /// In en, this message translates to:
  /// **'Invite friends'**
  String get inviteFriends;

  /// No description provided for @inviteHelp.
  ///
  /// In en, this message translates to:
  /// **'They get a link to download the app and add you'**
  String get inviteHelp;

  /// No description provided for @inviteText.
  ///
  /// In en, this message translates to:
  /// **'Let\'s chat on Kemloop, a private chat that needs no phone number. Download the app and add me: {link}'**
  String inviteText(String link);

  /// No description provided for @inviteCopied.
  ///
  /// In en, this message translates to:
  /// **'Invitation copied. You can also paste it in any chat.'**
  String get inviteCopied;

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

  /// No description provided for @language.
  ///
  /// In en, this message translates to:
  /// **'Language'**
  String get language;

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

  /// No description provided for @block.
  ///
  /// In en, this message translates to:
  /// **'Block'**
  String get block;

  /// No description provided for @unblock.
  ///
  /// In en, this message translates to:
  /// **'Unblock'**
  String get unblock;

  /// No description provided for @blockQuestion.
  ///
  /// In en, this message translates to:
  /// **'Block {name}?'**
  String blockQuestion(String name);

  /// No description provided for @blockExplanation.
  ///
  /// In en, this message translates to:
  /// **'You will stop getting their messages, and this chat leaves your list. They are not told. What they write while blocked is lost, even if you unblock them later.'**
  String get blockExplanation;

  /// No description provided for @blockDone.
  ///
  /// In en, this message translates to:
  /// **'{name} is blocked. You can undo it in Settings.'**
  String blockDone(String name);

  /// No description provided for @blockedPeople.
  ///
  /// In en, this message translates to:
  /// **'Blocked people'**
  String get blockedPeople;

  /// No description provided for @blockedNone.
  ///
  /// In en, this message translates to:
  /// **'You have not blocked anyone.'**
  String get blockedNone;

  /// No description provided for @blockedHelp.
  ///
  /// In en, this message translates to:
  /// **'Their messages do not reach you, and they are not told. If you unblock someone, the chat comes back with what you already had.'**
  String get blockedHelp;

  /// No description provided for @errorBlocked.
  ///
  /// In en, this message translates to:
  /// **'You blocked this person. To chat with them, unblock them first in Settings › Blocked people.'**
  String get errorBlocked;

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

  /// No description provided for @attach.
  ///
  /// In en, this message translates to:
  /// **'Add a photo or a file'**
  String get attach;

  /// No description provided for @today.
  ///
  /// In en, this message translates to:
  /// **'Today'**
  String get today;

  /// No description provided for @yesterday.
  ///
  /// In en, this message translates to:
  /// **'Yesterday'**
  String get yesterday;

  /// No description provided for @voiceNote.
  ///
  /// In en, this message translates to:
  /// **'Voice note'**
  String get voiceNote;

  /// No description provided for @voiceRecord.
  ///
  /// In en, this message translates to:
  /// **'Record a voice note'**
  String get voiceRecord;

  /// No description provided for @voiceDiscard.
  ///
  /// In en, this message translates to:
  /// **'Discard'**
  String get voiceDiscard;

  /// No description provided for @voicePlay.
  ///
  /// In en, this message translates to:
  /// **'Play'**
  String get voicePlay;

  /// No description provided for @voicePause.
  ///
  /// In en, this message translates to:
  /// **'Pause'**
  String get voicePause;

  /// No description provided for @voiceSpeed.
  ///
  /// In en, this message translates to:
  /// **'Speed'**
  String get voiceSpeed;

  /// No description provided for @voiceNoMicrophone.
  ///
  /// In en, this message translates to:
  /// **'Allow the microphone in your device\'s settings to record.'**
  String get voiceNoMicrophone;

  /// No description provided for @voiceFailed.
  ///
  /// In en, this message translates to:
  /// **'The voice note could not be recorded.'**
  String get voiceFailed;

  /// No description provided for @voicePlayFailed.
  ///
  /// In en, this message translates to:
  /// **'This voice note cannot be played.'**
  String get voicePlayFailed;

  /// No description provided for @attachPhoto.
  ///
  /// In en, this message translates to:
  /// **'Photo'**
  String get attachPhoto;

  /// No description provided for @attachFile.
  ///
  /// In en, this message translates to:
  /// **'File'**
  String get attachFile;

  /// No description provided for @photoPrivate.
  ///
  /// In en, this message translates to:
  /// **'Sent without its location or other data.'**
  String get photoPrivate;

  /// No description provided for @videoPlace.
  ///
  /// In en, this message translates to:
  /// **'A video can carry the location where it was recorded.'**
  String get videoPlace;

  /// No description provided for @photoUnreadable.
  ///
  /// In en, this message translates to:
  /// **'This photo cannot be opened here.'**
  String get photoUnreadable;

  /// No description provided for @photoShow.
  ///
  /// In en, this message translates to:
  /// **'Show photo'**
  String get photoShow;

  /// No description provided for @fileTooLarge.
  ///
  /// In en, this message translates to:
  /// **'Files can be up to 10 MB.'**
  String get fileTooLarge;

  /// No description provided for @fileSaved.
  ///
  /// In en, this message translates to:
  /// **'Saved'**
  String get fileSaved;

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
  /// **'{name} cannot receive messages right now. They may not have opened Kemloop yet, or not for a month. Try again later.'**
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

  /// No description provided for @stateExpired.
  ///
  /// In en, this message translates to:
  /// **'Not confirmed'**
  String get stateExpired;

  /// No description provided for @expiredNotice.
  ///
  /// In en, this message translates to:
  /// **'{name} has not confirmed the marked messages in 3 days, and the network no longer keeps them. If you send them again and they had arrived, they will show twice.'**
  String expiredNotice(String name);

  /// No description provided for @messageCopy.
  ///
  /// In en, this message translates to:
  /// **'Copy'**
  String get messageCopy;

  /// No description provided for @messageEdit.
  ///
  /// In en, this message translates to:
  /// **'Edit'**
  String get messageEdit;

  /// No description provided for @messageDelete.
  ///
  /// In en, this message translates to:
  /// **'Delete'**
  String get messageDelete;

  /// No description provided for @messageEdited.
  ///
  /// In en, this message translates to:
  /// **'Edited'**
  String get messageEdited;

  /// No description provided for @messageDeleted.
  ///
  /// In en, this message translates to:
  /// **'Message deleted'**
  String get messageDeleted;

  /// No description provided for @editing.
  ///
  /// In en, this message translates to:
  /// **'Editing message'**
  String get editing;

  /// No description provided for @deleteQuestion.
  ///
  /// In en, this message translates to:
  /// **'Delete this message?'**
  String get deleteQuestion;

  /// No description provided for @deleteExplanation.
  ///
  /// In en, this message translates to:
  /// **'It is deleted for {name} too. Copies they already made cannot be removed.'**
  String deleteExplanation(String name);

  /// No description provided for @sendAgain.
  ///
  /// In en, this message translates to:
  /// **'Send again'**
  String get sendAgain;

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

  /// No description provided for @nodeOfferLine.
  ///
  /// In en, this message translates to:
  /// **'It carries other people\'s encrypted messages and keeps up to 5 GB of them.'**
  String get nodeOfferLine;

  /// No description provided for @nodeOfferBody.
  ///
  /// In en, this message translates to:
  /// **'No other node is answering now, so you need yours to chat. It keeps messages only for a while. It is already in this app. Windows will ask you to allow it: answer Yes.'**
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

  /// No description provided for @startup.
  ///
  /// In en, this message translates to:
  /// **'Open with Windows'**
  String get startup;

  /// No description provided for @startupOff.
  ///
  /// In en, this message translates to:
  /// **'If you restart the computer or quit Kemloop, your node stays off until you open it again.'**
  String get startupOff;

  /// No description provided for @startupOn.
  ///
  /// In en, this message translates to:
  /// **'When you sign in to Windows, Kemloop opens next to the clock and turns your node on. Closing its window does not turn the node off.'**
  String get startupOn;

  /// No description provided for @startupRefused.
  ///
  /// In en, this message translates to:
  /// **'Windows did not allow the change. Look for Kemloop in Windows Settings › Apps › Startup.'**
  String get startupRefused;

  /// No description provided for @keepAwake.
  ///
  /// In en, this message translates to:
  /// **'Keep the computer awake'**
  String get keepAwake;

  /// No description provided for @keepAwakeOff.
  ///
  /// In en, this message translates to:
  /// **'Your node stops when the computer goes to sleep. Waiting messages are kept, for up to 72 hours.'**
  String get keepAwakeOff;

  /// No description provided for @keepAwakeOn.
  ///
  /// In en, this message translates to:
  /// **'While your node is on and the computer is plugged in, it does not go to sleep by itself. The screen does turn off. It uses more power and data. Closing the lid still puts it to sleep.'**
  String get keepAwakeOn;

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

  /// No description provided for @updateLine.
  ///
  /// In en, this message translates to:
  /// **'Your account and messages stay.'**
  String get updateLine;

  /// No description provided for @updateBody.
  ///
  /// In en, this message translates to:
  /// **'Kemloop closes for a moment to update.'**
  String get updateBody;

  /// No description provided for @updateNews.
  ///
  /// In en, this message translates to:
  /// **'What is new'**
  String get updateNews;

  /// No description provided for @updateNow.
  ///
  /// In en, this message translates to:
  /// **'Update'**
  String get updateNow;

  /// No description provided for @updateDownloading.
  ///
  /// In en, this message translates to:
  /// **'Downloading… {percent}%'**
  String updateDownloading(int percent);

  /// No description provided for @updateInstalling.
  ///
  /// In en, this message translates to:
  /// **'Installing. If your device asks, accept.'**
  String get updateInstalling;

  /// No description provided for @updateAllowBody.
  ///
  /// In en, this message translates to:
  /// **'Android needs your permission, only once. Turn it on for Kemloop and come back here.'**
  String get updateAllowBody;

  /// No description provided for @updateAllow.
  ///
  /// In en, this message translates to:
  /// **'Give permission'**
  String get updateAllow;

  /// No description provided for @updateFailed.
  ///
  /// In en, this message translates to:
  /// **'It could not be installed. Try again.'**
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

  /// No description provided for @globalLine.
  ///
  /// In en, this message translates to:
  /// **'A public bridge, run by another company, sees your internet address (IP). Nodes see which account writes to which.'**
  String get globalLine;

  /// No description provided for @globalBody.
  ///
  /// In en, this message translates to:
  /// **'Kemloop connects by itself to the nodes of the global network, from any internet connection. Nodes and other people do not see your IP. Nobody but your contacts can read your messages. If you have a node, it will carry messages for other people.'**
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
  /// **'When you create or recover your account, Kemloop connects by itself to its global network. A public bridge, run by another company, sees your internet address (IP); nodes and other people do not. The nodes cannot read your messages, but they can see which account writes to which. You can turn this off in Settings.'**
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

  /// No description provided for @tabWallet.
  ///
  /// In en, this message translates to:
  /// **'Wallet'**
  String get tabWallet;

  /// No description provided for @coins.
  ///
  /// In en, this message translates to:
  /// **'{amount} TKEM'**
  String coins(String amount);

  /// No description provided for @walletTestCoins.
  ///
  /// In en, this message translates to:
  /// **'Test coins (TKEM): they have no value and cannot be bought or sold.'**
  String get walletTestCoins;

  /// No description provided for @walletFirstTitle.
  ///
  /// In en, this message translates to:
  /// **'Try out payments'**
  String get walletFirstTitle;

  /// No description provided for @walletFirstBody.
  ///
  /// In en, this message translates to:
  /// **'A wallet is separate from your chat account. It is made on this device and nobody is told whose it is. You can have as many as you want.'**
  String get walletFirstBody;

  /// No description provided for @walletCreate.
  ///
  /// In en, this message translates to:
  /// **'Create a wallet'**
  String get walletCreate;

  /// No description provided for @walletName.
  ///
  /// In en, this message translates to:
  /// **'Wallet {number}'**
  String walletName(int number);

  /// No description provided for @walletNew.
  ///
  /// In en, this message translates to:
  /// **'New wallet'**
  String get walletNew;

  /// No description provided for @walletNewBody.
  ///
  /// In en, this message translates to:
  /// **'Made right away, with no link to the others.'**
  String get walletNewBody;

  /// No description provided for @walletCollects.
  ///
  /// In en, this message translates to:
  /// **'collects rewards'**
  String get walletCollects;

  /// No description provided for @walletSend.
  ///
  /// In en, this message translates to:
  /// **'Send'**
  String get walletSend;

  /// No description provided for @walletSending.
  ///
  /// In en, this message translates to:
  /// **'Sending…'**
  String get walletSending;

  /// No description provided for @walletSent.
  ///
  /// In en, this message translates to:
  /// **'Payment made'**
  String get walletSent;

  /// No description provided for @walletReceive.
  ///
  /// In en, this message translates to:
  /// **'Receive'**
  String get walletReceive;

  /// No description provided for @walletReceiveBody.
  ///
  /// In en, this message translates to:
  /// **'Show this code or share the address to be paid with test coins.'**
  String get walletReceiveBody;

  /// No description provided for @walletGift.
  ///
  /// In en, this message translates to:
  /// **'Get 100 test coins'**
  String get walletGift;

  /// No description provided for @walletGiftDone.
  ///
  /// In en, this message translates to:
  /// **'The test coins arrived'**
  String get walletGiftDone;

  /// No description provided for @walletGiftReceived.
  ///
  /// In en, this message translates to:
  /// **'Test coins'**
  String get walletGiftReceived;

  /// No description provided for @walletPayments.
  ///
  /// In en, this message translates to:
  /// **'Payments'**
  String get walletPayments;

  /// No description provided for @walletNoPayments.
  ///
  /// In en, this message translates to:
  /// **'No payments yet.'**
  String get walletNoPayments;

  /// No description provided for @walletFrom.
  ///
  /// In en, this message translates to:
  /// **'From {wallet}'**
  String walletFrom(String wallet);

  /// No description provided for @walletTo.
  ///
  /// In en, this message translates to:
  /// **'To {wallet}'**
  String walletTo(String wallet);

  /// No description provided for @walletFailed.
  ///
  /// In en, this message translates to:
  /// **'not made'**
  String get walletFailed;

  /// No description provided for @walletPublic.
  ///
  /// In en, this message translates to:
  /// **'Payments are public: which wallet paid which, when and how much. They never say whose the wallets are or where people are.'**
  String get walletPublic;

  /// No description provided for @walletOwnLinked.
  ///
  /// In en, this message translates to:
  /// **'Moving coins between your own wallets is public too: anyone can see that they are related.'**
  String get walletOwnLinked;

  /// No description provided for @walletPayTo.
  ///
  /// In en, this message translates to:
  /// **'Wallet to pay'**
  String get walletPayTo;

  /// No description provided for @walletAmount.
  ///
  /// In en, this message translates to:
  /// **'Amount'**
  String get walletAmount;

  /// No description provided for @walletAmountError.
  ///
  /// In en, this message translates to:
  /// **'Write an amount, for example {example}.'**
  String walletAmountError(String example);

  /// No description provided for @walletInvalid.
  ///
  /// In en, this message translates to:
  /// **'That is not the address of another wallet.'**
  String get walletInvalid;

  /// No description provided for @walletNotEnough.
  ///
  /// In en, this message translates to:
  /// **'This wallet does not have enough coins.'**
  String get walletNotEnough;

  /// No description provided for @walletNoChain.
  ///
  /// In en, this message translates to:
  /// **'The test chain does not answer. It works while the computer that keeps it is on, with Kemloop open and its node on. Your wallets and coins are safe.'**
  String get walletNoChain;

  /// No description provided for @walletOtherChain.
  ///
  /// In en, this message translates to:
  /// **'A different test chain answers. You can use your wallets on it; what they had on the earlier one stays there.'**
  String get walletOtherChain;

  /// No description provided for @walletUseNewChain.
  ///
  /// In en, this message translates to:
  /// **'Use the new chain'**
  String get walletUseNewChain;

  /// No description provided for @walletRefused.
  ///
  /// In en, this message translates to:
  /// **'The test chain did not accept it. The computer that keeps the chain has the details in its list of errors.'**
  String get walletRefused;

  /// No description provided for @walletUnconfirmed.
  ///
  /// In en, this message translates to:
  /// **'It was sent, but the chain has not confirmed it. Look at your payments in a minute before sending it again.'**
  String get walletUnconfirmed;

  /// No description provided for @walletStorage.
  ///
  /// In en, this message translates to:
  /// **'The wallets could not be read or saved on this device. Recent activity says why.'**
  String get walletStorage;

  /// No description provided for @walletShare.
  ///
  /// In en, this message translates to:
  /// **'Other apps'**
  String get walletShare;

  /// No description provided for @shareInChat.
  ///
  /// In en, this message translates to:
  /// **'Send in a chat'**
  String get shareInChat;

  /// No description provided for @shareNoContacts.
  ///
  /// In en, this message translates to:
  /// **'Add a contact in Chats first, and then you can send it here.'**
  String get shareNoContacts;

  /// No description provided for @walletCopy.
  ///
  /// In en, this message translates to:
  /// **'Copy address'**
  String get walletCopy;

  /// No description provided for @walletCopied.
  ///
  /// In en, this message translates to:
  /// **'Address copied'**
  String get walletCopied;

  /// No description provided for @walletNameTitle.
  ///
  /// In en, this message translates to:
  /// **'Name this wallet'**
  String get walletNameTitle;

  /// No description provided for @walletNameHelp.
  ///
  /// In en, this message translates to:
  /// **'Only you see it, on this device. Leave it empty to remove it.'**
  String get walletNameHelp;

  /// No description provided for @walletPayFromChat.
  ///
  /// In en, this message translates to:
  /// **'Send TKEM'**
  String get walletPayFromChat;

  /// No description provided for @walletPayFromChatTo.
  ///
  /// In en, this message translates to:
  /// **'Send TKEM to {wallet}'**
  String walletPayFromChatTo(String wallet);

  /// No description provided for @scanTitle.
  ///
  /// In en, this message translates to:
  /// **'Scan a code'**
  String get scanTitle;

  /// No description provided for @scanWalletBody.
  ///
  /// In en, this message translates to:
  /// **'Point the camera at the code of the wallet to pay.'**
  String get scanWalletBody;

  /// No description provided for @scanNotWallet.
  ///
  /// In en, this message translates to:
  /// **'That code is not of a wallet.'**
  String get scanNotWallet;

  /// No description provided for @scanNoCamera.
  ///
  /// In en, this message translates to:
  /// **'The camera could not start.'**
  String get scanNoCamera;

  /// No description provided for @scanNoPermission.
  ///
  /// In en, this message translates to:
  /// **'Kemloop needs permission to use the camera. You can give it in the phone\'s settings, or paste the address instead.'**
  String get scanNoPermission;

  /// No description provided for @rewardsTitle.
  ///
  /// In en, this message translates to:
  /// **'Rewards (test)'**
  String get rewardsTitle;

  /// No description provided for @rewardsBody.
  ///
  /// In en, this message translates to:
  /// **'Nodes earn test coins for being on. When the network needs more capacity, each node earns more; when there is plenty, less.'**
  String get rewardsBody;

  /// No description provided for @rewardsPrice.
  ///
  /// In en, this message translates to:
  /// **'Each node, every {minutes} minutes'**
  String rewardsPrice(int minutes);

  /// No description provided for @rewardsNodes.
  ///
  /// In en, this message translates to:
  /// **'Nodes on, and needed'**
  String get rewardsNodes;

  /// No description provided for @rewardsNodesOf.
  ///
  /// In en, this message translates to:
  /// **'{nodes} / {wanted}'**
  String rewardsNodesOf(int nodes, int wanted);

  /// No description provided for @rewardsEarned.
  ///
  /// In en, this message translates to:
  /// **'Received in {wallet}'**
  String rewardsEarned(String wallet);

  /// No description provided for @rewardsUp.
  ///
  /// In en, this message translates to:
  /// **'The network needs capacity: the reward went up from {start}.'**
  String rewardsUp(String start);

  /// No description provided for @rewardsDown.
  ///
  /// In en, this message translates to:
  /// **'The network has capacity to spare: the reward went down from {start}.'**
  String rewardsDown(String start);

  /// No description provided for @rewardsSteady.
  ///
  /// In en, this message translates to:
  /// **'This is the reward the chain started with.'**
  String get rewardsSteady;

  /// No description provided for @rewardsPublic.
  ///
  /// In en, this message translates to:
  /// **'Rewards go to a wallet, and the chain shows that this wallet belongs to someone with a node. Use a separate one if you prefer.'**
  String get rewardsPublic;

  /// No description provided for @rewardsNodeOff.
  ///
  /// In en, this message translates to:
  /// **'Turn on your node to earn.'**
  String get rewardsNodeOff;

  /// No description provided for @rewardsCounted.
  ///
  /// In en, this message translates to:
  /// **'Your node was counted. The reward arrives when the period ends.'**
  String get rewardsCounted;

  /// No description provided for @rewardsNotCounted.
  ///
  /// In en, this message translates to:
  /// **'Your node has not been counted in this period yet.'**
  String get rewardsNotCounted;

  /// No description provided for @rewardsCollect.
  ///
  /// In en, this message translates to:
  /// **'Collect in my wallet'**
  String get rewardsCollect;

  /// No description provided for @rewardsStop.
  ///
  /// In en, this message translates to:
  /// **'Stop collecting'**
  String get rewardsStop;

  /// No description provided for @chainTitle.
  ///
  /// In en, this message translates to:
  /// **'Test chain'**
  String get chainTitle;

  /// No description provided for @chainFailed.
  ///
  /// In en, this message translates to:
  /// **'Did not start'**
  String get chainFailed;

  /// No description provided for @chainOffBody.
  ///
  /// In en, this message translates to:
  /// **'Turn it on to try out payments and rewards. This computer keeps the chain, and your other devices use it through your node.'**
  String get chainOffBody;

  /// No description provided for @chainStartingBody.
  ///
  /// In en, this message translates to:
  /// **'The test chain is starting. It takes a few seconds.'**
  String get chainStartingBody;

  /// No description provided for @chainOnBody.
  ///
  /// In en, this message translates to:
  /// **'Payments and rewards work while this computer is on with Kemloop open. Balances are kept when you close it.'**
  String get chainOnBody;

  /// No description provided for @chainFailedBody.
  ///
  /// In en, this message translates to:
  /// **'Try again. If it keeps failing, Recent activity says why.'**
  String get chainFailedBody;

  /// No description provided for @chainTurnOn.
  ///
  /// In en, this message translates to:
  /// **'Turn on the test chain'**
  String get chainTurnOn;

  /// No description provided for @chainTurnOff.
  ///
  /// In en, this message translates to:
  /// **'Turn off the test chain'**
  String get chainTurnOff;

  /// No description provided for @chainNeedsNode.
  ///
  /// In en, this message translates to:
  /// **'Your node is off, so only this computer can use the chain. Turn it on in My node for your phone to pay.'**
  String get chainNeedsNode;

  /// No description provided for @chainBlock.
  ///
  /// In en, this message translates to:
  /// **'Last block'**
  String get chainBlock;

  /// No description provided for @chainDemand.
  ///
  /// In en, this message translates to:
  /// **'Nodes the network needs'**
  String get chainDemand;

  /// No description provided for @chainDemandBody.
  ///
  /// In en, this message translates to:
  /// **'Raise it to pretend that more people use the network, and watch the reward go up every 5 minutes. In the real network this would be measured, with periods of a day.'**
  String get chainDemandBody;

  /// No description provided for @chainLess.
  ///
  /// In en, this message translates to:
  /// **'One less'**
  String get chainLess;

  /// No description provided for @chainMore.
  ///
  /// In en, this message translates to:
  /// **'One more'**
  String get chainMore;

  /// No description provided for @chainErrors.
  ///
  /// In en, this message translates to:
  /// **'Errors of the chain'**
  String get chainErrors;

  /// No description provided for @chainErrorsBody.
  ///
  /// In en, this message translates to:
  /// **'What goes wrong while testing. They stay on this computer; copy them if you want to send them. They name no wallets or amounts.'**
  String get chainErrorsBody;

  /// No description provided for @chainErrorsOff.
  ///
  /// In en, this message translates to:
  /// **'Turn on the chain to see them.'**
  String get chainErrorsOff;

  /// No description provided for @chainErrorsNone.
  ///
  /// In en, this message translates to:
  /// **'No errors.'**
  String get chainErrorsNone;

  /// No description provided for @chainErrorsCopy.
  ///
  /// In en, this message translates to:
  /// **'Copy the errors'**
  String get chainErrorsCopy;

  /// No description provided for @chainErrorsCopied.
  ///
  /// In en, this message translates to:
  /// **'Errors copied'**
  String get chainErrorsCopied;

  /// No description provided for @chainErrorsClear.
  ///
  /// In en, this message translates to:
  /// **'Delete the errors'**
  String get chainErrorsClear;

  /// No description provided for @chainErrorTransaction.
  ///
  /// In en, this message translates to:
  /// **'A transaction was not accepted'**
  String get chainErrorTransaction;

  /// No description provided for @chainErrorTestCoins.
  ///
  /// In en, this message translates to:
  /// **'Test coins could not be given'**
  String get chainErrorTestCoins;

  /// No description provided for @chainErrorProgram.
  ///
  /// In en, this message translates to:
  /// **'The chain\'s program failed'**
  String get chainErrorProgram;

  /// No description provided for @activityChainStarted.
  ///
  /// In en, this message translates to:
  /// **'Test chain on'**
  String get activityChainStarted;

  /// No description provided for @activityChainStopped.
  ///
  /// In en, this message translates to:
  /// **'Test chain off'**
  String get activityChainStopped;

  /// No description provided for @activityChainFailed.
  ///
  /// In en, this message translates to:
  /// **'The test chain failed'**
  String get activityChainFailed;

  /// No description provided for @activityPaymentSent.
  ///
  /// In en, this message translates to:
  /// **'Payment made'**
  String get activityPaymentSent;

  /// No description provided for @activityPaymentFailed.
  ///
  /// In en, this message translates to:
  /// **'A payment failed'**
  String get activityPaymentFailed;

  /// No description provided for @activityRewardFailed.
  ///
  /// In en, this message translates to:
  /// **'The node could not be counted for its reward'**
  String get activityRewardFailed;

  /// No description provided for @chainOn.
  ///
  /// In en, this message translates to:
  /// **'On'**
  String get chainOn;

  /// No description provided for @chainOff.
  ///
  /// In en, this message translates to:
  /// **'Off'**
  String get chainOff;

  /// No description provided for @chainStarting.
  ///
  /// In en, this message translates to:
  /// **'Starting…'**
  String get chainStarting;

  /// No description provided for @notices.
  ///
  /// In en, this message translates to:
  /// **'Message notifications'**
  String get notices;

  /// No description provided for @noticesLinePhone.
  ///
  /// In en, this message translates to:
  /// **'Uses a fixed icon and some battery.'**
  String get noticesLinePhone;

  /// No description provided for @noticesLineComputer.
  ///
  /// In en, this message translates to:
  /// **'When you close the window, Kemloop stays next to the clock.'**
  String get noticesLineComputer;

  /// No description provided for @noticesBodyPhone.
  ///
  /// In en, this message translates to:
  /// **'Kemloop stays running to tell you about new messages while it is closed, so you will see a small fixed icon. It does it without Google or any other company in between. Android will ask for your permission.'**
  String get noticesBodyPhone;

  /// No description provided for @noticesBodyComputer.
  ///
  /// In en, this message translates to:
  /// **'Kemloop tells you about new messages while you do other things, and your node keeps working. To close it completely, right-click its icon.'**
  String get noticesBodyComputer;

  /// No description provided for @noticesTurnOn.
  ///
  /// In en, this message translates to:
  /// **'Turn on'**
  String get noticesTurnOn;

  /// No description provided for @noticesOff.
  ///
  /// In en, this message translates to:
  /// **'Off: you only see new messages when you open Kemloop.'**
  String get noticesOff;

  /// No description provided for @noticesOnPhone.
  ///
  /// In en, this message translates to:
  /// **'On. They never say who wrote or what.'**
  String get noticesOnPhone;

  /// No description provided for @noticesOnComputer.
  ///
  /// In en, this message translates to:
  /// **'On. They never say who wrote or what. When you close the window, Kemloop stays next to the clock.'**
  String get noticesOnComputer;

  /// No description provided for @noticesFast.
  ///
  /// In en, this message translates to:
  /// **'Fast notifications'**
  String get noticesFast;

  /// No description provided for @noticesFastOn.
  ///
  /// In en, this message translates to:
  /// **'Kemloop looks about every 2 minutes. It shows a fixed icon and uses some more battery.'**
  String get noticesFastOn;

  /// No description provided for @noticesFastOff.
  ///
  /// In en, this message translates to:
  /// **'Without the fixed icon and with less battery, but they can be 15 minutes late, or hours if the phone is not being used.'**
  String get noticesFastOff;

  /// No description provided for @noticesBlocked.
  ///
  /// In en, this message translates to:
  /// **'Your phone is not showing Kemloop\'s notifications.'**
  String get noticesBlocked;

  /// No description provided for @noticesLimited.
  ///
  /// In en, this message translates to:
  /// **'Your phone limits Kemloop to save battery, so notifications can be late while it sleeps.'**
  String get noticesLimited;

  /// No description provided for @noticesAllow.
  ///
  /// In en, this message translates to:
  /// **'Allow'**
  String get noticesAllow;

  /// No description provided for @noticeMore.
  ///
  /// In en, this message translates to:
  /// **'More details'**
  String get noticeMore;

  /// No description provided for @noticeLess.
  ///
  /// In en, this message translates to:
  /// **'Fewer details'**
  String get noticeLess;

  /// No description provided for @newMessages.
  ///
  /// In en, this message translates to:
  /// **'{count, plural, =1{You have a new message} other{You have {count} new messages}}'**
  String newMessages(int count);

  /// No description provided for @trayOpen.
  ///
  /// In en, this message translates to:
  /// **'Open Kemloop'**
  String get trayOpen;

  /// No description provided for @trayQuit.
  ///
  /// In en, this message translates to:
  /// **'Quit Kemloop'**
  String get trayQuit;

  /// No description provided for @haveAccount.
  ///
  /// In en, this message translates to:
  /// **'I already have an account'**
  String get haveAccount;

  /// No description provided for @backupTitle.
  ///
  /// In en, this message translates to:
  /// **'Account backup'**
  String get backupTitle;

  /// No description provided for @backupHelp.
  ///
  /// In en, this message translates to:
  /// **'To go on with your account on another device'**
  String get backupHelp;

  /// No description provided for @backupNone.
  ///
  /// In en, this message translates to:
  /// **'You have no backup: if you lose this device, you lose the account'**
  String get backupNone;

  /// No description provided for @backupLast.
  ///
  /// In en, this message translates to:
  /// **'Last one: {date}'**
  String backupLast(String date);

  /// No description provided for @backupOutdated.
  ///
  /// In en, this message translates to:
  /// **'Last one: {date}. It lacks your latest contacts or wallets'**
  String backupOutdated(String date);

  /// No description provided for @backupBody.
  ///
  /// In en, this message translates to:
  /// **'Save a file with your account and your contacts, locked with a password. If you lose or change this device, you open it on the new one and go on with the same account.'**
  String get backupBody;

  /// No description provided for @backupNoMessages.
  ///
  /// In en, this message translates to:
  /// **'Messages are not in it: they stay only on this device.'**
  String get backupNoMessages;

  /// No description provided for @backupPassword.
  ///
  /// In en, this message translates to:
  /// **'Backup password'**
  String get backupPassword;

  /// No description provided for @backupPasswordAgain.
  ///
  /// In en, this message translates to:
  /// **'Write it again'**
  String get backupPasswordAgain;

  /// No description provided for @copy.
  ///
  /// In en, this message translates to:
  /// **'Copy'**
  String get copy;

  /// No description provided for @backupSuggest.
  ///
  /// In en, this message translates to:
  /// **'Suggest one'**
  String get backupSuggest;

  /// No description provided for @backupPasswordCopied.
  ///
  /// In en, this message translates to:
  /// **'Password copied'**
  String get backupPasswordCopied;

  /// No description provided for @backupPasswordDifferent.
  ///
  /// In en, this message translates to:
  /// **'The two passwords are different.'**
  String get backupPasswordDifferent;

  /// No description provided for @backupPasswordShort.
  ///
  /// In en, this message translates to:
  /// **'Use at least 12 characters. Several words together work well.'**
  String get backupPasswordShort;

  /// No description provided for @backupWallets.
  ///
  /// In en, this message translates to:
  /// **'{count, plural, =1{Include my wallet} other{Include my {count} wallets}}'**
  String backupWallets(int count);

  /// No description provided for @backupWalletsHelp.
  ///
  /// In en, this message translates to:
  /// **'Without it, they cannot be recovered. Nobody can see which ones are yours without the password.'**
  String get backupWalletsHelp;

  /// No description provided for @backupWarning.
  ///
  /// In en, this message translates to:
  /// **'Keep the password somewhere safe, apart from the file. Nobody can recover it for you, not even Kemloop. Whoever has the file and the password can use your account.'**
  String get backupWarning;

  /// No description provided for @backupSave.
  ///
  /// In en, this message translates to:
  /// **'Save the backup'**
  String get backupSave;

  /// No description provided for @backupMaking.
  ///
  /// In en, this message translates to:
  /// **'Preparing it…'**
  String get backupMaking;

  /// No description provided for @backupSaved.
  ///
  /// In en, this message translates to:
  /// **'Backup saved. Keep a copy outside this device.'**
  String get backupSaved;

  /// No description provided for @backupNotSaved.
  ///
  /// In en, this message translates to:
  /// **'It could not be saved there. Try another folder.'**
  String get backupNotSaved;

  /// No description provided for @restoreTitle.
  ///
  /// In en, this message translates to:
  /// **'Recover my account'**
  String get restoreTitle;

  /// No description provided for @restoreBody.
  ///
  /// In en, this message translates to:
  /// **'Choose the backup file you saved and write its password.'**
  String get restoreBody;

  /// No description provided for @restorePick.
  ///
  /// In en, this message translates to:
  /// **'Choose the file'**
  String get restorePick;

  /// No description provided for @restoreNotRead.
  ///
  /// In en, this message translates to:
  /// **'That file could not be read.'**
  String get restoreNotRead;

  /// No description provided for @restoreNotABackup.
  ///
  /// In en, this message translates to:
  /// **'That file is not a Kemloop backup, or it was made by a newer version of the app.'**
  String get restoreNotABackup;

  /// No description provided for @restoreWrongPassword.
  ///
  /// In en, this message translates to:
  /// **'The password is not the one of this backup.'**
  String get restoreWrongPassword;

  /// No description provided for @restoreOneDevice.
  ///
  /// In en, this message translates to:
  /// **'Use the account on one device at a time. If you still have the old one, stop using Kemloop there: messages will arrive only here.'**
  String get restoreOneDevice;

  /// No description provided for @restoring.
  ///
  /// In en, this message translates to:
  /// **'Recovering…'**
  String get restoring;

  /// No description provided for @noticeRenewed.
  ///
  /// In en, this message translates to:
  /// **'{name} now uses their account on a new device. If you did not expect this, check with {name} in person.'**
  String noticeRenewed(String name);

  /// No description provided for @show.
  ///
  /// In en, this message translates to:
  /// **'Show'**
  String get show;

  /// No description provided for @hide.
  ///
  /// In en, this message translates to:
  /// **'Hide'**
  String get hide;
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
