import 'package:material_ui/material_ui.dart';

import '../core.dart';
import '../l10n/generated/app_localizations.dart';
import 'add_contact.dart';
import 'contact.dart';
import 'my_code.dart';

/// The contact list. Conversations open from here once delivery between
/// phones arrives (issue #41, part C).
class ChatsScreen extends StatefulWidget {
  const ChatsScreen({super.key, required this.core, required this.account});

  final Core core;
  final AccountInfo account;

  @override
  State<ChatsScreen> createState() => ChatsScreenState();
}

class ChatsScreenState extends State<ChatsScreen> {
  late Future<List<Contact>> _contacts = widget.core.contacts();

  void _reload() {
    final next = widget.core.contacts();
    setState(() {
      _contacts = next;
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
  }

  void _myCode() =>
      Navigator.of(context)
          .push(MaterialPageRoute(builder: (_) => MyCodeScreen(account: widget.account)));

  Future<void> _open(Contact c) async {
    await Navigator.of(context).push(
      MaterialPageRoute(
        builder: (_) => ContactScreen(core: widget.core, contact: c),
      ),
    );
    _reload();
  }

  @override
  Widget build(BuildContext context) {
    final l = AppLocalizations.of(context);
    return Scaffold(
      appBar: AppBar(
        title: Text(l.tabChats),
        actions: [
          IconButton(icon: const Icon(Icons.qr_code), tooltip: l.myCode, onPressed: _myCode),
        ],
      ),
      floatingActionButton: FloatingActionButton.extended(
        onPressed: _add,
        icon: const Icon(Icons.person_add_alt_1),
        label: Text(l.addContact),
      ),
      body: FutureBuilder<List<Contact>>(
        future: _contacts,
        builder: (context, snap) {
          if (snap.connectionState != ConnectionState.done) {
            return const Center(child: CircularProgressIndicator());
          }
          final list = snap.data ?? const [];
          if (snap.hasError || list.isEmpty) {
            return _Empty(onMyCode: _myCode, error: snap.hasError);
          }
          return ListView.separated(
            padding: const EdgeInsets.only(bottom: 96),
            itemCount: list.length,
            separatorBuilder: (_, _) => const Divider(height: 1),
            itemBuilder: (context, i) {
              final c = list[i];
              return ListTile(
                leading: CircleAvatar(child: Text(c.name.characters.first.toUpperCase())),
                title: Text(c.name),
                subtitle: Text(l.chatComingSoon, maxLines: 1, overflow: TextOverflow.ellipsis),
                onTap: () => _open(c),
              );
            },
          );
        },
      ),
    );
  }
}

class _Empty extends StatelessWidget {
  const _Empty({required this.onMyCode, required this.error});

  final VoidCallback onMyCode;
  final bool error;

  @override
  Widget build(BuildContext context) {
    final l = AppLocalizations.of(context);
    final theme = Theme.of(context);
    return Center(
      child: SingleChildScrollView(
        padding: const EdgeInsets.all(32),
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            Icon(Icons.people_outline, size: 64, color: theme.colorScheme.primary),
            const SizedBox(height: 16),
            Text(
              error ? l.errorGeneric : l.chatsEmptyTitle,
              style: theme.textTheme.titleLarge,
              textAlign: TextAlign.center,
            ),
            const SizedBox(height: 8),
            Text(l.chatsEmptyBody, textAlign: TextAlign.center),
            const SizedBox(height: 24),
            OutlinedButton.icon(
              onPressed: onMyCode,
              icon: const Icon(Icons.qr_code),
              label: Text(l.myCode),
            ),
          ],
        ),
      ),
    );
  }
}
