import 'dart:async';

import 'package:material_ui/material_ui.dart';

import '../brand_icons.dart';
import '../core.dart';
import '../l10n/generated/app_localizations.dart';
import '../messenger.dart';
import '../theme.dart';
import '../wallet.dart' show WalletController;
import 'add_contact.dart';
import 'attach.dart';
import 'block.dart';
import 'chat_file.dart';
import 'chats.dart';
import 'contact.dart';
import 'message_menu.dart';
import 'pay.dart';
import 'wallet_screen.dart';

/// The conversation with one person. A message shows as soon as it is written,
/// and its mark tells how far it got. The chat itself is created when the first
/// one is sent, so opening a contact who has not used Kemloop yet costs nothing.
class ChatScreen extends StatefulWidget {
  const ChatScreen({
    super.key,
    required this.core,
    required this.messenger,
    required this.wallet,
    required this.address,
    this.contact,
    this.chatId,
    this.draft = '',
  });

  final Core core;
  final Messenger messenger;
  final WalletController wallet;
  final String address;
  final Contact? contact;
  final String? chatId;

  /// What is already written, for the user to send.
  final String draft;

  @override
  State<ChatScreen> createState() => _ChatScreenState();
}

class _ChatScreenState extends State<ChatScreen> {
  late String? _chat = widget.chatId;
  late Contact? _contact = widget.contact;
  List<ChatLine> _lines = const [];
  bool _active = true;
  int _seen = 0;
  int _loads = 0;
  late final _text = TextEditingController(text: widget.draft);
  final _focus = FocusNode();

  /// The message being edited, and what was written before starting.
  ChatLine? _editing;
  String _draft = '';

  /// Chat accounts, which have no wallet; null until they are known.
  Set<String>? _accounts;

  String get _name => _contact?.name ?? shortAddress(widget.address);

  @override
  void initState() {
    super.initState();
    _seen = widget.messenger.revision;
    widget.messenger.addListener(_messengerChanged);
    widget.messenger.chatOpened();
    _load();
    _loadAccounts();
  }

  @override
  void dispose() {
    widget.messenger.removeListener(_messengerChanged);
    widget.messenger.chatClosed();
    _text.dispose();
    _focus.dispose();
    super.dispose();
  }

  void _messengerChanged() {
    if (widget.messenger.revision != _seen) {
      _seen = widget.messenger.revision;
      _load();
    }
  }

  Future<void> _load() async {
    final load = ++_loads;
    try {
      final chats = await widget.core.chats();
      // The chat may have started on the other side since this screen opened,
      // and it gets another id when its first message is sent.
      final summary =
          chats.where((c) => c.id == _chat).firstOrNull ??
          chats
              .where((c) => c.active && c.members.length == 1 && c.members.first == widget.address)
              .firstOrNull;
      if (summary == null) {
        // The only message, which had not been sent, was deleted.
        if (mounted && load == _loads) {
          setState(() {
            _chat = null;
            _lines = const [];
          });
        }
        return;
      }
      final lines = await widget.core.chatLines(summary.id);
      if (!mounted || load != _loads) return;
      final editing = _editing;
      setState(() {
        if (editing != null && _chat != summary.id) {
          // The chat started meanwhile, and its lines have other numbers.
          _editing = lines
              .where((e) => e.canChange && e.at == editing.at && e.text == editing.text)
              .firstOrNull;
        }
        _chat = summary.id;
        _lines = lines;
        _active = summary.active;
      });
      if (editing != null && _editing == null) _stopEditing();
      if (!widget.messenger.visible) return;
      await widget.core.markRead(summary.id);
      // Tells the other person that their messages were read.
      if (mounted) await widget.messenger.deliver();
    } on CoreException {
      // The chat got its final id in between; the change that follows loads it.
    }
  }

  Future<void> _loadAccounts() async {
    try {
      final accounts = await widget.wallet.accounts();
      if (mounted) setState(() => _accounts = {...accounts, widget.address});
    } on CoreException {
      // Without them no message offers to pay.
    }
  }

  /// The wallets that a received message names, to pay them with one touch.
  List<String> _walletsIn(ChatLine line) {
    final accounts = _accounts;
    if (accounts == null || line.outgoing || line.kind != ChatLineKind.text) return const [];
    final own = widget.wallet.wallets.map((w) => w.address);
    return widget.core
        .walletsIn(line.text)
        .where((a) => !accounts.contains(a) && !own.contains(a))
        .toList();
  }

  /// Opens the payment with everything but the amount. Who has no wallet gets one.
  Future<void> _pay(String to) async {
    final l = AppLocalizations.of(context);
    try {
      if (widget.wallet.wallets.isEmpty) await widget.wallet.load();
      if (widget.wallet.current == null) await widget.wallet.create();
    } on CoreException catch (e) {
      if (!mounted) return;
      ScaffoldMessenger.of(context)
          .showSnackBar(SnackBar(content: Text(walletError(l, e.failure))));
      return;
    }
    if (mounted) await PayScreen.open(context, widget.wallet, to: to);
  }

  Future<void> _send() async {
    final l = AppLocalizations.of(context);
    final text = _text.text.trim();
    if (text.isEmpty) return;
    final editing = _editing;
    if (editing != null) return _edit(editing, text);
    _text.clear();
    try {
      _chat = await widget.core.queueText(widget.address, _chat, text);
      widget.messenger.changed();
      await widget.messenger.deliver();
    } on CoreException {
      if (!mounted) return;
      // It could not even be stored: give the text back.
      if (_text.text.isEmpty) _text.text = text;
      ScaffoldMessenger.of(context).showSnackBar(SnackBar(content: Text(l.errorGeneric)));
    }
  }

  Future<void> _attach() async {
    final chat = await attachTo(
      context,
      core: widget.core,
      address: widget.address,
      name: _name,
      chat: _chat,
    );
    if (chat == null || !mounted) return;
    _chat = chat;
    widget.messenger.changed();
    await widget.messenger.deliver();
  }

  void _startEditing(ChatLine line) {
    if (_editing == null) _draft = _text.text;
    setState(() => _editing = line);
    _text.text = line.text;
    _focus.requestFocus();
  }

  void _stopEditing() {
    setState(() => _editing = null);
    _text.text = _draft;
    _draft = '';
  }

  Future<void> _edit(ChatLine line, String text) async {
    if (await _change(() => widget.core.editMessage(_chat!, line.seq, text)) && mounted) {
      _stopEditing();
    }
  }

  Future<void> _delete(ChatLine line) async {
    final chat = _chat!;
    if (!await confirmDelete(context, _name) || !mounted) return;
    if (await _change(() => widget.core.deleteMessage(chat, line.seq)) &&
        mounted &&
        _editing?.seq == line.seq) {
      _stopEditing();
    }
  }

  /// Changes a message here, and lets it reach the other person by itself.
  Future<bool> _change(Future<void> Function() change) async {
    final l = AppLocalizations.of(context);
    try {
      await change();
    } on CoreException {
      if (mounted) {
        ScaffoldMessenger.of(context).showSnackBar(SnackBar(content: Text(l.errorGeneric)));
      }
      return false;
    }
    widget.messenger.changed();
    unawaited(widget.messenger.deliver());
    return true;
  }

  Future<void> _retry() => _sendLater(() => widget.core.retryUnsent(_chat));

  Future<void> _sendAgain() => _sendLater(() => widget.core.sendAgain(_chat!));

  Future<void> _sendLater(Future<void> Function() queue) async {
    try {
      await queue();
    } on CoreException {
      return;
    }
    widget.messenger.changed();
    // Without a connection there is nothing to send with: look for one first.
    await widget.messenger.refresh();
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
    final gone = await Navigator.of(context).push<bool>(
      MaterialPageRoute(
        builder: (_) => ContactScreen(core: widget.core, contact: contact),
      ),
    );
    if (!mounted) return;
    if (gone == true) {
      Navigator.of(context).pop();
      return;
    }
    final updated = (await widget.core.contacts())
        .where((c) => c.address == widget.address)
        .firstOrNull;
    if (mounted) setState(() => _contact = updated);
  }

  Future<void> _block() async {
    if (await blockPerson(context, widget.core, widget.address, _name) && mounted) {
      Navigator.of(context).pop();
    }
  }

  @override
  Widget build(BuildContext context) {
    final lastExpired = _lines.where((e) => e.state == LineState.expired).lastOrNull?.seq;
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
          if (_contact == null) StrangerBar(onBlock: _block, onAdd: _info),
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
                    itemBuilder: (context, i) {
                      final line = _lines[_lines.length - 1 - i];
                      return _LineView(
                        line: line,
                        name: _name,
                        stranger: _contact == null,
                        onRetry: _retry,
                        onAction: (action) => switch (action) {
                          MessageAction.copy => null,
                          MessageAction.edit => _startEditing(line),
                          MessageAction.delete => _delete(line),
                        },
                        // Once, below the last one: it is about all of them.
                        onSendAgain: line.seq == lastExpired ? _sendAgain : null,
                        wallets: _walletsIn(line),
                        onPay: _pay,
                      );
                    },
                  ),
          ),
          if (_active && _editing != null) EditingBar(text: _editing!.text, onCancel: _stopEditing),
          if (_active)
            SafeArea(
              top: false,
              child: Padding(
                padding: const EdgeInsets.fromLTRB(12, 4, 8, 8),
                child: Row(
                  children: [
                    if (_editing == null)
                      IconButton(
                        key: const Key('attach'),
                        icon: const Icon(BrandIcons.plus),
                        tooltip: l.attach,
                        onPressed: _attach,
                      ),
                    Expanded(
                      child: TextField(
                        key: const Key('message'),
                        controller: _text,
                        focusNode: _focus,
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
                      icon: Icon(_editing == null ? BrandIcons.send : BrandIcons.check),
                      tooltip: _editing == null ? l.send : l.save,
                      onPressed: _send,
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
  const _LineView({
    required this.line,
    required this.name,
    required this.stranger,
    required this.onRetry,
    required this.onAction,
    required this.onSendAgain,
    required this.wallets,
    required this.onPay,
  });

  final ChatLine line;
  final String name;

  /// [name] is not a contact.
  final bool stranger;
  final VoidCallback onRetry;
  final void Function(MessageAction action) onAction;

  /// Given to the line that tells that messages were not confirmed.
  final VoidCallback? onSendAgain;

  /// Wallets in the message that can be paid.
  final List<String> wallets;
  final void Function(String wallet) onPay;

  @override
  Widget build(BuildContext context) {
    final l = AppLocalizations.of(context);
    final theme = Theme.of(context);
    if (line.kind != ChatLineKind.text) {
      final warning = line.kind == ChatLineKind.devicesChanged || line.kind == ChatLineKind.renewed;
      final text = switch (line.kind) {
        ChatLineKind.started => l.noticeStarted,
        ChatLineKind.added => l.noticeAdded(shortAddress(line.from)),
        ChatLineKind.removed => l.noticeRemoved(shortAddress(line.from)),
        ChatLineKind.removedMe => l.noticeRemovedMe,
        ChatLineKind.devicesChanged => l.noticeDevicesChanged(name),
        ChatLineKind.renewed => l.noticeRenewed(name),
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
    final again = onSendAgain != null;
    final card = Card(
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
              child: line.deleted
                  ? Text(
                      l.messageDeleted,
                      style: theme.textTheme.bodyMedium?.copyWith(
                        color: BrandColors.of(context).textMuted,
                        fontStyle: FontStyle.italic,
                      ),
                    )
                  : line.file != null
                  ? ChatFileView(
                      file: line.file!,
                      at: line.at,
                      sender: mine ? l.attachPhoto : name,
                      hidden: stranger && !mine,
                    )
                  : Text(line.text, style: theme.textTheme.bodyLarge),
            ),
            for (final w in wallets)
              Padding(
                padding: const EdgeInsets.symmetric(vertical: 6),
                child: FilledButton.icon(
                  key: Key('pay-$w'),
                  onPressed: () => onPay(w),
                  icon: const Icon(BrandIcons.arrowUpRight, size: 20),
                  label: Text(
                    wallets.length == 1
                        ? l.walletPayFromChat
                        : l.walletPayFromChatTo(shortAddress(w)),
                  ),
                ),
              ),
            const SizedBox(height: 2),
            Row(
              mainAxisSize: MainAxisSize.min,
              children: [
                if (line.edited) ...[
                  Text(l.messageEdited, style: theme.textTheme.labelSmall),
                  const SizedBox(width: 6),
                ],
                Text(formatTime(context, line.at), style: theme.textTheme.labelSmall),
                if (line.state != null) ...[
                  const SizedBox(width: 4),
                  LineStateIcon(state: line.state!),
                ],
              ],
            ),
          ],
        ),
      ),
    );
    final bubble = MessageMenu(line: line, onAction: onAction, child: card);
    return Align(
      alignment: mine ? Alignment.centerRight : Alignment.centerLeft,
      child: ConstrainedBox(
        constraints: BoxConstraints(maxWidth: MediaQuery.of(context).size.width * 0.8),
        child: !line.notSent && !again
            ? bubble
            : Column(
                crossAxisAlignment: CrossAxisAlignment.end,
                children: [
                  bubble,
                  Wrap(
                    alignment: WrapAlignment.end,
                    crossAxisAlignment: WrapCrossAlignment.center,
                    children: [
                      Text(
                        again
                            ? l.expiredNotice(name)
                            : line.state == LineState.unreachable
                            ? l.errorUnreachable(name)
                            : l.notSent,
                        textAlign: TextAlign.end,
                        style: theme.textTheme.bodySmall?.copyWith(
                          color: again
                              ? BrandColors.of(context).textMuted
                              : BrandColors.of(context).error,
                        ),
                      ),
                      TextButton.icon(
                        onPressed: onSendAgain ?? onRetry,
                        style: TextButton.styleFrom(
                          textStyle: theme.textTheme.bodySmall?.copyWith(
                            fontWeight: FontWeight.w600,
                          ),
                        ),
                        icon: const Icon(BrandIcons.refreshCw, size: 14),
                        label: Text(again ? l.sendAgain : l.retry),
                      ),
                    ],
                  ),
                ],
              ),
      ),
    );
  }
}

/// How far a sent message got: a clock while it waits, one check when it is on
/// the network, two when it is on the other device, and two blue ones when it
/// was read. If nobody confirmed it in three days, a warning.
class LineStateIcon extends StatelessWidget {
  const LineStateIcon({super.key, required this.state, this.size = 16});

  final LineState state;
  final double size;

  @override
  Widget build(BuildContext context) {
    final l = AppLocalizations.of(context);
    final brand = BrandColors.of(context);
    final (icon, color, label) = switch (state) {
      LineState.queued => (BrandIcons.clock, brand.textMuted, l.stateQueued),
      LineState.failed ||
      LineState.unreachable => (BrandIcons.triangleAlert, brand.error, l.notSent),
      LineState.sent => (BrandIcons.check, brand.textMuted, l.stateSent),
      LineState.expired => (BrandIcons.triangleAlert, brand.warning, l.stateExpired),
      LineState.delivered => (BrandIcons.checkCheck, brand.textMuted, l.stateDelivered),
      LineState.read => (BrandIcons.checkCheck, brand.info, l.stateRead),
    };
    return Icon(icon, color: color, size: size, semanticLabel: label);
  }
}
