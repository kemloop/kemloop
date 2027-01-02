import 'package:material_ui/material_ui.dart';

/// Two buttons that go together: half the width each and the same height
/// (docs/brand.md, section 5). Where their texts may not fit, one goes below the
/// other, with the same width.
class ButtonPair extends StatelessWidget {
  const ButtonPair(this.first, this.second, {super.key, this.always = false});

  final Widget first;
  final Widget second;

  /// Side by side at any size and over the whole width, for short texts in a
  /// [OneLine].
  final bool always;

  /// Enough for the longest pair of the app, with text of normal size.
  static const room = 500.0;

  @override
  Widget build(BuildContext context) {
    if (always) return _row();
    final room = MediaQuery.textScalerOf(context).scale(ButtonPair.room);
    return Center(
      heightFactor: 1,
      child: ConstrainedBox(
        constraints: BoxConstraints(maxWidth: room),
        child: LayoutBuilder(
          builder: (context, box) => box.maxWidth >= room
              ? _row()
              : Column(
                  mainAxisSize: MainAxisSize.min,
                  crossAxisAlignment: CrossAxisAlignment.stretch,
                  children: [first, const SizedBox(height: 12), second],
                ),
        ),
      ),
    );
  }

  Widget _row() => IntrinsicHeight(
    child: Row(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        Expanded(child: first),
        const SizedBox(width: 12),
        Expanded(child: second),
      ],
    ),
  );
}

/// The text of a button that always shares its row: smaller if it does not fit.
class OneLine extends StatelessWidget {
  const OneLine(this.text, {super.key});

  final String text;

  @override
  Widget build(BuildContext context) =>
      FittedBox(fit: BoxFit.scaleDown, child: Text(text, maxLines: 1));
}
