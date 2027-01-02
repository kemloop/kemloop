import 'dart:async';

import 'dart:convert';
import 'dart:typed_data';

import 'package:kemloop/backup.dart';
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

  // Backups. A backup is its password and what it holds, in clear.
  BackupState? saved;

  @override
  Future<Uint8List> makeBackup(String password, {required bool wallets}) async {
    if (password.trim().length < 12) throw const CoreException(CoreFailure.shortPassword);
    final names = {for (final c in _contacts) c.address: c.name};
    final content = {
      'password': password.trim(),
      'contacts': names,
      'wallets': wallets ? _balances.length : 0,
    };
    return utf8.encode(jsonEncode(content));
  }

  @override
  Future<void> backupSaved({required bool wallets}) async =>
      saved = BackupState(at: DateTime(2027, 1, 1), outdated: false);

  @override
  Future<BackupState?> backupState() async => saved;

  @override
  Future<String> suggestPassword() async => 'abcd-efgh-jkmn-pqrs-tuvw';

  @override
  Future<AccountInfo> restoreAccount(Uint8List backup, String password) async {
    final Map<String, dynamic> content;
    try {
      content = jsonDecode(utf8.decode(backup)) as Map<String, dynamic>;
    } on FormatException {
      throw const CoreException(CoreFailure.notABackup);
    }
    if (content['password'] != password.trim()) {
      throw const CoreException(CoreFailure.wrongPassword);
    }
    (content['contacts'] as Map<String, dynamic>).forEach(
      (address, name) => _contacts.add(Contact(name: name as String, address: address)),
    );
    for (var n = 0; n < (content['wallets'] as int); n++) {
      await createWallet();
    }
    return _account = me;
  }

  @override
  Future<String> contactLink({bool outside = false}) async =>
      outside && nodeRunning ? '${me.contactLink}&n=own' : me.contactLink;

  @override
  Future<List<Contact>> contacts() async =>
      _contacts.where((c) => !blockedOnes.contains(c.address)).toList()
        ..sort((a, b) => a.name.toLowerCase().compareTo(b.name.toLowerCase()));

  @override
  Future<Contact> addContact(String name, String link) async {
    final a = _parse(link);
    if (a == null) throw const CoreException(CoreFailure.invalidContact);
    if (a == me.address) throw const CoreException(CoreFailure.ownAddress);
    if (name.trim().isEmpty) throw const CoreException(CoreFailure.emptyName);
    if (blockedOnes.contains(a)) throw const CoreException(CoreFailure.blocked);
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

  final List<String> blockedOnes = [];

  @override
  Future<void> block(String address) async => blockedOnes.insert(0, address);

  @override
  Future<void> unblock(String address) async => blockedOnes.remove(address);

  @override
  Future<List<BlockedPerson>> blocked() async => [
    for (final a in blockedOnes)
      BlockedPerson(address: a, name: _contacts.where((c) => c.address == a).firstOrNull?.name),
  ];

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
    ChatFile? file,
  }) => ChatLine(
    seq: (_lines[chat]?.length ?? 0) + 1,
    kind: kind,
    from: from,
    outgoing: outgoing,
    text: text,
    at: DateTime(2026, 12, 19, 10, _lines[chat]?.length ?? 0),
    state: state,
    file: file,
    canChange: outgoing && kind == ChatLineKind.text,
  );

  /// Someone else says [text], in [chat] or in a new one; delivered by the next sync.
  String receiveFrom(String address, String text, {String? chat, ChatFile? file}) {
    if (chat != null) {
      incoming.add((chat, _line(chat, ChatLineKind.text, address, false, text, file: file)));
      return chat;
    }
    chat = 'chat${_next++}';
    _members[chat] = [address];
    _lines[chat] = [];
    incoming.add((chat, _line(chat, ChatLineKind.started, '', false, '')));
    incoming.add((chat, _line(chat, ChatLineKind.text, address, false, text, file: file)));
    return chat;
  }

  /// The notice that [address] goes on with [chat] from a new device.
  void renew(String chat, String address) =>
      _lines[chat]!.add(_line(chat, ChatLineKind.renewed, address, false, ''));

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
      if (blockedOnes.contains(line.from)) continue;
      _lines[chat]!.add(line);
      changed.add(chat);
      if (line.kind == ChatLineKind.text) texts++;
    }
    incoming.clear();
    return SyncResult(newMessages: texts, changed: changed.toList());
  }

  /// The core gives up on a message at once instead of after a minute.
  bool givesUp = false;

  ChatLine _copy(ChatLine l, {int? seq, LineState? state}) => ChatLine(
    seq: seq ?? l.seq,
    kind: l.kind,
    from: l.from,
    outgoing: l.outgoing,
    text: l.text,
    at: l.at,
    state: state ?? l.state,
    file: l.file,
    edited: l.edited,
    deleted: l.deleted,
    canChange: l.canChange,
  );

  /// Moves the texts of [chat] in one of the states [from] to the state [to].
  void moveTexts(String chat, Set<LineState> from, LineState to, {bool onlyFirst = false}) {
    final lines = _lines[chat]!;
    for (var i = 0; i < lines.length; i++) {
      final l = lines[i];
      if (!from.contains(l.state)) continue;
      lines[i] = _copy(l, state: to);
      if (onlyFirst) return;
    }
  }

  @override
  Future<String> queueText(String address, String? chat, String text) async =>
      _queue(address, chat, text.trim());

  /// The photos that were sent, as the core gets them.
  final List<({Uint8List pixels, int width, int height})> photos = [];

  /// What is shown for each of them.
  String photoPath = '';

  @override
  Future<String> queuePhoto(
    String address,
    String? chat,
    Uint8List pixels, {
    required int width,
    required int height,
  }) async {
    photos.add((pixels: pixels, width: width, height: height));
    final kind = ChatFileKind.photo;
    final file = ChatFile(kind: kind, path: photoPath, width: width, height: height);
    return _queue(address, chat, '', file: file);
  }

  @override
  Future<String> queueFile(String address, String? chat, String name, Uint8List bytes) async {
    final file = ChatFile(kind: ChatFileKind.file, path: '', name: name, size: bytes.length);
    return _queue(address, chat, '', file: file);
  }

  /// The sound of each voice note, by its path.
  final Map<String, Uint8List> sounds = {};

  @override
  Future<String> queueVoice(
    String address,
    String? chat,
    Uint8List bytes,
    Duration duration,
    Uint8List levels,
  ) async {
    final path = 'voice${sounds.length}.aac';
    sounds[path] = bytes;
    final file = ChatFile(kind: ChatFileKind.voice, path: path, duration: duration, levels: levels);
    return _queue(address, chat, '', file: file);
  }

  String _queue(String address, String? chat, String text, {ChatFile? file}) {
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
      text,
      file: file,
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
        _lines[id]!.addAll(waiting.map((l) => _copy(l, seq: l.seq + 1)));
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
  Future<void> sendAgain(String chat) async =>
      moveTexts(chat, {LineState.expired}, LineState.queued);

  @override
  Future<void> editMessage(String chat, int seq, String text) async => _change(chat, seq, text);

  @override
  Future<void> deleteMessage(String chat, int seq) async => _change(chat, seq, null);

  /// The author of a message changes it, or deletes it if there is no [text].
  void _change(String chat, int seq, String? text) {
    final lines = _lines[chat]!;
    final i = lines.indexWhere((l) => l.seq == seq);
    final l = lines[i];
    if (text == null && (l.state == LineState.queued || l.notSent)) {
      lines.removeAt(i);
      return;
    }
    lines[i] = ChatLine(
      seq: l.seq,
      kind: l.kind,
      from: l.from,
      outgoing: l.outgoing,
      text: text ?? '',
      at: l.at,
      state: l.outgoing ? LineState.queued : null,
      edited: text != null,
      deleted: text == null,
      canChange: l.outgoing && text != null,
    );
  }

  /// Someone else changes their message [text].
  void changeFrom(String chat, String text, String? to) =>
      _change(chat, _lines[chat]!.firstWhere((l) => l.text == text).seq, to);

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
          blocked: blockedOnes.contains(e.value.first),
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

  // Wallets and the test chain, in memory. [canKeepChain] is false on phones;
  // [chainAnswers] is whether some node keeps a chain. Everyone else's wallet
  // is [shop]. [payFailure] makes the next payments fail.
  static const shop = 'kem1shop000000000000000000000000000000000';
  static const _payLink = 'https://kemloop.com/pay#';

  @override
  bool canKeepChain = false;
  bool chainAnswers = false;
  bool chainRunning = false;
  bool failChain = false;
  bool otherChain = false;
  CoreFailure? payFailure;

  /// Holds the next payments until it completes.
  Completer<void>? paying;
  int wanted = 1;
  int price = 10 * coin;
  int earned = 0;
  List<ChainError> chainErrors = [];

  /// The device cannot save wallets.
  bool walletsBroken = false;
  final List<int> _balances = [];
  final Map<int, List<Payment>> _payments = {};
  int _current = 0;
  int? _collects;

  String _walletAddress(int number) => 'kem1wallet$number'.padRight(41, '0');

  void _needChain() {
    if (!chainAnswers && !chainRunning) throw const CoreException(CoreFailure.noChain);
    if (otherChain) throw const CoreException(CoreFailure.otherChain);
  }

  void _move(int number, int amount, String other, {bool incoming = false, bool gift = false}) {
    _balances[number - 1] += incoming ? amount : -amount;
    _payments
        .putIfAbsent(number, () => [])
        .insert(
          0,
          Payment(
            at: DateTime(2026, 12, 26, 15),
            amount: amount,
            incoming: incoming,
            other: other,
            gift: gift,
          ),
        );
  }

  @override
  Future<List<Wallet>> wallets() async => [
    for (var n = 1; n <= _balances.length; n++)
      Wallet(
        number: n,
        address: _walletAddress(n),
        link: '$_payLink${_walletAddress(n)}',
        current: n == _current,
        rewards: n == _collects,
      ),
  ];

  final Map<String, String> _walletNames = {};

  @override
  List<String> walletsIn(String text) => {
    for (final m in RegExp(r'(?<![\w#])kem1\w{37}\b|(?<=/pay#)kem1\w{37}\b').allMatches(text))
      m[0]!,
  }.toList();

  @override
  Future<Map<String, String>> walletNames() async => {..._walletNames};

  @override
  Future<void> nameWallet(String address, String name) async {
    if (name.trim().isEmpty) {
      _walletNames.remove(address);
    } else {
      _walletNames[address] = name.trim();
    }
  }

  @override
  Future<void> createWallet() async {
    if (walletsBroken) throw const CoreException(CoreFailure.other, 'storage');
    _balances.add(0);
    _current = _balances.length;
  }

  @override
  Future<void> chooseWallet(int number) async => _current = number;

  @override
  Future<void> collectRewards(int? number) async => _collects = number;

  @override
  Future<void> useNewChain() async {
    otherChain = false;
    _balances.fillRange(0, _balances.length, 0);
    _payments.clear();
  }

  @override
  Future<Funds> funds() async {
    _needChain();
    return Funds(balance: _balances[_current - 1], payments: [...?_payments[_current]]);
  }

  @override
  Future<void> pay(String to, int amount) async {
    final address = to.trim().replaceFirst(_payLink, '');
    if (!address.startsWith('kem1') ||
        address.length != 41 ||
        address == _walletAddress(_current)) {
      throw const CoreException(CoreFailure.invalidWallet);
    }
    _needChain();
    await paying?.future;
    if (payFailure != null) throw CoreException(payFailure!);
    if (amount > _balances[_current - 1]) throw const CoreException(CoreFailure.notEnough);
    _move(_current, amount, address);
    for (var n = 1; n <= _balances.length; n++) {
      if (_walletAddress(n) == address) _move(n, amount, _walletAddress(_current), incoming: true);
    }
  }

  @override
  Future<void> getTestCoins() async {
    _needChain();
    _move(_current, 100 * coin, 'kem1operator', incoming: true, gift: true);
  }

  @override
  Future<Rewards> rewards() async {
    _needChain();
    return Rewards(
      price: price,
      startPrice: 10 * coin,
      period: const Duration(minutes: 5),
      wanted: wanted,
      nodes: 1,
      earned: earned,
      counted: _collects != null && nodeRunning,
    );
  }

  @override
  Future<void> startChain() async {
    if (failChain) throw const CoreException(CoreFailure.noChain);
    chainRunning = true;
  }

  @override
  Future<void> stopChain() async => chainRunning = false;

  @override
  Future<ChainStatus?> chainStatus() async =>
      chainRunning ? ChainStatus(height: 1234, wanted: wanted, errors: [...chainErrors]) : null;

  @override
  Future<void> clearChainErrors() async => chainErrors = [];

  @override
  Future<void> setWantedNodes(int wanted) async => this.wanted = wanted;

  /// The activity log, the newest first.
  List<ActivityEntry> log = [];

  @override
  Future<List<ActivityEntry>> activity() async => [...log];

  @override
  Future<void> clearActivity() async => log = [];
}

/// [BackupFiles] in memory: what was saved is what opens next.
class FakeBackupFiles implements BackupFiles {
  String? name;
  Uint8List? bytes;

  /// The user closes the dialog, or the device cannot write there.
  bool cancels = false;
  bool fails = false;

  @override
  Future<bool> save(String name, Uint8List bytes) async {
    if (fails) throw Exception('no space');
    if (cancels) return false;
    this.name = name;
    this.bytes = bytes;
    return true;
  }

  @override
  Future<PickedBackup?> open() async => cancels ? null : PickedBackup(name!, bytes!);
}
