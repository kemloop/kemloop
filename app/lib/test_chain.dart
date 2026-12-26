import 'dart:async';

import 'package:flutter/foundation.dart';

import 'core.dart';
import 'settings.dart';

/// This computer's test chain as the app shows it.
enum ChainState { off, starting, on, failed }

/// Turns this computer's test chain on and off, and remembers the choice: once
/// on, it starts with the app. Not on phones, nor on computers whose app came
/// without the chain's program ([available] is false).
class TestChainController extends ChangeNotifier {
  TestChainController(this.core, this.settings);

  final Core core;
  final AppSettings settings;

  late final bool available = core.canKeepChain;

  ChainState _state = ChainState.off;
  ChainState get state => _state;

  /// Null while it is off.
  ChainStatus? _status;
  ChainStatus? get status => _status;

  bool _disposed = false;

  /// Starts the chain if it was on the last time.
  Future<void> start() async {
    if (available && settings.chainOn && _state == ChainState.off) await _run();
  }

  Future<void> turnOn() async {
    if (_state == ChainState.starting || _state == ChainState.on) return;
    await _run();
    if (_state == ChainState.on) settings.chainOn = true;
  }

  Future<void> _run() async {
    _set(ChainState.starting);
    try {
      await core.startChain();
      _status = await core.chainStatus();
      _set(ChainState.on);
    } on CoreException {
      _set(ChainState.failed);
    }
  }

  Future<void> turnOff() async {
    if (_state != ChainState.on) return;
    settings.chainOn = false;
    await stop();
  }

  /// Stops it before the app closes to be updated: its program is updated too.
  Future<void> stop() async {
    if (_state != ChainState.on) return;
    await core.stopChain();
    _status = null;
    _set(ChainState.off);
  }

  /// Reads again what it is doing.
  Future<void> refresh() async {
    if (_state != ChainState.on) return;
    try {
      final s = await core.chainStatus();
      if (_state == ChainState.on && s != null) {
        _status = s;
        _notify();
      }
    } on CoreException {
      // Keep showing the last reading.
    }
  }

  Future<void> clearErrors() async {
    await core.clearChainErrors();
    await refresh();
  }

  /// Says how many nodes the network needs. Returns false if it could not.
  Future<bool> setWanted(int wanted) async {
    try {
      await core.setWantedNodes(wanted);
      return true;
    } on CoreException {
      return false;
    } finally {
      await refresh();
    }
  }

  void _set(ChainState s) {
    _state = s;
    _notify();
  }

  void _notify() {
    if (!_disposed) notifyListeners();
  }

  @override
  void dispose() {
    _disposed = true;
    super.dispose();
  }
}
