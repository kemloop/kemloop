import 'package:flutter/services.dart';
import 'package:material_ui/material_ui.dart';

import '../brand_icons.dart';
import '../core.dart';
import '../l10n/generated/app_localizations.dart';
import '../theme.dart';

/// What the user picked in the menu of a message.
enum MessageAction { copy, edit, delete }

/// Opens its menu with a long press or the right button of a mouse.
class MessageMenu extends StatelessWidget {
  const MessageMenu({super.key, required this.line, required this.onAction, required this.child});

  final ChatLine line;
  final void Function(MessageAction action) onAction;
  final Widget child;

  Future<void> _open(BuildContext context) async {
    final l = AppLocalizations.of(context);
    final error = BrandColors.of(context).error;
    Widget item(BuildContext context, MessageAction action, IconData icon, String text) {
      final color = action == MessageAction.delete ? error : null;
      return ListTile(
        leading: Icon(icon, color: color),
        title: Text(text, style: TextStyle(color: color)),
        onTap: () => Navigator.pop(context, action),
      );
    }

    final action = await showModalBottomSheet<MessageAction>(
      context: context,
      showDragHandle: true,
      builder: (context) => SafeArea(
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            if (line.file == null)
              item(context, MessageAction.copy, BrandIcons.copy, l.messageCopy),
            if (line.canChange) ...[
              if (line.file == null)
                item(context, MessageAction.edit, BrandIcons.pencil, l.messageEdit),
              item(context, MessageAction.delete, BrandIcons.trash2, l.messageDelete),
            ],
          ],
        ),
      ),
    );
    if (action == MessageAction.copy) {
      await Clipboard.setData(ClipboardData(text: line.text));
    } else if (action != null) {
      onAction(action);
    }
  }

  @override
  Widget build(BuildContext context) {
    // Of a file, only the user's own have something to do: delete them.
    if (line.deleted || (line.file != null && !line.canChange)) return child;
    return GestureDetector(
      onLongPress: () => _open(context),
      onSecondaryTap: () => _open(context),
      child: child,
    );
  }
}

/// Asks before deleting a message, also for [name]. What they already copied
/// cannot be taken back (ADR 0027), and the question says so.
Future<bool> confirmDelete(BuildContext context, String name) async {
  final l = AppLocalizations.of(context);
  final ok = await showDialog<bool>(
    context: context,
    builder: (context) => AlertDialog(
      scrollable: true,
      title: Text(l.deleteQuestion),
      content: Text(l.deleteExplanation(name)),
      actions: [
        TextButton(onPressed: () => Navigator.pop(context, false), child: Text(l.cancel)),
        FilledButton(
          style: destructiveButtonStyle(context),
          onPressed: () => Navigator.pop(context, true),
          child: Text(l.messageDelete),
        ),
      ],
    ),
  );
  return ok == true;
}

/// Above the text field while a message is being edited.
class EditingBar extends StatelessWidget {
  const EditingBar({super.key, required this.text, required this.onCancel});

  /// What the message said.
  final String text;
  final VoidCallback onCancel;

  @override
  Widget build(BuildContext context) {
    final l = AppLocalizations.of(context);
    final theme = Theme.of(context);
    return Padding(
      padding: const EdgeInsets.fromLTRB(16, 0, 0, 4),
      child: Row(
        children: [
          Icon(BrandIcons.pencil, size: 18, color: theme.colorScheme.primary),
          const SizedBox(width: 12),
          Expanded(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text(l.editing, style: theme.textTheme.labelLarge),
                Text(
                  text,
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: theme.textTheme.bodySmall,
                ),
              ],
            ),
          ),
          IconButton(icon: const Icon(BrandIcons.circleX), tooltip: l.cancel, onPressed: onCancel),
        ],
      ),
    );
  }
}
