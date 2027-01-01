import 'dart:async';
import 'dart:io';

import 'package:flutter/foundation.dart';
import 'package:flutter/services.dart';

import 'node.dart';
import 'settings.dart';

/// What the system does to keep a computer's node on (ADR 0024).
abstract class ComputerSystem {
  /// Whether this device can do it.
  bool get available;

  /// Called when the user opens the window of an app that started without it.
  set onShown(void Function() callback);

  /// Whether the app opens when the user signs in, and changing it. Both return
  /// how it is now.
  Future<bool> startsWithWindows();
  Future<bool> setStartsWithWindows(bool on);

  /// Keeps the computer from going to sleep by itself, while it is plugged in.
  Future<void> keepAwake(bool on);
}

/// Phones, tests, and systems without a published app.
class NoComputer implements ComputerSystem {
  const NoComputer();

  @override
  bool get available => false;
  @override
  set onShown(void Function() callback) {}
  @override
  Future<bool> startsWithWindows() async => false;
  @override
  Future<bool> setStartsWithWindows(bool on) async => false;
  @override
  Future<void> keepAwake(bool on) async {}
}

/// Windows (flutter_window.cpp and always_on.cpp).
class WindowsComputer implements ComputerSystem {
  WindowsComputer() {
    if (available) {
      _channel.setMethodCallHandler((call) async {
        if (call.method == 'shown') _onShown?.call();
      });
    }
  }

  static const _channel = MethodChannel('kemloop/computer');

  void Function()? _onShown;

  @override
  bool get available => Platform.isWindows;

  @override
  set onShown(void Function() callback) => _onShown = callback;

  @override
  Future<bool> startsWithWindows() async =>
      await _channel.invokeMethod<bool>('startsWithWindows') == true;

  @override
  Future<bool> setStartsWithWindows(bool on) async =>
      await _channel.invokeMethod<bool>('setStartsWithWindows', on) == true;

  @override
  Future<void> keepAwake(bool on) => _channel.invokeMethod('keepAwake', on);
}

/// The user's choices to keep this computer's node on. Both are off until the
/// user turns them on, because they use power and data.
class AlwaysOnController extends ChangeNotifier {
  AlwaysOnController(this._system, this._settings, this._node, {required this.onShown});

  final ComputerSystem _system;
  final AppSettings _settings;
  final NodeController _node;

  /// Called when the user opens the window of an app that started without it.
  final void Function() onShown;

  bool get available => _system.available && _node.available;

  /// Windows keeps this one, where the user can change it too.
  bool _startsWithWindows = false;
  bool get startsWithWindows => _startsWithWindows;

  bool _disposed = false;

  void start() {
    if (!_system.available) return;
    _system.onShown = onShown;
    _node.addListener(_applyAwake);
    unawaited(look());
  }

  /// Reads the choice again.
  Future<void> look() async {
    if (!_system.available) return;
    _set(await _system.startsWithWindows());
  }

  /// Returns whether Windows allowed it.
  Future<bool> setStartsWithWindows(bool on) async {
    _set(await _system.setStartsWithWindows(on));
    return _startsWithWindows == on;
  }

  bool get keepAwake => _settings.keepAwake;

  /// The computer stays awake only while its node is on.
  set keepAwake(bool on) {
    _settings.keepAwake = on;
    _applyAwake();
    notifyListeners();
  }

  /// What was last asked of the system.
  bool _awake = false;

  void _applyAwake() {
    final awake = _settings.keepAwake && _node.state == NodeState.on;
    if (awake == _awake) return;
    _awake = awake;
    unawaited(_system.keepAwake(awake));
  }

  void _set(bool startsWithWindows) {
    if (_disposed || startsWithWindows == _startsWithWindows) return;
    _startsWithWindows = startsWithWindows;
    notifyListeners();
  }

  @override
  void dispose() {
    _disposed = true;
    _node.removeListener(_applyAwake);
    super.dispose();
  }
}
