import 'dart:async';
import 'dart:io';

import 'package:flutter/services.dart';
import 'package:flutter/widgets.dart';

import 'core.dart';
import 'l10n/generated/app_localizations.dart';
import 'messenger.dart';
import 'settings.dart';

/// The part of notifications that each system does in its own way (ADR 0019).
abstract class NotificationSystem {
  /// Whether this device can show them.
  bool get available;

  /// Whether the user can choose how often to look with the app closed (phones).
  bool get canChoose;

  /// Called when messages arrived while Flutter was not reading them.
  set onArrived(void Function() callback);

  /// Starts or stops looking for messages with the app closed. It lasts after a
  /// restart of the phone. [open] and [quit] are the menu of the icon on Windows,
  /// and [language] is for what Android shows while Flutter is not running.
  Future<void> configure({
    required NoticeMode mode,
    required List<String> nodes,
    required bool outside,
    required String language,
    required String open,
    required String quit,
  });

  /// Shows that there are [unread] messages, in the words of [text].
  Future<void> show(int unread, String text);

  /// Whether the system shows the notifications of this app, and asking for it.
  Future<bool> allowed();
  Future<bool> ask();
  Future<void> openSettings();

  /// Whether the app may use the network while the phone sleeps, and asking for it.
  Future<bool> unlimited();
  Future<void> askUnlimited();
}

/// No notifications: tests, and systems without a published app.
class NoNotifications implements NotificationSystem {
  const NoNotifications();

  @override
  bool get available => false;
  @override
  bool get canChoose => false;
  @override
  set onArrived(void Function() callback) {}
  @override
  Future<void> configure({
    required NoticeMode mode,
    required List<String> nodes,
    required bool outside,
    required String language,
    required String open,
    required String quit,
  }) async {}
  @override
  Future<void> show(int unread, String text) async {}
  @override
  Future<bool> allowed() async => false;
  @override
  Future<bool> ask() async => false;
  @override
  Future<void> openSettings() async {}
  @override
  Future<bool> unlimited() async => false;
  @override
  Future<void> askUnlimited() async {}
}

/// Android (Notifications.kt) and Windows (flutter_window.cpp).
class DeviceNotifications implements NotificationSystem {
  DeviceNotifications(this._root) {
    if (available) {
      _channel.setMethodCallHandler((call) async {
        if (call.method == 'arrived') _onArrived?.call();
      });
    }
  }

  static const _channel = MethodChannel('kemloop/notifications');

  /// The app's private storage.
  final String _root;
  void Function()? _onArrived;

  @override
  bool get available => Platform.isAndroid || Platform.isWindows;

  @override
  bool get canChoose => Platform.isAndroid;

  @override
  set onArrived(void Function() callback) => _onArrived = callback;

  @override
  Future<void> configure({
    required NoticeMode mode,
    required List<String> nodes,
    required bool outside,
    required String language,
    required String open,
    required String quit,
  }) => _channel.invokeMethod('configure', {
    'mode': mode.name,
    'root': _root,
    'nodes': nodes.join('\n'),
    'outside': outside,
    'language': language,
    'open': open,
    'quit': quit,
  });

  @override
  Future<void> show(int unread, String text) =>
      _channel.invokeMethod('show', {'unread': unread, 'text': text});

  Future<bool> _question(String method) async =>
      Platform.isWindows || await _channel.invokeMethod<bool>(method) == true;

  @override
  Future<bool> allowed() => _question('allowed');

  @override
  Future<bool> ask() => _question('ask');

  @override
  Future<void> openSettings() => _channel.invokeMethod('openSettings');

  @override
  Future<bool> unlimited() => _question('unlimited');

  @override
  Future<void> askUnlimited() async {
    if (Platform.isAndroid) await _channel.invokeMethod('askUnlimited');
  }
}

/// Tells the user about new messages while the app is not on screen.
class NotificationController extends ChangeNotifier with WidgetsBindingObserver {
  NotificationController(this._system, this._core, this._settings, this._messenger, {this.locale});

  final NotificationSystem _system;
  final Core _core;
  final AppSettings _settings;
  final Messenger _messenger;

  /// Fixed language for tests; the one chosen in Settings otherwise.
  final Locale? locale;

  bool get available => _system.available;
  bool get canChoose => _system.canChoose;

  /// Null until the user has answered.
  NoticeMode? get mode => _settings.notices;
  bool get on => mode != null && mode != NoticeMode.off;

  /// The user wants them, but the system does not show them.
  bool _blocked = false;
  bool get blocked => on && _blocked;

  /// The phone may keep the app off the network while it sleeps.
  bool _limited = false;
  bool get limited => mode == NoticeMode.instant && _limited;

  bool _disposed = false;

  Locale get _locale => locale ?? _settings.language.locale;
  AppLocalizations get _l => lookupAppLocalizations(_locale);

  Future<void> start() async {
    if (!available) return;
    WidgetsBinding.instance.addObserver(this);
    _system.onArrived = _messenger.changed;
    _messenger.onArrived = _arrived;
    _settings.addListener(_configure);
    await _configure();
    await _look();
  }

  /// What was last sent to the system.
  (NoticeMode, String, bool, String)? _sent;

  Future<void> _configure() async {
    final now = (
      mode ?? NoticeMode.off,
      _settings.networkNodes.join('\n'),
      _settings.global ?? false,
      _locale.languageCode,
    );
    if (now == _sent) return;
    _sent = now;
    final l = _l;
    try {
      await _system.configure(
        mode: now.$1,
        nodes: _settings.networkNodes,
        outside: now.$3,
        language: now.$4,
        open: l.trayOpen,
        quit: l.trayQuit,
      );
    } on PlatformException {
      _sent = null;
    }
  }

  /// Turns them on or off. It may ask the user for permission.
  Future<void> choose(NoticeMode mode) async {
    if (mode != NoticeMode.off) await _system.ask();
    _settings.notices = mode;
    if (mode == NoticeMode.instant && !await _system.unlimited()) await _system.askUnlimited();
    await _look();
  }

  Future<void> openSettings() => _system.openSettings();
  Future<void> askUnlimited() => _system.askUnlimited();

  /// The user may have changed it in the system's settings.
  Future<void> _look() async {
    if (on) {
      _blocked = !await _system.allowed();
      _limited = !await _system.unlimited();
    }
    if (!_disposed) notifyListeners();
  }

  @override
  void didChangeAppLifecycleState(AppLifecycleState state) {
    if (state == AppLifecycleState.resumed) _look();
  }

  /// Messages arrived. Whoever is looking at the app sees them already.
  Future<void> _arrived() async {
    if (!on || _messenger.visible) return;
    try {
      final chats = await _core.chats();
      final unread = chats.fold(0, (sum, c) => sum + c.unread);
      if (unread > 0) await _system.show(unread, _l.newMessages(unread));
    } on CoreException {
      // The messages are in their chats.
    }
  }

  @override
  void dispose() {
    _disposed = true;
    _settings.removeListener(_configure);
    WidgetsBinding.instance.removeObserver(this);
    super.dispose();
  }
}
