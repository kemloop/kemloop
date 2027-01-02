import 'package:flutter_test/flutter_test.dart';
import 'package:kemloop/app.dart';
import 'package:kemloop/core.dart';
import 'package:kemloop/notifications.dart';
import 'package:kemloop/settings.dart';
import 'package:material_ui/material_ui.dart';

import 'fake_core.dart';

/// A phone in memory.
class FakeNotifications implements NotificationSystem {
  FakeNotifications({this.canChoose = true});

  @override
  final bool canChoose;
  bool permission = false;
  bool grants = true;
  bool free = false;
  int settingsOpened = 0;
  final List<NoticeMode> modes = [];
  final List<String> shown = [];
  final List<(String, String)> texts = [];

  @override
  bool get available => true;
  @override
  set onArrived(void Function() callback) {}
  @override
  Future<void> configure({
    required NoticeMode mode,
    required List<String> nodes,
    required bool outside,
    required String language,
    required String open,
    required String quit,
  }) async {
    modes.add(mode);
    texts.add((language, open));
  }

  @override
  Future<void> show(int unread, String text) async => shown.add(text);
  @override
  Future<bool> allowed() async => permission;
  @override
  Future<bool> ask() async => permission = permission || grants;
  @override
  Future<void> openSettings() async => settingsOpened++;
  @override
  Future<bool> unlimited() async => free;
  @override
  Future<void> askUnlimited() async => free = grants;
}

/// Bob has written [texts], which the next read brings.
class Inbox extends FakeCore {
  Inbox() : super(withAccount: true) {
    found = ['near'];
  }

  List<String> texts = [];
  int unread = 0;

  @override
  Future<SyncResult> sync() async {
    final n = texts.length;
    unread += n;
    texts = [];
    return SyncResult(newMessages: n, changed: [if (n > 0) 'c1']);
  }

  @override
  Future<List<ChatSummary>> chats() async => [
    if (unread > 0)
      ChatSummary(id: 'c1', members: [FakeCore.bob], last: null, unread: unread, active: true),
  ];
}

void main() {
  Future<AppSettings> start(
    WidgetTester tester,
    FakeNotifications system, {
    FakeCore? core,
    NoticeMode? mode,
    Duration? every,
    Locale? locale = const Locale('en'),
  }) async {
    final settings = AppSettings(MemoryPreferenceStore())
      ..global = true
      ..notices = mode;
    await tester.pumpWidget(
      KemloopApp(
        core: core ?? FakeCore(withAccount: true),
        settings: settings,
        locale: locale,
        syncInterval: every,
        notifications: system,
      ),
    );
    await tester.pump();
    await tester.pump(const Duration(seconds: 1));
    return settings;
  }

  Future<void> openSettings(WidgetTester tester) async {
    await tester.tap(find.text('Settings'));
    await tester.pumpAndSettle();
  }

  testWidgets('it asks once, and turning them on asks Android', (tester) async {
    final system = FakeNotifications();
    final settings = await start(tester, system);
    expect(system.modes, [NoticeMode.off], reason: 'nothing runs before the user says so');
    await tester.tap(find.byKey(const Key('notices-on')));
    await tester.pumpAndSettle();
    expect(settings.notices, NoticeMode.instant);
    expect(system.modes.last, NoticeMode.instant);
    expect((system.permission, system.free), (true, true));
    expect(find.byKey(const Key('notices-on')), findsNothing);

    await openSettings(tester);
    await tester.tap(find.byKey(const Key('notices-fast')));
    await tester.pumpAndSettle();
    expect(system.modes.last, NoticeMode.periodic);
    await tester.tap(find.byKey(const Key('notices')));
    await tester.pumpAndSettle();
    expect(system.modes.last, NoticeMode.off);
    expect(find.byKey(const Key('notices-fast')), findsNothing);
  });

  testWidgets('notifications use the language chosen in Settings', (tester) async {
    final system = FakeNotifications()..permission = true;
    final core = Inbox();
    final settings = await start(
      tester,
      system,
      core: core,
      mode: NoticeMode.instant,
      every: const Duration(seconds: 5),
      locale: null,
    );
    expect(system.texts.last.$1, 'en');
    final english = system.texts.last.$2;
    settings.language = AppLanguage.es;
    await tester.pump();
    expect(system.texts.last.$1, 'es');
    expect(system.texts.last.$2, isNot(english));

    tester.binding.handleAppLifecycleStateChanged(AppLifecycleState.inactive);
    tester.binding.handleAppLifecycleStateChanged(AppLifecycleState.hidden);
    core.texts = ['hola'];
    await tester.pump(const Duration(seconds: 6));
    await tester.pump();
    expect(system.shown, ['Tienes un mensaje nuevo']);
    tester.binding.handleAppLifecycleStateChanged(AppLifecycleState.inactive);
    tester.binding.handleAppLifecycleStateChanged(AppLifecycleState.resumed);
    await tester.pumpWidget(const SizedBox());
  });

  testWidgets('"Not now" is remembered', (tester) async {
    final system = FakeNotifications();
    final settings = await start(tester, system);
    await tester.tap(find.byKey(const Key('notices-not-now')));
    await tester.pumpAndSettle();
    expect(settings.notices, NoticeMode.off);
    expect(system.permission, isFalse);
    expect(find.byKey(const Key('notices-on')), findsNothing);
  });

  testWidgets('what it costs shows before the details, and all fits with the largest text', (
    tester,
  ) async {
    tester.view.devicePixelRatio = 1;
    tester.view.physicalSize = const Size(320, 640);
    tester.platformDispatcher.textScaleFactorTestValue = 2;
    addTearDown(tester.view.reset);
    addTearDown(tester.platformDispatcher.clearAllTestValues);
    await start(tester, FakeNotifications());
    expect(find.textContaining('some battery'), findsOneWidget);
    await tester.ensureVisible(find.byKey(const Key('notice-more')));
    await tester.tap(find.byKey(const Key('notice-more')));
    await tester.pumpAndSettle();
    expect(find.textContaining('without Google'), findsOneWidget);
    await tester.ensureVisible(find.byKey(const Key('notices-on')));
  });

  testWidgets('Settings says when the phone does not show them', (tester) async {
    final system = FakeNotifications()..grants = false;
    await start(tester, system, mode: NoticeMode.instant);
    await openSettings(tester);
    expect(find.textContaining('is not showing'), findsOneWidget);
    await tester.ensureVisible(find.text('Allow'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Allow'));
    expect(system.settingsOpened, 1);

    // Back from there with them allowed, there is still the battery.
    system.permission = true;
    tester.binding.handleAppLifecycleStateChanged(AppLifecycleState.inactive);
    tester.binding.handleAppLifecycleStateChanged(AppLifecycleState.resumed);
    await tester.pumpAndSettle();
    expect(find.textContaining('is not showing'), findsNothing);
    expect(find.textContaining('to save battery, so'), findsOneWidget);
  });

  testWidgets('a computer has one choice, and says that it stays open', (tester) async {
    await start(tester, FakeNotifications(canChoose: false)..free = true, mode: NoticeMode.instant);
    await openSettings(tester);
    expect(find.byKey(const Key('notices-fast')), findsNothing);
    expect(find.textContaining('stays next to the clock'), findsOneWidget);
  });

  testWidgets('messages are announced only when nobody is looking', (tester) async {
    final system = FakeNotifications()..permission = true;
    final core = Inbox();
    await start(
      tester,
      system,
      core: core,
      mode: NoticeMode.instant,
      every: const Duration(seconds: 15),
    );
    Future<void> arrive(List<String> texts) async {
      core.texts = texts;
      await tester.pump(const Duration(seconds: 15));
      await tester.pump();
    }

    await arrive(['hi']);
    expect(system.shown, isEmpty);
    tester.binding.handleAppLifecycleStateChanged(AppLifecycleState.inactive);
    await arrive(['are you there?', 'hello?']);
    expect(system.shown, ['You have 3 new messages']);
    await arrive([]);
    expect(system.shown, hasLength(1), reason: 'the same messages are not announced again');
    tester.binding.handleAppLifecycleStateChanged(AppLifecycleState.resumed);
    await tester.pumpWidget(const SizedBox());
  });
}
