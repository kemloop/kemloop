import 'dart:math' as math;

import 'package:material_ui/material_ui.dart';

import '../brand_icons.dart';
import '../l10n/generated/app_localizations.dart';
import '../theme.dart';
import '../voice.dart';

/// A voice note inside a message: play, its drawing, its time and the speed.
class VoiceNoteView extends StatelessWidget {
  const VoiceNoteView({
    super.key,
    required this.player,
    required this.path,
    required this.duration,
    required this.levels,
    required this.outgoing,
    required this.meta,
  });

  final VoicePlayer player;

  /// The sound on this device; null if it is not there any more.
  final String? path;
  final Duration duration;
  final List<int> levels;
  final bool outgoing;

  /// The time of the message and its mark, at the end of the last line.
  final Widget meta;

  Future<void> _try(BuildContext context, Future<bool> played) async {
    final text = AppLocalizations.of(context).voicePlayFailed;
    final messages = ScaffoldMessenger.of(context);
    if (!await played) messages.showSnackBar(SnackBar(content: Text(text)));
  }

  @override
  Widget build(BuildContext context) {
    final l = AppLocalizations.of(context);
    final brand = BrandColors.of(context);
    final theme = Theme.of(context);
    final path = this.path;
    final played = outgoing ? brand.accentText : brand.info;
    return ListenableBuilder(
      listenable: player,
      builder: (context, _) {
        final playing = path != null && player.isPlaying(path);
        final position = path == null ? Duration.zero : player.positionOf(path);
        final started = playing || position > Duration.zero;
        final part = duration == Duration.zero
            ? 0.0
            : (position.inMilliseconds / duration.inMilliseconds).clamp(0.0, 1.0);
        final caption = theme.textTheme.labelSmall?.copyWith(
          fontFeatures: const [FontFeature.tabularFigures()],
        );
        return SizedBox(
          width: 256,
          child: Row(
            children: [
              IconButton(
                icon: Icon(playing ? BrandIcons.pause : BrandIcons.play),
                tooltip: playing ? l.voicePause : l.voicePlay,
                color: brand.text,
                onPressed: path == null ? null : () => _try(context, player.toggle(path)),
              ),
              const SizedBox(width: 4),
              Expanded(
                child: Column(
                  mainAxisSize: MainAxisSize.min,
                  children: [
                    Semantics(
                      label: '${l.voiceNote}, ${formatClock(duration)}',
                      excludeSemantics: true,
                      child: LayoutBuilder(
                        builder: (context, box) => GestureDetector(
                          behavior: HitTestBehavior.opaque,
                          onTapUp: path == null
                              ? null
                              : (d) => _try(
                                  context,
                                  player.seek(
                                    path,
                                    duration * (d.localPosition.dx / box.maxWidth).clamp(0.0, 1.0),
                                  ),
                                ),
                          child: SizedBox(
                            height: 32,
                            child: CustomPaint(
                              size: Size.infinite,
                              painter: WavePainter(
                                levels: levels,
                                part: part,
                                played: played,
                                rest: brand.textMuted,
                              ),
                            ),
                          ),
                        ),
                      ),
                    ),
                    const SizedBox(height: 4),
                    Row(
                      mainAxisAlignment: MainAxisAlignment.spaceBetween,
                      children: [
                        Text(formatClock(started ? position : duration), style: caption),
                        meta,
                      ],
                    ),
                  ],
                ),
              ),
              if (started)
                TextButton(
                  key: const Key('voice-speed'),
                  onPressed: player.nextSpeed,
                  style: TextButton.styleFrom(
                    padding: EdgeInsets.zero,
                    textStyle: theme.textTheme.labelLarge,
                  ),
                  child: Text(
                    '${player.speed == 1.5 ? '1.5' : player.speed.round()}×',
                    semanticsLabel: '${l.voiceSpeed} ${player.speed}',
                  ),
                ),
            ],
          ),
        );
      },
    );
  }
}

/// `m:ss`.
String formatClock(Duration d) => '${d.inMinutes}:${(d.inSeconds % 60).toString().padLeft(2, '0')}';

const _bar = 3.0;
const _step = 5.0;

void _drawBar(Canvas canvas, Size size, double x, int level, Paint paint) {
  final h = math.max(_bar, size.height * level / 255);
  canvas.drawRRect(
    RRect.fromRectAndRadius(
      Rect.fromLTWH(x, (size.height - h) / 2, _bar, h),
      const Radius.circular(_bar / 2),
    ),
    paint,
  );
}

/// The volume of a whole note, with what was already heard in another color.
class WavePainter extends CustomPainter {
  const WavePainter({
    required this.levels,
    required this.part,
    required this.played,
    required this.rest,
  });

  final List<int> levels;
  final double part;
  final Color played;
  final Color rest;

  @override
  void paint(Canvas canvas, Size size) {
    // The bars reach both ends, in line with the texts below.
    final count = math.max(2, ((size.width - _bar) / _step).floor() + 1);
    final step = (size.width - _bar) / (count - 1);
    final on = Paint()..color = played;
    final off = Paint()..color = rest;
    for (var i = 0; i < count; i++) {
      final level = levels.isEmpty ? 0 : levels[i * levels.length ~/ count];
      _drawBar(canvas, size, i * step, level, i < part * count ? on : off);
    }
  }

  @override
  bool shouldRepaint(WavePainter old) =>
      part != old.part || levels != old.levels || played != old.played || rest != old.rest;
}

/// The last seconds of what is being recorded, from the right.
class LiveWavePainter extends CustomPainter {
  LiveWavePainter({required this.levels, required this.color}) : _length = levels.length;

  final List<int> levels;
  final Color color;
  final int _length;

  @override
  void paint(Canvas canvas, Size size) {
    final paint = Paint()..color = color;
    final count = math.min(_length, (size.width / _step).floor());
    for (var i = 0; i < count; i++) {
      _drawBar(canvas, size, size.width - (i + 1) * _step, levels[_length - 1 - i], paint);
    }
  }

  @override
  bool shouldRepaint(LiveWavePainter old) => _length != old._length || color != old.color;
}
