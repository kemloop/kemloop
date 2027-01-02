import 'dart:async';
import 'dart:convert';
import 'dart:io';
import 'dart:typed_data' show BytesBuilder;

import 'package:flutter/foundation.dart';
import 'package:flutter/services.dart';
import 'package:flutter/widgets.dart';
import 'package:path_provider/path_provider.dart';

import 'settings.dart';
import 'src/rust/api/update.dart' as rust;

/// This version of the app: the same as `version` in pubspec.yaml (a test checks it).
const appVersion = '0.10.0';

/// A newer version that can be installed on this device.
class AppUpdate {
  const AppUpdate({
    required this.version,
    required this.name,
    required this.size,
    required this.sha256,
    this.news = const {},
  });

  final String version;

  /// The file's name in the release.
  final String name;
  final int size;
  final String sha256;

  /// What the version brings, a few short lines in each language.
  final Map<String, List<String>> news;

  /// The same in [language], or in English if it is not there.
  List<String> newsIn(String language) => news[language] ?? news['en'] ?? const [];
}

/// Finds, downloads and installs new versions of the app (ADR 0013).
abstract class UpdateSource {
  /// Whether the app updates itself on this device. An app store does it otherwise.
  Future<bool> get available;

  /// The newest version, or null if this one is the newest.
  Future<AppUpdate?> find();

  /// Downloads and checks the file; returns its path. [progress] goes from 0 to 1.
  Future<String> download(AppUpdate update, void Function(double) progress);

  /// Whether the system lets the app install the new version, and asking for it.
  Future<bool> get allowed;
  Future<void> askToAllow();

  /// Installs the file at [path]. The app closes if it works; [failed] hears if it does not.
  Future<void> install(String path, void Function() failed);
}

/// No updates: tests, and systems without a published app.
class NoUpdates implements UpdateSource {
  const NoUpdates();

  @override
  Future<bool> get available async => false;
  @override
  Future<AppUpdate?> find() async => null;
  @override
  Future<String> download(AppUpdate update, void Function(double) progress) =>
      throw UnsupportedError('no updates');
  @override
  Future<bool> get allowed async => false;
  @override
  Future<void> askToAllow() async {}
  @override
  Future<void> install(String path, void Function() failed) async {}
}

/// The releases of the repository on GitHub, the same files the website offers.
class DeviceUpdates implements UpdateSource {
  static const _api = 'https://api.github.com/repos/kemloop/kemloop/releases?per_page=30';
  static const _files = 'https://github.com/kemloop/kemloop/releases/download';
  static const _channel = MethodChannel('kemloop/updates');
  static const _timeout = Duration(seconds: 30);

  // No version or device in the name the app gives itself.
  final _http = HttpClient()
    ..userAgent = 'Kemloop'
    ..connectionTimeout = _timeout;

  @override
  Future<bool> get available async {
    if (Platform.isWindows) return kReleaseMode;
    return Platform.isAndroid && await _channel.invokeMethod<bool>('available') == true;
  }

  Future<HttpClientResponse> _get(String url) async {
    final request = await _http.getUrl(Uri.parse(url));
    final response = await request.close().timeout(_timeout);
    if (response.statusCode != HttpStatus.ok) {
      throw HttpException('answer ${response.statusCode}', uri: Uri.parse(url));
    }
    return response;
  }

  /// A small file, whole. An endless answer does not fill the memory.
  Future<Uint8List> _read(String url, int limit) async {
    final bytes = BytesBuilder(copy: false);
    await for (final chunk in (await _get(url)).timeout(_timeout)) {
      bytes.add(chunk);
      if (bytes.length > limit) throw HttpException('too long', uri: Uri.parse(url));
    }
    return bytes.takeBytes();
  }

  @override
  Future<AppUpdate?> find() async {
    final tag = newestRelease(jsonDecode(utf8.decode(await _read(_api, 4 << 20))));
    if (tag == null) return null;
    final manifest = await _read('$_files/$tag/update.json', 1 << 16);
    final file = await rust.readUpdate(
      manifest: manifest,
      signature: await _read('$_files/$tag/update.json.sig', 1 << 16),
      system: Platform.operatingSystem,
      current: appVersion,
    );
    if (file == null) return null;
    return AppUpdate(
      version: file.version,
      name: file.name,
      size: file.size,
      sha256: file.sha256,
      news: readNews(manifest),
    );
  }

  @override
  Future<String> download(AppUpdate update, void Function(double) progress) async {
    final dir = Directory('${(await getTemporaryDirectory()).path}/kemloop-update');
    final path = '${dir.path}/${update.name}';
    if (await rust.updateFileMatches(path: path, sha256: update.sha256)) return path;
    // What is left of earlier downloads.
    if (await dir.exists()) await dir.delete(recursive: true);
    await dir.create(recursive: true);

    final file = await File(path).open(mode: FileMode.write);
    try {
      final response = await _get('$_files/app-v${update.version}/${update.name}');
      var done = 0;
      await for (final chunk in response.timeout(_timeout)) {
        done += chunk.length;
        if (done > update.size) throw const FileSystemException('longer than announced');
        await file.writeFrom(chunk);
        progress(done / update.size);
      }
    } finally {
      await file.close();
    }
    if (!await rust.updateFileMatches(path: path, sha256: update.sha256)) {
      await File(path).delete();
      throw const FileSystemException('not the published file');
    }
    return path;
  }

  @override
  Future<bool> get allowed async =>
      Platform.isWindows || await _channel.invokeMethod<bool>('allowed') == true;

  @override
  Future<void> askToAllow() => _channel.invokeMethod('askToAllow');

  @override
  Future<void> install(String path, void Function() failed) async {
    if (Platform.isWindows) {
      // The installer replaces the app and opens it again (windows/installer.iss).
      await Process.start(path, [
        '/SILENT',
        '/SUPPRESSMSGBOXES',
        '/CURRENTUSER',
        '/RELAUNCH=1',
      ], mode: ProcessStartMode.detached);
      exit(0);
    }
    _channel.setMethodCallHandler((call) async {
      if (call.method == 'failed') failed();
    });
    await _channel.invokeMethod('install', path);
  }
}

/// What is new according to [manifest], an `update.json` whose signature is
/// already checked. Empty if it does not say, or not as expected: a version is
/// offered all the same.
@visibleForTesting
Map<String, List<String>> readNews(List<int> manifest) {
  try {
    final news = (jsonDecode(utf8.decode(manifest)) as Map)['news'] as Map? ?? const {};
    return {
      for (final MapEntry(:key, :value) in news.entries)
        key as String: List<String>.from(value as List),
    };
  } on FormatException {
    return const {};
  } on TypeError {
    return const {};
  }
}

/// The tag of the newest published release of the app with a signed list of
/// files, from GitHub's [releases]. The signature is checked later.
@visibleForTesting
String? newestRelease(Object? releases) {
  String? best;
  var bestVersion = const [0, 0, 0];
  for (final release in releases as List) {
    final tag = release['tag_name'] as String;
    final match = RegExp(r'^app-v(\d{1,6})\.(\d{1,6})\.(\d{1,6})$').firstMatch(tag);
    if (match == null || release['draft'] == true) continue;
    final names = {for (final a in release['assets'] as List) a['name']};
    if (!names.containsAll(const ['update.json', 'update.json.sig'])) continue;
    final version = [for (var i = 1; i <= 3; i++) int.parse(match[i]!)];
    for (var i = 0; i < 3; i++) {
      if (version[i] == bestVersion[i]) continue;
      if (version[i] > bestVersion[i]) (best, bestVersion) = (tag, version);
      break;
    }
  }
  return best;
}

/// What the app shows about new versions.
enum UpdateState {
  /// Nothing known yet.
  unknown,
  checking,
  upToDate,

  /// The last check failed, for example without internet.
  checkFailed,

  /// [UpdateController.update] can be installed.
  found,
  downloading,

  /// Android wants the user to let Kemloop install apps.
  needsPermission,
  installing,
  failed,
}

/// Looks for new versions when the app opens, every hour, and when the user
/// comes back to it, and installs one when the user says so.
class UpdateController extends ChangeNotifier with WidgetsBindingObserver {
  UpdateController(
    this._source,
    this._settings, {
    this.beforeInstall,
    this.afterFailure,
    this.now = DateTime.now,
  });

  /// A computer keeps the app open for days, because its node runs in it.
  /// GitHub answers 60 questions an hour to all the devices behind one address.
  static const _interval = Duration(hours: 1);

  /// The least time between two checks when the user goes in and out of the app.
  static const _pause = Duration(minutes: 10);

  final UpdateSource _source;
  final AppSettings _settings;

  /// Closes what has to be closed before the app is replaced.
  final Future<void> Function()? beforeInstall;

  /// Opens it again if the app was not replaced.
  final Future<void> Function()? afterFailure;
  final DateTime Function() now;

  bool _available = false;
  bool get available => _available;

  UpdateState _state = UpdateState.unknown;
  UpdateState get state => _state;

  AppUpdate? _update;
  AppUpdate? get update => _update;

  int _percent = 0;
  int get percent => _percent;

  DateTime? _checked;
  Timer? _timer;
  bool _disposed = false;

  Future<void> start() async {
    try {
      _available = await _source.available;
    } on Exception {
      return;
    }
    if (!_available || _disposed) return;
    WidgetsBinding.instance.addObserver(this);
    // More often than the interval, so that a check that failed is tried again soon.
    _timer = Timer.periodic(const Duration(minutes: 15), (_) => _checkIfDue(_interval));
    _notify();
    await _checkIfDue(_interval);
  }

  @override
  void didChangeAppLifecycleState(AppLifecycleState state) {
    if (state == AppLifecycleState.resumed) _resumed();
  }

  Future<void> _resumed() async {
    // Back from Android's settings.
    if (_state == UpdateState.needsPermission) {
      if (await _source.allowed && _state == UpdateState.needsPermission) _set(UpdateState.found);
      return;
    }
    await _checkIfDue(_pause);
  }

  Future<void> _checkIfDue(Duration interval) async {
    final last = _checked;
    if (!_settings.findUpdates || (last != null && now().difference(last) < interval)) return;
    await check();
  }

  bool get _busy => const {
    UpdateState.checking,
    UpdateState.downloading,
    UpdateState.needsPermission,
    UpdateState.installing,
  }.contains(_state);

  /// Looks for a new version now.
  Future<void> check() async {
    if (!_available || _busy) return;
    final before = _update;
    // A version already found stays on screen while looking again.
    if (before == null) _set(UpdateState.checking);
    try {
      final found = await _source.find();
      _checked = now();
      if (_busy && _state != UpdateState.checking) return;
      _update = found;
      _set(found == null ? UpdateState.upToDate : UpdateState.found);
    } on Exception {
      if (before == null) _set(UpdateState.checkFailed);
    }
  }

  /// Downloads the new version and installs it; asks for permission if it is missing.
  Future<void> install() async {
    final update = _update;
    if (update == null || _busy) return;
    try {
      if (!await _source.allowed) return _set(UpdateState.needsPermission);
      _percent = 0;
      _set(UpdateState.downloading);
      final path = await _source.download(update, (done) {
        final percent = (done * 100).floor();
        if (percent == _percent) return;
        _percent = percent;
        _notify();
      });
      _set(UpdateState.installing);
      await beforeInstall?.call();
      await _source.install(path, _failed);
    } on Exception {
      _failed();
    }
  }

  void _failed() {
    _set(UpdateState.failed);
    unawaited(afterFailure?.call());
  }

  Future<void> askToAllow() async {
    try {
      await _source.askToAllow();
    } on Exception {
      _set(UpdateState.failed);
    }
  }

  void _set(UpdateState state) {
    _state = state;
    _notify();
  }

  void _notify() {
    if (!_disposed) notifyListeners();
  }

  @override
  void dispose() {
    _disposed = true;
    _timer?.cancel();
    WidgetsBinding.instance.removeObserver(this);
    super.dispose();
  }
}
