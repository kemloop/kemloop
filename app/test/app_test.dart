import 'package:flutter_test/flutter_test.dart';
import 'package:kemloop/app.dart';
import 'package:kemloop/core.dart';
import 'package:kemloop/screens/chat.dart';
import 'package:kemloop/settings.dart';
import 'package:kemloop/theme.dart';
import 'package:material_ui/material_ui.dart';
import 'package:qr_flutter/qr_flutter.dart';

import 'fake_core.dart';

/// The marks of the messages that got as far as [state].
Finder mark(LineState state) =>
    find.byWidgetPredicate((w) => w is LineStateIcon && w.state == state);

Future<FakeCore> start(
  WidgetTester tester, {
  bool withAccount = false,
  Locale? locale = const Locale('en'),
  AppSettings? settings,
  FakeCore? core,
}) async {
  core ??= FakeCore(withAccount: withAccount);
  await tester.pumpWidget(
    KemloopApp(
      core: core,
      settings: settings ?? (AppSettings(MemoryPreferenceStore())..global = true),
      locale: locale,
      syncInterval: null,
    ),
  );
  await tester.pumpAndSettle();
  return core;
}

/// Chooses something in the menu at the top of Chats.
Future<void> chooseInChats(WidgetTester tester, String key) async {
  await tester.tap(find.byKey(const Key('chats-menu')));
  await tester.pumpAndSettle();
  await tester.tap(find.byKey(Key(key)));
}

void main() {
  testWidgets('first start creates the account and shows the chats', (tester) async {
    await start(tester);
    expect(find.text('Welcome to Kemloop'), findsOneWidget);
    expect(find.textContaining('sees your internet address (IP)'), findsOneWidget);
    await tester.ensureVisible(find.text('Create my account'));
    await tester.tap(find.text('Create my account'));
    await tester.pumpAndSettle();
    expect(find.text('No contacts yet'), findsOneWidget);
    expect(find.byKey(const Key('chats-menu')), findsOneWidget);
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
    await chooseInChats(tester, 'add-contact');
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
    await chooseInChats(tester, 'add-contact');
    await tester.pumpAndSettle();
    await tester.enterText(find.byKey(const Key('contact-link')), FakeCore.bob);
    await tester.enterText(find.byKey(const Key('contact-name')), 'Bob');
    await tester.tap(find.text('Save'));
    await tester.pumpAndSettle();

    await tester.tap(find.widgetWithText(ListTile, 'Bob'));
    await tester.pumpAndSettle();
    await tester.tap(find.byTooltip('Contact details'));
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
    await chooseInChats(tester, 'my-code');
    await tester.pumpAndSettle();
    final qr = tester.widget<QrImageView>(find.byKey(const Key('my-qr')));
    expect(find.byKey(const Key('my-qr')), findsOneWidget);
    expect(qr, isNotNull);
    expect(find.text('Share link'), findsOneWidget);
    await tester.scrollUntilVisible(
      find.text(FakeCore.me.fingerprint),
      100,
      scrollable: find.byType(Scrollable).first,
    );
  });

  testWidgets('the text size setting enlarges text and is remembered', (tester) async {
    final store = MemoryPreferenceStore();
    await start(tester, withAccount: true, settings: AppSettings(store));
    await tester.tap(find.text('Settings'));
    await tester.pumpAndSettle();
    await tester.ensureVisible(find.text('Largest'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Largest'));
    await tester.pumpAndSettle();

    await tester.scrollUntilVisible(
      find.text('This is how messages will look.'),
      100,
      scrollable: find.byType(Scrollable).last,
    );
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
    await tester.tap(find.byTooltip('Más opciones'));
    await tester.pumpAndSettle();
    expect(find.text('Agregar contacto'), findsOneWidget);
  });

  AppSettings online() {
    final store = MemoryPreferenceStore()
      ..values['network_nodes'] = '/ip4/127.0.0.1/udp/4100/quic-v1'
      ..values['global_network'] = 'false';
    return AppSettings(store);
  }

  Future<void> addBob(WidgetTester tester, [String address = FakeCore.bob]) async {
    await chooseInChats(tester, 'add-contact');
    await tester.pumpAndSettle();
    await tester.enterText(find.byKey(const Key('contact-link')), address);
    await tester.enterText(find.byKey(const Key('contact-name')), 'Bob');
    await tester.tap(find.text('Save'));
    await tester.pumpAndSettle();
    // Let the "Bob added" message close, so it does not cover the message box.
    await tester.pump(const Duration(seconds: 5));
    await tester.pumpAndSettle();
  }

  testWidgets('when no node answers the chat list says so', (tester) async {
    await start(tester, withAccount: true);
    expect(find.text('No node of the network is answering. Kemloop keeps trying.'), findsOneWidget);
  });

  testWidgets('sending a message to a contact', (tester) async {
    await start(tester, withAccount: true, settings: online());
    expect(find.textContaining('No node of the network'), findsNothing);
    await addBob(tester);
    expect(find.text('No messages yet'), findsOneWidget);
    await tester.tap(find.widgetWithText(ListTile, 'Bob'));
    await tester.pumpAndSettle();
    expect(find.textContaining('Write your first message to Bob'), findsOneWidget);
    await tester.enterText(find.byKey(const Key('message')), 'Hi Bob!');
    await tester.pump();
    await tester.tap(find.byKey(const Key('send')));
    await tester.pumpAndSettle();
    expect(find.text('Hi Bob!'), findsOneWidget);
    expect(mark(LineState.sent), findsOneWidget);
    expect(find.text('Chat started. Messages are end-to-end encrypted.'), findsOneWidget);
    await tester.pageBack();
    await tester.pumpAndSettle();
    expect(find.text('You: Hi Bob!'), findsOneWidget);
  });

  testWidgets('a message from someone new arrives when the list is pulled', (tester) async {
    final core = FakeCore(withAccount: true);
    await start(tester, core: core, settings: online());
    core.receiveFrom(FakeCore.bob, 'Hello from Bob');
    await tester.fling(find.byType(Scrollable).first, const Offset(0, 400), 1000);
    await tester.pumpAndSettle();
    expect(find.text('Not in your contacts'), findsOneWidget);
    expect(find.text('1'), findsOneWidget);
    await tester.tap(find.text('Not in your contacts'));
    await tester.pumpAndSettle();
    expect(find.text('Hello from Bob'), findsOneWidget);
    await tester.pageBack();
    await tester.pumpAndSettle();
    expect(find.text('1'), findsNothing, reason: 'opening the chat marks it read');
  });

  testWidgets('a contact who has not opened Kemloop yet cannot be reached', (tester) async {
    await start(tester, withAccount: true, settings: online());
    const carol = 'kem1carol00000000000000000000000000000000';
    await addBob(tester, carol);
    await tester.tap(find.widgetWithText(ListTile, 'Bob'));
    await tester.pumpAndSettle();
    await tester.enterText(find.byKey(const Key('message')), 'Hi');
    await tester.pump();
    await tester.tap(find.byKey(const Key('send')));
    await tester.pumpAndSettle();
    expect(find.textContaining('cannot receive messages right now'), findsOneWidget);
    expect(find.text('Hi'), findsOneWidget, reason: 'the message stays, to send it later');
    expect(find.text('Try again'), findsOneWidget);
  });

  testWidgets('a message shows at once and its mark tells how far it got', (tester) async {
    final core = FakeCore(withAccount: true);
    await start(tester, core: core, settings: online());
    await addBob(tester);
    await tester.tap(find.widgetWithText(ListTile, 'Bob'));
    await tester.pumpAndSettle();
    Future<void> write(String text) async {
      await tester.enterText(find.byKey(const Key('message')), text);
      await tester.pump();
      await tester.tap(find.byKey(const Key('send')));
      await tester.pumpAndSettle();
    }

    core.online = false;
    await write('one');
    await write('two');
    expect(find.text('one'), findsOneWidget);
    expect(find.text('two'), findsOneWidget, reason: 'nobody waits for the network to write');
    expect(mark(LineState.queued), findsNWidgets(2));
    expect(find.text('Try again'), findsNothing);

    core.givesUp = true;
    await write('three');
    expect(find.text('Not sent'), findsNWidgets(3));
    core.online = true;
    await tester.tap(find.text('Try again').first);
    await tester.pumpAndSettle();
    expect(find.text('Not sent'), findsNothing);
    expect(mark(LineState.sent), findsNWidgets(3));

    // Bob's app acknowledges them.
    final messenger = tester.widget<ChatScreen>(find.byType(ChatScreen)).messenger;
    core.moveTexts('chat0', {LineState.sent}, LineState.delivered);
    messenger.changed();
    await tester.pumpAndSettle();
    expect(mark(LineState.delivered), findsNWidgets(3));
    core.moveTexts('chat0', {LineState.delivered}, LineState.read);
    messenger.changed();
    await tester.pumpAndSettle();
    final icon = tester.widget<Icon>(
      find.descendant(of: mark(LineState.read).first, matching: find.byType(Icon)),
    );
    expect(icon.semanticLabel, 'Read');
    expect(icon.color, BrandColors.light.info);
    await tester.pageBack();
    await tester.pumpAndSettle();
    expect(mark(LineState.read), findsOneWidget, reason: 'the list shows it too');
  });

  testWidgets('messages that nobody confirmed can be sent again', (tester) async {
    final core = FakeCore(withAccount: true);
    await start(tester, core: core, settings: online());
    await addBob(tester);
    await tester.tap(find.widgetWithText(ListTile, 'Bob'));
    await tester.pumpAndSettle();
    for (final text in ['one', 'two']) {
      await tester.enterText(find.byKey(const Key('message')), text);
      await tester.pump();
      await tester.tap(find.byKey(const Key('send')));
      await tester.pumpAndSettle();
    }
    core.moveTexts('chat0', {LineState.sent}, LineState.expired);
    tester.widget<ChatScreen>(find.byType(ChatScreen)).messenger.changed();
    await tester.pumpAndSettle();
    expect(mark(LineState.expired), findsNWidgets(2));
    expect(find.textContaining('has not confirmed'), findsOneWidget, reason: 'told once');
    await tester.tap(find.text('Send again'));
    await tester.pumpAndSettle();
    expect(mark(LineState.sent), findsNWidgets(2));
    expect(find.textContaining('has not confirmed'), findsNothing);
  });

  testWidgets('own messages can be edited and deleted', (tester) async {
    final core = FakeCore(withAccount: true);
    await start(tester, core: core, settings: online());
    await addBob(tester);
    await tester.tap(find.widgetWithText(ListTile, 'Bob'));
    await tester.pumpAndSettle();
    final field = find.byKey(const Key('message'));
    Future<void> send(String text) async {
      await tester.enterText(field, text);
      await tester.pump();
      await tester.tap(find.byKey(const Key('send')));
      await tester.pumpAndSettle();
    }

    Future<void> pick(String message, String action) async {
      await tester.longPress(find.text(message));
      await tester.pumpAndSettle();
      await tester.tap(find.text(action));
      await tester.pumpAndSettle();
    }

    String written() => tester.widget<TextField>(field).controller!.text;

    await send('see you at 5');
    await tester.enterText(field, 'a draft');
    await pick('see you at 5', 'Edit');
    expect(find.text('Editing message'), findsOneWidget);
    expect(written(), 'see you at 5');
    await tester.tap(find.byTooltip('Cancel'));
    await tester.pumpAndSettle();
    expect(written(), 'a draft', reason: 'what was being written comes back');

    await pick('see you at 5', 'Edit');
    await send('see you at 6');
    expect(find.text('see you at 5'), findsNothing);
    expect(find.text('see you at 6'), findsOneWidget);
    expect(find.text('Edited'), findsOneWidget);
    expect(mark(LineState.sent), findsOneWidget);
    expect((find.text('Editing message').evaluate().isEmpty, written()), (true, 'a draft'));

    await pick('see you at 6', 'Delete');
    expect(find.textContaining('Copies they already made cannot be removed'), findsOneWidget);
    await tester.tap(find.text('Cancel'));
    await tester.pumpAndSettle();
    expect(find.text('see you at 6'), findsOneWidget);
    await pick('see you at 6', 'Delete');
    await tester.tap(find.widgetWithText(FilledButton, 'Delete'));
    await tester.pumpAndSettle();
    expect(find.text('see you at 6'), findsNothing);
    expect(find.text('Message deleted'), findsOneWidget);
    expect(find.text('Edited'), findsNothing);

    // Only the text of others can be copied; their changes show too.
    core.receiveFrom(FakeCore.bob, 'helo', chat: 'chat0');
    final messenger = tester.widget<ChatScreen>(find.byType(ChatScreen)).messenger;
    await messenger.refresh();
    await tester.pumpAndSettle();
    await tester.longPress(find.text('helo'));
    await tester.pumpAndSettle();
    expect(find.text('Copy'), findsOneWidget);
    expect(find.text('Edit'), findsNothing);
    await tester.tap(find.text('Copy'));
    await tester.pumpAndSettle();
    core.changeFrom('chat0', 'helo', 'hello');
    messenger.changed();
    await tester.pumpAndSettle();
    expect(find.text('hello'), findsOneWidget);
    expect(find.text('Edited'), findsOneWidget);

    // One that never left just goes away.
    core.online = false;
    await send('oops');
    await pick('oops', 'Delete');
    await tester.tap(find.widgetWithText(FilledButton, 'Delete'));
    await tester.pumpAndSettle();
    expect(find.text('oops'), findsNothing);
    expect(find.text('Message deleted'), findsOneWidget);
  });

  testWidgets('what was not sent goes out when the connection is back', (tester) async {
    final core = FakeCore(withAccount: true)
      ..online = false
      ..givesUp = true;
    await start(tester, core: core, settings: online());
    await addBob(tester);
    await tester.tap(find.widgetWithText(ListTile, 'Bob'));
    await tester.pumpAndSettle();
    await tester.enterText(find.byKey(const Key('message')), 'later');
    await tester.pump();
    await tester.tap(find.byKey(const Key('send')));
    await tester.pumpAndSettle();
    expect(find.text('Not sent'), findsOneWidget);
    core.online = true;
    await tester.widget<ChatScreen>(find.byType(ChatScreen)).messenger.refresh();
    await tester.pumpAndSettle();
    expect(mark(LineState.sent), findsOneWidget);
  });

  testWidgets('network nodes are set in Settings and used to connect', (tester) async {
    final core = FakeCore(withAccount: true);
    final store = MemoryPreferenceStore()..values['global_network'] = 'true';
    await start(tester, core: core, settings: AppSettings(store));
    await tester.tap(find.text('Settings'));
    await tester.pumpAndSettle();
    await tester.scrollUntilVisible(
      find.byKey(const Key('network')),
      100,
      scrollable: find.byType(Scrollable).last,
    );
    await tester.pumpAndSettle();
    expect(find.text('No node of the network is answering. Kemloop keeps trying.'), findsOneWidget);
    await tester.tap(find.byKey(const Key('network')));
    await tester.pumpAndSettle();
    await tester.enterText(
      find.byKey(const Key('network-nodes')),
      ' /ip4/10.0.0.1/udp/1/quic-v1 \n\n',
    );
    await tester.tap(find.text('Save'));
    await tester.pumpAndSettle();
    expect(store.values['network_nodes'], '/ip4/10.0.0.1/udp/1/quic-v1');
    expect(core.connectedTo, ['/ip4/10.0.0.1/udp/1/quic-v1']);
    expect(find.text('Connected through 1 node'), findsOneWidget);
  });

  testWidgets('one button on a computer turns the node on and connects', (tester) async {
    final core = FakeCore(withAccount: true)
      ..canRunNode = true
      ..devices = 1;
    final store = MemoryPreferenceStore()..values['global_network'] = 'true';
    await start(tester, core: core, settings: AppSettings(store));
    expect(find.text('Turn on your node to strengthen the network'), findsOneWidget);
    await tester.tap(find.byKey(const Key('node-offer')));
    await tester.pumpAndSettle();
    expect(find.text('Turn on your node to strengthen the network'), findsNothing);
    expect(core.connectedTo, ['own']);
    expect(store.values['node_on'], 'true');

    await tester.tap(find.text('My node'));
    await tester.pumpAndSettle();
    expect(find.text('On'), findsOneWidget);
    expect(
      find.descendant(of: find.byKey(const Key('node-devices')), matching: find.text('1')),
      findsOneWidget,
    );
    expect(find.text('12.3 kB'), findsOneWidget);

    await tester.scrollUntilVisible(
      find.byKey(const Key('node-off')),
      200,
      scrollable: find.byType(Scrollable).last,
    );
    await tester.tap(find.byKey(const Key('node-off')));
    await tester.pumpAndSettle();
    expect(core.nodeRunning, isFalse);
    await tester.scrollUntilVisible(
      find.text('Off'),
      -200,
      scrollable: find.byType(Scrollable).last,
    );
    expect(store.values['node_on'], 'false');
  });

  testWidgets('a node that was on starts with the app and asks nothing', (tester) async {
    final core = FakeCore(withAccount: true)..canRunNode = true;
    final store = MemoryPreferenceStore()
      ..values['node_on'] = 'true'
      ..values['global_network'] = 'true';
    await start(tester, core: core, settings: AppSettings(store));
    expect(core.nodeRunning, isTrue);
    expect(core.connectedTo, ['own']);
    expect(core.firewall, isFalse, reason: 'Windows is only asked when the user turns it on');
  });

  testWidgets('refusing the Windows permission is explained and can be undone', (tester) async {
    final core = FakeCore(withAccount: true)
      ..canRunNode = true
      ..userAllows = false;
    await start(tester, core: core);
    await tester.tap(find.byKey(const Key('node-offer')));
    await tester.pumpAndSettle();
    await tester.tap(find.text('My node'));
    await tester.pumpAndSettle();
    expect(find.text('Windows is not letting other devices reach your node.'), findsOneWidget);
    core.userAllows = true;
    await tester.tap(find.byKey(const Key('node-firewall')));
    await tester.pumpAndSettle();
    expect(find.textContaining('not letting'), findsNothing);
  });

  testWidgets('a node that cannot start can be tried again', (tester) async {
    final core = FakeCore(withAccount: true)
      ..canRunNode = true
      ..failNode = true;
    await start(tester, core: core);
    await tester.tap(find.byKey(const Key('node-offer')));
    await tester.pumpAndSettle();
    expect(find.textContaining('not open twice'), findsOneWidget);
    core.failNode = false;
    await tester.tap(find.byKey(const Key('node-offer')));
    await tester.pumpAndSettle();
    expect(core.connectedTo, ['own']);
  });

  testWidgets('a node that was on is tried again while the old version closes', (tester) async {
    final core = FakeCore(withAccount: true)
      ..canRunNode = true
      ..failNode = true;
    final store = MemoryPreferenceStore()
      ..values['node_on'] = 'true'
      ..values['global_network'] = 'true';
    await start(tester, core: core, settings: AppSettings(store));
    expect(core.nodeRunning, isFalse);
    await tester.pump(const Duration(seconds: 3));
    expect(core.nodeRunning, isFalse);
    core.failNode = false;
    await tester.pump(const Duration(seconds: 3));
    await tester.pumpAndSettle();
    expect(core.nodeRunning, isTrue);
    expect(core.connectedTo, ['own']);
  });

  testWidgets('a phone finds the node on the Wi-Fi without typing anything', (tester) async {
    final core = FakeCore(withAccount: true);
    await start(tester, core: core);
    expect(find.byKey(const Key('node-offer')), findsNothing);
    await tester.tap(find.text('See'));
    await tester.pumpAndSettle();
    expect(find.text('No node found'), findsOneWidget);
    core.found = ['laptop'];
    await tester.tap(find.byKey(const Key('node-search')));
    await tester.pumpAndSettle();
    expect(find.text('Connected through 1 node'), findsWidgets);
    expect(core.connectedTo, ['laptop']);
  });

  testWidgets('a new account goes straight to the global network', (tester) async {
    final core = FakeCore()..outsideNodes.addAll(['far', 'farther']);
    final store = MemoryPreferenceStore();
    await start(tester, core: core, settings: AppSettings(store));
    expect(core.connectedTo, isNull, reason: 'nothing before the notice is read');
    await tester.ensureVisible(find.text('Create my account'));
    await tester.tap(find.text('Create my account'));
    await tester.pumpAndSettle();
    expect(store.values['global_network'], 'true');
    expect(core.connectedTo, ['far', 'farther']);
    expect(find.byKey(const Key('global-connect')), findsNothing);
  });

  testWidgets('an account from an earlier version reads the notice first', (tester) async {
    final core = FakeCore(withAccount: true)
      ..canRunNode = true
      ..outsideNodes.add('far');
    // Saying yes to the earlier, smaller step is not enough.
    final store = MemoryPreferenceStore()
      ..values['outside'] = 'true'
      ..values['node_on'] = 'true';
    await start(tester, core: core, settings: AppSettings(store));
    expect(core.connectedOutside || core.nodeOutside, isFalse);
    expect(find.textContaining('sees your internet address (IP)'), findsOneWidget);
    expect(find.textContaining('which account writes to which'), findsOneWidget);
    expect(find.textContaining('carry messages for other people'), findsNothing);
    await tester.ensureVisible(find.byKey(const Key('global-connect')));
    await tester.tap(find.byKey(const Key('global-connect')));
    await tester.pumpAndSettle();
    expect(find.byKey(const Key('global-connect')), findsNothing);
    expect(core.connectedOutside && core.nodeOutside, isTrue);
    expect(core.connectedTo, contains('far'));
  });

  testWidgets('refusing keeps everything on the own network', (tester) async {
    final core = FakeCore(withAccount: true)..found = ['laptop'];
    final store = MemoryPreferenceStore();
    await start(tester, core: core, settings: AppSettings(store));
    await tester.ensureVisible(find.byKey(const Key('global-not-now')));
    await tester.tap(find.byKey(const Key('global-not-now')));
    await tester.pumpAndSettle();
    expect(find.byKey(const Key('global-connect')), findsNothing);
    expect(store.values['global_network'], 'false');
    expect(core.connectedOutside, isFalse);
    await chooseInChats(tester, 'my-code');
    await tester.pumpAndSettle();
    expect(find.byKey(const Key('code-local')), findsOneWidget);

    // Who refused the earlier step is not asked again.
    final before = MemoryPreferenceStore()..values['outside'] = 'false';
    expect(AppSettings(before).global, isFalse);
  });

  testWidgets('the network tab counts the nodes and offers no Wi-Fi switch', (tester) async {
    final core = FakeCore(withAccount: true)..outsideNodes.add('far');
    await start(tester, core: core);
    await tester.tap(find.text('Network'));
    await tester.pumpAndSettle();
    expect(find.text('1 node on now'), findsOneWidget);
    expect(find.textContaining('With only one node'), findsOneWidget);
    expect(find.byType(Switch), findsNothing);
    core.others = const [NetworkNode(name: 'A'), NetworkNode(name: 'B')];
    await tester.tap(find.text('Chats'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Network'));
    await tester.pumpAndSettle();
    expect(find.text('3 nodes on now'), findsOneWidget);
    expect(find.text('Other nodes'), findsOneWidget);
    expect(find.textContaining('With only one node'), findsNothing);
  });

  testWidgets('the appearance follows the device until one is chosen', (tester) async {
    addTearDown(tester.platformDispatcher.clearPlatformBrightnessTestValue);
    tester.platformDispatcher.platformBrightnessTestValue = Brightness.dark;
    final store = MemoryPreferenceStore();
    await start(tester, withAccount: true, settings: AppSettings(store));
    Brightness shown() => Theme.of(tester.element(find.byType(Scaffold).first)).brightness;
    expect(shown(), Brightness.dark);
    tester.platformDispatcher.platformBrightnessTestValue = Brightness.light;
    await tester.pumpAndSettle();
    expect(shown(), Brightness.light);

    await tester.tap(find.text('Settings'));
    await tester.pumpAndSettle();
    await tester.scrollUntilVisible(
      find.text('Dark'),
      100,
      scrollable: find.byType(Scrollable).last,
    );
    await tester.pumpAndSettle();
    await tester.tap(find.text('Dark'));
    await tester.pumpAndSettle();
    expect(shown(), Brightness.dark);
    expect(store.values['theme_mode'], 'dark');
    expect(AppSettings(store).themeMode, ThemeMode.dark);
  });

  testWidgets('English unless the user chooses Spanish, whatever the device uses', (tester) async {
    addTearDown(tester.platformDispatcher.clearLocalesTestValue);
    tester.platformDispatcher.localesTestValue = const [Locale('es', 'VE')];
    final store = MemoryPreferenceStore();
    await start(tester, withAccount: true, settings: AppSettings(store), locale: null);
    await tester.tap(find.text('Settings'));
    await tester.pumpAndSettle();
    await tester.scrollUntilVisible(
      find.text('Español'),
      100,
      scrollable: find.byType(Scrollable).last,
    );
    await tester.pumpAndSettle();
    expect(find.text('Text size'), findsOneWidget);
    await tester.tap(find.text('Español'));
    await tester.pumpAndSettle();
    expect(find.text('Tamaño del texto'), findsOneWidget);
    expect(find.text('Ajustes'), findsWidgets);
    expect(AppSettings(store).language, AppLanguage.es);

    await tester.tap(find.text('English'));
    await tester.pumpAndSettle();
    expect(find.text('Text size'), findsOneWidget);
    expect(AppSettings(store).language, AppLanguage.en);
  });
}
