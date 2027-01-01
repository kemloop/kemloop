import 'package:flutter/foundation.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:kemloop/app.dart';
import 'package:kemloop/screens/voice_note.dart';
import 'package:kemloop/settings.dart';
import 'package:kemloop/voice.dart';
import 'package:material_ui/material_ui.dart';

import 'fake_core.dart';
import 'fake_voice.dart';

const mic = Key('voice-record');
const send = Key('send');

/// The chat with Bob, with nothing in it.
Future<(FakeCore, FakeVoice)> openChat(WidgetTester tester) async {
  final core = FakeCore(withAccount: true);
  await core.addContact('Bob', FakeCore.bob);
  final voice = FakeVoice();
  await tester.pumpWidget(
    KemloopApp(
      core: core,
      voice: voice,
      settings: AppSettings(MemoryPreferenceStore())
        ..global = true
        ..networkNodes = ['a'],
      locale: const Locale('en'),
      syncInterval: null,
    ),
  );
  await tester.pumpAndSettle();
  await tester.tap(find.text('Bob'));
  await tester.pumpAndSettle();
  return (core, voice);
}

Future<void> record(WidgetTester tester, FakeVoice voice, {int frames = 100}) async {
  await tester.tap(find.byKey(mic));
  await tester.pump();
  await tester.pump();
  voice.hear(adts(frames));
  for (var i = 0; i < 23; i++) {
    await tester.pump(const Duration(milliseconds: 100));
  }
}

void main() {
  test('the duration comes from the sound itself', () {
    expect(adtsDuration(adts(100)).inMilliseconds, 2321);
    expect(adtsDuration(Uint8List(0)), Duration.zero);
    expect(adtsDuration(Uint8List.fromList([1, 2, 3, 4, 5, 6, 7, 8])), Duration.zero);
    // A frame cut in half does not count.
    expect(adtsDuration(Uint8List.sublistView(adts(2), 0, 15)), adtsDuration(adts(1)));
  });

  test('the drawing keeps the peaks and fits in the message', () {
    expect(shrinkLevels([1, 2], 64), [1, 2]);
    expect(shrinkLevels([for (var i = 0; i < 128; i++) i == 77 ? 255 : 0], 64)[38], 255);
    expect(shrinkLevels(List.filled(6000, 9), 64), hasLength(64));
    expect(
      [levelFromDb(0), levelFromDb(-50), levelFromDb(-160), levelFromDb(double.nan)],
      [255, 0, 0, 0],
    );
  });

  testWidgets('a voice note is recorded, sent and heard', (tester) async {
    final (core, voice) = await openChat(tester);
    await record(tester, voice);
    expect(find.text('0:02'), findsOneWidget);
    expect(find.byKey(const Key('message')), findsNothing);

    await tester.tap(find.byKey(send));
    await tester.pumpAndSettle();
    expect(voice.recording, isFalse);
    expect(core.sounds.values.single, adts(100));
    expect(find.byType(VoiceNoteView), findsOneWidget);
    expect(find.byKey(const Key('message')), findsOneWidget);

    await tester.tap(find.byTooltip('Play'));
    await tester.pump();
    expect(voice.playing, core.sounds.keys.single);
    await tester.tap(find.byKey(const Key('voice-speed')));
    await tester.pump();
    expect(voice.speed, 1.5);
    voice.moveTo(const Duration(seconds: 1));
    await tester.pump();
    await tester.tap(find.byTooltip('Pause'));
    await tester.pump();
    expect(voice.playing, isNull);
    await tester.tap(find.byTooltip('Play'));
    await tester.pump();
    expect(voice.playedFrom, const Duration(seconds: 1), reason: 'it goes on where it was');
    voice.finish();
    await tester.pumpAndSettle();
    expect(find.byTooltip('Play'), findsOneWidget);

    await tester.pageBack();
    await tester.pumpAndSettle();
    expect(find.text('You: Voice note (0:02)'), findsOneWidget);
  });

  testWidgets('a discarded note, or a slip of the finger, sends nothing', (tester) async {
    final (core, voice) = await openChat(tester);
    await record(tester, voice);
    await tester.tap(find.byKey(const Key('voice-discard')));
    await tester.pumpAndSettle();
    expect(voice.recording, isFalse);
    await record(tester, voice, frames: 5);
    await tester.tap(find.byKey(send));
    await tester.pumpAndSettle();
    expect(core.sounds, isEmpty);
    expect(find.byKey(mic), findsOneWidget);
  });

  testWidgets('without permission it says what to do', (tester) async {
    final (_, voice) = await openChat(tester);
    voice.allow = false;
    await tester.tap(find.byKey(mic));
    await tester.pumpAndSettle();
    expect(find.textContaining('Allow the microphone'), findsOneWidget);
    expect(find.byKey(const Key('message')), findsOneWidget);
  });

  testWidgets('leaving the app keeps the note, leaving the chat closes the microphone', (
    tester,
  ) async {
    final (core, voice) = await openChat(tester);
    await record(tester, voice);
    for (final s in [
      AppLifecycleState.inactive,
      AppLifecycleState.hidden,
      AppLifecycleState.paused,
      AppLifecycleState.hidden,
      AppLifecycleState.inactive,
      AppLifecycleState.resumed,
    ]) {
      tester.binding.handleAppLifecycleStateChanged(s);
    }
    await tester.pumpAndSettle();
    expect(voice.recording, isFalse);
    await tester.tap(find.byKey(send));
    await tester.pumpAndSettle();
    expect(core.sounds, hasLength(1));

    await record(tester, voice);
    await tester.pageBack();
    await tester.pumpAndSettle();
    expect(voice.recording, isFalse);
    expect(core.sounds, hasLength(1));
  });

  testWidgets('a note stops by itself at the limit', (tester) async {
    final (_, voice) = await openChat(tester);
    await record(tester, voice);
    await tester.pump(VoiceRecorder.limit);
    await tester.pumpAndSettle();
    expect(voice.recording, isFalse);
    expect(find.text('10:00'), findsOneWidget);
  });

  testWidgets('on a computer Enter sends and Shift+Enter does not', (tester) async {
    debugDefaultTargetPlatformOverride = TargetPlatform.windows;
    await openChat(tester);
    await tester.enterText(find.byKey(const Key('message')), 'Hi');
    await tester.sendKeyDownEvent(LogicalKeyboardKey.shiftLeft);
    await tester.sendKeyEvent(LogicalKeyboardKey.enter);
    await tester.sendKeyUpEvent(LogicalKeyboardKey.shiftLeft);
    await tester.pumpAndSettle();
    expect(find.byWidgetPredicate((w) => w is Text && w.data == 'Hi'), findsNothing);
    await tester.sendKeyEvent(LogicalKeyboardKey.enter);
    await tester.pumpAndSettle();
    expect(find.byWidgetPredicate((w) => w is Text && w.data == 'Hi'), findsOneWidget);
    debugDefaultTargetPlatformOverride = null;
  });
}
