import 'dart:async';

import 'package:flutter/foundation.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:kemloop/brand_icons.dart';
import 'package:kemloop/app.dart';
import 'package:kemloop/core.dart';
import 'package:kemloop/links.dart';
import 'package:kemloop/screens/scan.dart';
import 'package:kemloop/screens/test_chain_screen.dart';
import 'package:kemloop/settings.dart';
import 'package:kemloop/wallet.dart';
import 'package:material_ui/material_ui.dart';
import 'package:qr_flutter/qr_flutter.dart';

import 'fake_core.dart';

Future<AppSettings> start(
  WidgetTester tester,
  FakeCore core, {
  AppSettings? settings,
  Locale locale = const Locale('en'),
  IncomingLinks? links,
}) async {
  tester.view.physicalSize = const Size(1200, 3600);
  tester.view.devicePixelRatio = 2;
  addTearDown(tester.view.reset);
  settings ??= AppSettings(MemoryPreferenceStore())..global = true;
  await tester.pumpWidget(
    KemloopApp(core: core, settings: settings, locale: locale, links: links, syncInterval: null),
  );
  await tester.pumpAndSettle();
  return settings;
}

Future<void> tap(WidgetTester tester, String key) async {
  await tester.ensureVisible(find.byKey(Key(key)));
  await tester.tap(find.byKey(Key(key)));
  await tester.pumpAndSettle();
}

String text(WidgetTester tester, String key) => tester.widget<Text>(find.byKey(Key(key))).data!;

Future<void> pay(WidgetTester tester, String to, String amount) async {
  await tester.enterText(find.byKey(const Key('pay-to')), to);
  await tester.enterText(find.byKey(const Key('pay-amount')), amount);
  await tap(tester, 'pay-send');
}

void main() {
  test('amounts are read with a comma or a point, unless they are not clear', () {
    expect(parseCoins('2.5', 'en'), 2500000);
    expect(parseCoins('2,5', 'es'), 2500000);
    expect(parseCoins('2.5', 'es'), 2500000);
    expect(parseCoins('0.000001', 'en'), 1);
    expect(parseCoins('1.000', 'en'), coin);
    expect(parseCoins('1.000', 'es'), isNull);
    expect(parseCoins('1,000', 'en'), isNull);
    for (final bad in ['', '0', '-1', '1.', '1.2.3', 'one', '0.0000001']) {
      expect(parseCoins(bad, 'en'), isNull, reason: bad);
    }
    expect(formatCoins(1234500000, 'en'), '1,234.5');
    expect(formatCoins(1, 'en'), '0.000001');
  });

  testWidgets('a wallet is made with one touch, gets coins and pays', (tester) async {
    final core = FakeCore(withAccount: true)..chainAnswers = true;
    await start(tester, core);
    await tester.tap(find.text('Wallet'));
    await tester.pumpAndSettle();
    expect(find.textContaining('they have no value'), findsOneWidget);
    await tap(tester, 'wallet-create');
    expect(text(tester, 'wallet-balance'), '0 TKEM');
    await tap(tester, 'wallet-gift');
    expect(text(tester, 'wallet-balance'), '100 TKEM');
    expect(find.byKey(const Key('wallet-gift')), findsNothing);

    await tap(tester, 'wallet-send');
    await pay(tester, 'hello', '5');
    expect(find.text('That is not the address of another wallet.'), findsOneWidget);
    await pay(tester, FakeCore.shop, 'five');
    expect(find.text('Write an amount, for example 2.5.'), findsOneWidget);
    await pay(tester, FakeCore.shop, '100.5');
    expect(find.text('This wallet does not have enough coins.'), findsOneWidget);
    core.payFailure = CoreFailure.unconfirmed;
    await pay(tester, FakeCore.shop, '1');
    expect(find.textContaining('before sending it again'), findsOneWidget);
    core.payFailure = null;
    await pay(tester, 'https://kemloop.com/pay#${FakeCore.shop}', '2.5');
    expect(find.text('Payment made'), findsOneWidget);
    expect(text(tester, 'wallet-balance'), '97.5 TKEM');
    expect(find.text('To kem1shop0…0000'), findsOneWidget);
    expect(find.text('−2.5 TKEM'), findsOneWidget);
  });

  testWidgets('a wallet that cannot be saved says so', (tester) async {
    await start(tester, FakeCore(withAccount: true)..walletsBroken = true);
    await tester.tap(find.text('Wallet'));
    await tester.pumpAndSettle();
    await tap(tester, 'wallet-create');
    expect(find.textContaining('could not be read or saved on this device'), findsOneWidget);
  });

  testWidgets('changing wallet, and moving coins between them', (tester) async {
    final core = FakeCore(withAccount: true)..chainAnswers = true;
    await core.createWallet();
    await core.getTestCoins();
    await start(tester, core);
    await tester.tap(find.text('Wallet'));
    await tester.pumpAndSettle();
    await tap(tester, 'wallet-change');
    await tap(tester, 'wallet-new');
    expect(find.text('Wallet 2'), findsOneWidget);
    expect(text(tester, 'wallet-balance'), '0 TKEM');

    await tap(tester, 'wallet-change');
    await tap(tester, 'wallet-1');
    expect(text(tester, 'wallet-balance'), '100 TKEM');
    await tap(tester, 'wallet-send');
    expect(find.textContaining('anyone can see that they are related'), findsOneWidget);
    await tester.tap(find.widgetWithText(ActionChip, 'Wallet 2'));
    await tester.enterText(find.byKey(const Key('pay-amount')), '30');
    await tap(tester, 'pay-send');
    expect(find.text('To Wallet 2'), findsOneWidget);

    await tap(tester, 'wallet-receive');
    expect(find.byType(QrImageView), findsOneWidget);
    final address = (await core.wallets()).first.address;
    expect(find.text(address), findsOneWidget);
    String? copied;
    tester.binding.defaultBinaryMessenger.setMockMethodCallHandler(SystemChannels.platform, (
      call,
    ) async {
      if (call.method == 'Clipboard.setData') copied = (call.arguments as Map)['text'] as String;
      return null;
    });
    addTearDown(
      () => tester.binding.defaultBinaryMessenger.setMockMethodCallHandler(
        SystemChannels.platform,
        null,
      ),
    );
    await tap(tester, 'wallet-copy');
    expect(copied, address);
  });

  testWidgets('a wallet in a message is paid with one button', (tester) async {
    final core = FakeCore(withAccount: true)..chainAnswers = true;
    await core.addContact('Bob', FakeCore.bob);
    final chat = core.receiveFrom(FakeCore.bob, 'Pay me here: ${FakeCore.shop}');
    // Accounts are not wallets, and coins sent to one are lost.
    core.receiveFrom(FakeCore.bob, 'This is my account: ${FakeCore.bob}', chat: chat);
    core.receiveFrom(
      FakeCore.bob,
      'https://kemloop.com/add#kem1eve0000000000000000000000000000000000',
      chat: chat,
    );
    await core.sync();
    await core.queueText(FakeCore.bob, chat, 'Mine: kem1mine000000000000000000000000000000000');
    await start(tester, core);
    await tester.tap(find.text('Bob'));
    await tester.pumpAndSettle();
    expect(find.text('Send TKEM'), findsOneWidget);

    // Who has no wallet gets one.
    await tap(tester, 'pay-${FakeCore.shop}');
    expect(await core.wallets(), hasLength(1));
    final field = tester.widget<TextField>(find.byKey(const Key('pay-to')));
    expect(field.controller!.text, FakeCore.shop);
    await core.getTestCoins();
    await tester.enterText(find.byKey(const Key('pay-amount')), '5');
    await tap(tester, 'pay-send');
    expect(find.text('Payment made'), findsOneWidget);
    expect((await core.funds()).payments.first.other, FakeCore.shop);
  });

  testWidgets('coins cannot be sent to a chat account', (tester) async {
    final core = FakeCore(withAccount: true)..chainAnswers = true;
    await core.addContact('Bob', FakeCore.bob);
    await core.createWallet();
    await core.getTestCoins();
    await start(tester, core);
    await tester.tap(find.text('Wallet'));
    await tester.pumpAndSettle();
    await tap(tester, 'wallet-send');
    await pay(tester, FakeCore.bob, '5');
    expect(find.text('That is not the address of another wallet.'), findsOneWidget);
    expect((await core.funds()).balance, 100 * coin);
  });

  testWidgets('a wallet gets a name, only here', (tester) async {
    final core = FakeCore(withAccount: true)..chainAnswers = true;
    await core.createWallet();
    await core.getTestCoins();
    await core.pay(FakeCore.shop, coin);
    await start(tester, core);
    await tester.tap(find.text('Wallet'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('To kem1shop0…0000'));
    await tester.pumpAndSettle();
    await tester.enterText(find.byKey(const Key('wallet-name')), 'Ana');
    await tap(tester, 'wallet-name-save');
    expect(find.text('To Ana'), findsOneWidget);
    expect(find.textContaining('kem1shop0…0000 · '), findsOneWidget);

    await tap(tester, 'wallet-send');
    await tester.tap(find.widgetWithText(ActionChip, 'Ana'));
    await tester.pumpAndSettle();
    final field = tester.widget<TextField>(find.byKey(const Key('pay-to')));
    expect(field.controller!.text, FakeCore.shop);
    expect(field.decoration!.helperText, 'Ana');
    await tester.pageBack();
    await tester.pumpAndSettle();

    await tester.tap(find.text('To Ana'));
    await tester.pumpAndSettle();
    await tester.enterText(find.byKey(const Key('wallet-name')), '');
    await tap(tester, 'wallet-name-save');
    expect(find.text('To kem1shop0…0000'), findsOneWidget);
  });

  testWidgets('the camera reads the code of the wallet to pay', (tester) async {
    tester.binding.defaultBinaryMessenger.setMockMethodCallHandler(
      SystemChannels.platform_views,
      (call) async => switch (call.method) {
        'create' => 1,
        'resize' => {'width': 800.0, 'height': 400.0},
        _ => null,
      },
    );
    addTearDown(
      () => tester.binding.defaultBinaryMessenger.setMockMethodCallHandler(
        SystemChannels.platform_views,
        null,
      ),
    );
    final core = FakeCore(withAccount: true)..chainAnswers = true;
    await core.createWallet();
    await start(tester, core);
    await tester.tap(find.text('Wallet'));
    await tester.pumpAndSettle();
    await tap(tester, 'wallet-send');
    await tester.tap(find.byKey(const Key('pay-scan')));
    await tester.pump();
    await tester.pump(const Duration(seconds: 1));
    final camera = tester.state<ScanScreenState>(find.byType(ScanScreen));
    camera.found(FakeCore.me.contactLink);
    await tester.pump();
    expect(find.text('That code is not of a wallet.'), findsOneWidget);
    camera
      ..found('https://kemloop.com/pay#${FakeCore.shop}')
      ..found('https://kemloop.com/pay#${FakeCore.shop}');
    await tester.pumpAndSettle();
    final field = tester.widget<TextField>(find.byKey(const Key('pay-to')));
    expect(field.controller!.text, FakeCore.shop);
  });

  testWidgets('what is being sent cannot change until there is an answer', (tester) async {
    final core = FakeCore(withAccount: true)
      ..chainAnswers = true
      ..payFailure = CoreFailure.network
      ..paying = Completer();
    await core.createWallet();
    await core.getTestCoins();
    await core.nameWallet(FakeCore.shop, 'Ana');
    await start(tester, core);
    await tester.tap(find.text('Wallet'));
    await tester.pumpAndSettle();
    await tap(tester, 'wallet-send');
    await pay(tester, FakeCore.shop, '5');

    bool open(String key) => tester.widget<TextField>(find.byKey(Key(key))).enabled!;
    Iterable<bool> buttons() => [
      for (final b in tester.widgetList<IconButton>(
        find.descendant(of: find.byKey(const Key('pay-to')), matching: find.byType(IconButton)),
      ))
        b.onPressed != null,
      tester.widget<ActionChip>(find.byType(ActionChip)).onPressed != null,
      tester.widget<FilledButton>(find.byKey(const Key('pay-send'))).onPressed != null,
    ];
    expect(find.text('Sending…'), findsOneWidget);
    expect([open('pay-to'), open('pay-amount')], [false, false]);
    expect(buttons(), everyElement(isFalse));

    core.paying!.complete();
    await tester.pumpAndSettle();
    expect([open('pay-to'), open('pay-amount')], [true, true]);
    expect(buttons(), everyElement(isTrue));
  });

  testWidgets('the address goes to a contact in a chat, when the user sends it', (tester) async {
    final core = FakeCore(withAccount: true)..chainAnswers = true;
    await core.addContact('Bob', FakeCore.bob);
    await core.createWallet();
    final address = (await core.wallets()).first.address;
    await start(tester, core);
    await tester.tap(find.text('Wallet'));
    await tester.pumpAndSettle();
    await tap(tester, 'wallet-receive');
    await tap(tester, 'wallet-share-chat');
    await tap(tester, 'share-${FakeCore.bob}');
    expect(await core.chats(), isEmpty);
    expect(find.widgetWithText(TextField, address), findsOneWidget);
    await tester.tap(find.byIcon(BrandIcons.arrowUp));
    await tester.pumpAndSettle();
    expect((await core.chats()).single.last!.text, address);
    await tester.pageBack();
    await tester.pumpAndSettle();
    expect(find.byKey(const Key('wallet-qr')), findsOneWidget);
  });

  testWidgets('without contacts, sharing in a chat says what to do; the blocked are left out', (
    tester,
  ) async {
    final core = FakeCore(withAccount: true)..chainAnswers = true;
    await core.addContact('Bob', FakeCore.bob);
    await core.block(FakeCore.bob);
    await core.createWallet();
    await start(tester, core);
    await tester.tap(find.text('Wallet'));
    await tester.pumpAndSettle();
    await tap(tester, 'wallet-receive');
    await tap(tester, 'wallet-share-chat');
    expect(find.textContaining('Add a contact in Chats first'), findsOneWidget);
  });

  testWidgets('Send and Receive share the width, also in a narrow window with large text', (
    tester,
  ) async {
    final core = FakeCore(withAccount: true)..chainAnswers = true;
    await core.createWallet();
    final settings = AppSettings(MemoryPreferenceStore())
      ..global = true
      ..textSize = TextSize.largest;
    await start(tester, core, settings: settings, locale: const Locale('es'));
    tester.view.physicalSize = const Size(640, 1600);
    await tester.tap(find.text('Billetera'));
    await tester.pumpAndSettle();
    final send = tester.getRect(find.byKey(const Key('wallet-send')));
    final receive = tester.getRect(find.byKey(const Key('wallet-receive')));
    expect(send.size, receive.size);
    expect(send.top, receive.top);
    expect(receive.right - send.left, tester.getSize(find.byKey(const Key('wallet-gift'))).width);
  });

  testWidgets('two buttons have the same size, side by side only if they fit', (tester) async {
    final core = FakeCore(withAccount: true)..chainAnswers = true;
    await core.createWallet();
    await start(tester, core, locale: const Locale('es'));
    await tester.tap(find.text('Billetera'));
    await tester.pumpAndSettle();
    await tap(tester, 'wallet-receive');
    Rect button(String text) =>
        tester.getRect(find.ancestor(of: find.text(text), matching: find.byType(OutlinedButton)));
    for (final (width, together) in [(1200.0, true), (720.0, false)]) {
      tester.view.physicalSize = Size(width, 2400);
      await tester.pumpAndSettle();
      final (share, copy) = (button('Otras apps'), button('Copiar dirección'));
      expect((share.width, share.top == copy.top), (copy.width, together));
      // In a column a text may take two lines: the font of the tests is wide.
      if (together) expect(share.height, copy.height);
    }
  });

  testWidgets('a computer has no scanner', (tester) async {
    debugDefaultTargetPlatformOverride = TargetPlatform.windows;
    final core = FakeCore(withAccount: true)..chainAnswers = true;
    await core.createWallet();
    await start(tester, core);
    await tester.tap(find.text('Wallet'));
    await tester.pumpAndSettle();
    await tap(tester, 'wallet-send');
    expect(find.byKey(const Key('pay-scan')), findsNothing);
    debugDefaultTargetPlatformOverride = null;
  });

  testWidgets('without a chain, a phone says what is missing', (tester) async {
    final core = FakeCore(withAccount: true);
    await core.createWallet();
    await start(tester, core);
    await tester.tap(find.text('Wallet'));
    await tester.pumpAndSettle();
    expect(find.textContaining('The test chain does not answer'), findsOneWidget);
    expect(find.byKey(const Key('wallet-start-chain')), findsNothing);
  });

  testWidgets('another chain is used only if the user says so', (tester) async {
    final core = FakeCore(withAccount: true)
      ..chainAnswers = true
      ..otherChain = true;
    await core.createWallet();
    await start(tester, core);
    await tester.tap(find.text('Wallet'));
    await tester.pumpAndSettle();
    expect(find.byKey(const Key('wallet-balance')), findsOneWidget);
    await tap(tester, 'wallet-new-chain');
    expect(text(tester, 'wallet-balance'), '0 TKEM');
    expect(find.byKey(const Key('wallet-new-chain')), findsNothing);
  });

  testWidgets('a payment link opens the app ready to pay', (tester) async {
    const channel = MethodChannel('kemloop/links');
    final messenger = tester.binding.defaultBinaryMessenger;
    messenger.setMockMethodCallHandler(
      channel,
      (call) async =>
          call.method == 'initialLink' ? 'https://kemloop.com/pay#${FakeCore.shop}' : null,
    );
    addTearDown(() => messenger.setMockMethodCallHandler(channel, null));
    final core = FakeCore(withAccount: true)..chainAnswers = true;
    await core.createWallet();
    await start(tester, core, links: IncomingLinks(channel));
    final field = tester.widget<TextField>(find.byKey(const Key('pay-to')));
    expect(field.controller!.text, contains(FakeCore.shop));
  });

  testWidgets('the test chain is turned on, remembered, and lists its errors', (tester) async {
    final core = FakeCore(withAccount: true)
      ..canRunNode = true
      ..canKeepChain = true;
    final settings = await start(tester, core);
    await tester.tap(find.text('Wallet'));
    await tester.pumpAndSettle();
    await tap(tester, 'wallet-create');
    await tap(tester, 'wallet-start-chain');
    expect(text(tester, 'wallet-balance'), '0 TKEM');
    expect(settings.chainOn, isTrue);

    core.chainErrors = [
      ChainError(
        at: DateTime(2026, 12, 26, 15, 4, 5),
        source: ChainErrorSource.transaction,
        detail: 'sdk/5: insufficient funds',
        count: 3,
      ),
    ];
    await tester.tap(find.text('My node'));
    await tester.pumpAndSettle();
    await tap(tester, 'chain-open');
    expect(find.text('1,234'), findsOneWidget);
    expect(find.textContaining('only this computer can use the chain'), findsOneWidget);
    expect(find.text('A transaction was not accepted (×3)'), findsOneWidget);
    expect(find.textContaining('insufficient funds'), findsOneWidget);
    expect(
      chainErrorsText((await core.chainStatus())!),
      endsWith('2026-12-26 15:04:05 transaction x3 sdk/5: insufficient funds'),
    );
    await tap(tester, 'chain-more');
    expect(core.wanted, 2);
    expect(text(tester, 'chain-wanted'), '2');
    await tap(tester, 'chain-errors-clear');
    expect(find.text('No errors.'), findsOneWidget);
    await tap(tester, 'chain-off');
    expect(core.chainRunning, isFalse);
    expect(settings.chainOn, isFalse);
  });

  testWidgets('a chain that was on starts with the app; a failure is shown', (tester) async {
    final on = AppSettings(MemoryPreferenceStore())
      ..global = true
      ..chainOn = true;
    final core = FakeCore(withAccount: true)
      ..canRunNode = true
      ..canKeepChain = true;
    await start(tester, core, settings: on);
    expect(core.chainRunning, isTrue);
    await tester.pumpWidget(const SizedBox());
    core
      ..chainRunning = false
      ..failChain = true;
    await start(tester, core, settings: on);
    await tester.tap(find.text('My node'));
    await tester.pumpAndSettle();
    expect(find.text('Did not start'), findsOneWidget);
  });

  testWidgets('the node earns in a wallet, and more when capacity is missing', (tester) async {
    final core = FakeCore(withAccount: true)
      ..canRunNode = true
      ..chainAnswers = true;
    await start(tester, core);
    await tester.tap(find.text('My node'));
    await tester.pumpAndSettle();
    expect(find.text('Collect in my wallet'), findsOneWidget);
    expect(find.byKey(const Key('chain-open')), findsNothing);
    await tap(tester, 'rewards-collect');
    expect(find.text('Received in Wallet 1'), findsOneWidget);
    expect(find.text('Turn on your node to earn.'), findsOneWidget);

    core
      ..price = 10300000
      ..earned = 20 * coin
      ..wanted = 4;
    await tap(tester, 'node-on');
    await tester.tap(find.text('Chats'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('My node'));
    await tester.pumpAndSettle();
    expect(find.text('10.3 TKEM'), findsOneWidget);
    expect(find.text('20 TKEM'), findsOneWidget);
    expect(find.text('1 / 4'), findsOneWidget);
    expect(find.textContaining('went up from 10 TKEM'), findsOneWidget);
    expect(find.textContaining('Your node was counted'), findsOneWidget);
    await tap(tester, 'rewards-stop');
    expect(find.byKey(const Key('rewards-collect')), findsOneWidget);
  });

  testWidgets('phones have no rewards card', (tester) async {
    await start(tester, FakeCore(withAccount: true)..chainAnswers = true);
    await tester.tap(find.text('Network'));
    await tester.pumpAndSettle();
    expect(find.text('Rewards (test)'), findsNothing);
  });

  testWidgets('everything is in Spanish too, at the largest text', (tester) async {
    final core = FakeCore(withAccount: true)
      ..canRunNode = true
      ..canKeepChain = true;
    await core.createWallet();
    final settings = AppSettings(MemoryPreferenceStore())
      ..global = true
      ..chainOn = true
      ..textSize = TextSize.largest;
    await start(tester, core, settings: settings, locale: const Locale('es'));
    await tester.tap(find.text('Billetera'));
    await tester.pumpAndSettle();
    await tap(tester, 'wallet-gift');
    expect(find.textContaining('no tienen valor'), findsOneWidget);
    await tester.tap(find.text('Mi nodo'));
    await tester.pumpAndSettle();
    await tap(tester, 'rewards-collect');
    await tap(tester, 'chain-open');
    expect(find.text('Cadena de prueba'), findsWidgets);
  });
}
