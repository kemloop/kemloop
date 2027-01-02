import 'dart:async';

import 'package:material_ui/material_ui.dart';

import 'core.dart';
import 'settings.dart';

/// The connection to the network as the app shows it.
enum NetworkStatus { noNodes, connecting, online, offline }

/// Keeps the app connected and its chats up to date: finds nodes on the local
/// network, connects to them and to those in Settings, and reads new messages
/// (or tries to connect again) every [interval] while the app is on screen, more
/// often with a chat open. It also sends the messages that wait ([deliver]).
/// Screens listen to it and reload when [revision] changes.
class Messenger extends ChangeNotifier with WidgetsBindingObserver {
  Messenger(
    this.core,
    this.settings, {
    this.interval = const Duration(seconds: 15),
    this.background = false,
  }) {
    _nodes = settings.networkNodes;
    _outside = settings.global ?? false;
    settings.addListener(_settingsChanged);
  }

  final Core core;
  final AppSettings settings;

  /// How often to read new messages; null to read only when asked (tests).
  final Duration? interval;

  /// The same while a chat is open, where a slow answer is noticed.
  static const chatInterval = Duration(seconds: 5);

  NetworkStatus _status = NetworkStatus.connecting;
  NetworkStatus get status => _status;

  /// Called when new messages arrived, for notifications.
  void Function()? onArrived;

  /// How many nodes answered when the app connected.
  int _nodeCount = 0;
  int get nodeCount => _nodeCount;

  /// Increases whenever chats may have changed.
  int _revision = 0;
  int get revision => _revision;

  Timer? _timer;
  bool _syncing = false;
  bool _connecting = false;
  bool _connectAgain = false;
  bool _delivering = false;
  bool _deliverAgain = false;
  int _openChats = 0;
  bool _started = false;
  bool _disposed = false;
  late List<String> _nodes;
  late bool _outside;

  /// Connects, reads what arrived, and starts the periodic reads.
  Future<void> start() async {
    if (_started) return;
    _started = true;
    WidgetsBinding.instance.addObserver(this);
    _schedule();
    await reconnect();
  }

  void _settingsChanged() {
    final nodes = settings.networkNodes;
    final outside = settings.global ?? false;
    if (nodes.join('\n') == _nodes.join('\n') && outside == _outside) return;
    _nodes = nodes;
    _outside = outside;
    if (_started) reconnect();
  }

  /// Looks for nodes and connects again, for example after this computer's
  /// node was turned on or off. A [quiet] try shows nothing until it succeeds.
  Future<void> reconnect({bool quiet = false}) async {
    if (_connecting) {
      if (!quiet) _connectAgain = true;
      return;
    }
    _connecting = true;
    try {
      do {
        _connectAgain = false;
        await _connect(quiet: quiet);
      } while (_connectAgain && !_disposed);
    } finally {
      _connecting = false;
    }
    if (_status == NetworkStatus.online) {
      // What could not be sent without a connection goes out now.
      try {
        await core.retryUnsent();
        changed();
      } on CoreException {
        // They stay marked, with their button.
      }
      await refresh();
    }
  }

  Future<void> _connect({required bool quiet}) async {
    if (!quiet) _set(NetworkStatus.connecting);
    try {
      final nodes = {...await core.findNodes(), ..._nodes}.toList();
      if (nodes.isEmpty && !_outside) {
        _set(NetworkStatus.noNodes);
        return;
      }
      _nodeCount = await core.connect(nodes, outside: _outside);
      _set(NetworkStatus.online);
    } on CoreException catch (e) {
      _set(e.failure == CoreFailure.noNetwork ? NetworkStatus.noNodes : NetworkStatus.offline);
    }
  }

  /// A new contact may read their messages on a node of another home.
  Future<void> contactAdded() async {
    if (_started && _outside) await reconnect();
  }

  void _schedule() {
    _timer?.cancel();
    final every = interval == null || _openChats == 0 ? interval : chatInterval;
    if (every != null) _timer = Timer.periodic(every, (_) => refresh());
  }

  /// Whether the app started next to the clock and nobody has opened its window.
  bool background;

  /// Whether the user can see the app, so that an open chat counts as read.
  bool get visible =>
      !background &&
      (WidgetsBinding.instance.lifecycleState ?? AppLifecycleState.resumed) ==
          AppLifecycleState.resumed;

  /// A chat screen opens (or closes).
  void chatOpened() {
    _openChats++;
    _schedule();
  }

  void chatClosed() {
    _openChats--;
    if (!_disposed) _schedule();
  }

  /// Sends the messages and acknowledgements that wait, one after another, and
  /// tells listeners after each message. What fails is tried again by the next
  /// call; the core decides when to give up.
  Future<void> deliver() async {
    if (_delivering) {
      _deliverAgain = true;
      return;
    }
    _delivering = true;
    try {
      do {
        _deliverAgain = false;
        SendStep step;
        do {
          step = await core.sendNext();
          if (step == SendStep.sent || step == SendStep.failed) changed();
        } while (step != SendStep.idle && step != SendStep.waiting && !_disposed);
      } while (_deliverAgain && !_disposed);
    } on CoreException {
      // The core has it in the activity log; the next call tries again.
    } finally {
      _delivering = false;
    }
  }

  void _set(NetworkStatus s) {
    if (s == _status || _disposed) return;
    _status = s;
    notifyListeners();
  }

  /// Tells listeners that chats changed (for example after sending).
  void changed() {
    if (_disposed) return;
    _revision++;
    notifyListeners();
  }

  /// Reads new messages now, and sends what waits. Returns how many arrived.
  Future<int> refresh() async {
    if (_syncing) return 0;
    final arrived = await _read();
    if (!_disposed) unawaited(deliver());
    return arrived;
  }

  Future<int> _read() async {
    if (_status != NetworkStatus.online) {
      if (_status != NetworkStatus.connecting) await reconnect(quiet: true);
      return 0;
    }
    _syncing = true;
    try {
      final r = await core.sync();
      if (r.changed.isNotEmpty) changed();
      if (r.newMessages > 0) onArrived?.call();
      return r.newMessages;
    } on CoreException catch (e) {
      if (e.failure == CoreFailure.network || e.failure == CoreFailure.noNetwork) {
        _set(NetworkStatus.offline);
      }
      return 0;
    } finally {
      _syncing = false;
    }
  }

  @override
  void didChangeAppLifecycleState(AppLifecycleState state) {
    if (state == AppLifecycleState.resumed) {
      refresh();
      _schedule();
      // An open chat is on screen again: what arrived meanwhile is read now.
      changed();
    } else if (state == AppLifecycleState.paused) {
      _timer?.cancel();
    }
  }

  @override
  void dispose() {
    _disposed = true;
    _timer?.cancel();
    settings.removeListener(_settingsChanged);
    if (_started) WidgetsBinding.instance.removeObserver(this);
    super.dispose();
  }
}
