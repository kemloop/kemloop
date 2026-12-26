import 'dart:async';
import 'dart:math' as math;

import 'package:material_ui/material_ui.dart';

import '../core.dart';
import '../l10n/generated/app_localizations.dart';
import '../messenger.dart';
import '../theme.dart';

/// The global network as this device sees it: how many nodes are on, and which
/// ones it is connected to. Where a node is drawn means nothing, because nobody
/// knows where it is.
class NetworkMap extends StatefulWidget {
  const NetworkMap({super.key, required this.messenger, required this.visible});

  final Messenger messenger;

  /// Whether the tab is on screen; the network is asked only then.
  final bool visible;

  @override
  State<NetworkMap> createState() => _NetworkMapState();
}

class _NetworkMapState extends State<NetworkMap> {
  /// How often to look again. Each look asks some dozens of nodes.
  static const _every = Duration(seconds: 30);

  Timer? _timer;
  List<NetworkNode>? _nodes;
  bool _looking = false;
  late NetworkStatus _was = widget.messenger.status;

  @override
  void initState() {
    super.initState();
    widget.messenger.addListener(_messengerChanged);
    _schedule();
  }

  @override
  void didUpdateWidget(NetworkMap old) {
    super.didUpdateWidget(old);
    if (old.visible != widget.visible) _schedule();
  }

  void _messengerChanged() {
    if (widget.messenger.status == _was) return;
    _was = widget.messenger.status;
    _schedule();
  }

  void _schedule() {
    _timer?.cancel();
    if (!widget.visible || widget.messenger.status != NetworkStatus.online) return;
    _look();
    // Follows the messenger, which has no timer in tests.
    if (widget.messenger.interval != null) _timer = Timer.periodic(_every, (_) => _look());
  }

  Future<void> _look() async {
    if (_looking) return;
    _looking = true;
    try {
      final nodes = await widget.messenger.core.networkNodes();
      if (mounted) setState(() => _nodes = nodes);
    } on CoreException {
      // Keep showing the last look.
    } finally {
      _looking = false;
    }
  }

  @override
  void dispose() {
    _timer?.cancel();
    widget.messenger.removeListener(_messengerChanged);
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    if (widget.messenger.status != NetworkStatus.online) return const SizedBox.shrink();
    final l = AppLocalizations.of(context);
    final theme = Theme.of(context);
    final colors = BrandColors.of(context);
    final nodes = _nodes;
    return Card(
      margin: EdgeInsets.zero,
      child: Padding(
        padding: const EdgeInsets.all(20),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Text(l.mapTitle, style: theme.textTheme.titleLarge),
            const SizedBox(height: 4),
            Text(
              nodes == null ? l.mapLooking : l.mapCount(nodes.length),
              key: const Key('map-count'),
              style: theme.textTheme.titleMedium?.copyWith(color: colors.info),
            ),
            if (nodes != null) ...[
              const SizedBox(height: 16),
              ExcludeSemantics(
                child: SizedBox(
                  height: 220,
                  width: double.infinity,
                  child: CustomPaint(
                    painter: _MapPainter(
                      nodes: nodes,
                      colors: colors,
                      you: l.mapYou,
                      style: theme.textTheme.labelLarge!.copyWith(color: colors.text),
                    ),
                  ),
                ),
              ),
              const SizedBox(height: 12),
              Wrap(
                spacing: 16,
                runSpacing: 8,
                children: [
                  if (nodes.any((n) => n.mine)) _Legend(color: colors.accent, text: l.mapMine),
                  if (nodes.any((n) => n.connected && !n.mine))
                    _Legend(color: colors.success, text: l.mapConnected),
                  if (nodes.any((n) => !n.connected && !n.mine))
                    _Legend(color: colors.textMuted, text: l.mapOthers),
                ],
              ),
              const SizedBox(height: 12),
              if (nodes.length == 1) ...[Text(l.mapOnlyOne), const SizedBox(height: 8)],
              Text(
                l.mapPrivacy,
                style: theme.textTheme.bodySmall?.copyWith(color: colors.textMuted),
              ),
            ],
          ],
        ),
      ),
    );
  }
}

class _Legend extends StatelessWidget {
  const _Legend({required this.color, required this.text});

  final Color color;
  final String text;

  @override
  Widget build(BuildContext context) => Row(
    mainAxisSize: MainAxisSize.min,
    children: [
      DecoratedBox(
        decoration: BoxDecoration(color: color, shape: BoxShape.circle),
        child: const SizedBox.square(dimension: 10),
      ),
      const SizedBox(width: 8),
      Flexible(child: Text(text)),
    ],
  );
}

/// This device in the center; the nodes it is connected to around it, joined by
/// a line; the others further out.
class _MapPainter extends CustomPainter {
  _MapPainter({required this.nodes, required this.colors, required this.you, required this.style});

  final List<NetworkNode> nodes;
  final BrandColors colors;
  final String you;
  final TextStyle style;

  @override
  void paint(Canvas canvas, Size size) {
    final center = size.center(Offset.zero);
    final line = Paint()
      ..color = colors.borderStrong
      ..strokeWidth = 1.5;
    final inner = nodes.where((n) => n.connected).toList();
    final outer = nodes.where((n) => !n.connected).toList();

    void ring(List<NetworkNode> list, double scale, double turn) {
      for (final (i, n) in list.indexed) {
        final angle = turn + 2 * math.pi * i / list.length;
        final at =
            center +
            Offset(
              math.cos(angle) * (size.width / 2 - 16) * scale,
              math.sin(angle) * (size.height / 2 - 16) * scale,
            );
        if (n.connected) canvas.drawLine(center, at, line);
        final color = n.mine
            ? colors.accent
            : n.connected
            ? colors.success
            : colors.textMuted;
        canvas.drawCircle(at, n.connected || n.mine ? 9 : 6, Paint()..color = color);
      }
    }

    ring(outer, 1, -math.pi / 3);
    ring(inner, 0.62, -math.pi / 6);
    canvas.drawCircle(center, 13, Paint()..color = colors.info);
    final text = TextPainter(
      text: TextSpan(text: you, style: style),
      textDirection: TextDirection.ltr,
    )..layout();
    text.paint(canvas, center + Offset(-text.width / 2, 18));
  }

  @override
  bool shouldRepaint(_MapPainter old) => old.nodes != nodes || old.colors != colors;
}
