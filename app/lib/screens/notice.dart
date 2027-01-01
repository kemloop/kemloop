import 'package:material_ui/material_ui.dart';

import '../brand_icons.dart';
import '../l10n/generated/app_localizations.dart';
import '../theme.dart';

/// A button of a [Notice]. Without [onPressed] it is disabled.
class NoticeAction {
  const NoticeAction(this.label, this.onPressed, {this.key, this.main = true});

  final Key? key;
  final String label;
  final VoidCallback? onPressed;

  /// Whether it does what the notice offers; the other one says no.
  final bool main;
}

/// Something the app offers above the content of a screen: an icon, a title and
/// one short [line]. The [details] open with a touch.
///
/// What a person must know before saying yes, such as who sees what, goes in
/// [line], never only in [details] (docs/brand.md, section 5).
class Notice extends StatefulWidget {
  const Notice({
    super.key,
    required this.icon,
    required this.title,
    required this.line,
    this.details = const [],
    this.actions = const [],
    this.working = false,
    this.progress,
    this.margin = const EdgeInsets.fromLTRB(16, 16, 16, 0),
  });

  final IconData icon;
  final String title;
  final String line;

  /// Paragraphs, or [NoticeList]s.
  final List<Widget> details;
  final List<NoticeAction> actions;

  /// Shows a bar instead of the actions, filled up to [progress] if it is known.
  final bool working;
  final double? progress;
  final EdgeInsets margin;

  @override
  State<Notice> createState() => _NoticeState();
}

class _NoticeState extends State<Notice> {
  bool _open = false;

  void _toggle() => setState(() => _open = !_open);

  @override
  Widget build(BuildContext context) => LayoutBuilder(
    builder: (context, box) => _card(context, box.maxWidth - widget.margin.horizontal >= 600),
  );

  /// In a [wide] window the actions share the row of the title.
  Widget _card(BuildContext context, bool wide) {
    final l = AppLocalizations.of(context);
    final text = Theme.of(context).textTheme;
    final c = BrandColors.of(context);
    final muted = text.bodyMedium!.copyWith(color: c.textMuted);
    final more = widget.details.isNotEmpty;
    final large = MediaQuery.textScalerOf(context).scale(1) > 1.3;
    final beside = wide && !large && !widget.working;

    final header = InkWell(
      onTap: more ? _toggle : null,
      excludeFromSemantics: true,
      child: Padding(
        padding: EdgeInsetsDirectional.fromSTEB(16, 12, more ? 4 : 16, 12),
        child: Row(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            // With large text the room is for the words.
            if (!large) ...[
              DecoratedBox(
                decoration: BoxDecoration(
                  color: c.accentContainer,
                  borderRadius: BorderRadius.circular(12),
                ),
                child: Padding(
                  padding: const EdgeInsets.all(10),
                  child: Icon(widget.icon, size: 20, color: c.accentText),
                ),
              ),
              const SizedBox(width: 12),
            ],
            Expanded(
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Text(widget.title, style: text.titleMedium!.copyWith(height: 1.3)),
                  const SizedBox(height: 2),
                  Text(widget.line, style: muted),
                ],
              ),
            ),
            if (beside && widget.actions.isNotEmpty)
              Padding(
                padding: const EdgeInsetsDirectional.only(start: 16),
                child: SizedBox(width: 176.0 * widget.actions.length, child: _actions(c, false)),
              ),
            if (more)
              Semantics(
                expanded: _open,
                child: IconButton(
                  key: const Key('notice-more'),
                  tooltip: _open ? l.noticeLess : l.noticeMore,
                  onPressed: _toggle,
                  icon: AnimatedRotation(
                    turns: _open ? 0.5 : 0,
                    duration: _duration(context),
                    child: Icon(BrandIcons.chevronDown, size: 20, color: c.textMuted),
                  ),
                ),
              ),
          ],
        ),
      ),
    );

    return Card(
      margin: widget.margin,
      clipBehavior: Clip.antiAlias,
      shape: RoundedRectangleBorder(
        borderRadius: BorderRadius.circular(16),
        side: BorderSide(color: c.border),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          header,
          AnimatedSize(
            duration: _duration(context),
            curve: Curves.easeOut,
            alignment: Alignment.topCenter,
            child: _open && more
                ? Padding(
                    padding: const EdgeInsets.fromLTRB(16, 0, 16, 12),
                    child: DefaultTextStyle.merge(
                      style: text.bodyMedium,
                      child: Column(
                        crossAxisAlignment: CrossAxisAlignment.start,
                        spacing: 8,
                        children: widget.details,
                      ),
                    ),
                  )
                : const SizedBox(width: double.infinity),
          ),
          if (widget.working)
            Padding(
              padding: const EdgeInsets.fromLTRB(16, 4, 16, 16),
              child: LinearProgressIndicator(value: widget.progress),
            )
          else if (!beside && widget.actions.isNotEmpty)
            Padding(padding: const EdgeInsets.fromLTRB(12, 0, 12, 8), child: _actions(c, large)),
        ],
      ),
    );
  }

  /// All of the same size; one below the other with large text.
  Widget _actions(BrandColors c, bool large) {
    final buttons = [
      for (final a in widget.actions)
        FilledButton(
          key: a.key,
          onPressed: a.onPressed,
          style: FilledButton.styleFrom(
            backgroundColor: a.main ? c.accentContainer : c.surfaceRaised,
            foregroundColor: a.main ? c.accentText : c.text,
            textStyle: Theme.of(context).textTheme.titleMedium,
            minimumSize: const Size(64, 40),
            padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 8),
          ),
          child: Text(a.label, textAlign: TextAlign.center),
        ),
    ];
    if (large) {
      return Column(crossAxisAlignment: CrossAxisAlignment.stretch, children: buttons);
    }
    return Row(spacing: 8, children: [for (final b in buttons) Expanded(child: b)]);
  }

  static Duration _duration(BuildContext context) =>
      MediaQuery.disableAnimationsOf(context) ? Duration.zero : const Duration(milliseconds: 200);
}

/// A title and short items below it, in the details of a [Notice].
class NoticeList extends StatelessWidget {
  const NoticeList({super.key, required this.title, required this.items});

  final String title;
  final List<String> items;

  @override
  Widget build(BuildContext context) => Column(
    crossAxisAlignment: CrossAxisAlignment.start,
    spacing: 4,
    children: [
      Text(title, style: Theme.of(context).textTheme.titleSmall),
      for (final item in items)
        Row(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            const Text('•  '),
            Expanded(child: Text(item)),
          ],
        ),
    ],
  );
}
