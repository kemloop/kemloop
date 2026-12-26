import 'package:kemloop/core.dart';

/// An in-memory [Core] for widget tests: same rules as the Rust core, no FFI.
class FakeCore implements Core {
  FakeCore({bool withAccount = false}) {
    if (withAccount) _account = me;
  }

  static const me = AccountInfo(
    address: 'kem1me00000000000000000000000000000000000',
    fingerprint: '0123 4567 89ab cdef 0123 4567 89ab cdef 0123 4567 89ab cdef 0123 4567 89ab cdef',
    contactLink: 'https://kemloop.com/add#kem1me00000000000000000000000000000000000',
    linkedDevice: false,
  );
  static const bob = 'kem1bob0000000000000000000000000000000000';

  AccountInfo? _account;
  final List<Contact> _contacts = [];
  bool failCreate = false;

  String? _parse(String link) {
    final t = link.trim();
    final a = (t.startsWith('https://kemloop.com/add#') ? t.substring(24) : t).split('&').first;
    return a.startsWith('kem1') && a.length == 41 ? a : null;
  }

  @override
  bool get hasAccount => _account != null;

  @override
  Future<AccountInfo> createAccount() async {
    if (failCreate) throw const CoreException(CoreFailure.other, 'storage');
    return _account = me;
  }

  @override
  Future<AccountInfo> loadAccount() async => _account!;

  @override
  Future<String> contactLink({bool outside = false}) async =>
      outside && nodeRunning ? '${me.contactLink}&n=own' : me.contactLink;

  @override
  Future<List<Contact>> contacts() async =>
      [..._contacts]..sort((a, b) => a.name.toLowerCase().compareTo(b.name.toLowerCase()));

  @override
  Future<Contact> addContact(String name, String link) async {
    final a = _parse(link);
    if (a == null) throw const CoreException(CoreFailure.invalidContact);
    if (a == me.address) throw const CoreException(CoreFailure.ownAddress);
    if (name.trim().isEmpty) throw const CoreException(CoreFailure.emptyName);
    if (_contacts.any((c) => c.address == a)) throw const CoreException(CoreFailure.alreadyAdded);
    final c = Contact(name: name.trim(), address: a);
    _contacts.add(c);
    if (link.contains('&n=')) outsideNodes.add(link.split('&n=').last.trim());
    return c;
  }

  @override
  Future<Contact> renameContact(String address, String name) async {
    final i = _contacts.indexWhere((c) => c.address == address);
    return _contacts[i] = Contact(name: name.trim(), address: address);
  }

  @override
  Future<void> removeContact(String address) async =>
      _contacts.removeWhere((c) => c.address == address);

  @override
  String get coreVersion => '0.0.1';

  // Chats, in memory. [online] decides whether network calls work;
  // [reachable] lists who has keys published; [incoming] queues what the
  // next [sync] delivers.
  bool online = true;
  final Set<String> reachable = {bob};
  final Map<String, List<ChatLine>> _lines = {};
  final Map<String, List<String>> _members = {};
  final Map<String, int> _read = {};
  final List<(String, ChatLine)> incoming = [];
  List<String>? connectedTo;

  /// Nodes of the global network, also those from contact links.
  final List<String> outsideNodes = [];
  bool connectedOutside = false;
  int _next = 0;

  ChatLine _line(
    String chat,
    ChatLineKind kind,
    String from,
    bool outgoing,
    String text, {
    LineState? state,
  }) => ChatLine(
    seq: (_lines[chat]?.length ?? 0) + 1,
    kind: kind,
    from: from,
    outgoing: outgoing,
    text: text,
    at: DateTime(2026, 12, 19, 10, _lines[chat]?.length ?? 0),
    state: state,
  );

  /// Someone else starts a chat with this phone and says [text]; delivered by the next sync.
  String receiveFrom(String address, String text) {
    final chat = 'chat${_next++}';
    _members[chat] = [address];
    _lines[chat] = [];
    incoming.add((chat, _line(chat, ChatLineKind.started, '', false, '')));
    incoming.add((chat, _line(chat, ChatLineKind.text, address, false, text)));
    return chat;
  }

  @override
  Future<int> connect(List<String> nodes, {bool outside = false}) async {
    if (!online) throw const CoreException(CoreFailure.network);
    connectedOutside = outside;
    if (outside) nodes = [...nodes, ...outsideNodes];
    if (nodes.isEmpty) throw const CoreException(CoreFailure.noNetwork);
    connectedTo = nodes;
    return nodes.length;
  }

  @override
  Future<List<NetworkNode>> networkNodes() async => [
    for (final n in connectedTo ?? const <String>[])
      NetworkNode(name: n, connected: true, mine: n == 'own'),
    ...others,
  ];

  /// Nodes that the network has besides those this device is connected to.
  List<NetworkNode> others = [];

  @override
  Future<SyncResult> sync() async {
    if (!online) throw const CoreException(CoreFailure.network);
    final changed = <String>{};
    var texts = 0;
    for (final (chat, line) in incoming) {
      _lines[chat]!.add(line);
      changed.add(chat);
      if (line.kind == ChatLineKind.text) texts++;
    }
    incoming.clear();
    return SyncResult(newMessages: texts, changed: changed.toList());
  }

  /// The core gives up on a message at once instead of after a minute.
  bool givesUp = false;

  /// Moves the texts of [chat] in one of the states [from] to the state [to].
  void moveTexts(String chat, Set<LineState> from, LineState to, {bool onlyFirst = false}) {
    final lines = _lines[chat]!;
    for (var i = 0; i < lines.length; i++) {
      final l = lines[i];
      if (!from.contains(l.state)) continue;
      lines[i] = ChatLine(
        seq: l.seq,
        kind: l.kind,
        from: l.from,
        outgoing: l.outgoing,
        text: l.text,
        at: l.at,
        state: to,
      );
      if (onlyFirst) return;
    }
  }

  @override
  Future<String> queueText(String address, String? chat, String text) async {
    var id =
        chat ??
        _members.entries
            .where((e) => e.value.length == 1 && e.value.first == address)
            .firstOrNull
            ?.key;
    if (id == null) {
      id = 'to:$address';
      _members[id] = [address];
      _lines[id] = [];
    }
    final line = _line(
      id,
      ChatLineKind.text,
      me.address,
      true,
      text.trim(),
      state: LineState.queued,
    );
    _lines[id]!.add(line);
    _read[id] = line.seq;
    return id;
  }

  @override
  Future<SendStep> sendNext() async {
    for (final chat in _lines.keys.toList()) {
      if (!_lines[chat]!.any((l) => l.state == LineState.queued)) continue;
      if (!online) {
        if (!givesUp) return SendStep.waiting;
        moveTexts(chat, {LineState.queued}, LineState.failed);
        return SendStep.failed;
      }
      if (!reachable.contains(_members[chat]!.first)) {
        moveTexts(chat, {LineState.queued}, LineState.unreachable);
        return SendStep.failed;
      }
      if (chat.startsWith('to:')) {
        // The chat starts, with an id of its own.
        final id = 'chat${_next++}';
        _members[id] = _members.remove(chat)!;
        final waiting = _lines.remove(chat)!;
        _lines[id] = [];
        _lines[id]!.add(_line(id, ChatLineKind.started, '', true, ''));
        _lines[id]!.addAll(waiting);
        _read[id] = _lines[id]!.length + 1;
        return SendStep.quiet;
      }
      moveTexts(chat, {LineState.queued}, LineState.sent, onlyFirst: true);
      return SendStep.sent;
    }
    return SendStep.idle;
  }

  @override
  Future<void> retryUnsent([String? chat]) async {
    for (final id in _lines.keys) {
      if (chat == null || chat == id) {
        moveTexts(id, {LineState.failed, LineState.unreachable}, LineState.queued);
      }
    }
  }

  @override
  Future<List<ChatSummary>> chats() async => [
    for (final e in _members.entries)
      if (_lines[e.key]!.isNotEmpty)
        ChatSummary(
          id: e.key,
          members: e.value,
          last: _lines[e.key]!.last,
          unread: _lines[e.key]!
              .where(
                (l) => l.kind == ChatLineKind.text && !l.outgoing && l.seq > (_read[e.key] ?? 0),
              )
              .length,
          active: true,
        ),
  ];

  @override
  Future<List<ChatLine>> chatLines(String chat) async => [...?_lines[chat]];

  @override
  Future<void> markRead(String chat) async => _read[chat] = _lines[chat]?.length ?? 0;

  // The node of this computer. [canRunNode] is false on phones; [found] is
  // what a search on the Wi-Fi returns; [userAllows] is the answer to Windows.
  @override
  bool canRunNode = false;
  List<String> found = [];
  bool firewall = false;
  bool userAllows = true;
  bool failNode = false;
  bool nodeRunning = false;
  bool nodeOutside = false;
  int devices = 0;

  @override
  Future<void> startNode({bool outside = false}) async {
    if (failNode) throw const CoreException(CoreFailure.node);
    nodeOutside = outside;
    nodeRunning = true;
  }

  @override
  Future<void> stopNode() async => nodeRunning = false;

  @override
  Future<NodeStatus?> nodeStatus() async => nodeRunning
      ? NodeStatus(
          devices: devices,
          nodes: 0,
          waiting: 2,
          storedBytes: 12345,
          delivered: 7,
          since: DateTime(2026, 12, 25, 9, 30),
          discoverable: true,
          outside: nodeOutside ? true : null,
          addresses: const ['/ip4/192.168.1.20/udp/4100/quic-v1/p2p/12D3KooTest'],
        )
      : null;

  @override
  Future<List<String>> findNodes() async => [if (nodeRunning) 'own', ...found];

  @override
  Future<bool> firewallOpen() async => firewall;

  @override
  Future<bool> openFirewall() async => firewall = userAllows;

  /// The activity log, the newest first.
  List<ActivityEntry> log = [];

  @override
  Future<List<ActivityEntry>> activity() async => [...log];

  @override
  Future<void> clearActivity() async => log = [];
}
