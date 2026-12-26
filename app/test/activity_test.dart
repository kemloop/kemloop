import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:kemloop/activity.dart';
import 'package:kemloop/app.dart';
import 'package:kemloop/core.dart';
import 'package:kemloop/screens/activity_screen.dart';
import 'package:kemloop/settings.dart';
import 'package:material_ui/material_ui.dart';

import 'fake_core.dart';

final _at = DateTime(2026, 12, 26, 6, 8, 12);

FakeCore _core() => FakeCore(withAccount: true)
  ..log = [
    ActivityEntry(
      at: _at,
      kind: ActivityKind.connectionFailed,
      detail: 'Network: no mailbox node answered',
      count: 3,
      problem: true,
    ),
    ActivityEntry(at: _at, kind: ActivityKind.messagesReceived, detail: '2'),
    for (var i = 0; i < 5; i++) ActivityEntry(at: _at, kind: ActivityKind.messageDelivered),
  ];

void main() {
  Future<void> open(WidgetTester tester, FakeCore core) async {
    await tester.pumpWidget(
      KemloopApp(
        core: core,
        settings: AppSettings(MemoryPreferenceStore())..global = true,
        locale: const Locale('en'),
        syncInterval: null,
      ),
    );
    await tester.pumpAndSettle();
    await tester.tap(find.text('Network'));
    await tester.pumpAndSettle();
  }

  testWidgets('the node tab shows the last events and opens the whole list', (tester) async {
    final core = _core();
    await open(tester, core);
    await tester.scrollUntilVisible(
      find.text('Recent activity'),
      200,
      scrollable: find.byType(Scrollable).last,
    );
    expect(find.text('You received 2 messages', skipOffstage: false), findsOneWidget);
    expect(find.byType(ActivityTile, skipOffstage: false), findsNWidgets(5));

    await tester.ensureVisible(find.byKey(const Key('activity-all')));
    await tester.tap(find.byKey(const Key('activity-all')));
    await tester.pumpAndSettle();
    expect(find.byType(ActivityTile), findsNWidgets(7));
    expect(find.text('Could not connect to a node (×3)'), findsOneWidget);
    expect(find.text('Network: no mailbox node answered'), findsOneWidget);

    await tester.tap(find.byKey(const Key('activity-problems')));
    await tester.pumpAndSettle();
    expect(find.byType(ActivityTile), findsOneWidget);

    String? copied;
    tester.binding.defaultBinaryMessenger.setMockMethodCallHandler(SystemChannels.platform, (
      call,
    ) async {
      if (call.method == 'Clipboard.setData') copied = (call.arguments as Map)['text'] as String;
      return null;
    });
    await tester.tap(find.byKey(const Key('activity-copy')));
    await tester.pumpAndSettle();
    expect(
      copied,
      contains(
        '2026-12-26 06:08:12 PROBLEM connectionFailed x3 (Network: no mailbox node answered)',
      ),
    );
    expect(copied, contains('ok messageDelivered'), reason: 'everything, not only what is shown');

    await tester.tap(find.byKey(const Key('activity-clear')));
    await tester.pumpAndSettle();
    expect(core.log, isEmpty);
    expect(find.text('No problems.'), findsOneWidget);
  });

  test('a failure of the app is logged without its text', () {
    final stack = StackTrace.fromString(
      '#0 f (package:flutter/x.dart:1:2)\n#1 g (package:kemloop/screens/chat.dart:42:7)',
    );
    expect(
      describeError(const FormatException('what the user wrote'), stack),
      'FormatException at screens/chat.dart:42',
    );
    expect(describeError(StateError('x'), null), 'StateError');
  });
}
