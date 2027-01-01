// The app's view of the Rust core. Screens talk to [Core]; [FfiCore] calls
// the Rust library through flutter_rust_bridge, and tests use a fake.

import 'dart:io' show Platform;
import 'dart:typed_data';

import 'src/rust/api/account.dart' as account;
import 'src/rust/api/activity.dart' as ract;
import 'src/rust/api/backup.dart' as rb;
import 'src/rust/api/chats.dart' as rchat;
import 'src/rust/api/contacts.dart' as rc;
import 'src/rust/api/node.dart' as rn;
import 'src/rust/api/test_chain.dart' as rt;
import 'src/rust/api/wallet.dart' as rw;
import 'src/rust/journal.dart' as rj;

/// What the app shows about the account on this phone.
class AccountInfo {
  const AccountInfo({
    required this.address,
    required this.fingerprint,
    required this.contactLink,
    required this.linkedDevice,
  });

  final String address;
  final String fingerprint;
  final String contactLink;
  final bool linkedDevice;
}

/// A contact kept on this phone.
class Contact {
  const Contact({required this.name, required this.address});

  final String name;
  final String address;
}

/// Someone the user blocked; the name is only there if they are a contact.
class BlockedPerson {
  const BlockedPerson({required this.address, this.name});

  final String address;
  final String? name;
}

/// What a chat line is.
enum ChatLineKind { text, started, added, removed, removedMe, devicesChanged, renewed }

/// How far a sent message got. The Rust core explains each one.
enum LineState { queued, failed, unreachable, sent, expired, delivered, read }

/// What [Core.sendNext] did.
enum SendStep { idle, sent, failed, quiet, waiting }

/// One line of a chat: a message or a notice.
class ChatLine {
  const ChatLine({
    required this.seq,
    required this.kind,
    required this.from,
    required this.outgoing,
    required this.text,
    required this.at,
    this.state,
    this.file,
    this.edited = false,
    this.deleted = false,
    this.canChange = false,
  });

  final int seq;
  final ChatLineKind kind;

  /// The sender of a text, or the member a notice is about.
  final String from;
  final bool outgoing;
  final String text;
  final DateTime at;

  /// How far a sent message got; null for anything else. Of one that was edited
  /// or deleted, how far that change got.
  final LineState? state;

  /// The photo, file or voice note that the message is, instead of a text.
  final ChatFile? file;

  /// Its author changed the text after sending it.
  final bool edited;

  /// Its author deleted it; [text] is empty.
  final bool deleted;

  /// The user can delete it and, if it is a text, edit it.
  final bool canChange;

  /// It did not go out, and the app is not trying any more.
  bool get notSent => state == LineState.failed || state == LineState.unreachable;
}

enum ChatFileKind { photo, file, voice }

/// A photo, a file or a voice note in a message, already on this device.
class ChatFile {
  const ChatFile({
    required this.kind,
    required this.path,
    this.name = '',
    this.size = 0,
    this.width = 0,
    this.height = 0,
    this.duration = Duration.zero,
    this.levels = const [],
  });

  final ChatFileKind kind;

  /// Where its bytes are. The name there is not the one to show.
  final String path;

  /// Of a file: what it is called, safe to show.
  final String name;

  /// In bytes.
  final int size;

  /// Of a photo, in pixels.
  final int width;
  final int height;

  /// Of a voice note: how long it is, and its volume along the way.
  final Duration duration;
  final List<int> levels;
}

/// The most bytes of a file that the core sends.
const maxFileSize = 10 * 1024 * 1024;

/// A chat in the list.
class ChatSummary {
  const ChatSummary({
    required this.id,
    required this.members,
    required this.last,
    required this.unread,
    required this.active,
    this.blocked = false,
  });

  final String id;

  /// The other members' addresses.
  final List<String> members;
  final ChatLine? last;
  final int unread;
  final bool active;

  /// It is with someone the user blocked: the list does not show it.
  final bool blocked;
}

/// What a sync brought.
class SyncResult {
  const SyncResult({required this.newMessages, required this.changed});

  final int newMessages;
  final List<String> changed;
}

/// What this computer's node is doing.
class NodeStatus {
  const NodeStatus({
    required this.devices,
    required this.nodes,
    required this.waiting,
    required this.storedBytes,
    required this.delivered,
    required this.since,
    required this.discoverable,
    this.outside,
    required this.addresses,
  });

  /// Other devices connected now.
  final int devices;

  /// Other nodes connected now.
  final int nodes;

  /// Encrypted messages kept until their recipients collect them.
  final int waiting;
  final int storedBytes;

  /// Collected by their recipients since the node started.
  final int delivered;
  final DateTime since;

  /// Whether devices on this network find the node by themselves.
  final bool discoverable;

  /// Whether it is reachable in the global network now; null if that is off.
  final bool? outside;

  /// To type in by hand on another device.
  final List<String> addresses;
}

/// A node of the global network, without any address: the app does not know where it is.
class NetworkNode {
  const NetworkNode({
    required this.name,
    this.connected = false,
    this.mine = false,
    this.near = false,
  });

  /// A few letters that tell it from others.
  final String name;

  /// This device is connected to it now.
  final bool connected;

  /// It runs on this computer.
  final bool mine;

  /// It is on this device's own network.
  final bool near;
}

/// What an event of the activity log is.
enum ActivityKind {
  nodeStarted,
  nodeStopped,
  nodeFailed,
  deviceConnected,
  deviceLeft,
  otherNodeConnected,
  otherNodeLeft,
  messageStored,
  messageDelivered,
  messagesExpired,
  requestRefused,
  connected,
  connectionFailed,
  noNodeFound,
  messageSent,
  messagesReceived,
  sendFailed,
  receiveFailed,
  chainStarted,
  chainStopped,
  chainFailed,
  paymentSent,
  paymentFailed,
  rewardFailed,
  appError,
}

/// One event of the activity log. It names no messages, contacts or accounts.
class ActivityEntry {
  const ActivityEntry({
    required this.at,
    required this.kind,
    this.detail = '',
    this.count = 1,
    this.problem = false,
  });

  /// The last time, if it repeated.
  final DateTime at;
  final ActivityKind kind;

  /// A technical detail in English, or a number of messages or nodes.
  final String detail;

  /// How many times in a row.
  final int count;
  final bool problem;
}

/// One coin of the test chain, in the units the core counts.
const coin = 1000000;

/// A wallet of test coins on this device, apart from the chat account.
class Wallet {
  const Wallet({
    required this.number,
    required this.address,
    required this.link,
    this.current = false,
    this.rewards = false,
  });

  /// 1 for the first one, and so on.
  final int number;

  /// Where others pay.
  final String address;

  /// The address as a link that opens the app.
  final String link;

  /// The one in use.
  final bool current;

  /// It collects the rewards of this computer's node.
  final bool rewards;
}

/// A payment that the wallet in use made or received.
class Payment {
  const Payment({
    required this.at,
    required this.amount,
    required this.incoming,
    required this.other,
    this.gift = false,
    this.ok = true,
  });

  final DateTime at;

  /// In units ([coin]).
  final int amount;
  final bool incoming;

  /// The other wallet.
  final String other;

  /// Test coins from the chain itself.
  final bool gift;

  /// Whether the coins moved.
  final bool ok;
}

/// What the wallet in use has.
class Funds {
  const Funds({required this.balance, required this.payments});

  /// In units ([coin]).
  final int balance;

  /// The last ones, the newest first.
  final List<Payment> payments;
}

/// What nodes earn on the test chain, in units ([coin]).
class Rewards {
  const Rewards({
    required this.price,
    required this.startPrice,
    required this.period,
    required this.wanted,
    required this.nodes,
    required this.earned,
    required this.counted,
  });

  /// For each node and period, now and when the chain started.
  final int price;
  final int startPrice;
  final Duration period;

  /// Nodes that the network needs, and nodes in the last period.
  final int wanted;
  final int nodes;

  /// What the wallet that collects has received.
  final int earned;

  /// This computer's node was already counted in this period.
  final bool counted;
}

/// Where an error of the test chain came from.
enum ChainErrorSource { transaction, testCoins, program }

/// An error of this computer's test chain. It names no wallets or amounts.
class ChainError {
  const ChainError({required this.at, required this.source, required this.detail, this.count = 1});

  /// The last time.
  final DateTime at;
  final ChainErrorSource source;

  /// In English.
  final String detail;
  final int count;
}

/// What this computer's test chain is doing.
class ChainStatus {
  const ChainStatus({required this.height, required this.wanted, required this.errors});

  /// Its last block; 0 while it starts.
  final int height;

  /// Nodes that it says the network needs.
  final int wanted;

  /// The newest first.
  final List<ChainError> errors;
}

/// The last backup of the account that the user saved.
class BackupState {
  const BackupState({required this.at, required this.outdated});

  final DateTime at;

  /// There are contacts or wallets that it does not have.
  final bool outdated;
}

/// Why a core call failed. Screens turn each value into their own message.
enum CoreFailure {
  invalidContact,
  ownAddress,
  alreadyAdded,
  blocked,
  emptyName,
  noNetwork,
  network,
  invalidNode,
  unreachable,
  unknownChat,
  emptyMessage,

  /// More than [maxFileSize].
  fileTooLarge,
  node,

  /// No node that answers keeps a test chain.
  noChain,

  /// The one that answers is not the one these wallets were used on.
  otherChain,
  notEnough,
  invalidWallet,

  /// The chain did not accept the transaction.
  refused,

  /// It was sent, but nobody said whether it arrived.
  unconfirmed,
  wrongPassword,
  shortPassword,

  /// The file is not a backup of an account, or is from a later version.
  notABackup,
  other,
}

class CoreException implements Exception {
  const CoreException(this.failure, [this.detail = '']);

  final CoreFailure failure;
  final String detail;

  @override
  String toString() => 'CoreException($failure${detail.isEmpty ? '' : ': $detail'})';
}

/// Everything the screens need from the core.
abstract class Core {
  bool get hasAccount;
  Future<AccountInfo> createAccount();
  Future<AccountInfo> loadAccount();

  /// The file that brings this account to another device, with the contacts and,
  /// with [wallets], the keys of the wallets. Call [backupSaved] once it is saved.
  Future<Uint8List> makeBackup(String password, {required bool wallets});
  Future<void> backupSaved({required bool wallets});

  /// Null if the user never saved one.
  Future<BackupState?> backupState();
  Future<String> suggestPassword();

  /// Puts the account of a backup on this device, which has none.
  Future<AccountInfo> restoreAccount(Uint8List backup, String password);

  /// The link that adds this account as a contact. With [outside], it also
  /// tells people in other homes where to leave their messages.
  Future<String> contactLink({bool outside = false});
  Future<List<Contact>> contacts();
  Future<Contact> addContact(String name, String link);
  Future<Contact> renameContact(String address, String name);
  Future<void> removeContact(String address);

  /// Discards what [address] writes from now on. They are not told.
  Future<void> block(String address);
  Future<void> unblock(String address);
  Future<List<BlockedPerson>> blocked();
  String get coreVersion;

  /// Connects to the mailbox network through [nodes]; returns how many nodes answered.
  /// With [outside], also to the global network, which it finds by itself.
  Future<int> connect(List<String> nodes, {bool outside = false});

  /// The nodes of the network that answer now.
  Future<List<NetworkNode>> networkNodes();

  /// Reads new messages from the network.
  Future<SyncResult> sync();

  /// Stores a message for [address], in [chat] if it is open, and returns its
  /// chat. It does not use the network: [sendNext] sends it.
  Future<String> queueText(String address, String? chat, String text);

  /// The same for a photo, given by its pixels in RGBA without transparency:
  /// nothing else of the original file leaves the device.
  Future<String> queuePhoto(
    String address,
    String? chat,
    Uint8List pixels, {
    required int width,
    required int height,
  });

  /// The same for a file, which is sent as it is.
  Future<String> queueFile(String address, String? chat, String name, Uint8List bytes);

  /// The same for a voice note, with at most 64 [levels].
  Future<String> queueVoice(
    String address,
    String? chat,
    Uint8List bytes,
    Duration duration,
    Uint8List levels,
  );

  /// Sends the next message or acknowledgement that waits. Call it again until
  /// it says idle or waiting.
  Future<SendStep> sendNext();

  /// Queues again what was not sent, in one chat or in all.
  Future<void> retryUnsent([String? chat]);

  /// Queues again the messages of [chat] that nobody confirmed in three days.
  Future<void> sendAgain(String chat);

  /// Changes or deletes a message of the user, also for the other person.
  /// [sendNext] tells them.
  Future<void> editMessage(String chat, int seq, String text);
  Future<void> deleteMessage(String chat, int seq);
  Future<List<ChatSummary>> chats();
  Future<List<ChatLine>> chatLines(String chat);
  Future<void> markRead(String chat);

  /// Whether this device can be a node: computers can, phones only use nodes.
  bool get canRunNode;

  /// With [outside], the node joins the global network and anyone can use it.
  Future<void> startNode({bool outside = false});
  Future<void> stopNode();

  /// Null while the node is off.
  Future<NodeStatus?> nodeStatus();

  /// Nodes on this computer and its local network, without typing addresses.
  Future<List<String>> findNodes();

  /// Whether other devices may reach the node, and asking Windows for it.
  Future<bool> firewallOpen();
  Future<bool> openFirewall();

  /// The wallets of this device, oldest first.
  Future<List<Wallet>> wallets();

  /// The addresses in a text, each one once; a contact's link has none.
  List<String> walletsIn(String text);

  /// The names the user gave to other people's wallets, by address. They stay
  /// on this device.
  Future<Map<String, String>> walletNames();

  /// An empty name takes it away.
  Future<void> nameWallet(String address, String name);

  /// Makes a wallet and starts using it.
  Future<void> createWallet();
  Future<void> chooseWallet(int number);

  /// Which wallet collects the rewards of this computer's node; null for none.
  Future<void> collectRewards(int? number);

  /// Uses the wallets on the test chain that answers now.
  Future<void> useNewChain();
  Future<Funds> funds();

  /// Pays [amount] units from the wallet in use to an address or its link.
  Future<void> pay(String to, int amount);
  Future<void> getTestCoins();

  /// What nodes earn. If a wallet collects and this computer's node is on, it
  /// also reports the node, which counts once in each period.
  Future<Rewards> rewards();

  /// Whether this computer can keep a test chain.
  bool get canKeepChain;
  Future<void> startChain();
  Future<void> stopChain();

  /// Null while it is off.
  Future<ChainStatus?> chainStatus();
  Future<void> clearChainErrors();

  /// Says how many nodes the network needs, to see how the reward changes.
  Future<void> setWantedNodes(int wanted);

  /// What the app and its node did, the newest first.
  Future<List<ActivityEntry>> activity();
  Future<void> clearActivity();
}

/// The real core: the Rust library, with its data in folders of [root] (the
/// app's private storage).
class FfiCore implements Core {
  FfiCore(String root)
    : dir = '$root/account',
      nodeDir = '$root/node',
      walletDir = '$root/wallets',
      chainDir = '$root/chain';

  /// The account, its contacts and chats.
  final String dir;

  /// Where this computer's node keeps its key and other people's encrypted messages.
  final String nodeDir;

  /// The keys of the wallets, apart from the account.
  final String walletDir;

  /// The test chain of this computer.
  final String chainDir;

  static AccountInfo _info(account.AccountInfo a) => AccountInfo(
    address: a.address,
    fingerprint: a.fingerprint,
    contactLink: a.contactLink,
    linkedDevice: a.linkedDevice,
  );

  static DateTime _time(BigInt seconds) =>
      DateTime.fromMillisecondsSinceEpoch(seconds.toInt() * 1000);

  static Contact _contact(rc.Contact c) => Contact(name: c.name, address: c.address);

  static Future<T> _guard<T>(Future<T> Function() call) async {
    try {
      return await call();
    } on rc.CoreError catch (e) {
      final failure = switch (e.code) {
        rc.ErrorCode.invalidContact => CoreFailure.invalidContact,
        rc.ErrorCode.ownAddress => CoreFailure.ownAddress,
        rc.ErrorCode.alreadyAdded => CoreFailure.alreadyAdded,
        rc.ErrorCode.blocked => CoreFailure.blocked,
        rc.ErrorCode.emptyName => CoreFailure.emptyName,
        rc.ErrorCode.noNetwork => CoreFailure.noNetwork,
        rc.ErrorCode.network => CoreFailure.network,
        rc.ErrorCode.invalidNode => CoreFailure.invalidNode,
        rc.ErrorCode.unreachable => CoreFailure.unreachable,
        rc.ErrorCode.unknownChat => CoreFailure.unknownChat,
        rc.ErrorCode.emptyMessage => CoreFailure.emptyMessage,
        rc.ErrorCode.fileTooLarge => CoreFailure.fileTooLarge,
        rc.ErrorCode.node => CoreFailure.node,
        rc.ErrorCode.noChain => CoreFailure.noChain,
        rc.ErrorCode.otherChain => CoreFailure.otherChain,
        rc.ErrorCode.notEnough => CoreFailure.notEnough,
        rc.ErrorCode.invalidWallet => CoreFailure.invalidWallet,
        rc.ErrorCode.refused => CoreFailure.refused,
        rc.ErrorCode.unconfirmed => CoreFailure.unconfirmed,
        rc.ErrorCode.wrongPassword => CoreFailure.wrongPassword,
        rc.ErrorCode.shortPassword => CoreFailure.shortPassword,
        rc.ErrorCode.notABackup => CoreFailure.notABackup,
        _ => CoreFailure.other,
      };
      throw CoreException(failure, '${e.code.name}: ${e.detail}');
    }
  }

  @override
  bool get hasAccount => account.hasAccount(dir: dir);

  @override
  Future<AccountInfo> createAccount() =>
      _guard(() async => _info(await account.createAccount(dir: dir)));

  @override
  Future<AccountInfo> loadAccount() =>
      _guard(() async => _info(await account.loadAccount(dir: dir)));

  @override
  Future<Uint8List> makeBackup(String password, {required bool wallets}) => _guard(
    () => rb.makeBackup(dir: dir, walletDir: walletDir, password: password, withWallets: wallets),
  );

  @override
  Future<void> backupSaved({required bool wallets}) =>
      _guard(() => rb.backupSaved(dir: dir, walletDir: walletDir, withWallets: wallets));

  @override
  Future<BackupState?> backupState() => _guard(() async {
    final s = await rb.backupState(dir: dir, walletDir: walletDir);
    return s == null ? null : BackupState(at: _time(s.at), outdated: s.outdated);
  });

  @override
  Future<String> suggestPassword() => _guard(rb.suggestPassword);

  @override
  Future<AccountInfo> restoreAccount(Uint8List backup, String password) => _guard(
    () async => _info(
      await rb.restoreAccount(dir: dir, walletDir: walletDir, backup: backup, password: password),
    ),
  );

  @override
  Future<String> contactLink({bool outside = false}) =>
      _guard(() => account.contactLink(dir: dir, outside: outside));

  @override
  Future<List<Contact>> contacts() =>
      _guard(() async => (await rc.listContacts(dir: dir)).map(_contact).toList());

  @override
  Future<Contact> addContact(String name, String link) =>
      _guard(() async => _contact(await rc.addContact(dir: dir, name: name, link: link)));

  @override
  Future<Contact> renameContact(String address, String name) =>
      _guard(() async => _contact(await rc.renameContact(dir: dir, address: address, name: name)));

  @override
  Future<void> removeContact(String address) =>
      _guard(() => rc.removeContact(dir: dir, address: address));

  @override
  Future<void> block(String address) => _guard(() => rc.blockPerson(dir: dir, address: address));

  @override
  Future<void> unblock(String address) =>
      _guard(() => rc.unblockPerson(dir: dir, address: address));

  @override
  Future<List<BlockedPerson>> blocked() => _guard(
    () async => [
      for (final p in await rc.listBlocked(dir: dir))
        BlockedPerson(address: p.address, name: p.name),
    ],
  );

  @override
  String get coreVersion => account.coreVersion();

  static ChatLine _line(rchat.ChatLine l) => ChatLine(
    seq: l.seq.toInt(),
    kind: switch (l.kind) {
      rchat.LineKind.text => ChatLineKind.text,
      rchat.LineKind.started => ChatLineKind.started,
      rchat.LineKind.added => ChatLineKind.added,
      rchat.LineKind.removed => ChatLineKind.removed,
      rchat.LineKind.removedMe => ChatLineKind.removedMe,
      rchat.LineKind.devicesChanged => ChatLineKind.devicesChanged,
      rchat.LineKind.renewed => ChatLineKind.renewed,
    },
    from: l.from,
    outgoing: l.outgoing,
    text: l.text,
    at: _time(l.at),
    state: switch (l.state) {
      null => null,
      rchat.LineState.queued => LineState.queued,
      rchat.LineState.failed => LineState.failed,
      rchat.LineState.unreachable => LineState.unreachable,
      rchat.LineState.sent => LineState.sent,
      rchat.LineState.expired => LineState.expired,
      rchat.LineState.delivered => LineState.delivered,
      rchat.LineState.read => LineState.read,
    },
    file: l.file == null ? null : _file(l.file!),
    edited: l.edited,
    deleted: l.deleted,
    canChange: l.canChange,
  );

  static ChatFile _file(rchat.ChatFile f) => ChatFile(
    kind: switch (f.kind) {
      rchat.FileKind.photo => ChatFileKind.photo,
      rchat.FileKind.file => ChatFileKind.file,
      rchat.FileKind.voice => ChatFileKind.voice,
    },
    path: f.path,
    name: f.name,
    size: f.size.toInt(),
    width: f.width,
    height: f.height,
    duration: Duration(milliseconds: f.durationMs),
    levels: f.levels,
  );

  @override
  Future<int> connect(List<String> nodes, {bool outside = false}) =>
      _guard(() => rchat.setNetwork(dir: dir, nodes: nodes, outside: outside));

  @override
  Future<List<NetworkNode>> networkNodes() => _guard(
    () async => [
      for (final n in await rchat.networkNodes())
        NetworkNode(name: n.name, connected: n.connected, mine: n.mine, near: n.near),
    ],
  );

  @override
  Future<SyncResult> sync() => _guard(() async {
    final s = await rchat.syncChats(dir: dir);
    return SyncResult(newMessages: s.newMessages, changed: s.changed);
  });

  @override
  Future<String> queueText(String address, String? chat, String text) =>
      _guard(() => rchat.queueText(dir: dir, address: address, conversation: chat, text: text));

  @override
  Future<String> queuePhoto(
    String address,
    String? chat,
    Uint8List pixels, {
    required int width,
    required int height,
  }) => _guard(
    () => rchat.queuePhoto(
      dir: dir,
      address: address,
      conversation: chat,
      pixels: pixels,
      width: width,
      height: height,
    ),
  );

  @override
  Future<String> queueFile(String address, String? chat, String name, Uint8List bytes) => _guard(
    () =>
        rchat.queueFile(dir: dir, address: address, conversation: chat, name: name, data: bytes),
  );

  @override
  Future<String> queueVoice(
    String address,
    String? chat,
    Uint8List bytes,
    Duration duration,
    Uint8List levels,
  ) => _guard(
    () => rchat.queueVoice(
      dir: dir,
      address: address,
      conversation: chat,
      data: bytes,
      durationMs: duration.inMilliseconds,
      levels: levels,
    ),
  );

  @override
  Future<SendStep> sendNext() => _guard(
    () async => switch (await rchat.sendNext(dir: dir)) {
      rchat.SendStep.idle => SendStep.idle,
      rchat.SendStep.sent => SendStep.sent,
      rchat.SendStep.failed => SendStep.failed,
      rchat.SendStep.quiet => SendStep.quiet,
      rchat.SendStep.waiting => SendStep.waiting,
    },
  );

  @override
  Future<void> retryUnsent([String? chat]) =>
      _guard(() => rchat.retryUnsent(dir: dir, conversation: chat));

  @override
  Future<void> sendAgain(String chat) =>
      _guard(() => rchat.sendAgain(dir: dir, conversation: chat));

  @override
  Future<void> editMessage(String chat, int seq, String text) => _guard(
    () => rchat.editMessage(dir: dir, conversation: chat, seq: BigInt.from(seq), text: text),
  );

  @override
  Future<void> deleteMessage(String chat, int seq) =>
      _guard(() => rchat.deleteMessage(dir: dir, conversation: chat, seq: BigInt.from(seq)));

  @override
  Future<List<ChatSummary>> chats() => _guard(() async {
    final list = await rchat.listChats(dir: dir);
    return [
      for (final c in list)
        ChatSummary(
          id: c.id,
          members: c.members,
          last: c.last == null ? null : _line(c.last!),
          unread: c.unread,
          active: c.active,
          blocked: c.blocked,
        ),
    ];
  });

  @override
  Future<List<ChatLine>> chatLines(String chat) =>
      _guard(() async => (await rchat.chatLines(dir: dir, conversation: chat)).map(_line).toList());

  @override
  Future<void> markRead(String chat) => _guard(() => rchat.markRead(dir: dir, conversation: chat));

  @override
  bool get canRunNode => Platform.isWindows || Platform.isLinux || Platform.isMacOS;

  @override
  Future<void> startNode({bool outside = false}) =>
      _guard(() => rn.startNode(dir: nodeDir, outside: outside));

  @override
  Future<void> stopNode() => _guard(rn.stopNode);

  @override
  Future<NodeStatus?> nodeStatus() => _guard(() async {
    final s = await rn.nodeStatus();
    if (s == null) return null;
    return NodeStatus(
      devices: s.devices,
      nodes: s.nodes,
      waiting: s.waiting,
      storedBytes: s.storedBytes.toInt(),
      delivered: s.delivered,
      since: _time(s.since),
      discoverable: s.discoverable,
      outside: s.outside,
      addresses: s.addresses,
    );
  });

  @override
  Future<List<String>> findNodes() => rn.findNodes();

  @override
  Future<bool> firewallOpen() => rn.firewallOpen();

  @override
  Future<bool> openFirewall() => rn.openFirewall();

  @override
  Future<List<Wallet>> wallets() => _guard(
    () async => [
      for (final w in await rw.listWallets(dir: walletDir))
        Wallet(
          number: w.number,
          address: w.address,
          link: w.link,
          current: w.current,
          rewards: w.rewards,
        ),
    ],
  );

  @override
  List<String> walletsIn(String text) => rw.walletsIn(text: text);

  @override
  Future<Map<String, String>> walletNames() =>
      _guard(() async => {for (final n in await rw.walletNames(dir: walletDir)) n.address: n.name});

  @override
  Future<void> nameWallet(String address, String name) =>
      _guard(() => rw.nameWallet(dir: walletDir, address: address, name: name));

  @override
  Future<void> createWallet() => _guard(() => rw.createWallet(dir: walletDir));

  @override
  Future<void> chooseWallet(int number) =>
      _guard(() => rw.chooseWallet(dir: walletDir, number: number));

  @override
  Future<void> collectRewards(int? number) =>
      _guard(() => rw.collectRewards(dir: walletDir, number: number));

  @override
  Future<void> useNewChain() => _guard(() => rw.useNewChain(dir: walletDir));

  @override
  Future<Funds> funds() => _guard(() async {
    final v = await rw.walletView(dir: walletDir);
    return Funds(
      balance: v.balance.toInt(),
      payments: [
        for (final p in v.payments)
          Payment(
            at: _time(p.at),
            amount: p.amount.toInt(),
            incoming: p.incoming,
            other: p.other,
            gift: p.gift,
            ok: p.ok,
          ),
      ],
    );
  });

  @override
  Future<void> pay(String to, int amount) =>
      _guard(() => rw.pay(dir: walletDir, to: to, amount: BigInt.from(amount)));

  @override
  Future<void> getTestCoins() => _guard(() => rw.getTestCoins(dir: walletDir));

  @override
  Future<Rewards> rewards() => _guard(() async {
    final r = await rw.nodeRewards(dir: walletDir);
    return Rewards(
      price: r.price.toInt(),
      startPrice: r.startPrice.toInt(),
      period: Duration(seconds: r.periodSeconds),
      wanted: r.wanted,
      nodes: r.nodes,
      earned: r.earned.toInt(),
      counted: r.counted,
    );
  });

  @override
  bool get canKeepChain => canRunNode && rt.canKeepChain();

  @override
  Future<void> startChain() => _guard(() => rt.startTestChain(dir: chainDir));

  @override
  Future<void> stopChain() => _guard(rt.stopTestChain);

  @override
  Future<ChainStatus?> chainStatus() => _guard(() async {
    final s = await rt.testChainStatus();
    if (s == null) return null;
    return ChainStatus(
      height: s.height.toInt(),
      wanted: s.wanted,
      errors: [
        for (final e in s.errors)
          ChainError(
            at: _time(e.at),
            source: switch (e.source) {
              rt.TestChainSource.transaction => ChainErrorSource.transaction,
              rt.TestChainSource.testCoins => ChainErrorSource.testCoins,
              rt.TestChainSource.program => ChainErrorSource.program,
            },
            detail: e.detail,
            count: e.count,
          ),
      ],
    );
  });

  @override
  Future<void> clearChainErrors() => _guard(rt.clearTestChainErrors);

  @override
  Future<void> setWantedNodes(int wanted) => _guard(() => rt.setWantedNodes(wanted: wanted));

  static ActivityKind _kind(rj.ActivityKind k) => switch (k) {
    rj.ActivityKind.nodeStarted => ActivityKind.nodeStarted,
    rj.ActivityKind.nodeStopped => ActivityKind.nodeStopped,
    rj.ActivityKind.nodeFailed => ActivityKind.nodeFailed,
    rj.ActivityKind.deviceConnected => ActivityKind.deviceConnected,
    rj.ActivityKind.deviceLeft => ActivityKind.deviceLeft,
    rj.ActivityKind.otherNodeConnected => ActivityKind.otherNodeConnected,
    rj.ActivityKind.otherNodeLeft => ActivityKind.otherNodeLeft,
    rj.ActivityKind.messageStored => ActivityKind.messageStored,
    rj.ActivityKind.messageDelivered => ActivityKind.messageDelivered,
    rj.ActivityKind.messagesExpired => ActivityKind.messagesExpired,
    rj.ActivityKind.requestRefused => ActivityKind.requestRefused,
    rj.ActivityKind.connected => ActivityKind.connected,
    rj.ActivityKind.connectionFailed => ActivityKind.connectionFailed,
    rj.ActivityKind.noNodeFound => ActivityKind.noNodeFound,
    rj.ActivityKind.messageSent => ActivityKind.messageSent,
    rj.ActivityKind.messagesReceived => ActivityKind.messagesReceived,
    rj.ActivityKind.sendFailed => ActivityKind.sendFailed,
    rj.ActivityKind.receiveFailed => ActivityKind.receiveFailed,
    rj.ActivityKind.chainStarted => ActivityKind.chainStarted,
    rj.ActivityKind.chainStopped => ActivityKind.chainStopped,
    rj.ActivityKind.chainFailed => ActivityKind.chainFailed,
    rj.ActivityKind.paymentSent => ActivityKind.paymentSent,
    rj.ActivityKind.paymentFailed => ActivityKind.paymentFailed,
    rj.ActivityKind.rewardFailed => ActivityKind.rewardFailed,
    rj.ActivityKind.appError => ActivityKind.appError,
  };

  @override
  Future<List<ActivityEntry>> activity() async => [
    for (final e in await ract.listActivity())
      ActivityEntry(
        at: _time(e.at),
        kind: _kind(e.kind),
        detail: e.detail,
        count: e.count,
        problem: e.problem,
      ),
  ];

  @override
  Future<void> clearActivity() => ract.clearActivity();
}
