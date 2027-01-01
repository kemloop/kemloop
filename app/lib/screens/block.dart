import 'package:material_ui/material_ui.dart';

import '../brand_icons.dart';
import '../core.dart';
import '../l10n/generated/app_localizations.dart';
import '../messenger.dart';
import '../theme.dart';
import 'chats.dart';

/// Asks, and blocks [address] (ADR 0021). Returns whether it did. The chat with
/// them is no longer in the list, so the screen that shows it has to close.
Future<bool> blockPerson(BuildContext context, Core core, String address, String name) async {
  final l = AppLocalizations.of(context);
  final messages = ScaffoldMessenger.of(context);
  final ok = await showDialog<bool>(
    context: context,
    builder: (context) => AlertDialog(
      scrollable: true,
      title: Text(l.blockQuestion(name)),
      content: Text(l.blockExplanation),
      actions: [
        TextButton(onPressed: () => Navigator.pop(context, false), child: Text(l.cancel)),
        FilledButton(
          style: destructiveButtonStyle(context),
          onPressed: () => Navigator.pop(context, true),
          child: Text(l.block),
        ),
      ],
    ),
  );
  if (ok != true) return false;
  try {
    await core.block(address);
  } on CoreException {
    messages.showSnackBar(SnackBar(content: Text(l.errorGeneric)));
    return false;
  }
  messages.showSnackBar(SnackBar(content: Text(l.blockDone(name))));
  return true;
}

/// Above a chat with someone who is not a contact.
class StrangerBar extends StatelessWidget {
  const StrangerBar({super.key, required this.onBlock, required this.onAdd});

  final VoidCallback onBlock;
  final VoidCallback onAdd;

  @override
  Widget build(BuildContext context) {
    final l = AppLocalizations.of(context);
    return Material(
      color: Theme.of(context).colorScheme.surfaceContainerHigh,
      child: Padding(
        padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 4),
        child: SizedBox(
          width: double.infinity,
          child: Wrap(
            alignment: WrapAlignment.spaceBetween,
            crossAxisAlignment: WrapCrossAlignment.center,
            children: [
              Text(l.notAContact),
              Wrap(
                children: [
                  TextButton.icon(
                    key: const Key('block'),
                    style: TextButton.styleFrom(foregroundColor: BrandColors.of(context).error),
                    onPressed: onBlock,
                    icon: const Icon(BrandIcons.ban, size: 20),
                    label: Text(l.block),
                  ),
                  TextButton.icon(
                    onPressed: onAdd,
                    icon: const Icon(BrandIcons.userPlus, size: 20),
                    label: Text(l.addContact),
                  ),
                ],
              ),
            ],
          ),
        ),
      ),
    );
  }
}

/// The people blocked, each with a button to undo it.
class BlockedScreen extends StatefulWidget {
  const BlockedScreen({super.key, required this.core, required this.messenger});

  final Core core;
  final Messenger messenger;

  @override
  State<BlockedScreen> createState() => _BlockedScreenState();
}

class _BlockedScreenState extends State<BlockedScreen> {
  List<BlockedPerson>? _people;
  bool _failed = false;

  @override
  void initState() {
    super.initState();
    _load();
  }

  Future<void> _load() async {
    try {
      final people = await widget.core.blocked();
      if (mounted) setState(() => _people = people);
    } on CoreException {
      if (mounted) setState(() => _failed = true);
    }
  }

  Future<void> _unblock(String address) async {
    final l = AppLocalizations.of(context);
    try {
      await widget.core.unblock(address);
    } on CoreException {
      if (!mounted) return;
      ScaffoldMessenger.of(context).showSnackBar(SnackBar(content: Text(l.errorGeneric)));
      return;
    }
    // Their chat is back in the list.
    widget.messenger.changed();
    await _load();
  }

  @override
  Widget build(BuildContext context) {
    final l = AppLocalizations.of(context);
    final people = _people;
    return Scaffold(
      appBar: AppBar(title: Text(l.blockedPeople)),
      body: people == null
          ? Center(child: _failed ? Text(l.errorGeneric) : const CircularProgressIndicator())
          : ListView(
              children: [
                Padding(
                  padding: const EdgeInsets.all(16),
                  child: Text(people.isEmpty ? l.blockedNone : l.blockedHelp),
                ),
                for (final p in people)
                  Padding(
                    padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 4),
                    // With large text the button goes below the name.
                    child: Wrap(
                      key: Key(p.address),
                      alignment: WrapAlignment.spaceBetween,
                      crossAxisAlignment: WrapCrossAlignment.center,
                      children: [
                        Column(
                          crossAxisAlignment: CrossAxisAlignment.start,
                          children: [
                            Text(
                              p.name ?? shortAddress(p.address),
                              style: Theme.of(context).textTheme.titleMedium,
                            ),
                            if (p.name == null) Text(l.notAContact),
                          ],
                        ),
                        TextButton(onPressed: () => _unblock(p.address), child: Text(l.unblock)),
                      ],
                    ),
                  ),
              ],
            ),
    );
  }
}
