import 'package:material_ui/material_ui.dart';

import '../core.dart';
import '../l10n/generated/app_localizations.dart';
import '../messenger.dart';
import '../wallet.dart' show WalletController;
import 'chat.dart';
import 'chats.dart';

/// Chooses a contact and opens the chat with them with [text] already written.
/// Nothing is sent until the user does it there.
class ShareInChatScreen extends StatefulWidget {
  const ShareInChatScreen({
    super.key,
    required this.messenger,
    required this.wallet,
    required this.text,
  });

  final Messenger messenger;
  final WalletController wallet;
  final String text;

  @override
  State<ShareInChatScreen> createState() => _ShareInChatScreenState();
}

class _ShareInChatScreenState extends State<ShareInChatScreen> {
  late final Future<List<(Contact, ChatSummary?)>> _people = _load();

  Core get _core => widget.messenger.core;

  /// Contacts who are not blocked, the latest chats first.
  Future<List<(Contact, ChatSummary?)>> _load() async {
    final blocked = {for (final p in await _core.blocked()) p.address};
    final chats = <String, ChatSummary>{};
    for (final c in await _core.chats()) {
      if (c.members.length == 1) chats.putIfAbsent(c.members.first, () => c);
    }
    final people = [
      for (final c in await _core.contacts())
        if (!blocked.contains(c.address)) (c, chats[c.address]),
    ];
    int when((Contact, ChatSummary?) p) => p.$2?.last?.at.millisecondsSinceEpoch ?? 0;
    people.sort((a, b) {
      final t = when(b).compareTo(when(a));
      return t != 0 ? t : a.$1.name.toLowerCase().compareTo(b.$1.name.toLowerCase());
    });
    return people;
  }

  void _open(Contact contact, ChatSummary? chat) => Navigator.of(context).pushReplacement(
    MaterialPageRoute<void>(
      builder: (_) => ChatScreen(
        core: _core,
        messenger: widget.messenger,
        wallet: widget.wallet,
        address: contact.address,
        contact: contact,
        chatId: chat?.id,
        draft: widget.text,
      ),
    ),
  );

  @override
  Widget build(BuildContext context) {
    final l = AppLocalizations.of(context);
    final colors = Theme.of(context).colorScheme;
    return Scaffold(
      appBar: AppBar(title: Text(l.shareInChat)),
      body: FutureBuilder(
        future: _people,
        builder: (context, snap) {
          final people = snap.data;
          if (people == null && !snap.hasError) {
            return const Center(child: CircularProgressIndicator());
          }
          if (people == null || people.isEmpty) {
            return Center(
              child: Padding(
                padding: const EdgeInsets.all(32),
                child: Text(
                  snap.hasError ? l.errorGeneric : l.shareNoContacts,
                  textAlign: TextAlign.center,
                ),
              ),
            );
          }
          return ListView.separated(
            itemCount: people.length,
            separatorBuilder: (_, _) => const Divider(height: 1),
            itemBuilder: (context, i) {
              final (contact, chat) = people[i];
              return ListTile(
                key: Key('share-${contact.address}'),
                leading: CircleAvatar(
                  backgroundColor: colors.tertiaryContainer,
                  foregroundColor: colors.tertiary,
                  child: Text(contact.name.characters.first.toUpperCase()),
                ),
                title: Text(contact.name, maxLines: 1, overflow: TextOverflow.ellipsis),
                subtitle: Text(shortAddress(contact.address)),
                onTap: () => _open(contact, chat),
              );
            },
          );
        },
      ),
    );
  }
}
