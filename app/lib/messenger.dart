import 'dart:async';

import 'package:material_ui/material_ui.dart';

import 'core.dart';
import 'settings.dart';

/// The connection to the network as the app shows it.
enum NetworkStatus { noNodes, connecting, online, offline }

/// Keeps the app connected and its chats up to date: connects at start and
/// when the nodes change in Settings, and reads new messages every
/// [interval] while the app is on screen. Screens listen to it and reload
/// when [revision] changes.
class Messenger extends ChangeNotifier with WidgetsBindingObserver {
  Messenger(this.core, this.settings, {this.interval = const Duration(seconds: 15)}) {
    _nodes = settings.networkNodes;
    settings.addListener(_settingsChanged);
  }

  final Core core;
  final AppSettings settings;

  /// How often to read new messages; null to read only when asked (tests).
  final Duration? interval;

  NetworkStatus _status = NetworkStatus.offline;
  NetworkStatus get status => _status;

  /// Increases whenever chats may have changed.
  int _revision = 0;
  int get revision => _revision;

  Timer? _timer;
  bool _syncing = false;
  bool _started = false;
  late List<String> _nodes;

  /// Connects, reads what arrived, and starts the periodic reads.
  Future<void> start() async {
    if (_started) return;
    _started = true;
    WidgetsBinding.instance.addObserver(this);
    await _connect();
  }

  void _settingsChanged() {
    final nodes = settings.networkNodes;
    if (nodes.join('\n') == _nodes.join('\n')) return;
    _nodes = nodes;
    if (_started) _connect();
  }

  Future<void> _connect() async {
    _timer?.cancel();
    if (_nodes.isEmpty) {
      _set(NetworkStatus.noNodes);
      return;
    }
    _set(NetworkStatus.connecting);
    try {
      await core.connect(_nodes);
      _set(NetworkStatus.online);
      await refresh();
      _schedule();
    } on CoreException {
      _set(NetworkStatus.offline);
    }
  }

  void _schedule() {
    _timer?.cancel();
    final every = interval;
    if (every != null && _status == NetworkStatus.online) {
      _timer = Timer.periodic(every, (_) => refresh());
    }
  }

  void _set(NetworkStatus s) {
    if (s == _status) return;
    _status = s;
    notifyListeners();
  }

  /// Tells listeners that chats changed (for example after sending).
  void changed() {
    _revision++;
    notifyListeners();
  }

  /// Reads new messages now. Returns how many arrived.
  Future<int> refresh() async {
    if (_syncing) return 0;
    if (_status != NetworkStatus.online) {
      if (_status == NetworkStatus.offline && _nodes.isNotEmpty) await _connect();
      return 0;
    }
    _syncing = true;
    try {
      final r = await core.sync();
      if (r.changed.isNotEmpty) changed();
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
    } else if (state == AppLifecycleState.paused) {
      _timer?.cancel();
    }
  }

  @override
  void dispose() {
    _timer?.cancel();
    settings.removeListener(_settingsChanged);
    if (_started) WidgetsBinding.instance.removeObserver(this);
    super.dispose();
  }
}
