import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:kemloop/app.dart';
import 'package:kemloop/backup.dart';
import 'package:kemloop/core.dart';
import 'package:kemloop/settings.dart';
import 'package:material_ui/material_ui.dart';

import 'fake_core.dart';

const password = 'three words here';

Future<void> start(
  WidgetTester tester,
  FakeCore core,
  FakeBackupFiles files, {
  Locale locale = const Locale('en'),
  AppSettings? settings,
}) async {
  await tester.pumpWidget(
    KemloopApp(
      key: UniqueKey(),
      core: core,
      files: files,
      settings: settings ?? (AppSettings(MemoryPreferenceStore())..global = true),
      locale: locale,
      syncInterval: null,
    ),
  );
  await tester.pumpAndSettle();
}

Future<void> tap(WidgetTester tester, Finder what) async {
  await tester.ensureVisible(what);
  await tester.pumpAndSettle();
  await tester.tap(what);
  await tester.pumpAndSettle();
}

Future<void> openBackup(WidgetTester tester) async {
  await tap(tester, find.byIcon(const IconData(0xe154, fontFamily: 'Lucide')).last);
  await tap(tester, find.byKey(const Key('backup')));
}

Finder field(String key) =>
    find.descendant(of: find.byKey(Key(key)), matching: find.byType(TextField));

/// A phone as tall as a page, so that nothing is off the screen.
void tall(WidgetTester tester) {
  tester.view.physicalSize = const Size(1200, 3600);
  addTearDown(tester.view.reset);
}

void main() {
  test('the name of the file tells the day and nothing about the account', () {
    expect(backupName(DateTime(2027, 1, 5)), 'kemloop-2027-01-05.kemloop');
  });

  testWidgets('an account goes from one phone to another', (tester) async {
    tall(tester);
    final files = FakeBackupFiles();
    final old = FakeCore(withAccount: true);
    await old.addContact('Bob', FakeCore.bob);
    await old.createWallet();
    await start(tester, old, files);
    await openBackup(tester);
    expect(find.textContaining('Messages are not in it'), findsOneWidget);
    expect(find.text('Include my wallet'), findsOneWidget);

    await tester.enterText(field('backup-password'), 'short');
    await tap(tester, find.byKey(const Key('backup-save')));
    expect(find.text('The two passwords are different.'), findsOneWidget);
    await tester.enterText(field('backup-password-again'), 'short');
    await tap(tester, find.byKey(const Key('backup-save')));
    expect(find.textContaining('at least 12 characters'), findsOneWidget);

    for (final f in ['backup-password', 'backup-password-again']) {
      await tester.enterText(field(f), password);
    }
    files.fails = true;
    await tap(tester, find.byKey(const Key('backup-save')));
    expect(find.textContaining('could not be saved there'), findsOneWidget);
    files.fails = false;
    files.cancels = true;
    await tap(tester, find.byKey(const Key('backup-save')));
    expect(old.saved, isNull);
    files.cancels = false;
    await tap(tester, find.byKey(const Key('backup-save')));
    expect(find.textContaining('Backup saved'), findsOneWidget);
    expect(find.text('Last one: Jan 1, 2027'), findsOneWidget);
    expect(files.name, endsWith('.kemloop'));

    // The new phone.
    final settings = AppSettings(MemoryPreferenceStore());
    final core = FakeCore();
    await start(tester, core, files, settings: settings);
    await tap(tester, find.text('I already have an account'));
    files.cancels = true;
    await tap(tester, find.byKey(const Key('restore-pick')));
    expect(
      tester.widget<FilledButton>(find.byKey(const Key('restore'))).onPressed,
      isNull,
      reason: 'there is no file yet',
    );
    files.cancels = false;
    await tap(tester, find.byKey(const Key('restore-pick')));
    expect(find.text(files.name!), findsOneWidget);
    await tester.enterText(field('restore-password'), 'another password');
    await tap(tester, find.byKey(const Key('restore')));
    expect(find.text('The password is not the one of this backup.'), findsOneWidget);
    await tester.enterText(field('restore-password'), password);
    await tap(tester, find.byKey(const Key('restore')));
    expect(find.widgetWithText(ListTile, 'Bob'), findsOneWidget);
    expect(settings.global, isTrue);
    expect((await core.wallets()).length, 1);
  });

  testWidgets('a file that is something else is refused', (tester) async {
    tall(tester);
    final files = FakeBackupFiles()
      ..name = 'photo.jpg'
      ..bytes = Uint8List.fromList([1, 2, 3]);
    await start(tester, FakeCore(), files);
    await tap(tester, find.byKey(const Key('have-account')));
    await tap(tester, find.byKey(const Key('restore-pick')));
    await tap(tester, find.byKey(const Key('restore')));
    expect(find.textContaining('not a Kemloop backup'), findsOneWidget);
    await tester.pageBack();
    await tester.pumpAndSettle();
    expect(find.text('Create my account'), findsOneWidget);
  });

  testWidgets('a suggested password shows and can be copied', (tester) async {
    tall(tester);
    String? copied;
    tester.binding.defaultBinaryMessenger.setMockMethodCallHandler(SystemChannels.platform, (
      call,
    ) async {
      if (call.method == 'Clipboard.setData') copied = (call.arguments as Map)['text'] as String;
      return null;
    });
    await start(tester, FakeCore(withAccount: true), FakeBackupFiles());
    await openBackup(tester);
    await tap(tester, find.byKey(const Key('backup-suggest')));
    expect(tester.widget<TextField>(field('backup-password')).obscureText, isFalse);
    await tap(tester, find.text('Copy'));
    expect(copied, 'abcd-efgh-jkmn-pqrs-tuvw');
  });

  testWidgets('Settings warns when there is no backup or it is old', (tester) async {
    final core = FakeCore(withAccount: true);
    await start(tester, core, FakeBackupFiles());
    await tap(tester, find.text('Settings'));
    expect(find.textContaining('You have no backup'), findsOneWidget);
    core.saved = BackupState(at: DateTime(2027, 1, 1), outdated: true);
    await tap(tester, find.text('Chats').last);
    await tap(tester, find.text('Settings'));
    expect(find.textContaining('lacks your latest contacts'), findsOneWidget);
  });

  testWidgets('the contact is told of a new device', (tester) async {
    final core = FakeCore(withAccount: true);
    await core.addContact('Bob', FakeCore.bob);
    final chat = core.receiveFrom(FakeCore.bob, 'hi');
    await start(tester, core, FakeBackupFiles());
    core.renew(chat, FakeCore.bob);
    await tap(tester, find.widgetWithText(ListTile, 'Bob'));
    expect(find.textContaining('Bob now uses their account on a new device'), findsOneWidget);
  });

  testWidgets('the screens fit a small phone with the largest text', (tester) async {
    tester.view.physicalSize = const Size(320, 640);
    tester.view.devicePixelRatio = 1;
    addTearDown(tester.view.reset);
    for (final locale in const [Locale('en'), Locale('es')]) {
      final settings = AppSettings(MemoryPreferenceStore())
        ..global = true
        ..textSize = TextSize.largest;
      final core = FakeCore(withAccount: true);
      await core.createWallet();
      await core.createWallet();
      await start(tester, core, FakeBackupFiles(), locale: locale, settings: settings);
      await openBackup(tester);
      await tester.drag(find.byType(ListView).last, const Offset(0, -3000));
      await tester.pumpAndSettle();
      await start(tester, FakeCore(), FakeBackupFiles(), locale: locale, settings: settings);
      await tap(tester, find.byKey(const Key('have-account')));
      await tester.drag(find.byType(ListView).last, const Offset(0, -3000));
      await tester.pumpAndSettle();
    }
  });
}
