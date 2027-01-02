import 'package:flutter_test/flutter_test.dart';
import 'package:kemloop/app.dart';
import 'package:kemloop/core.dart';
import 'package:kemloop/settings.dart';
import 'package:kemloop/wallet.dart';
import 'package:material_ui/material_ui.dart';

import 'fake_core.dart';

Future<void> start(
  WidgetTester tester,
  FakeCore core, {
  Locale locale = const Locale('en'),
  TextSize size = TextSize.normal,
}) async {
  await tester.pumpWidget(
    KemloopApp(
      key: UniqueKey(),
      core: core,
      settings: AppSettings(MemoryPreferenceStore())
        ..global = true
        ..networkNodes = ['/ip4/127.0.0.1/udp/1/quic-v1/p2p/x']
        ..textSize = size,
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

/// The gear of the tabs: its word changes with the language.
final settingsTab = find.byIcon(const IconData(0xe154, fontFamily: 'Lucide')).last;
final chatsTab = find.byIcon(const IconData(0xe40d, fontFamily: 'Lucide')).last;

Future<void> openBlocked(WidgetTester tester) async {
  // The notice covers part of the screen for some seconds.
  await tester.pumpAndSettle(const Duration(seconds: 5));
  await tap(tester, settingsTab);
  final row = find.byKey(const Key('blocked'));
  await tester.scrollUntilVisible(row, 100, scrollable: find.byType(Scrollable).last);
  await tap(tester, row);
}

void main() {
  testWidgets('a contact is blocked from their chat, and comes back when unblocked', (
    tester,
  ) async {
    final core = FakeCore(withAccount: true);
    await core.addContact('Bob', FakeCore.bob);
    core.receiveFrom(FakeCore.bob, 'first');
    await start(tester, core);
    await tap(tester, find.widgetWithText(ListTile, 'Bob'));
    await tap(tester, find.byTooltip('Contact details'));

    await tap(tester, find.byKey(const Key('block')));
    expect(find.text('Block Bob?'), findsOneWidget);
    await tap(tester, find.text('Cancel'));
    expect(core.blockedOnes, isEmpty);

    await tap(tester, find.byKey(const Key('block')));
    await tap(tester, find.widgetWithText(FilledButton, 'Block'));
    expect(find.textContaining('Bob is blocked.'), findsOneWidget);
    expect(find.text('No contacts yet'), findsOneWidget, reason: 'the chat closed and left');

    // The notice covers the button for some seconds.
    await tester.pumpAndSettle(const Duration(seconds: 5));
    await tap(tester, find.byKey(const Key('chats-menu')));
    await tap(tester, find.byKey(const Key('add-contact')));
    await tester.enterText(find.byKey(const Key('contact-link')), FakeCore.bob);
    await tester.enterText(find.byKey(const Key('contact-name')), 'Bob');
    await tap(tester, find.text('Save'));
    expect(find.textContaining('You blocked this person.'), findsOneWidget);
    await tester.pageBack();
    await tester.pumpAndSettle();

    await openBlocked(tester);
    expect(find.text('Bob'), findsOneWidget);
    await tap(tester, find.text('Unblock'));
    expect(find.text('You have not blocked anyone.'), findsOneWidget);
    await tester.pageBack();
    await tester.pumpAndSettle();
    await tap(tester, chatsTab);
    expect(find.widgetWithText(ListTile, 'Bob'), findsOneWidget);
    expect(find.text('first'), findsOneWidget);
  });

  testWidgets('a stranger is blocked with a button above their chat', (tester) async {
    final core = FakeCore(withAccount: true);
    core.receiveFrom(FakeCore.bob, 'buy this');
    await start(tester, core);
    await tap(tester, find.text('Not in your contacts'));
    expect(find.text('buy this'), findsOneWidget);
    await tap(tester, find.byKey(const Key('block')));
    await tap(tester, find.widgetWithText(FilledButton, 'Block'));
    expect(find.text('No contacts yet'), findsOneWidget);
  });

  test('coins cannot be sent to the chat account of someone blocked', () async {
    final core = FakeCore(withAccount: true)..chainAnswers = true;
    final wallet = WalletController(core, interval: null);
    await wallet.create();
    await wallet.getTestCoins();
    await core.addContact('Bob', FakeCore.bob);
    await core.block(FakeCore.bob);
    await expectLater(
      wallet.pay(FakeCore.bob, coin),
      throwsA(isA<CoreException>().having((e) => e.failure, 'why', CoreFailure.invalidWallet)),
    );
  });

  testWidgets('everything fits a small phone with the largest text', (tester) async {
    tester.view.physicalSize = const Size(320, 640);
    tester.view.devicePixelRatio = 1;
    addTearDown(tester.view.reset);
    for (final (locale, stranger) in const [
      (Locale('en'), 'Not in your contacts'),
      (Locale('es'), 'No está en tus contactos'),
    ]) {
      final core = FakeCore(withAccount: true);
      core.receiveFrom(FakeCore.bob, 'hi');
      await start(tester, core, locale: locale, size: TextSize.largest);
      await tap(tester, find.text(stranger));
      await tap(tester, find.byKey(const Key('block')));
      await tap(tester, find.byType(FilledButton).last);
      await openBlocked(tester);
      expect(find.byKey(const Key(FakeCore.bob)), findsOneWidget);
    }
  });
}
