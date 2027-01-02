import 'dart:convert';
import 'dart:io';

import 'package:flutter_test/flutter_test.dart';
import 'package:kemloop/app.dart';
import 'package:kemloop/settings.dart';
import 'package:kemloop/update.dart';
import 'package:material_ui/material_ui.dart';

import 'fake_core.dart';

/// Updates in memory: [next] is the newest version, or null.
class FakeUpdates implements UpdateSource {
  AppUpdate? next = const AppUpdate(
    version: '0.6.0',
    name: 'k',
    size: 10,
    sha256: 'x',
    news: {
      'en': ['Messages with photos.'],
    },
  );
  bool online = true;
  bool mayInstall = true;
  bool goodFile = true;
  int checks = 0;
  bool asked = false;
  String? installed;
  void Function()? fail;

  @override
  Future<bool> get available async => true;

  @override
  Future<AppUpdate?> find() async {
    checks++;
    if (!online) throw const SocketException('offline');
    return next;
  }

  @override
  Future<String> download(AppUpdate update, void Function(double) progress) async {
    progress(0.5);
    if (!goodFile) throw const FileSystemException('not the published file');
    return '/tmp/${update.name}';
  }

  @override
  Future<bool> get allowed async => mayInstall;

  @override
  Future<void> askToAllow() async => asked = true;

  @override
  Future<void> install(String path, void Function() failed) async {
    installed = path;
    fail = failed;
  }
}

void main() {
  Future<AppSettings> start(
    WidgetTester tester,
    FakeUpdates updates, {
    FakeCore? core,
    DateTime Function() now = DateTime.now,
  }) async {
    final settings = AppSettings(MemoryPreferenceStore())..global = true;
    await tester.pumpWidget(
      KemloopApp(
        core: core ?? FakeCore(withAccount: true),
        settings: settings,
        locale: const Locale('en'),
        syncInterval: null,
        updates: updates,
        now: now,
      ),
    );
    await tester.pumpAndSettle();
    return settings;
  }

  test('the version shown is the one that is built', () {
    final pubspec = File('pubspec.yaml').readAsStringSync();
    expect(pubspec, contains('\nversion: $appVersion+'));
  });

  test('each version says what is new, briefly and in every language', () {
    final file = jsonDecode(File('whats_new.json').readAsStringSync()) as Map;
    expect(file.remove('version'), appVersion);
    expect(file.keys, unorderedEquals(['en', 'es']));
    for (final lines in file.values.cast<List>()) {
      expect(lines.length, inInclusiveRange(1, 5));
      expect(lines.cast<String>().every((l) => l.isNotEmpty && l.length <= 80), isTrue);
    }
  });

  test('what is new is read from the signed list, if it is there', () {
    Map<String, List<String>> read(String text) => readNews(utf8.encode(text));
    expect(read('{"news": {"es": ["Hola"]}}'), {
      'es': ['Hola'],
    });
    for (final bad in ['{}', '[]', '{"news": 1}', '{"news": {"es": [1]}}', '{"news": {"es": 1}}']) {
      expect(read(bad), isEmpty, reason: bad);
    }
  });

  testWidgets('the notice is short, and opens to say what is new', (tester) async {
    await start(tester, FakeUpdates());
    expect(find.text('Messages with photos.'), findsNothing);
    await tester.tap(find.byTooltip('More details'));
    await tester.pumpAndSettle();
    expect(find.text('Messages with photos.'), findsOneWidget);
    expect(find.textContaining('closes for a moment'), findsOneWidget);
    await tester.tap(find.text('New version 0.6.0'));
    await tester.pumpAndSettle();
    expect(find.text('Messages with photos.'), findsNothing);
  });

  test('the newest complete release is chosen', () {
    Map<String, Object> release(String tag, {bool draft = false, bool signed = true}) => {
      'tag_name': tag,
      'draft': draft,
      'assets': [
        {'name': 'kemloop.apk'},
        if (signed) ...[
          {'name': 'update.json'},
          {'name': 'update.json.sig'},
        ],
      ],
    };
    expect(
      newestRelease([
        release('app-v0.9.1'),
        release('app-v0.10.0'),
        release('app-v0.11.0', signed: false),
        release('app-v0.12.0', draft: true),
        release('v9.0.0'),
        release('app-v0.2.0'),
      ]),
      'app-v0.10.0',
    );
    expect(newestRelease([release('app-v0.4.0', signed: false)]), isNull);
  });

  testWidgets('a new version is offered above the chats and installed with one tap', (
    tester,
  ) async {
    final updates = FakeUpdates();
    await start(tester, updates);
    expect(find.text('New version 0.6.0'), findsOneWidget);
    await tester.tap(find.text('Update'));
    await tester.pump();
    await tester.pump();
    expect(updates.installed, '/tmp/k');

    // The user said no to Android's question.
    updates.fail!();
    await tester.pumpAndSettle();
    expect(find.textContaining('could not be installed'), findsOneWidget);
    expect(find.text('Update'), findsOneWidget);
  });

  testWidgets('a file that is not the published one is not installed', (tester) async {
    final updates = FakeUpdates()..goodFile = false;
    await start(tester, updates);
    await tester.tap(find.text('Update'));
    await tester.pumpAndSettle();
    expect(updates.installed, isNull);
    expect(find.textContaining('could not be installed'), findsOneWidget);
  });

  testWidgets('Android is asked once for permission', (tester) async {
    final updates = FakeUpdates()..mayInstall = false;
    await start(tester, updates);
    await tester.tap(find.text('Update'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Give permission'));
    await tester.pumpAndSettle();
    expect(updates.asked, isTrue);
    expect(updates.installed, isNull);

    updates.mayInstall = true;
    tester.binding.handleAppLifecycleStateChanged(AppLifecycleState.inactive);
    tester.binding.handleAppLifecycleStateChanged(AppLifecycleState.resumed);
    await tester.pumpAndSettle();
    await tester.tap(find.text('Update'));
    await tester.pump();
    await tester.pump();
    expect(updates.installed, '/tmp/k');
  });

  testWidgets('the node stops for the update and stays chosen', (tester) async {
    final core = FakeCore(withAccount: true)..canRunNode = true;
    final updates = FakeUpdates();
    final settings = await start(tester, updates, core: core);
    await tester.ensureVisible(find.text('Turn on my node'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Turn on my node'));
    await tester.pumpAndSettle();
    expect(core.nodeRunning, isTrue);
    await tester.ensureVisible(find.text('Update'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Update'));
    await tester.pump();
    await tester.pump();
    expect(updates.installed, isNotNull);
    expect(core.nodeRunning, isFalse);
    expect(settings.nodeOn, isTrue);
  });

  testWidgets('Settings looks for a new version and can stop doing it alone', (tester) async {
    final updates = FakeUpdates()..online = false;
    final settings = await start(tester, updates);
    expect(find.textContaining('New version'), findsNothing);
    await tester.tap(find.text('Settings'));
    await tester.pumpAndSettle();
    await tester.scrollUntilVisible(
      find.byKey(const Key('find-updates')),
      200,
      scrollable: find.byType(Scrollable).last,
    );
    expect(find.textContaining('Could not check'), findsOneWidget);

    updates
      ..online = true
      ..next = null;
    await tester.ensureVisible(find.byKey(const Key('find-updates')));
    await tester.pumpAndSettle();
    await tester.tap(find.byKey(const Key('check-updates')));
    await tester.pumpAndSettle();
    expect(find.text('You have the newest version'), findsOneWidget);

    await tester.tap(find.byKey(const Key('find-updates')));
    await tester.pumpAndSettle();
    expect(settings.findUpdates, isFalse);
  });

  testWidgets('an app left open finds a version published later, also in the node tab', (
    tester,
  ) async {
    var time = DateTime(2027);
    final updates = FakeUpdates();
    final later = updates.next;
    updates.next = null;
    await start(tester, updates, now: () => time);
    await tester.tap(find.text('Network'));
    await tester.pumpAndSettle();
    updates.next = later;
    for (var i = 0; i < 3; i++) {
      time = time.add(const Duration(minutes: 15));
      await tester.pump(const Duration(minutes: 15));
    }
    expect(updates.checks, 1);
    time = time.add(const Duration(minutes: 15));
    await tester.pump(const Duration(minutes: 15));
    await tester.pumpAndSettle();
    expect(updates.checks, 2);
    expect(find.text('New version 0.6.0'), findsOneWidget);
  });

  test('it looks again when the user comes back, but not all the time', () async {
    TestWidgetsFlutterBinding.ensureInitialized();
    var time = DateTime(2027);
    final updates = FakeUpdates()..online = false;
    final settings = AppSettings(MemoryPreferenceStore())..global = true;
    final controller = UpdateController(updates, settings, now: () => time);
    addTearDown(controller.dispose);
    Future<void> resume() async {
      controller.didChangeAppLifecycleState(AppLifecycleState.resumed);
      await pumpEventQueue();
    }

    await controller.start();
    updates.online = true;
    await resume();
    expect(updates.checks, 2);
    await resume();
    expect(updates.checks, 2);
    time = time.add(const Duration(minutes: 11));
    settings.findUpdates = false;
    await resume();
    expect(updates.checks, 2);
    settings.findUpdates = true;
    await resume();
    expect(updates.checks, 3);
  });
}
