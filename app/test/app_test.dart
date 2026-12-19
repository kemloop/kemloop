import 'package:flutter_test/flutter_test.dart';
import 'package:kemloop/app.dart';
import 'package:kemloop/settings.dart';
import 'package:material_ui/material_ui.dart';
import 'package:qr_flutter/qr_flutter.dart';

import 'fake_core.dart';

Future<FakeCore> start(
  WidgetTester tester, {
  bool withAccount = false,
  Locale locale = const Locale('en'),
  AppSettings? settings,
}) async {
  final core = FakeCore(withAccount: withAccount);
  await tester.pumpWidget(
    KemloopApp(
      core: core,
      settings: settings ?? AppSettings(MemoryPreferenceStore()),
      locale: locale,
    ),
  );
  await tester.pumpAndSettle();
  return core;
}

void main() {
  testWidgets('first start creates the account and shows the chats', (tester) async {
    await start(tester);
    expect(find.text('Welcome to Kemloop'), findsOneWidget);
    await tester.tap(find.text('Create my account'));
    await tester.pumpAndSettle();
    expect(find.text('No contacts yet'), findsOneWidget);
    expect(find.text('Add contact'), findsOneWidget);
  });

  testWidgets('a failed account creation can be retried', (tester) async {
    final core = await start(tester);
    core.failCreate = true;
    await tester.tap(find.text('Create my account'));
    await tester.pumpAndSettle();
    expect(find.text('Something went wrong. Please try again.'), findsOneWidget);
    core.failCreate = false;
    await tester.tap(find.text('Create my account'));
    await tester.pumpAndSettle();
    expect(find.text('No contacts yet'), findsOneWidget);
  });

  testWidgets('adding a contact checks the link and the name', (tester) async {
    await start(tester, withAccount: true);
    await tester.tap(find.text('Add contact'));
    await tester.pumpAndSettle();

    Future<void> save(String link, String name) async {
      await tester.enterText(find.byKey(const Key('contact-link')), link);
      await tester.enterText(find.byKey(const Key('contact-name')), name);
      await tester.tap(find.text('Save'));
      await tester.pumpAndSettle();
    }

    await save('hello', 'Bob');
    expect(find.text('That is not a Kemloop link or code.'), findsOneWidget);
    await save(FakeCore.me.contactLink, 'Me');
    expect(find.text('That is your own code.'), findsOneWidget);
    await save('https://kemloop.com/add#${FakeCore.bob}', ' ');
    expect(find.text('Write a name for this contact.'), findsOneWidget);
    await save('https://kemloop.com/add#${FakeCore.bob}', 'Bob');

    expect(find.text('Bob added'), findsOneWidget);
    expect(find.widgetWithText(ListTile, 'Bob'), findsOneWidget);
  });

  testWidgets('a contact can be renamed and removed', (tester) async {
    await start(tester, withAccount: true);
    await tester.tap(find.text('Add contact'));
    await tester.pumpAndSettle();
    await tester.enterText(find.byKey(const Key('contact-link')), FakeCore.bob);
    await tester.enterText(find.byKey(const Key('contact-name')), 'Bob');
    await tester.tap(find.text('Save'));
    await tester.pumpAndSettle();

    await tester.tap(find.widgetWithText(ListTile, 'Bob'));
    await tester.pumpAndSettle();
    await tester.tap(find.byTooltip('Rename'));
    await tester.pumpAndSettle();
    await tester.enterText(find.byType(TextField), 'Uncle Bob');
    await tester.tap(find.text('Save'));
    await tester.pumpAndSettle();
    expect(find.text('Uncle Bob'), findsOneWidget);

    await tester.tap(find.byTooltip('Remove'));
    await tester.pumpAndSettle();
    expect(find.text('Remove Uncle Bob from your contacts?'), findsOneWidget);
    await tester.tap(find.widgetWithText(FilledButton, 'Remove'));
    await tester.pumpAndSettle();
    expect(find.text('No contacts yet'), findsOneWidget);
  });

  testWidgets('my code shows the QR code, the link and the security code', (tester) async {
    await start(tester, withAccount: true);
    await tester.tap(find.byTooltip('My code'));
    await tester.pumpAndSettle();
    final qr = tester.widget<QrImageView>(find.byKey(const Key('my-qr')));
    expect(find.byKey(const Key('my-qr')), findsOneWidget);
    expect(qr, isNotNull);
    expect(find.text(FakeCore.me.fingerprint), findsOneWidget);
    expect(find.text('Share link'), findsOneWidget);
  });

  testWidgets('the text size setting enlarges text and is remembered', (tester) async {
    final store = MemoryPreferenceStore();
    await start(tester, withAccount: true, settings: AppSettings(store));
    await tester.tap(find.text('Settings'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Largest'));
    await tester.pumpAndSettle();

    final context = tester.element(find.text('This is how messages will look.'));
    expect(MediaQuery.textScalerOf(context).scale(10), closeTo(16, 0.001));
    expect(store.values['text_size'], 'largest');
    expect(AppSettings(store).textSize, TextSize.largest);
  });

  testWidgets('the app speaks Spanish', (tester) async {
    await start(tester, locale: const Locale('es'));
    expect(find.text('Bienvenido a Kemloop'), findsOneWidget);
    await tester.tap(find.text('Crear mi cuenta'));
    await tester.pumpAndSettle();
    expect(find.text('Ajustes'), findsOneWidget);
    expect(find.text('Agregar contacto'), findsOneWidget);
  });
}
