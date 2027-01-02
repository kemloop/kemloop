import 'package:flutter_test/flutter_test.dart';
import 'package:kemloop/always_on.dart';
import 'package:kemloop/app.dart';
import 'package:kemloop/core.dart';
import 'package:kemloop/settings.dart';
import 'package:material_ui/material_ui.dart';

import 'fake_core.dart';
import 'notifications_test.dart' show FakeNotifications, Inbox;

/// A Windows computer in memory.
class FakeComputer implements ComputerSystem {
  bool startup = false;
  bool allows = true;
  final List<bool> awake = [];
  void Function()? shown;

  @override
  bool get available => true;
  @override
  set onShown(void Function() callback) => shown = callback;
  @override
  Future<bool> startsWithWindows() async => startup;
  @override
  Future<bool> setStartsWithWindows(bool on) async => startup = allows ? on : startup;
  @override
  Future<void> keepAwake(bool on) async => awake.add(on);
}

/// Reading the account takes longer than drawing the first frame.
class SlowInbox extends Inbox {
  @override
  Future<AccountInfo> loadAccount() async {
    await Future<void>.delayed(const Duration(milliseconds: 500));
    return super.loadAccount();
  }
}

void main() {
  const startup = Key('starts-with-windows');
  const awake = Key('keep-awake');

  MemoryPreferenceStore saved(Map<String, String> values) =>
      MemoryPreferenceStore()
        ..values.addAll({'global_network': 'true', 'notices': 'off', ...values});

  Future<void> start(
    WidgetTester tester,
    FakeComputer computer,
    MemoryPreferenceStore store, {
    FakeCore? core,
    bool background = false,
    Locale locale = const Locale('en'),
    FakeNotifications? notifications,
    Duration? every,
  }) async {
    await tester.pumpWidget(
      KemloopApp(
        core: (core ?? FakeCore(withAccount: true))..canRunNode = true,
        settings: AppSettings(store),
        locale: locale,
        syncInterval: every,
        computer: computer,
        background: background,
        notifications: notifications ?? FakeNotifications(canChoose: false),
      ),
    );
    await tester.pump();
    if (background) {
      // The first frame is always drawn; then a hidden window gets none.
      tester.binding.handleAppLifecycleStateChanged(AppLifecycleState.inactive);
      tester.binding.handleAppLifecycleStateChanged(AppLifecycleState.hidden);
      // Lets time go by without drawing, unlike pump.
      await tester.binding.delayed(const Duration(seconds: 1));
      return;
    }
    await tester.pump(const Duration(seconds: 1));
  }

  Future<void> show(WidgetTester tester, Key key) async {
    await tester.scrollUntilVisible(find.byKey(key), 150, scrollable: find.byType(Scrollable).last);
    await tester.pumpAndSettle();
  }

  bool isOn(WidgetTester tester, Key key) => tester.widget<SwitchListTile>(find.byKey(key)).value;

  testWidgets('both choices are off until the user makes them', (tester) async {
    final computer = FakeComputer();
    final store = saved({'node_on': 'true'});
    await start(tester, computer, store);
    await tester.tap(find.text('My node'));
    await tester.pumpAndSettle();
    await show(tester, startup);
    expect(isOn(tester, startup), isFalse);
    await show(tester, awake);
    expect(isOn(tester, awake), isFalse);
    expect(computer.awake, isEmpty);

    await tester.tap(find.byKey(awake));
    await tester.pumpAndSettle();
    expect(computer.awake, [true]);
    expect(store.values['keep_awake'], 'true');
    expect(find.textContaining('plugged in'), findsOneWidget);
    await tester.ensureVisible(find.byKey(startup, skipOffstage: false));
    await tester.pumpAndSettle();
    await tester.tap(find.byKey(startup));
    await tester.pumpAndSettle();
    expect(computer.startup, isTrue);
    expect(find.textContaining('opens next to the clock'), findsOneWidget);

    // Without the node the computer may sleep, and startup can still be undone.
    await show(tester, const Key('node-off'));
    await tester.tap(find.byKey(const Key('node-off')));
    await tester.pumpAndSettle();
    expect(computer.awake, [true, false]);
    await tester.scrollUntilVisible(
      find.byKey(startup),
      -150,
      scrollable: find.byType(Scrollable).last,
    );
    await tester.pumpAndSettle();
    expect(find.byKey(awake), findsNothing);
    await tester.tap(find.byKey(startup));
    await tester.pumpAndSettle();
    expect(computer.startup, isFalse);
    expect(find.byKey(startup), findsNothing);
  });

  testWidgets('a change made in Windows shows, and a refusal is explained', (tester) async {
    final computer = FakeComputer();
    await start(tester, computer, saved({'node_on': 'true'}));
    computer.startup = true;
    await tester.tap(find.text('My node'));
    await tester.pumpAndSettle();
    await show(tester, startup);
    expect(isOn(tester, startup), isTrue);
    computer.allows = false;
    await tester.tap(find.byKey(startup));
    await tester.pumpAndSettle();
    expect(isOn(tester, startup), isTrue);
    expect(find.textContaining('did not allow'), findsOneWidget);
  });

  testWidgets('the node starts, and messages are announced, without a screen', (tester) async {
    final computer = FakeComputer()..startup = true;
    final notifications = FakeNotifications(canChoose: false)..permission = true;
    final core = SlowInbox();
    await start(
      tester,
      computer,
      saved({'node_on': 'true', 'keep_awake': 'true', 'notices': 'instant'}),
      core: core,
      background: true,
      notifications: notifications,
      every: const Duration(seconds: 15),
    );
    expect(find.text('My node'), findsNothing);
    expect(core.nodeRunning, isTrue);
    expect(computer.awake, [true]);

    // Even if Flutter takes the app as visible, as it does before it hears of
    // the window.
    tester.binding.handleAppLifecycleStateChanged(AppLifecycleState.inactive);
    tester.binding.handleAppLifecycleStateChanged(AppLifecycleState.resumed);
    Future<void> arrive(String text) async {
      core.texts = [text];
      await tester.pump(const Duration(seconds: 15));
      await tester.pump();
    }

    await arrive('hi');
    expect(notifications.shown, ['You have a new message']);
    computer.shown!();
    await arrive('are you there?');
    expect(notifications.shown, hasLength(1));
    await tester.pumpWidget(const SizedBox());
  });

  testWidgets('the choices fit a narrow window with the largest text', (tester) async {
    tester.view.physicalSize = const Size(400, 640);
    tester.view.devicePixelRatio = 1;
    addTearDown(tester.view.reset);
    for (final locale in const [Locale('en'), Locale('es')]) {
      await start(
        tester,
        FakeComputer()..startup = true,
        saved({'node_on': 'true', 'keep_awake': 'true', 'text_size': 'largest'}),
        locale: locale,
      );
      await tester.tap(find.byType(NavigationDestination).at(2));
      await tester.pumpAndSettle();
      await show(tester, awake);
      expect(tester.takeException(), isNull);
      await tester.pumpWidget(const SizedBox());
    }
  });
}
