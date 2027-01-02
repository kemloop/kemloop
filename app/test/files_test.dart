import 'dart:io';

import 'package:file_picker/file_picker.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:kemloop/app.dart';
import 'package:kemloop/core.dart';
import 'package:kemloop/photo.dart';
import 'package:kemloop/screens/chat_file.dart';
import 'package:kemloop/settings.dart';
import 'package:material_ui/material_ui.dart';

import 'fake_core.dart';

/// 60 × 40, red and blue, to be turned to the right. Its Exif data has a place
/// and the maker of the camera.
final withLocation = File('test/data/photo-with-location.jpg');

base class Picked extends PlatformFile {
  Picked(this.name, this.bytes);

  @override
  final String name;
  final Uint8List bytes;

  @override
  Uri get uri => Uri.file('/$name');
  @override
  Never get xFile => throw UnimplementedError();
  @override
  int? lengthSync() => bytes.length;
  @override
  Future<int?> length() async => bytes.length;
  @override
  Future<Uint8List> readAsBytes() async => bytes;
  @override
  Stream<Uint8List> readAsByteStream() => Stream.value(bytes);
}

/// The dialogs of the device.
class Dialogs extends FilePickerPlatform {
  Picked? next;
  FileType? asked;
  int cleared = 0;
  (String, Uint8List)? saved;

  @override
  Future<PlatformFile?> pickFile({
    String? dialogTitle,
    String? initialDirectory,
    FileType type = FileType.any,
    List<String>? allowedExtensions,
    Function(FilePickerStatus)? onFileLoading,
    int compressionQuality = 0,
    AndroidOptions androidOptions = const AndroidOptions(),
    DarwinOptions darwinOptions = const DarwinOptions(),
    WindowsOptions windowsOptions = const WindowsOptions(),
    LinuxOptions linuxOptions = const LinuxOptions(),
    WebOptions webOptions = const WebOptions(),
  }) async {
    asked = type;
    return next;
  }

  @override
  Future<void> clearTemporaryFiles() async => cleared++;

  @override
  Future<Uri?> saveFile({
    required String fileName,
    required Uint8List bytes,
    required String mimeType,
    String? dialogTitle,
    String? initialDirectory,
    List<String>? allowedExtensions,
    Function(FilePickerStatus)? onFileSaving,
    DarwinOptions darwinOptions = const DarwinOptions(),
    WindowsOptions windowsOptions = const WindowsOptions(),
    LinuxOptions linuxOptions = const LinuxOptions(),
    WebOptions webOptions = const WebOptions(),
  }) async {
    saved = (fileName, bytes);
    return Uri.file('/saved');
  }
}

/// Lets images be decoded, which happens outside the test's clock.
Future<void> settle(WidgetTester tester) async {
  for (var i = 0; i < 5; i++) {
    await tester.runAsync(() => Future<void>.delayed(const Duration(milliseconds: 20)));
    await tester.pumpAndSettle();
  }
}

Future<(FakeCore, Dialogs)> openChat(WidgetTester tester, {bool stranger = false}) async {
  final dialogs = FilePickerPlatform.instance = Dialogs();
  final core = FakeCore(withAccount: true)..photoPath = withLocation.path;
  if (stranger) {
    final file = ChatFile(kind: ChatFileKind.photo, path: withLocation.path, width: 40, height: 60);
    core.receiveFrom(FakeCore.bob, '', file: file);
  } else {
    await core.addContact('Bob', FakeCore.bob);
  }
  final store = MemoryPreferenceStore()
    ..values['network_nodes'] = '/ip4/127.0.0.1/udp/4100/quic-v1'
    ..values['global_network'] = 'false';
  await tester.pumpWidget(
    KemloopApp(
      core: core,
      settings: AppSettings(store),
      locale: const Locale('en'),
      syncInterval: null,
    ),
  );
  await tester.pumpAndSettle();
  if (stranger) {
    await tester.fling(find.byType(Scrollable).first, const Offset(0, 400), 1000);
    await tester.pumpAndSettle();
    await tester.tap(find.text('Not in your contacts'));
  } else {
    await tester.tap(find.text('Bob'));
  }
  await tester.pumpAndSettle();
  return (core, dialogs);
}

Future<void> attach(WidgetTester tester, String what) async {
  await tester.tap(find.byKey(const Key('attach')));
  await tester.pumpAndSettle();
  await tester.tap(find.text(what));
  await settle(tester);
}

void main() {
  testWidgets('a photo is sent as pixels, without its location', (tester) async {
    final (core, dialogs) = await openChat(tester);
    final original = withLocation.readAsBytesSync();
    expect(String.fromCharCodes(original), contains('Exif'));
    dialogs.next = Picked('IMG_1.jpg', original);

    await attach(tester, 'Photo');
    expect(dialogs.asked, FileType.image);
    expect(dialogs.cleared, 1, reason: 'the copy with the location is deleted');
    expect(find.text('Sent without its location or other data.'), findsOneWidget);
    expect(core.photos, isEmpty, reason: 'nothing is sent before the user says so');
    await tester.tap(find.byKey(const Key('send-file')));
    await settle(tester);

    final photo = core.photos.single;
    expect((photo.width, photo.height), (40, 60), reason: 'turned as the camera says');
    expect(photo.pixels.length, 40 * 60 * 4);
    final (top, bottom) = (photo.pixels.sublist(0, 4), photo.pixels.sublist(40 * 59 * 4));
    expect(top[0] > 200 && top[2] < 60 && bottom[0] < 60 && bottom[2] > 200, isTrue);
    expect(top[3], 255);
    expect(find.byKey(const Key('photo')), findsOneWidget);

    // It opens in full, and can be saved.
    await tester.tap(find.byKey(const Key('photo')));
    await tester.pumpAndSettle();
    await tester.tap(find.byKey(const Key('save-photo')));
    await settle(tester);
    expect(dialogs.saved!.$1, 'kemloop-2026-12-19.jpg');
    expect(find.text('Saved'), findsOneWidget);
  });

  testWidgets('a photo chosen as a file is still sent as a photo', (tester) async {
    final (core, dialogs) = await openChat(tester);
    dialogs.next = Picked('holiday.pdf', withLocation.readAsBytesSync());
    await attach(tester, 'File');
    await tester.tap(find.byKey(const Key('send-file')));
    await settle(tester);
    expect(core.photos, hasLength(1));
  });

  testWidgets('a photo that cannot be opened is not sent as it is', (tester) async {
    final (core, dialogs) = await openChat(tester);
    dialogs.next = Picked('a.jpg', Uint8List.fromList([0xff, 0xd8, 0xff, 0xe1, 1, 2, 3]));
    await attach(tester, 'File');
    expect(find.text('This photo cannot be opened here.'), findsOneWidget);
    expect(find.byKey(const Key('send-file')), findsNothing);
    expect(await core.chats(), isEmpty);
  });

  testWidgets('a file shows its name and size', (tester) async {
    final (core, dialogs) = await openChat(tester);
    dialogs.next = Picked('plan.pdf', Uint8List(2 * 1024 * 1024));
    await attach(tester, 'File');
    await tester.tap(find.byKey(const Key('send-file')));
    await settle(tester);
    expect(find.text('plan.pdf'), findsOneWidget);
    expect(find.text('2.0 MB'), findsOneWidget);

    // Its menu only deletes: there is no text to copy or edit.
    await tester.longPress(find.text('plan.pdf'));
    await tester.pumpAndSettle();
    expect(find.text('Delete'), findsOneWidget);
    expect(find.text('Copy'), findsNothing);
    expect(find.text('Edit'), findsNothing);
    await tester.tapAt(const Offset(10, 10));
    await tester.pumpAndSettle();
    await tester.pageBack();
    await tester.pumpAndSettle();
    expect(find.text('You: plan.pdf'), findsOneWidget);

    await tester.tap(find.text('Bob'));
    await tester.pumpAndSettle();
    dialogs.next = Picked('film.bin', Uint8List(maxFileSize + 1));
    await attach(tester, 'File');
    expect(find.text('Files can be up to 10 MB.'), findsOneWidget);
    expect(await core.chats(), hasLength(1));
  });

  testWidgets('a video tells that it can carry its location', (tester) async {
    final (_, dialogs) = await openChat(tester);
    final video = Uint8List.fromList([0, 0, 0, 24, ...'ftypmp42'.codeUnits, 0, 0]);
    dialogs.next = Picked('a.mp4', video);
    await attach(tester, 'File');
    expect(find.textContaining('A video can carry the location'), findsOneWidget);
  });

  testWidgets('a photo of a stranger is not opened until asked', (tester) async {
    await openChat(tester, stranger: true);
    expect(find.byType(ChatFileView), findsOneWidget);
    expect(find.byType(Image), findsNothing);
    await tester.tap(find.byKey(const Key('show-photo')));
    await settle(tester);
    expect(find.byKey(const Key('photo')), findsOneWidget);
  });

  testWidgets('computers ask with one dialog', (tester) async {
    final (_, dialogs) = await openChat(tester);
    await tester.tap(find.byKey(const Key('attach')));
    await settle(tester);
    expect(dialogs.asked, FileType.any);
    expect(dialogs.cleared, 0);
  }, variant: TargetPlatformVariant.only(TargetPlatform.windows));

  test('what a file is does not depend on its name', () {
    FileLooks of(String start) => looksLike(Uint8List.fromList(start.codeUnits));
    expect(of('\u00ff\u00d8\u00ff\u00e0'), FileLooks.photo);
    expect(of('\x00\x00\x00\x18ftypheic'), FileLooks.photo);
    expect(of('\x00\x00\x00\x18ftypisom'), FileLooks.video);
    expect(of('\x1a\u0045\u00df\u00a3'), FileLooks.video);
    expect(of('RIFF\x01\x01\x01\x01WEBP'), FileLooks.photo);
    expect(of('%PDF-1.7'), FileLooks.other);
    expect(of(''), FileLooks.other);
  });
}
