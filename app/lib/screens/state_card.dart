import 'package:material_ui/material_ui.dart';

import '../brand_icons.dart';
import '../theme.dart';

/// A dot, a word and one line that explains it.
class StateCard extends StatelessWidget {
  const StateCard({super.key, required this.color, required this.word, required this.explanation});

  final Color color;
  final String word;
  final String explanation;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    return Semantics(
      liveRegion: true,
      child: Card(
        margin: EdgeInsets.zero,
        child: Padding(
          padding: const EdgeInsets.all(20),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Row(
                children: [
                  DecoratedBox(
                    decoration: BoxDecoration(color: color, shape: BoxShape.circle),
                    child: const SizedBox.square(dimension: 14),
                  ),
                  const SizedBox(width: 12),
                  Expanded(child: Text(word, style: theme.textTheme.headlineSmall)),
                ],
              ),
              const SizedBox(height: 8),
              Text(explanation),
            ],
          ),
        ),
      ),
    );
  }
}

/// A warning, and what to do about it.
class NoticeCard extends StatelessWidget {
  const NoticeCard({super.key, required this.text, this.action});

  final String text;
  final Widget? action;

  @override
  Widget build(BuildContext context) {
    return Card(
      margin: const EdgeInsets.only(bottom: 8),
      shape: RoundedRectangleBorder(
        borderRadius: BorderRadius.circular(16),
        side: BorderSide(color: BrandColors.of(context).border),
      ),
      child: Padding(
        padding: const EdgeInsets.all(16),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Row(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Icon(BrandIcons.triangleAlert, color: BrandColors.of(context).warning),
                const SizedBox(width: 12),
                Expanded(child: Text(text)),
              ],
            ),
            if (action != null) ...[
              const SizedBox(height: 12),
              Align(alignment: AlignmentDirectional.centerEnd, child: action),
            ],
          ],
        ),
      ),
    );
  }
}
