import 'dart:async';

import 'package:flutter/foundation.dart';
import 'package:material_ui/material_ui.dart';
import 'package:path_provider/path_provider.dart';
import 'package:shared_preferences/shared_preferences.dart';

import 'activity.dart';
import 'always_on.dart';
import 'app.dart';
import 'core.dart';
import 'links.dart';
import 'notifications.dart';
import 'settings.dart';
import 'src/rust/api/activity.dart' as rust;
import 'src/rust/frb_generated.dart';
import 'theme.dart';
import 'update.dart';

Future<void> main(List<String> arguments) async {
  WidgetsFlutterBinding.ensureInitialized();
  registerBrandLicenses();
  await RustLib.init();
  // Private storage of the app on Android, or of the user on Windows
  // (%APPDATA%\Kemloop\Kemloop). Android backup is turned off for it
  // (android/app/src/main/res/xml/data_extraction_rules.xml).
  final dir = await getApplicationSupportDirectory();
  unawaited(rust.openActivity(file: '${dir.path}/activity.log'));
  _logErrors();
  final prefs = await SharedPreferencesWithCache.create(
    cacheOptions: const SharedPreferencesWithCacheOptions(),
  );
  runApp(
    KemloopApp(
      core: FfiCore(dir.path),
      settings: AppSettings(SharedPreferenceStore(prefs)),
      links: IncomingLinks(),
      updates: DeviceUpdates(),
      notifications: DeviceNotifications(dir.path),
      computer: WindowsComputer(),
      background: arguments.contains('--background'),
    ),
  );
}

/// Failures nobody handled go to the activity log, so that the user can send it.
void _logErrors() {
  final show = FlutterError.onError;
  FlutterError.onError = (details) {
    show?.call(details);
    unawaited(rust.recordAppError(detail: describeError(details.exception, details.stack)));
  };
  PlatformDispatcher.instance.onError = (error, stack) {
    unawaited(rust.recordAppError(detail: describeError(error, stack)));
    return false;
  };
}
