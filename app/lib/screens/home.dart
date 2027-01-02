import 'dart:async';

import 'package:material_ui/material_ui.dart';

import '../always_on.dart';
import '../backup.dart';
import '../brand_icons.dart';
import '../core.dart';
import '../l10n/generated/app_localizations.dart';
import '../links.dart';
import '../messenger.dart';
import '../node.dart';
import '../notifications.dart';
import '../settings.dart';
import '../test_chain.dart';
import '../update.dart';
import '../wallet.dart';
import 'add_contact.dart';
import 'chats.dart';
import 'node_screen.dart';
import 'pay.dart';
import 'settings_screen.dart';
import 'wallet_screen.dart';

/// The tabs: Chats, Wallet, My node and Settings.
class HomeScreen extends StatefulWidget {
  const HomeScreen({
    super.key,
    required this.core,
    required this.settings,
    required this.messenger,
    required this.node,
    required this.alwaysOn,
    required this.updates,
    required this.notices,
    required this.wallet,
    required this.chain,
    required this.account,
    required this.files,
    this.links,
  });

  final Core core;
  final AppSettings settings;
  final Messenger messenger;
  final NodeController node;
  final AlwaysOnController alwaysOn;
  final UpdateController updates;
  final NotificationController notices;
  final WalletController wallet;
  final TestChainController chain;
  final AccountInfo account;
  final BackupFiles files;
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

  /// A link opened the app: offer to add that contact, or to pay that wallet.
  Future<void> _openLink(String link) async {
    if (!mounted) return;
    if (Uri.tryParse(link)?.path == '/pay') {
      setState(() => _tab = 1);
      // The wallets may still be loading when the link starts the app.
      if (widget.wallet.wallets.isEmpty) await widget.wallet.load();
      if (!mounted || widget.wallet.current == null) return;
      await PayScreen.open(context, widget.wallet, to: link);
      return;
    }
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
            wallet: widget.wallet,
            node: widget.node,
            updates: widget.updates,
            notices: widget.notices,
            onOpenNode: () => setState(() => _tab = 2),
            account: widget.account,
          ),
          WalletScreen(
            wallet: widget.wallet,
            chain: widget.chain,
            messenger: widget.messenger,
            live: widget.messenger.interval != null,
            visible: _tab == 1,
          ),
          NodeScreen(
            node: widget.node,
            alwaysOn: widget.alwaysOn,
            messenger: widget.messenger,
            updates: widget.updates,
            wallet: widget.wallet,
            chain: widget.chain,
            visible: _tab == 2,
          ),
          SettingsScreen(
            core: widget.core,
            settings: widget.settings,
            messenger: widget.messenger,
            updates: widget.updates,
            notices: widget.notices,
            account: widget.account,
            files: widget.files,
          ),
        ],
      ),
      bottomNavigationBar: NavigationBar(
        selectedIndex: _tab,
        onDestinationSelected: (i) => setState(() => _tab = i),
        destinations: [
          NavigationDestination(icon: const Icon(BrandIcons.messagesSquare), label: l.tabChats),
          NavigationDestination(icon: const Icon(BrandIcons.wallet), label: l.tabWallet),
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
