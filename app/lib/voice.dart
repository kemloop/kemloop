import 'dart:async';
import 'dart:math' as math;
import 'dart:typed_data';

import 'package:audioplayers/audioplayers.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter/widgets.dart';
import 'package:record/record.dart';

/// A recorded voice note, ready to send.
class VoiceClip {
  const VoiceClip({required this.bytes, required this.duration, required this.levels});

  /// AAC-LC in ADTS frames: sound only, with no place for a location, a date or
  /// the name of the device (ADR 0029).
  final Uint8List bytes;
  final Duration duration;

  /// The volume along the note, to draw it: [voiceLevels] bytes at most.
  final Uint8List levels;
}

/// How many volume samples travel with a voice note.
const voiceLevels = 64;

/// The microphone and the speaker of the device; fake in tests.
abstract interface class VoiceDevice {
  /// Whether the app may use the microphone. Asks the user the first time.
  Future<bool> allowed();

  /// Starts to record. The stream ends after [stopRecording].
  Future<Stream<Uint8List>> record();

  /// The volume now, in dBFS: 0 is the loudest.
  Future<double> level();

  Future<void> stopRecording();

  Future<void> play(String path, {required Duration from, required double speed});
  Future<void> pause();
  Future<void> setSpeed(double speed);
  Stream<Duration> get positions;

  /// One event each time that a note was heard to its end.
  Stream<void> get finished;
  Future<void> dispose();
}

/// The real microphone and speaker. Nothing is written to disk while recording.
class SystemVoiceDevice implements VoiceDevice {
  AudioRecorder? _recorderOrNull;
  AudioPlayer? _playerOrNull;

  // Made when first needed: most sessions use neither.
  AudioRecorder get _recorder => _recorderOrNull ??= AudioRecorder();
  AudioPlayer get _player => _playerOrNull ??= AudioPlayer();

  @override
  Future<bool> allowed() => _recorder.hasPermission();

  @override
  Future<Stream<Uint8List>> record() => _recorder.startStream(
    // 96 kbit/s is the least that the encoder of Windows accepts.
    const RecordConfig(encoder: AudioEncoder.aacLc, bitRate: 96000, numChannels: 1),
  );

  @override
  Future<double> level() async => (await _recorder.getAmplitude()).current;

  @override
  Future<void> stopRecording() => _recorder.stop();

  @override
  Future<void> play(String path, {required Duration from, required double speed}) async {
    await _player.play(
      DeviceFileSource(path, mimeType: 'audio/aac'),
      position: from == Duration.zero ? null : from,
    );
    await _player.setPlaybackRate(speed);
  }

  @override
  Future<void> pause() => _player.pause();

  @override
  Future<void> setSpeed(double speed) => _player.setPlaybackRate(speed);

  @override
  Stream<Duration> get positions => _player.onPositionChanged;

  @override
  Stream<void> get finished => _player.onPlayerComplete;

  @override
  Future<void> dispose() async {
    await _recorderOrNull?.dispose();
    await _playerOrNull?.dispose();
  }
}

enum RecorderState {
  idle,
  starting,
  recording,

  /// Stopped and not sent yet: the limit was reached or the app left the screen.
  held,
}

enum RecordStart { started, notAllowed, failed }

/// Records one voice note at a time.
class VoiceRecorder extends ChangeNotifier {
  VoiceRecorder(this._device);

  /// 10 minutes are about 7 MB, below the 10 MiB that a file may have.
  static const limit = Duration(minutes: 10);

  /// Shorter than this was a slip of the finger.
  static const shortest = Duration(milliseconds: 500);

  static const _tick = Duration(milliseconds: 100);

  final VoiceDevice _device;
  final _sound = BytesBuilder(copy: false);
  final List<int> _levels = [];
  Future<void>? _ended;
  Timer? _timer;
  bool _disposed = false;

  RecorderState _state = RecorderState.idle;
  RecorderState get state => _state;

  /// Ten samples a second, for the live drawing.
  List<int> get levels => _levels;
  Duration get elapsed => _tick * _levels.length;

  Future<RecordStart> start() async {
    if (_state != RecorderState.idle) return RecordStart.started;
    _set(RecorderState.starting);
    try {
      if (!await _device.allowed()) {
        _set(RecorderState.idle);
        return RecordStart.notAllowed;
      }
      _sound.clear();
      _levels.clear();
      final stream = await _device.record();
      final ended = Completer<void>();
      _ended = ended.future;
      stream.listen(_sound.add, onError: (Object _) => hold(), onDone: ended.complete);
      if (_disposed) {
        await _device.stopRecording();
        return RecordStart.failed;
      }
      _timer = Timer.periodic(_tick, (_) => _measure());
      _set(RecorderState.recording);
      return RecordStart.started;
    } on Exception {
      _set(RecorderState.idle);
      return RecordStart.failed;
    }
  }

  Future<void> _measure() async {
    // Counted before asking for the volume, so that a slow answer does not
    // make the clock late.
    final i = _levels.length;
    _levels.add(i == 0 ? 0 : _levels.last);
    if (elapsed >= limit) unawaited(hold());
    _notify();
    try {
      final level = levelFromDb(await _device.level());
      if (i < _levels.length) _levels[i] = level;
    } on Exception {
      // The drawing keeps the previous volume.
    }
  }

  /// Stops recording and keeps the note, to send or discard it.
  Future<void> hold() async {
    if (_state != RecorderState.recording) return;
    _timer?.cancel();
    _set(RecorderState.held);
    try {
      await _device.stopRecording();
      await _ended?.timeout(const Duration(seconds: 2));
    } on Exception {
      // What arrived until now is still a valid note.
    }
  }

  /// Stops and returns the note; null if there was nothing to hear.
  Future<VoiceClip?> finish() async {
    if (_state != RecorderState.recording && _state != RecorderState.held) return null;
    await hold();
    final bytes = _sound.takeBytes();
    final duration = adtsDuration(bytes);
    final levels = shrinkLevels(_levels, voiceLevels);
    _levels.clear();
    _set(RecorderState.idle);
    return duration < shortest ? null : VoiceClip(bytes: bytes, duration: duration, levels: levels);
  }

  Future<void> discard() async {
    await hold();
    _sound.clear();
    _levels.clear();
    _set(RecorderState.idle);
  }

  void _set(RecorderState s) {
    _state = s;
    _notify();
  }

  void _notify() {
    if (!_disposed) notifyListeners();
  }

  @override
  void dispose() {
    _disposed = true;
    _timer?.cancel();
    if (_state == RecorderState.recording) unawaited(_device.stopRecording());
    super.dispose();
  }
}

/// Plays one voice note at a time.
class VoicePlayer extends ChangeNotifier {
  VoicePlayer(this._device);

  static const speeds = [1.0, 1.5, 2.0];

  final VoiceDevice _device;
  StreamSubscription<Duration>? _positions;
  StreamSubscription<void>? _finished;

  String? _path;
  bool _playing = false;
  Duration _position = Duration.zero;
  double _speed = 1;
  double get speed => _speed;

  bool isPlaying(String path) => _playing && _path == path;

  /// Where [path] is; zero for any note but the last one that was played.
  Duration positionOf(String path) => _path == path ? _position : Duration.zero;

  /// Plays [path], or pauses it. Returns false if it cannot be played.
  Future<bool> toggle(String path) async {
    if (isPlaying(path)) {
      await pause();
      return true;
    }
    return _play(path, positionOf(path));
  }

  Future<bool> seek(String path, Duration to) => _play(path, to);

  Future<bool> _play(String path, Duration from) async {
    _positions ??= _device.positions.listen((p) {
      if (!_playing) return;
      _position = p;
      notifyListeners();
    });
    _finished ??= _device.finished.listen((_) {
      _playing = false;
      _position = Duration.zero;
      notifyListeners();
    });
    _path = path;
    _position = from;
    _playing = true;
    notifyListeners();
    try {
      await _device.play(path, from: from, speed: _speed);
      return true;
    } on Exception {
      _playing = false;
      notifyListeners();
      return false;
    }
  }

  Future<void> pause() async {
    if (!_playing) return;
    _playing = false;
    notifyListeners();
    try {
      await _device.pause();
    } on Exception {
      // It was not sounding any more.
    }
  }

  Future<void> nextSpeed() async {
    _speed = speeds[(speeds.indexOf(_speed) + 1) % speeds.length];
    notifyListeners();
    if (_playing) await _device.setSpeed(_speed);
  }

  @override
  void dispose() {
    _positions?.cancel();
    _finished?.cancel();
    super.dispose();
  }
}

/// Gives the screens below it the microphone and the speaker.
class VoiceScope extends InheritedWidget {
  const VoiceScope({super.key, required this.device, required super.child});

  final VoiceDevice device;

  static VoiceDevice of(BuildContext context) =>
      context.getInheritedWidgetOfExactType<VoiceScope>()!.device;

  @override
  bool updateShouldNotify(VoiceScope oldWidget) => device != oldWidget.device;
}

/// One byte for a volume in dBFS: silence is -50 or less.
int levelFromDb(double db) => db.isNaN ? 0 : (((db + 50) / 50).clamp(0.0, 1.0) * 255).round();

/// At most [count] samples that keep the peaks of [levels].
Uint8List shrinkLevels(List<int> levels, int count) {
  if (levels.length <= count) return Uint8List.fromList(levels);
  return Uint8List.fromList([
    for (var i = 0; i < count; i++)
      levels.sublist(i * levels.length ~/ count, (i + 1) * levels.length ~/ count).reduce(math.max),
  ]);
}

/// How long the sound in [bytes] lasts, by counting its ADTS frames.
Duration adtsDuration(Uint8List bytes) {
  const rates = [96000, 88200, 64000, 48000, 44100, 32000, 24000, 22050, 16000, 12000, 11025, 8000];
  var at = 0;
  var micros = 0.0;
  while (at + 7 <= bytes.length) {
    if (bytes[at] != 0xFF || bytes[at + 1] & 0xF6 != 0xF0) break;
    final rate = (bytes[at + 2] >> 2) & 0xF;
    final size = (bytes[at + 3] & 3) << 11 | bytes[at + 4] << 3 | bytes[at + 5] >> 5;
    if (rate >= rates.length || size < 7 || at + size > bytes.length) break;
    micros += 1024 * 1e6 / rates[rate];
    at += size;
  }
  return Duration(microseconds: micros.round());
}
