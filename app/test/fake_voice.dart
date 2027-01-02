import 'dart:async';
import 'dart:typed_data';

import 'package:kemloop/voice.dart';

/// [frames] ADTS frames without sound, 44.1 kHz and mono.
Uint8List adts(int frames) => Uint8List.fromList([
  for (var i = 0; i < frames; i++) ...[0xFF, 0xF1, 0x50, 0x40, 0x01, 0x7F, 0xFC, 0, 0, 0, 0],
]);

/// A microphone and a speaker in memory.
class FakeVoice implements VoiceDevice {
  bool allow = true;
  StreamController<Uint8List>? _mic;
  final _positions = StreamController<Duration>.broadcast();
  final _finished = StreamController<void>.broadcast();

  bool get recording => _mic != null;
  String? playing;
  Duration? playedFrom;
  double speed = 1;

  /// What the microphone hears.
  void hear(Uint8List sound) => _mic!.add(sound);
  void moveTo(Duration position) => _positions.add(position);
  void finish() {
    playing = null;
    _finished.add(null);
  }

  @override
  Future<bool> allowed() async => allow;

  @override
  Future<Stream<Uint8List>> record() async => (_mic = StreamController<Uint8List>()).stream;

  @override
  Future<double> level() async => -10;

  @override
  Future<void> stopRecording() async {
    final mic = _mic;
    _mic = null;
    unawaited(mic?.close());
  }

  @override
  Future<void> play(String path, {required Duration from, required double speed}) async {
    playing = path;
    playedFrom = from;
    this.speed = speed;
  }

  @override
  Future<void> pause() async => playing = null;

  @override
  Future<void> setSpeed(double speed) async => this.speed = speed;

  @override
  Stream<Duration> get positions => _positions.stream;

  @override
  Stream<void> get finished => _finished.stream;

  @override
  Future<void> dispose() async {}
}
