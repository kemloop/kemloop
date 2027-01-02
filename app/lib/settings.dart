import 'dart:ui' show Locale;

import 'package:flutter/foundation.dart';
import 'package:material_ui/material_ui.dart' show ThemeMode;
import 'package:shared_preferences/shared_preferences.dart';

/// Text sizes offered in Settings, on top of the phone's own setting.
enum TextSize {
  normal(1.0),
  large(1.3),
  largest(1.6);

  const TextSize(this.scale);
  final double scale;
}

/// Languages of the app. English unless the user chooses another, whatever the
/// device uses.
enum AppLanguage {
  en('English'),
  es('Español');

  const AppLanguage(this.ownName);

  /// Its name in the language itself, so that whoever speaks it finds it.
  final String ownName;

  Locale get locale => Locale(name);
}

/// How the app tells about new messages while it is not on screen.
enum NoticeMode {
  /// It stays running and looks every few minutes.
  instant,

  /// Android runs it now and then, at most every 15 minutes.
  periodic,
  off,
}

/// Where preferences are kept; shared preferences on the phone, a map in tests.
abstract class PreferenceStore {
  String? getString(String key);
  void setString(String key, String value);
}

/// [PreferenceStore] on the phone's shared preferences.
class SharedPreferenceStore implements PreferenceStore {
  SharedPreferenceStore(this._prefs);

  final SharedPreferencesWithCache _prefs;

  @override
  String? getString(String key) => _prefs.getString(key);

  @override
  void setString(String key, String value) => _prefs.setString(key, value);
}

/// [PreferenceStore] in memory.
class MemoryPreferenceStore implements PreferenceStore {
  final Map<String, String> values = {};

  @override
  String? getString(String key) => values[key];

  @override
  void setString(String key, String value) => values[key] = value;
}

/// Mailbox nodes the app connects to unless the user sets others. Empty until
/// the public testnet runs (issue #48); nodes on the local network are found
/// without being listed here.
const defaultNetworkNodes = <String>[];

/// Preferences kept on this phone (not secret).
class AppSettings extends ChangeNotifier {
  AppSettings(this._prefs)
    : _textSize = TextSize.values.firstWhere(
        (t) => t.name == _prefs.getString(_textSizeKey),
        orElse: () => TextSize.normal,
      ),
      _themeMode = ThemeMode.values.firstWhere(
        (m) => m.name == _prefs.getString(_themeModeKey),
        orElse: () => ThemeMode.system,
      ),
      _language = AppLanguage.values.firstWhere(
        (l) => l.name == _prefs.getString(_languageKey),
        orElse: () => AppLanguage.en,
      );

  static const _textSizeKey = 'text_size';
  static const _themeModeKey = 'theme_mode';
  static const _languageKey = 'language';
  static const _nodesKey = 'network_nodes';
  static const _nodeOnKey = 'node_on';
  static const _keepAwakeKey = 'keep_awake';
  static const _chainOnKey = 'test_chain_on';
  static const _noticesKey = 'notices';
  static const _globalKey = 'global_network';

  /// Up to 0.6.1: chatting outside the Wi-Fi, among people who knew each other.
  static const _outsideKey = 'outside';
  static const _findUpdatesKey = 'find_updates';

  final PreferenceStore _prefs;
  TextSize _textSize;
  ThemeMode _themeMode;
  AppLanguage _language;

  TextSize get textSize => _textSize;

  /// Light, dark, or whichever the device uses.
  ThemeMode get themeMode => _themeMode;

  set themeMode(ThemeMode value) {
    if (value == _themeMode) return;
    _themeMode = value;
    _prefs.setString(_themeModeKey, value.name);
    notifyListeners();
  }

  AppLanguage get language => _language;

  set language(AppLanguage value) {
    if (value == _language) return;
    _language = value;
    _prefs.setString(_languageKey, value.name);
    notifyListeners();
  }

  /// Whether this computer's node starts with the app.
  bool get nodeOn => _prefs.getString(_nodeOnKey) == 'true';

  set nodeOn(bool value) => _prefs.setString(_nodeOnKey, '$value');

  /// Whether this computer stays awake while its node is on.
  bool get keepAwake => _prefs.getString(_keepAwakeKey) == 'true';

  set keepAwake(bool value) {
    if (value == keepAwake) return;
    _prefs.setString(_keepAwakeKey, '$value');
    notifyListeners();
  }

  /// Whether this computer's test chain starts with the app.
  bool get chainOn => _prefs.getString(_chainOnKey) == 'true';

  set chainOn(bool value) => _prefs.setString(_chainOnKey, '$value');

  /// Whether to use the global network, whose public bridge sees the IP address.
  /// Null until the user has read about it. Who refused the smaller step of
  /// earlier versions is not asked again.
  bool? get global => switch (_prefs.getString(_globalKey)) {
    'true' => true,
    'false' => false,
    _ => _prefs.getString(_outsideKey) == 'false' ? false : null,
  };

  set global(bool? value) {
    if (value == null || value == global) return;
    _prefs.setString(_globalKey, '$value');
    notifyListeners();
  }

  /// Notifications of new messages. Null until the user has answered.
  NoticeMode? get notices => NoticeMode.values.asNameMap()[_prefs.getString(_noticesKey)];

  set notices(NoticeMode? value) {
    if (value == null || value == notices) return;
    _prefs.setString(_noticesKey, value.name);
    notifyListeners();
  }

  /// Whether the app looks for new versions by itself.
  bool get findUpdates => _prefs.getString(_findUpdatesKey) != 'false';

  set findUpdates(bool value) {
    _prefs.setString(_findUpdatesKey, '$value');
    notifyListeners();
  }

  /// The mailbox nodes to connect through besides the ones
  /// found on the local network (multiaddresses), one per entry.
  List<String> get networkNodes {
    final saved = _prefs.getString(_nodesKey);
    if (saved == null) return defaultNetworkNodes;
    return saved.split('\n').map((n) => n.trim()).where((n) => n.isNotEmpty).toList();
  }

  set networkNodes(List<String> nodes) {
    _prefs.setString(_nodesKey, nodes.map((n) => n.trim()).where((n) => n.isNotEmpty).join('\n'));
    notifyListeners();
  }

  set textSize(TextSize value) {
    if (value == _textSize) return;
    _textSize = value;
    _prefs.setString(_textSizeKey, value.name);
    notifyListeners();
  }
}
