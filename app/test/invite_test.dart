import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:kemloop/app.dart';
import 'package:kemloop/settings.dart';
import 'package:material_ui/material_ui.dart';

import 'fake_core.dart';

void main() {
  const share = MethodChannel('dev.fluttercommunity.plus/share');
  late List<String> shared;
  late String answer;
  String? clipboard;

  Future<void> start(WidgetTester tester, {TextSize size = TextSize.normal}) async {
    shared = [];
    answer = 'com.whatsapp';
    clipboard = null;
    final messenger = tester.binding.defaultBinaryMessenger;
    messenger.setMockMethodCallHandler(share, (call) async {
      shared.add((call.arguments as Map)['text'] as String);
      return answer;
    });
    messenger.setMockMethodCallHandler(SystemChannels.platform, (call) async {
      if (call.method == 'Clipboard.setData') clipboard = (call.arguments as Map)['text'] as String;
      return null;
    });
    addTearDown(() {
      messenger.setMockMethodCallHandler(share, null);
      messenger.setMockMethodCallHandler(SystemChannels.platform, null);
    });
    // With a node on, the link of "My code" names it; the invitation must not.
    final core = FakeCore(withAccount: true)..nodeRunning = true;
    await tester.pumpWidget(
      KemloopApp(
        core: core,
        settings: AppSettings(MemoryPreferenceStore())
          ..global = true
          ..textSize = size,
        locale: const Locale('en'),
        syncInterval: null,
      ),
    );
    await tester.pumpAndSettle();
  }

  testWidgets('the menu shares the contact link, without the nodes of the user', (tester) async {
    await start(tester);
    await tester.tap(find.byKey(const Key('chats-menu')));
    await tester.pumpAndSettle();
    await tester.tap(find.byKey(const Key('invite')));
    await tester.pumpAndSettle();
    expect(shared.single, endsWith(' ${FakeCore.me.contactLink}'));
    expect(shared.single, isNot(contains('&n=')));
    expect(clipboard, isNull);
  });

  testWidgets('without an answer from the system, the invitation is copied too', (tester) async {
    await start(tester);
    answer = 'dev.fluttercommunity.plus/share/unavailable';
    await tester.tap(find.byKey(const Key('chats-menu')));
    await tester.pumpAndSettle();
    await tester.tap(find.byKey(const Key('invite')));
    await tester.pumpAndSettle();
    expect(clipboard, shared.single);
    expect(find.textContaining('Invitation copied'), findsOneWidget);
  });

  testWidgets('the empty list and Settings invite too', (tester) async {
    await start(tester);
    await tester.ensureVisible(find.text('Invite friends'));
    await tester.tap(find.text('Invite friends'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Settings'));
    await tester.pumpAndSettle();
    await tester.tap(find.widgetWithText(ListTile, 'Invite friends'));
    await tester.pumpAndSettle();
    expect(shared, hasLength(2));
  });

  testWidgets('the menu fits a narrow phone with the largest text', (tester) async {
    tester.view.physicalSize = const Size(320, 640);
    tester.view.devicePixelRatio = 1;
    addTearDown(tester.view.reset);
    await start(tester, size: TextSize.largest);
    await tester.tap(find.byKey(const Key('chats-menu')));
    await tester.pumpAndSettle();
    expect(tester.takeException(), isNull);
    expect(tester.getRect(find.byKey(const Key('invite'))).left, greaterThan(0));
  });
}
