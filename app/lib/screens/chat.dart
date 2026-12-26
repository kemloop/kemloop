import 'package:material_ui/material_ui.dart';

import '../brand_icons.dart';
import '../core.dart';
import '../l10n/generated/app_localizations.dart';
import '../messenger.dart';
import '../theme.dart';
import 'add_contact.dart';
import 'chats.dart';
import 'contact.dart';

/// The conversation with one person. The chat itself is created when the
/// first message is sent, so opening a contact who has not used Kemloop yet
/// costs nothing.
class ChatScreen extends StatefulWidget {
  const ChatScreen({
    super.key,
    required this.core,
    required this.messenger,
    required this.address,
    this.contact,
    this.chatId,
  });

  final Core core;
  final Messenger messenger;
  final String address;
  final Contact? contact;
  final String? chatId;

  @override
  State<ChatScreen> createState() => _ChatScreenState();
}

class _ChatScreenState extends State<ChatScreen> {
  late String? _chat = widget.chatId;
  late Contact? _contact = widget.contact;
  List<ChatLine> _lines = const [];
  bool _active = true;
  bool _sending = false;
  int _seen = 0;
  final _text = TextEditingController();

  String get _name => _contact?.name ?? shortAddress(widget.address);

  @override
  void initState() {
    super.initState();
    _seen = widget.messenger.revision;
    widget.messenger.addListener(_messengerChanged);
    _load();
  }

  @override
  void dispose() {
    widget.messenger.removeListener(_messengerChanged);
    _text.dispose();
    super.dispose();
  }

  void _messengerChanged() {
    if (widget.messenger.revision != _seen) {
      _seen = widget.messenger.revision;
      _load();
    }
  }

  Future<void> _load() async {
    var chat = _chat;
    // A chat may have started on the other side since this screen opened.
    if (chat == null) {
      final chats = await widget.core.chats();
      for (final c in chats) {
        if (c.active && c.members.length == 1 && c.members.first == widget.address) {
          chat = c.id;
          break;
        }
      }
    }
    if (chat == null) return;
    final lines = await widget.core.chatLines(chat);
    final summary = (await widget.core.chats()).where((c) => c.id == chat).firstOrNull;
    await widget.core.markRead(chat);
    if (!mounted) return;
    setState(() {
      _chat = chat;
      _lines = lines;
      _active = summary?.active ?? true;
    });
  }

  Future<void> _send() async {
    final l = AppLocalizations.of(context);
    final text = _text.text.trim();
    if (text.isEmpty || _sending) return;
    setState(() => _sending = true);
    try {
      final chat = _chat ?? await widget.core.openChat(widget.address);
      _chat = chat;
      await widget.core.sendText(chat, text);
      _text.clear();
      widget.messenger.changed();
      await _load();
    } on CoreException catch (e) {
      if (!mounted) return;
      final message = switch (e.failure) {
        CoreFailure.unreachable => l.errorUnreachable(_name),
        CoreFailure.noNetwork || CoreFailure.network => l.errorNetwork,
        _ => l.errorGeneric,
      };
      ScaffoldMessenger.of(context).showSnackBar(SnackBar(content: Text(message)));
    } finally {
      if (mounted) setState(() => _sending = false);
    }
  }

  Future<void> _info() async {
    final contact = _contact;
    if (contact == null) {
      final added = await Navigator.of(context).push<Contact>(
        MaterialPageRoute(
          builder: (_) => AddContactScreen(core: widget.core, initialLink: widget.address),
        ),
      );
      if (added != null && mounted) setState(() => _contact = added);
      return;
    }
    final removed = await Navigator.of(context).push<bool>(
      MaterialPageRoute(
        builder: (_) => ContactScreen(core: widget.core, contact: contact),
      ),
    );
    if (!mounted) return;
    if (removed == true) {
      Navigator.of(context).pop();
      return;
    }
    final updated = (await widget.core.contacts())
        .where((c) => c.address == widget.address)
        .firstOrNull;
    if (mounted) setState(() => _contact = updated);
  }

  @override
  Widget build(BuildContext context) {
    final l = AppLocalizations.of(context);
    return Scaffold(
      appBar: AppBar(
        title: Text(_name),
        actions: [
          IconButton(
            icon: Icon(_contact == null ? BrandIcons.userPlus : BrandIcons.info),
            tooltip: _contact == null ? l.addContact : l.contactInfo,
            onPressed: _info,
          ),
        ],
      ),
      body: Column(
        children: [
          NetworkBanner(messenger: widget.messenger),
          Expanded(
            child: _lines.isEmpty
                ? Center(
                    child: Padding(
                      padding: const EdgeInsets.all(32),
                      child: Text(l.chatEmpty(_name), textAlign: TextAlign.center),
                    ),
                  )
                : ListView.builder(
                    reverse: true,
                    padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 8),
                    itemCount: _lines.length,
                    itemBuilder: (context, i) =>
                        _LineView(line: _lines[_lines.length - 1 - i], name: _name),
                  ),
          ),
          if (_active)
            SafeArea(
              top: false,
              child: Padding(
                padding: const EdgeInsets.fromLTRB(12, 4, 8, 8),
                child: Row(
                  children: [
                    Expanded(
                      child: TextField(
                        key: const Key('message'),
                        controller: _text,
                        minLines: 1,
                        maxLines: 5,
                        textCapitalization: TextCapitalization.sentences,
                        decoration: InputDecoration(
                          hintText: l.messageHint,
                          border: const OutlineInputBorder(),
                        ),
                      ),
                    ),
                    const SizedBox(width: 8),
                    IconButton.filled(
                      key: const Key('send'),
                      icon: _sending
                          ? const SizedBox.square(
                              dimension: 20,
                              child: CircularProgressIndicator(strokeWidth: 2),
                            )
                          : const Icon(BrandIcons.send),
                      tooltip: l.send,
                      onPressed: _sending ? null : _send,
                    ),
                  ],
                ),
              ),
            ),
        ],
      ),
    );
  }
}

class _LineView extends StatelessWidget {
  const _LineView({required this.line, required this.name});

  final ChatLine line;
  final String name;

  @override
  Widget build(BuildContext context) {
    final l = AppLocalizations.of(context);
    final theme = Theme.of(context);
    if (line.kind != ChatLineKind.text) {
      final warning = line.kind == ChatLineKind.devicesChanged;
      final text = switch (line.kind) {
        ChatLineKind.started => l.noticeStarted,
        ChatLineKind.added => l.noticeAdded(shortAddress(line.from)),
        ChatLineKind.removed => l.noticeRemoved(shortAddress(line.from)),
        ChatLineKind.removedMe => l.noticeRemovedMe,
        ChatLineKind.devicesChanged => l.noticeDevicesChanged(name),
        ChatLineKind.text => '',
      };
      return Padding(
        padding: const EdgeInsets.symmetric(vertical: 8),
        child: Row(
          mainAxisAlignment: MainAxisAlignment.center,
          children: [
            if (warning) ...[
              Icon(BrandIcons.triangleAlert, color: BrandColors.of(context).warning, size: 20),
              const SizedBox(width: 8),
            ],
            Flexible(
              child: Text(
                text,
                textAlign: TextAlign.center,
                style: theme.textTheme.bodySmall?.copyWith(
                  color: warning ? BrandColors.of(context).warning : null,
                ),
              ),
            ),
          ],
        ),
      );
    }
    final mine = line.outgoing;
    final color = mine
        ? theme.colorScheme.primaryContainer
        : theme.colorScheme.surfaceContainerHigh;
    return Align(
      alignment: mine ? Alignment.centerRight : Alignment.centerLeft,
      child: ConstrainedBox(
        constraints: BoxConstraints(maxWidth: MediaQuery.of(context).size.width * 0.8),
        child: Card(
          color: color,
          margin: const EdgeInsets.symmetric(vertical: 3),
          child: Padding(
            padding: const EdgeInsets.fromLTRB(12, 8, 12, 6),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.end,
              children: [
                Align(
                  alignment: Alignment.centerLeft,
                  widthFactor: 1,
                  child: SelectableText(line.text, style: theme.textTheme.bodyLarge),
                ),
                const SizedBox(height: 2),
                Text(formatTime(context, line.at), style: theme.textTheme.labelSmall),
              ],
            ),
          ),
        ),
      ),
    );
  }
}
