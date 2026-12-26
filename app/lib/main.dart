import 'package:material_ui/material_ui.dart';
import 'package:path_provider/path_provider.dart';
import 'package:shared_preferences/shared_preferences.dart';

import 'app.dart';
import 'core.dart';
import 'links.dart';
import 'settings.dart';
import 'src/rust/frb_generated.dart';
import 'theme.dart';
import 'update.dart';

Future<void> main() async {
  WidgetsFlutterBinding.ensureInitialized();
  registerBrandLicenses();
  await RustLib.init();
  // Private storage of the app on Android, or of the user on Windows
  // (%APPDATA%\Kemloop\Kemloop). Android backup is turned off for it
  // (android/app/src/main/res/xml/data_extraction_rules.xml).
  final dir = await getApplicationSupportDirectory();
  final prefs = await SharedPreferencesWithCache.create(
    cacheOptions: const SharedPreferencesWithCacheOptions(),
  );
  runApp(
    KemloopApp(
      core: FfiCore('${dir.path}/account', '${dir.path}/node'),
      settings: AppSettings(SharedPreferenceStore(prefs)),
      links: IncomingLinks(),
      updates: DeviceUpdates(),
    ),
  );
}
