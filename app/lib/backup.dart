import 'dart:typed_data';

import 'package:file_picker/file_picker.dart';
import 'package:flutter/foundation.dart';

/// Where backup files are saved and opened: the device's own dialog, or memory
/// in tests.
abstract class BackupFiles {
  /// Asks where to save [bytes]. False if the user changed their mind.
  Future<bool> save(String name, Uint8List bytes);

  /// Asks for a file. Null if the user changed their mind.
  Future<PickedBackup?> open();
}

/// A file the user chose.
class PickedBackup {
  const PickedBackup(this.name, this.bytes);

  final String name;
  final Uint8List bytes;
}

/// [BackupFiles] with the dialogs of Android and Windows, which also reach the
/// user's cloud storage. They need no permission.
class DeviceBackupFiles implements BackupFiles {
  const DeviceBackupFiles();

  @override
  Future<bool> save(String name, Uint8List bytes) async =>
      await FilePicker.saveFile(fileName: name, bytes: bytes) != null;

  @override
  Future<PickedBackup?> open() async {
    // Any file: Android does not know this extension, and would hide them.
    final file = await FilePicker.pickFile();
    if (file == null) return null;
    // The core refuses what is not a backup; this only avoids reading a film.
    final bytes = (await file.length() ?? 0) > maxBackupSize
        ? Uint8List(0)
        : await file.readAsBytes();
    return PickedBackup(file.name, bytes);
  }
}

/// The longest file that the core opens.
const maxBackupSize = 16 * 1024 * 1024;

/// `kemloop-2027-01-31.kemloop`. It says nothing about whose it is.
String backupName(DateTime now) {
  String two(int n) => '$n'.padLeft(2, '0');
  return 'kemloop-${now.year}-${two(now.month)}-${two(now.day)}.kemloop';
}
