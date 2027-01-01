import 'dart:math' as math;

import 'package:intl/intl.dart';
import 'package:material_ui/material_ui.dart';

import '../brand_icons.dart';
import '../core.dart';
import '../invite.dart';
import '../l10n/generated/app_localizations.dart';
import '../messenger.dart';
import '../node.dart';
import '../notifications.dart';
import '../theme.dart';
import '../update.dart';
import '../wallet.dart' show WalletController;
import 'add_contact.dart';
import 'chat.dart';
import 'global.dart';
import 'notices.dart';
import 'my_code.dart';
import 'update_card.dart';
import 'voice_note.dart';

/// One row of the list: a contact, a chat, or both.
class _Row {
  _Row({required this.address, this.contact, this.chat});

  final String address;
  final Contact? contact;
  final ChatSummary? chat;
}

/// The chat list: every contact, with the last message of the chat with them
/// first, and chats with people who are not contacts yet.
class ChatsScreen extends StatefulWidget {
  const ChatsScreen({
    super.key,
    required this.core,
    required this.messenger,
    required this.wallet,
    required this.node,
    required this.updates,
    required this.notices,
    required this.onOpenNode,
    required this.account,
  });

  final Core core;
  final Messenger messenger;
  final WalletController wallet;
  final NodeController node;
  final UpdateController updates;
  final NotificationController notices;

  /// Shows the node tab.
  final VoidCallback onOpenNode;
  final AccountInfo account;

  @override
  State<ChatsScreen> createState() => ChatsScreenState();
}

class ChatsScreenState extends State<ChatsScreen> {
  late Future<List<_Row>> _rows = _load();
  int _seen = 0;

  @override
  void initState() {
    super.initState();
    _seen = widget.messenger.revision;
    widget.messenger.addListener(_messengerChanged);
  }

  @override
  void dispose() {
    widget.messenger.removeListener(_messengerChanged);
    super.dispose();
  }

  void _messengerChanged() {
    if (widget.messenger.revision != _seen) {
      _seen = widget.messenger.revision;
      _reload();
    } else {
      setState(() {});
    }
  }

  Future<List<_Row>> _load() async {
    final contacts = await widget.core.contacts();
    final chats = (await widget.core.chats()).where((c) => !c.blocked).toList();
    final rows = <_Row>[];
    final used = <String>{};
    // One-to-one chats, matched to contacts by address.
    final byAddress = <String, ChatSummary>{};
    for (final c in chats) {
      if (c.members.length == 1 && !byAddress.containsKey(c.members.first)) {
        byAddress[c.members.first] = c;
      }
    }
    for (final c in contacts) {
      rows.add(_Row(address: c.address, contact: c, chat: byAddress[c.address]));
      if (byAddress.containsKey(c.address)) used.add(byAddress[c.address]!.id);
    }
    for (final c in chats) {
      if (!used.contains(c.id) && c.members.length == 1) {
        rows.add(_Row(address: c.members.first, chat: c));
      }
    }
    int when(_Row r) => r.chat?.last?.at.millisecondsSinceEpoch ?? 0;
    String name(_Row r) => (r.contact?.name ?? r.address).toLowerCase();
    rows.sort((a, b) {
      final t = when(b).compareTo(when(a));
      return t != 0 ? t : name(a).compareTo(name(b));
    });
    return rows;
  }

  void _reload() {
    if (!mounted) return;
    final next = _load();
    setState(() {
      _rows = next;
    });
  }

  Future<void> _add() async {
    final added = await Navigator.of(context)
        .push<Contact>(MaterialPageRoute(builder: (_) => AddContactScreen(core: widget.core)));
    if (added != null) this.added(added);
  }

  /// Shows that [contact] was added and refreshes the list.
  void added(Contact contact) {
    if (!mounted) return;
    ScaffoldMessenger.of(context).showSnackBar(
      SnackBar(content: Text(AppLocalizations.of(context).contactAdded(contact.name))),
    );
    _reload();
    widget.messenger.contactAdded();
  }

  void _myCode() => Navigator.of(context).push(
    MaterialPageRoute(
      builder: (_) => MyCodeScreen(
        core: widget.core,
        settings: widget.messenger.settings,
        account: widget.account,
      ),
    ),
  );

  void _invite() => inviteFriends(context, widget.account);

  Future<void> _open(_Row r) async {
    await Navigator.of(context).push(
      MaterialPageRoute(
        builder: (_) => ChatScreen(
          core: widget.core,
          messenger: widget.messenger,
          wallet: widget.wallet,
          address: r.address,
          contact: r.contact,
          chatId: r.chat?.id,
        ),
      ),
    );
    _reload();
  }

  String _preview(AppLocalizations l, _Row r) {
    final last = r.chat?.last;
    if (last == null) return l.noMessagesYet;
    return switch (last.kind) {
      ChatLineKind.text => switch (last.file?.kind == ChatFileKind.voice
          ? '${l.voiceNote} (${formatClock(last.file!.duration)})'
          : last.text) {
        final text => last.outgoing ? l.youSaid(text) : text,
      },
      ChatLineKind.devicesChanged || ChatLineKind.renewed => l.noticeDevicesShort,
      ChatLineKind.removedMe => l.noticeRemovedMe,
      _ => l.noticeStarted,
    };
  }

  @override
  Widget build(BuildContext context) {
    final l = AppLocalizations.of(context);
    final theme = Theme.of(context);
    return Scaffold(
      appBar: AppBar(
        title: Text(l.tabChats),
        actions: [
          TextButton.icon(
            key: const Key('invite'),
            onPressed: _invite,
            icon: const Icon(BrandIcons.share2),
            label: Text(l.invite),
          ),
          IconButton(icon: const Icon(BrandIcons.qrCode), tooltip: l.myCode, onPressed: _myCode),
        ],
      ),
      floatingActionButton: FloatingActionButton.extended(
        onPressed: _add,
        icon: const Icon(BrandIcons.userPlus),
        label: Text(l.addContact),
      ),
      body: Column(
        children: [
          // In a small window, or with large text, the notices scroll and
          // leave room for the chats.
          ConstrainedBox(
            constraints: BoxConstraints(maxHeight: MediaQuery.sizeOf(context).height * 0.5),
            child: SingleChildScrollView(
              child: Column(
                children: [
                  UpdateCard(updates: widget.updates),
                  ListenableBuilder(
                    listenable: widget.messenger.settings,
                    // One question at a time.
                    builder: (context, _) => widget.messenger.settings.global == null
                        ? GlobalCard(settings: widget.messenger.settings)
                        : Column(
                            children: [
                              NetworkBanner(
                                messenger: widget.messenger,
                                node: widget.node,
                                onOpenNode: widget.onOpenNode,
                              ),
                              if (widget.notices.available && widget.notices.mode == null)
                                NoticesCard(notices: widget.notices),
                            ],
                          ),
                  ),
                ],
              ),
            ),
          ),
          Expanded(
            child: RefreshIndicator(
              onRefresh: () async {
                await widget.messenger.refresh();
                _reload();
              },
              child: FutureBuilder<List<_Row>>(
                future: _rows,
                builder: (context, snap) {
                  if (snap.connectionState != ConnectionState.done && !snap.hasData) {
                    return const Center(child: CircularProgressIndicator());
                  }
                  final list = snap.data ?? const [];
                  if (snap.hasError || list.isEmpty) {
                    return _Empty(onInvite: _invite, onMyCode: _myCode, error: snap.hasError);
                  }
                  return ListView.separated(
                    physics: const AlwaysScrollableScrollPhysics(),
                    padding: const EdgeInsets.only(bottom: 96),
                    itemCount: list.length,
                    separatorBuilder: (_, _) => const Divider(height: 1),
                    itemBuilder: (context, i) {
                      final r = list[i];
                      final name = r.contact?.name ?? shortAddress(r.address);
                      final unread = r.chat?.unread ?? 0;
                      final at = r.chat?.last?.at;
                      return ListTile(
                        leading: PersonAvatar(name: r.contact?.name, radius: 24),
                        title: Text(name, maxLines: 1, overflow: TextOverflow.ellipsis),
                        subtitle: Row(
                          children: [
                            if (r.contact != null && r.chat?.last?.state != null) ...[
                              LineStateIcon(state: r.chat!.last!.state!),
                              const SizedBox(width: 4),
                            ],
                            Expanded(
                              child: Text(
                                r.contact == null ? l.notAContact : _preview(l, r),
                                maxLines: 1,
                                overflow: TextOverflow.ellipsis,
                                style: unread > 0
                                    ? const TextStyle(fontWeight: FontWeight.bold)
                                    : null,
                              ),
                            ),
                          ],
                        ),
                        trailing: Column(
                          mainAxisAlignment: MainAxisAlignment.center,
                          crossAxisAlignment: CrossAxisAlignment.end,
                          children: [
                            if (at != null)
                              Text(formatTime(context, at), style: theme.textTheme.bodySmall),
                            if (unread > 0)
                              Semantics(
                                label: l.unreadCount(unread),
                                excludeSemantics: true,
                                child: Badge(label: Text('$unread')),
                              ),
                          ],
                        ),
                        onTap: () => _open(r),
                      );
                    },
                  );
                },
              ),
            ),
          ),
        ],
      ),
    );
  }
}

/// The initial of a contact, or a person without a name.
class PersonAvatar extends StatelessWidget {
  const PersonAvatar({super.key, required this.name, required this.radius});

  final String? name;
  final double radius;

  @override
  Widget build(BuildContext context) {
    final colors = Theme.of(context).colorScheme;
    return CircleAvatar(
      radius: radius,
      backgroundColor: colors.tertiaryContainer,
      foregroundColor: colors.tertiary,
      child: name == null
          ? Icon(BrandIcons.user, size: radius)
          : Text(
              name!.characters.first.toUpperCase(),
              style: TextStyle(fontSize: radius * 0.8, fontWeight: FontWeight.w700),
            ),
    );
  }
}

/// `kem1abcd…wxyz`, for people who are not contacts.
String shortAddress(String a) =>
    a.length > 16 ? '${a.substring(0, 8)}…${a.substring(a.length - 4)}' : a;

/// The time for today's messages, the date otherwise.
String formatTime(BuildContext context, DateTime at) {
  final locale = Localizations.localeOf(context).toString();
  final now = DateTime.now();
  final today = at.year == now.year && at.month == now.month && at.day == now.day;
  return today ? DateFormat.Hm(locale).format(at) : DateFormat.MMMd(locale).format(at);
}

/// What to do when the app cannot reach the network: on a computer without a node,
/// an offer to turn one on; otherwise a line at the top that opens the node tab.
class NetworkBanner extends StatelessWidget {
  const NetworkBanner({super.key, required this.messenger, this.node, this.onOpenNode});

  final Messenger messenger;

  /// Both null inside a chat, where only the line is shown.
  final NodeController? node;
  final VoidCallback? onOpenNode;

  @override
  Widget build(BuildContext context) {
    final l = AppLocalizations.of(context);
    final theme = Theme.of(context);
    final node = this.node;
    return ListenableBuilder(
      listenable: Listenable.merge([messenger, node]),
      builder: (context, _) {
        final down =
            messenger.status == NetworkStatus.noNodes || messenger.status == NetworkStatus.offline;
        if (node != null &&
            (node.state == NodeState.starting ||
                (down && node.available && node.state != NodeState.on))) {
          return _NodeOffer(node: node);
        }
        final text = switch (messenger.status) {
          NetworkStatus.online => null,
          NetworkStatus.connecting => l.networkConnecting,
          NetworkStatus.noNodes => l.networkNoNodes,
          NetworkStatus.offline => l.networkOffline,
        };
        if (text == null) return const SizedBox.shrink();
        return Material(
          color: theme.colorScheme.surfaceContainerHigh,
          child: Padding(
            padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 8),
            child: Row(
              children: [
                Icon(
                  messenger.status == NetworkStatus.connecting
                      ? BrandIcons.refreshCw
                      : BrandIcons.wifiOff,
                  size: 20,
                  color: BrandColors.of(context).warning,
                ),
                const SizedBox(width: 12),
                Expanded(child: Text(text)),
                if (down && onOpenNode != null)
                  TextButton(onPressed: onOpenNode, child: Text(l.nodeSee)),
              ],
            ),
          ),
        );
      },
    );
  }
}

/// One button from a new installation to being able to chat.
class _NodeOffer extends StatelessWidget {
  const _NodeOffer({required this.node});

  final NodeController node;

  @override
  Widget build(BuildContext context) {
    final l = AppLocalizations.of(context);
    final theme = Theme.of(context);
    final starting = node.state == NodeState.starting;
    return Card(
      margin: const EdgeInsets.all(16),
      color: theme.colorScheme.secondaryContainer,
      child: Padding(
        padding: const EdgeInsets.all(20),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Text(l.nodeOfferTitle, style: theme.textTheme.titleLarge),
            const SizedBox(height: 8),
            Text(node.state == NodeState.failed ? l.nodeFailedBody : l.nodeOfferBody),
            const SizedBox(height: 16),
            FilledButton.icon(
              key: const Key('node-offer'),
              onPressed: starting ? null : node.turnOn,
              icon: const Icon(BrandIcons.power),
              label: Text(starting ? l.nodeStarting : l.nodeTurnOn),
            ),
          ],
        ),
      ),
    );
  }
}

class _Empty extends StatelessWidget {
  const _Empty({required this.onInvite, required this.onMyCode, required this.error});

  final VoidCallback onInvite;
  final VoidCallback onMyCode;
  final bool error;

  @override
  Widget build(BuildContext context) {
    final l = AppLocalizations.of(context);
    final theme = Theme.of(context);
    return LayoutBuilder(
      builder: (context, box) => SingleChildScrollView(
        physics: const AlwaysScrollableScrollPhysics(),
        padding: const EdgeInsets.all(32),
        child: ConstrainedBox(
          constraints: BoxConstraints(minHeight: math.max(0, box.maxHeight - 64)),
          child: Center(
            child: Column(
              mainAxisSize: MainAxisSize.min,
              children: [
                Icon(BrandIcons.users, size: 64, color: theme.colorScheme.tertiary),
                const SizedBox(height: 16),
                Text(
                  error ? l.errorGeneric : l.chatsEmptyTitle,
                  style: theme.textTheme.titleLarge,
                  textAlign: TextAlign.center,
                ),
                const SizedBox(height: 8),
                Text(l.chatsEmptyBody, textAlign: TextAlign.center),
                const SizedBox(height: 24),
                FilledButton.icon(
                  onPressed: onInvite,
                  icon: const Icon(BrandIcons.share2),
                  label: Text(l.inviteFriends),
                ),
                const SizedBox(height: 12),
                OutlinedButton.icon(
                  onPressed: onMyCode,
                  icon: const Icon(BrandIcons.qrCode),
                  label: Text(l.myCode),
                ),
              ],
            ),
          ),
        ),
      ),
    );
  }
}
