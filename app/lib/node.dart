import 'dart:async';

import 'package:flutter/foundation.dart';

import 'core.dart';
import 'settings.dart';

/// This computer's node as the app shows it.
enum NodeState { off, starting, on, failed }

/// Turns this computer's node on and off, and remembers the choice: once on,
/// the node starts with the app. Phones only use nodes ([available] is false).
class NodeController extends ChangeNotifier {
  NodeController(this.core, this.settings) {
    settings.addListener(_settingsChanged);
  }

  final Core core;
  final AppSettings settings;

  bool get available => core.canRunNode;

  NodeState _state = NodeState.off;
  NodeState get state => _state;

  /// What the node is doing; null while it is off.
  NodeStatus? _status;
  NodeStatus? get status => _status;

  /// Whether the computer's firewall lets other devices reach the node.
  bool _firewallOpen = true;
  bool get firewallOpen => _firewallOpen;

  bool _disposed = false;

  /// Whether the running node can be reached from outside this Wi-Fi.
  bool _outside = false;

  /// Starts the node again when the user allows or stops reaching it from outside.
  Future<void> _settingsChanged() async {
    if (_state != NodeState.on || (settings.outside ?? false) == _outside) return;
    try {
      await stop();
    } on CoreException {
      _set(NodeState.failed);
      return;
    }
    await _run(ask: false);
  }

  /// Starts the node if it was on the last time. Never asks the user anything.
  /// Right after an update the old version may still be closing, and it keeps
  /// the node's files until it ends, so a failure is tried again for a while.
  Future<void> start() async {
    if (!available || !settings.nodeOn || _state != NodeState.off) return;
    await _run(ask: false);
    if (_state == NodeState.failed) _startAgain(_startTries);
  }

  static const _startTries = 10;
  static const _startEvery = Duration(seconds: 3);
  Timer? _again;

  void _startAgain(int left) {
    _again = Timer(_startEvery, () async {
      if (_disposed || _state != NodeState.failed) return;
      await _run(ask: false);
      if (_state == NodeState.failed && left > 1 && !_disposed) _startAgain(left - 1);
    });
  }

  /// Turns the node on. Windows may ask the user to let other devices in.
  Future<void> turnOn() async {
    if (_state == NodeState.starting || _state == NodeState.on) return;
    await _run(ask: true);
    if (_state == NodeState.on) settings.nodeOn = true;
  }

  Future<void> _run({required bool ask}) async {
    _set(NodeState.starting);
    try {
      // Before the node listens; otherwise Windows asks a question of its own.
      _firewallOpen = await core.firewallOpen();
      if (!_firewallOpen && ask) _firewallOpen = await core.openFirewall();
      _outside = settings.outside ?? false;
      await core.startNode(outside: _outside);
      _status = await core.nodeStatus();
      _set(NodeState.on);
    } on CoreException {
      _set(NodeState.failed);
      return;
    }
    // The user may have answered while the node was starting.
    await _settingsChanged();
  }

  Future<void> turnOff() async {
    if (_state != NodeState.on) return;
    settings.nodeOn = false;
    try {
      await core.stopNode();
    } on CoreException {
      // It is off either way for this app; nothing the user can do about it.
    }
    _status = null;
    _set(NodeState.off);
  }

  /// Stops the node before the app closes to be updated. It starts again with
  /// the new version, because the choice to have it on is kept.
  Future<void> stop() async {
    if (_state != NodeState.on) return;
    await core.stopNode();
    _status = null;
    _set(NodeState.off);
  }

  /// Asks Windows again to let other devices in.
  Future<void> allowDevices() async {
    _firewallOpen = await core.openFirewall();
    _notify();
  }

  /// Reads again what the node is doing.
  Future<void> refresh() async {
    if (_state != NodeState.on) return;
    try {
      final s = await core.nodeStatus();
      if (_state == NodeState.on && s != null) {
        _status = s;
        _notify();
      }
    } on CoreException {
      // Keep showing the last reading.
    }
  }

  void _set(NodeState s) {
    _state = s;
    _notify();
  }

  void _notify() {
    if (!_disposed) notifyListeners();
  }

  @override
  void dispose() {
    _disposed = true;
    _again?.cancel();
    settings.removeListener(_settingsChanged);
    super.dispose();
  }
}
