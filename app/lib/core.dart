// The app's view of the Rust core. Screens talk to [Core]; [FfiCore] calls
// the Rust library through flutter_rust_bridge, and tests use a fake.

import 'dart:io' show Platform;

import 'src/rust/api/account.dart' as account;
import 'src/rust/api/activity.dart' as ract;
import 'src/rust/api/chats.dart' as rchat;
import 'src/rust/api/contacts.dart' as rc;
import 'src/rust/api/node.dart' as rn;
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

/// What a chat line is.
enum ChatLineKind { text, started, added, removed, removedMe, devicesChanged }

/// How far a sent message got. The Rust core explains each one.
enum LineState { queued, failed, unreachable, sent, delivered, read }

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
  });

  final int seq;
  final ChatLineKind kind;

  /// The sender of a text, or the member a notice is about.
  final String from;
  final bool outgoing;
  final String text;
  final DateTime at;

  /// How far a sent message got; null for anything else.
  final LineState? state;

  /// It did not go out, and the app is not trying any more.
  bool get notSent => state == LineState.failed || state == LineState.unreachable;
}

/// A chat in the list.
class ChatSummary {
  const ChatSummary({
    required this.id,
    required this.members,
    required this.last,
    required this.unread,
    required this.active,
  });

  final String id;

  /// The other members' addresses.
  final List<String> members;
  final ChatLine? last;
  final int unread;
  final bool active;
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

/// Why a core call failed. Screens turn each value into their own message.
enum CoreFailure {
  invalidContact,
  ownAddress,
  alreadyAdded,
  emptyName,
  noNetwork,
  network,
  invalidNode,
  unreachable,
  unknownChat,
  emptyMessage,
  node,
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

  /// The link that adds this account as a contact. With [outside], it also
  /// tells people in other homes where to leave their messages.
  Future<String> contactLink({bool outside = false});
  Future<List<Contact>> contacts();
  Future<Contact> addContact(String name, String link);
  Future<Contact> renameContact(String address, String name);
  Future<void> removeContact(String address);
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

  /// Sends the next message or acknowledgement that waits. Call it again until
  /// it says idle or waiting.
  Future<SendStep> sendNext();

  /// Queues again what was not sent, in one chat or in all.
  Future<void> retryUnsent([String? chat]);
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

  /// What the app and its node did, the newest first.
  Future<List<ActivityEntry>> activity();
  Future<void> clearActivity();
}

/// The real core: the Rust library, with the account stored in [dir]
/// (the app's private storage).
class FfiCore implements Core {
  FfiCore(this.dir, this.nodeDir);

  final String dir;

  /// Where this computer's node keeps its key and other people's encrypted messages.
  final String nodeDir;

  static AccountInfo _info(account.AccountInfo a) => AccountInfo(
    address: a.address,
    fingerprint: a.fingerprint,
    contactLink: a.contactLink,
    linkedDevice: a.linkedDevice,
  );

  static Contact _contact(rc.Contact c) => Contact(name: c.name, address: c.address);

  static Future<T> _guard<T>(Future<T> Function() call) async {
    try {
      return await call();
    } on rc.CoreError catch (e) {
      final failure = switch (e.code) {
        rc.ErrorCode.invalidContact => CoreFailure.invalidContact,
        rc.ErrorCode.ownAddress => CoreFailure.ownAddress,
        rc.ErrorCode.alreadyAdded => CoreFailure.alreadyAdded,
        rc.ErrorCode.emptyName => CoreFailure.emptyName,
        rc.ErrorCode.noNetwork => CoreFailure.noNetwork,
        rc.ErrorCode.network => CoreFailure.network,
        rc.ErrorCode.invalidNode => CoreFailure.invalidNode,
        rc.ErrorCode.unreachable => CoreFailure.unreachable,
        rc.ErrorCode.unknownChat => CoreFailure.unknownChat,
        rc.ErrorCode.emptyMessage => CoreFailure.emptyMessage,
        rc.ErrorCode.node => CoreFailure.node,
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
    },
    from: l.from,
    outgoing: l.outgoing,
    text: l.text,
    at: DateTime.fromMillisecondsSinceEpoch(l.at.toInt() * 1000),
    state: switch (l.state) {
      null => null,
      rchat.LineState.queued => LineState.queued,
      rchat.LineState.failed => LineState.failed,
      rchat.LineState.unreachable => LineState.unreachable,
      rchat.LineState.sent => LineState.sent,
      rchat.LineState.delivered => LineState.delivered,
      rchat.LineState.read => LineState.read,
    },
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
      since: DateTime.fromMillisecondsSinceEpoch(s.since.toInt() * 1000),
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
    rj.ActivityKind.appError => ActivityKind.appError,
  };

  @override
  Future<List<ActivityEntry>> activity() async => [
    for (final e in await ract.listActivity())
      ActivityEntry(
        at: DateTime.fromMillisecondsSinceEpoch(e.at.toInt() * 1000),
        kind: _kind(e.kind),
        detail: e.detail,
        count: e.count,
        problem: e.problem,
      ),
  ];

  @override
  Future<void> clearActivity() => ract.clearActivity();
}
