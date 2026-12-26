import 'dart:async';

import 'package:material_ui/material_ui.dart';

import '../brand_icons.dart';
import '../core.dart';
import '../l10n/generated/app_localizations.dart';
import '../links.dart';
import '../messenger.dart';
import '../node.dart';
import '../settings.dart';
import '../update.dart';
import 'add_contact.dart';
import 'chats.dart';
import 'node_screen.dart';
import 'settings_screen.dart';

/// The tabs: Chats, My node and Settings.
class HomeScreen extends StatefulWidget {
  const HomeScreen({
    super.key,
    required this.core,
    required this.settings,
    required this.messenger,
    required this.node,
    required this.updates,
    required this.account,
    this.links,
  });

  final Core core;
  final AppSettings settings;
  final Messenger messenger;
  final NodeController node;
  final UpdateController updates;
  final AccountInfo account;
  final IncomingLinks? links;

  @override
  State<HomeScreen> createState() => _HomeScreenState();
}

class _HomeScreenState extends State<HomeScreen> {
  int _tab = 0;
  late NodeState _nodeWas;
  StreamSubscription<String>? _sub;
  final _chatsKey = GlobalKey<ChatsScreenState>();

  @override
  void initState() {
    super.initState();
    _nodeWas = widget.node.state;
    widget.node.addListener(_nodeChanged);
    _start();
    final links = widget.links;
    if (links != null) {
      _sub = links.links.listen(_openLink);
      links.initialLink().then((l) {
        if (l != null) _openLink(l);
      });
    }
  }

  /// The node first, so that this computer connects to it right away.
  Future<void> _start() async {
    await widget.node.start();
    await widget.messenger.start();
  }

  void _nodeChanged() {
    final now = widget.node.state;
    if (now == _nodeWas) return;
    final was = _nodeWas;
    _nodeWas = now;
    if (now == NodeState.on || was == NodeState.on) widget.messenger.reconnect();
  }

  @override
  void dispose() {
    widget.node.removeListener(_nodeChanged);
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
            node: widget.node,
            updates: widget.updates,
            onOpenNode: () => setState(() => _tab = 1),
            account: widget.account,
          ),
          NodeScreen(
            node: widget.node,
            messenger: widget.messenger,
            updates: widget.updates,
            visible: _tab == 1,
          ),
          SettingsScreen(
            core: widget.core,
            settings: widget.settings,
            messenger: widget.messenger,
            updates: widget.updates,
            account: widget.account,
          ),
        ],
      ),
      bottomNavigationBar: NavigationBar(
        selectedIndex: _tab,
        onDestinationSelected: (i) => setState(() => _tab = i),
        destinations: [
          NavigationDestination(icon: const Icon(BrandIcons.messagesSquare), label: l.tabChats),
          NavigationDestination(
            icon: const Icon(BrandIcons.server),
            label: widget.node.available ? l.tabMyNode : l.tabNode,
          ),
          NavigationDestination(icon: const Icon(BrandIcons.settings), label: l.tabSettings),
        ],
      ),
    );
  }
}
