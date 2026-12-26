import 'dart:async';

import 'package:material_ui/material_ui.dart';

import '../brand_icons.dart';
import '../core.dart';
import '../l10n/generated/app_localizations.dart';
import '../links.dart';
import '../messenger.dart';
import '../settings.dart';
import 'add_contact.dart';
import 'chats.dart';
import 'settings_screen.dart';

/// The two tabs: Chats and Settings.
class HomeScreen extends StatefulWidget {
  const HomeScreen({
    super.key,
    required this.core,
    required this.settings,
    required this.messenger,
    required this.account,
    this.links,
  });

  final Core core;
  final AppSettings settings;
  final Messenger messenger;
  final AccountInfo account;
  final IncomingLinks? links;

  @override
  State<HomeScreen> createState() => _HomeScreenState();
}

class _HomeScreenState extends State<HomeScreen> {
  int _tab = 0;
  StreamSubscription<String>? _sub;
  final _chatsKey = GlobalKey<ChatsScreenState>();

  @override
  void initState() {
    super.initState();
    widget.messenger.start();
    final links = widget.links;
    if (links != null) {
      _sub = links.links.listen(_openLink);
      links.initialLink().then((l) {
        if (l != null) _openLink(l);
      });
    }
  }

  @override
  void dispose() {
    _sub?.cancel();
    super.dispose();
  }

  /// A contact link opened the app: offer to add that contact.
  Future<void> _openLink(String link) async {
    if (!mounted) return;
    setState(() {
      _tab = 0;
    });
    final added = await Navigator.of(context).push<Contact>(
      MaterialPageRoute(
        builder: (_) => AddContactScreen(core: widget.core, initialLink: link),
      ),
    );
    if (added != null) _chatsKey.currentState?.added(added);
  }

  @override
  Widget build(BuildContext context) {
    final l = AppLocalizations.of(context);
    return Scaffold(
      body: IndexedStack(
        index: _tab,
        children: [
          ChatsScreen(
            key: _chatsKey,
            core: widget.core,
            messenger: widget.messenger,
            account: widget.account,
          ),
          SettingsScreen(
            core: widget.core,
            settings: widget.settings,
            messenger: widget.messenger,
            account: widget.account,
          ),
        ],
      ),
      bottomNavigationBar: NavigationBar(
        selectedIndex: _tab,
        onDestinationSelected: (i) => setState(() => _tab = i),
        destinations: [
          NavigationDestination(icon: const Icon(BrandIcons.messagesSquare), label: l.tabChats),
          NavigationDestination(icon: const Icon(BrandIcons.settings), label: l.tabSettings),
        ],
      ),
    );
  }
}
