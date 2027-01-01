import 'dart:async';

import 'package:flutter/services.dart';
import 'package:intl/intl.dart';
import 'package:material_ui/material_ui.dart';
import 'package:qr_flutter/qr_flutter.dart';
import 'package:share_plus/share_plus.dart';

import '../brand_icons.dart';
import '../core.dart';
import '../l10n/generated/app_localizations.dart';
import '../messenger.dart';
import '../test_chain.dart';
import '../theme.dart';
import '../wallet.dart';
import 'pay.dart';
import 'share_in_chat.dart';
import 'state_card.dart';

/// Why something with the wallet did not work, in the user's words.
String walletError(AppLocalizations l, CoreFailure failure) => switch (failure) {
  CoreFailure.noNetwork || CoreFailure.network || CoreFailure.noChain => l.walletNoChain,
  CoreFailure.otherChain => l.walletOtherChain,
  CoreFailure.notEnough => l.walletNotEnough,
  CoreFailure.invalidWallet => l.walletInvalid,
  CoreFailure.refused => l.walletRefused,
  CoreFailure.unconfirmed => l.walletUnconfirmed,
  _ => l.walletStorage,
};

/// The wallets of test coins: what the one in use has, paying and being paid,
/// and changing to another one or making it with one touch.
class WalletScreen extends StatefulWidget {
  const WalletScreen({
    super.key,
    required this.wallet,
    required this.chain,
    required this.messenger,
    required this.live,
    required this.visible,
  });

  final WalletController wallet;
  final TestChainController chain;

  /// To send the address of a wallet in a chat.
  final Messenger messenger;

  /// Whether the screen keeps itself up to date (off in tests).
  final bool live;

  /// Whether the tab is on screen; the wallet is read again only then.
  final bool visible;

  @override
  State<WalletScreen> createState() => _WalletScreenState();
}

class _WalletScreenState extends State<WalletScreen> {
  Timer? _timer;
  bool _busy = false;

  @override
  void didUpdateWidget(WalletScreen old) {
    super.didUpdateWidget(old);
    if (old.visible != widget.visible) _schedule();
  }

  void _schedule() {
    _timer?.cancel();
    if (!widget.visible) return;
    widget.wallet.refresh();
    if (widget.live) {
      _timer = Timer.periodic(const Duration(seconds: 6), (_) => widget.wallet.refresh());
    }
  }

  @override
  void dispose() {
    _timer?.cancel();
    super.dispose();
  }

  Future<void> _do(Future<void> Function() action, {String? done}) async {
    final l = AppLocalizations.of(context);
    final messages = ScaffoldMessenger.of(context);
    setState(() => _busy = true);
    try {
      await action();
      if (done != null) messages.showSnackBar(SnackBar(content: Text(done)));
    } on CoreException catch (e) {
      messages.showSnackBar(SnackBar(content: Text(walletError(l, e.failure))));
    } finally {
      if (mounted) setState(() => _busy = false);
    }
  }

  void _receive(Wallet wallet) => Navigator.of(context).push<void>(
    MaterialPageRoute(
      builder: (_) => ReceiveScreen(wallet: wallet, onShareInChat: () => _shareInChat(wallet)),
    ),
  );

  void _shareInChat(Wallet wallet) => Navigator.of(context).push<void>(
    MaterialPageRoute(
      builder: (_) => ShareInChatScreen(
        messenger: widget.messenger,
        wallet: widget.wallet,
        text: wallet.address,
      ),
    ),
  );

  /// Asks for the name of someone else's wallet.
  Future<void> _name(String address) async {
    final name = await showDialog<String>(
      context: context,
      builder: (_) => _NameDialog(address: address, name: widget.wallet.names[address] ?? ''),
    );
    if (name != null) await _do(() => widget.wallet.name(address, name));
  }

  Future<void> _change() async {
    final picked = await showModalBottomSheet<int>(
      context: context,
      showDragHandle: true,
      isScrollControlled: true,
      builder: (_) => _WalletList(wallets: widget.wallet.wallets),
    );
    if (picked == null) return;
    await _do(() => picked == _newWallet ? widget.wallet.create() : widget.wallet.choose(picked));
  }

  @override
  Widget build(BuildContext context) {
    final l = AppLocalizations.of(context);
    return Scaffold(
      appBar: AppBar(title: Text(l.tabWallet)),
      body: ListenableBuilder(
        listenable: Listenable.merge([widget.wallet, widget.chain]),
        builder: (context, _) {
          final wallet = widget.wallet.current;
          return Align(
            alignment: Alignment.topCenter,
            child: ConstrainedBox(
              constraints: const BoxConstraints(maxWidth: 640),
              child: ListView(
                padding: const EdgeInsets.all(16),
                children: [
                  const TestCoinsNotice(),
                  const SizedBox(height: 16),
                  ...wallet == null ? _first(l) : _wallet(context, l, wallet),
                ],
              ),
            ),
          );
        },
      ),
    );
  }

  List<Widget> _first(AppLocalizations l) => [
    Text(l.walletFirstTitle, style: Theme.of(context).textTheme.titleLarge),
    const SizedBox(height: 8),
    Text(l.walletFirstBody),
    const SizedBox(height: 16),
    FilledButton.icon(
      key: const Key('wallet-create'),
      onPressed: _busy ? null : () => _do(widget.wallet.create),
      icon: const Icon(BrandIcons.plus),
      label: Text(l.walletCreate),
    ),
  ];

  List<Widget> _wallet(BuildContext context, AppLocalizations l, Wallet wallet) {
    final theme = Theme.of(context);
    final locale = Localizations.localeOf(context).toString();
    final funds = widget.wallet.funds;
    final failure = widget.wallet.failure;
    return [
      Card(
        margin: EdgeInsets.zero,
        clipBehavior: Clip.antiAlias,
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            ListTile(
              key: const Key('wallet-change'),
              leading: const Icon(BrandIcons.wallet),
              title: Text(l.walletName(wallet.number)),
              subtitle: Text(
                shortAddress(wallet.address),
                style: const TextStyle(fontFamily: brandMono),
              ),
              trailing: const Icon(BrandIcons.arrowLeftRight),
              onTap: _busy ? null : _change,
            ),
            Padding(
              padding: const EdgeInsets.fromLTRB(16, 8, 16, 20),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Text(
                    funds == null ? '…' : l.coins(formatCoins(funds.balance, locale)),
                    key: const Key('wallet-balance'),
                    style: theme.textTheme.headlineMedium,
                  ),
                  const SizedBox(height: 16),
                  // Half the width each, and the same height.
                  IntrinsicHeight(
                    child: Row(
                      crossAxisAlignment: CrossAxisAlignment.stretch,
                      children: [
                        Expanded(
                          child: FilledButton.icon(
                            key: const Key('wallet-send'),
                            onPressed: _busy ? null : () => PayScreen.open(context, widget.wallet),
                            icon: const Icon(BrandIcons.arrowUpRight),
                            label: _OneLine(l.walletSend),
                          ),
                        ),
                        const SizedBox(width: 12),
                        Expanded(
                          child: OutlinedButton.icon(
                            key: const Key('wallet-receive'),
                            onPressed: () => _receive(wallet),
                            icon: const Icon(BrandIcons.qrCode),
                            label: _OneLine(l.walletReceive),
                          ),
                        ),
                      ],
                    ),
                  ),
                  if (funds != null && funds.balance < _giftBelow) ...[
                    const SizedBox(height: 12),
                    SizedBox(
                      width: double.infinity,
                      child: OutlinedButton.icon(
                        key: const Key('wallet-gift'),
                        onPressed: _busy
                            ? null
                            : () => _do(widget.wallet.getTestCoins, done: l.walletGiftDone),
                        icon: const Icon(BrandIcons.gift),
                        label: Text(l.walletGift),
                      ),
                    ),
                  ],
                ],
              ),
            ),
          ],
        ),
      ),
      const SizedBox(height: 16),
      if (failure != null) _problem(l, failure),
      if (funds != null) ...[
        Text(l.walletPayments, style: theme.textTheme.titleMedium),
        if (funds.payments.isEmpty)
          Padding(
            padding: const EdgeInsets.symmetric(vertical: 12),
            child: Text(l.walletNoPayments),
          ),
        for (final p in funds.payments)
          _PaymentTile(payment: p, wallet: widget.wallet, onName: () => _name(p.other)),
        const SizedBox(height: 16),
      ],
      Text(l.walletPublic, style: theme.textTheme.bodySmall),
    ];
  }

  Widget _problem(AppLocalizations l, CoreFailure failure) {
    final chain = widget.chain;
    final here =
        chain.available && (failure == CoreFailure.noChain || failure == CoreFailure.noNetwork);
    final starting =
        chain.state == ChainState.starting ||
        chain.state == ChainState.on && (chain.status?.height ?? 0) == 0;
    if (here && starting) {
      return NoticeCard(text: l.chainStartingBody);
    }
    return NoticeCard(
      text: walletError(l, failure),
      action: failure == CoreFailure.otherChain
          ? FilledButton(
              key: const Key('wallet-new-chain'),
              onPressed: _busy ? null : () => _do(widget.wallet.useNewChain),
              child: Text(l.walletUseNewChain),
            )
          : here && chain.state != ChainState.on
          ? FilledButton(
              key: const Key('wallet-start-chain'),
              onPressed: () async {
                await chain.turnOn();
                await widget.wallet.refresh();
              },
              child: Text(l.chainTurnOn),
            )
          : null,
    );
  }
}

/// The test chain gives coins to wallets with less than this.
const _giftBelow = 10 * coin;

/// Says that the coins are worth nothing, wherever they are shown.
class TestCoinsNotice extends StatelessWidget {
  const TestCoinsNotice({super.key});

  @override
  Widget build(BuildContext context) {
    final colors = BrandColors.of(context);
    return DecoratedBox(
      decoration: BoxDecoration(
        color: colors.infoContainer,
        borderRadius: BorderRadius.circular(12),
      ),
      child: Padding(
        padding: const EdgeInsets.all(12),
        child: Row(
          children: [
            Icon(BrandIcons.info, size: 20, color: colors.info),
            const SizedBox(width: 12),
            Expanded(child: Text(AppLocalizations.of(context).walletTestCoins)),
          ],
        ),
      ),
    );
  }
}

const _newWallet = 0;

/// The wallets, to change to another one, and making one more.
class _WalletList extends StatelessWidget {
  const _WalletList({required this.wallets});

  final List<Wallet> wallets;

  @override
  Widget build(BuildContext context) {
    final l = AppLocalizations.of(context);
    return SafeArea(
      child: ListView(
        shrinkWrap: true,
        padding: const EdgeInsets.fromLTRB(8, 0, 8, 16),
        children: [
          for (final w in wallets)
            ListTile(
              key: Key('wallet-${w.number}'),
              selected: w.current,
              leading: const Icon(BrandIcons.wallet),
              title: Text(l.walletName(w.number)),
              subtitle: Text(
                w.rewards
                    ? '${shortAddress(w.address)} · ${l.walletCollects}'
                    : shortAddress(w.address),
              ),
              trailing: w.current ? const Icon(BrandIcons.check) : null,
              onTap: () => Navigator.of(context).pop(w.number),
            ),
          ListTile(
            key: const Key('wallet-new'),
            leading: const Icon(BrandIcons.plus),
            title: Text(l.walletNew),
            subtitle: Text(l.walletNewBody),
            onTap: () => Navigator.of(context).pop(_newWallet),
          ),
        ],
      ),
    );
  }
}

class _PaymentTile extends StatelessWidget {
  const _PaymentTile({required this.payment, required this.wallet, required this.onName});

  final Payment payment;
  final WalletController wallet;
  final VoidCallback onName;

  @override
  Widget build(BuildContext context) {
    final l = AppLocalizations.of(context);
    final p = payment;
    final colors = BrandColors.of(context);
    final locale = Localizations.localeOf(context).toString();
    final own = wallet.wallets.where((w) => w.address == p.other).firstOrNull;
    final name = own == null && !p.gift ? wallet.names[p.other] : null;
    final other = own == null ? name ?? shortAddress(p.other) : l.walletName(own.number);
    final amount = l.coins(formatCoins(p.amount, locale));
    final details = [
      if (name != null) shortAddress(p.other),
      DateFormat.MMMd(locale).add_Hm().format(p.at),
      if (!p.ok) l.walletFailed,
    ];
    return ListTile(
      contentPadding: EdgeInsets.zero,
      onTap: own == null && !p.gift ? onName : null,
      leading: Icon(
        !p.ok
            ? BrandIcons.circleX
            : p.gift
            ? BrandIcons.gift
            : p.incoming
            ? BrandIcons.arrowDownLeft
            : BrandIcons.arrowUpRight,
        color: p.ok ? null : colors.error,
      ),
      title: Text(
        p.gift
            ? l.walletGiftReceived
            : p.incoming
            ? l.walletFrom(other)
            : l.walletTo(other),
      ),
      subtitle: Text(details.join(' · ')),
      trailing: Text(
        p.incoming ? '+$amount' : '−$amount',
        style: Theme.of(context).textTheme.titleSmall?.copyWith(
          color: p.ok && p.incoming ? colors.success : null,
          decoration: p.ok ? null : TextDecoration.lineThrough,
        ),
      ),
    );
  }
}

/// The text of a button that shares its row: smaller if it does not fit.
class _OneLine extends StatelessWidget {
  const _OneLine(this.text);

  final String text;

  @override
  Widget build(BuildContext context) =>
      FittedBox(fit: BoxFit.scaleDown, child: Text(text, maxLines: 1));
}

/// Names someone else's wallet. Gives back the name, or null if cancelled.
class _NameDialog extends StatefulWidget {
  const _NameDialog({required this.address, required this.name});

  final String address;
  final String name;

  @override
  State<_NameDialog> createState() => _NameDialogState();
}

class _NameDialogState extends State<_NameDialog> {
  late final _name = TextEditingController(text: widget.name);

  @override
  void dispose() {
    _name.dispose();
    super.dispose();
  }

  void _save() => Navigator.of(context).pop(_name.text);

  @override
  Widget build(BuildContext context) {
    final l = AppLocalizations.of(context);
    return AlertDialog(
      title: Text(l.walletNameTitle),
      scrollable: true,
      content: Column(
        mainAxisSize: MainAxisSize.min,
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          SelectableText(widget.address, style: const TextStyle(fontFamily: brandMono)),
          const SizedBox(height: 16),
          TextField(
            key: const Key('wallet-name'),
            controller: _name,
            autofocus: true,
            maxLength: 40,
            textCapitalization: TextCapitalization.words,
            decoration: InputDecoration(
              labelText: l.contactNameLabel,
              helperText: l.walletNameHelp,
              helperMaxLines: 3,
            ),
            onSubmitted: (_) => _save(),
          ),
        ],
      ),
      actions: [
        TextButton(onPressed: () => Navigator.of(context).pop(), child: Text(l.cancel)),
        FilledButton(key: const Key('wallet-name-save'), onPressed: _save, child: Text(l.save)),
      ],
    );
  }
}

/// The wallet's address, for others to pay it. The code is the address as a
/// link, so that a phone's own camera opens the app; people see only the address.
class ReceiveScreen extends StatelessWidget {
  const ReceiveScreen({super.key, required this.wallet, required this.onShareInChat});

  final Wallet wallet;
  final VoidCallback onShareInChat;

  @override
  Widget build(BuildContext context) {
    final l = AppLocalizations.of(context);
    final theme = Theme.of(context);
    return Scaffold(
      appBar: AppBar(title: Text(l.walletReceive)),
      body: ListView(
        padding: const EdgeInsets.all(24),
        children: [
          Text(
            l.walletName(wallet.number),
            style: theme.textTheme.titleLarge,
            textAlign: TextAlign.center,
          ),
          const SizedBox(height: 8),
          Text(l.walletReceiveBody, textAlign: TextAlign.center),
          const SizedBox(height: 24),
          Center(
            child: Container(
              padding: const EdgeInsets.all(16),
              decoration: BoxDecoration(
                color: Colors.white,
                borderRadius: BorderRadius.circular(16),
              ),
              child: QrImageView(
                key: const Key('wallet-qr'),
                data: wallet.link,
                size: 240,
                semanticsLabel: l.walletReceive,
              ),
            ),
          ),
          const SizedBox(height: 24),
          SelectableText(
            wallet.address,
            style: const TextStyle(fontFamily: brandMono),
            textAlign: TextAlign.center,
          ),
          const SizedBox(height: 24),
          Center(
            child: ConstrainedBox(
              constraints: const BoxConstraints(maxWidth: 400),
              child: Column(
                spacing: 12,
                crossAxisAlignment: CrossAxisAlignment.stretch,
                children: [
                  FilledButton.icon(
                    key: const Key('wallet-share-chat'),
                    icon: const Icon(BrandIcons.messagesSquare),
                    label: Text(l.shareInChat),
                    onPressed: onShareInChat,
                  ),
                  OutlinedButton.icon(
                    icon: const Icon(BrandIcons.share2),
                    label: Text(l.walletShare),
                    onPressed: () => SharePlus.instance.share(ShareParams(text: wallet.address)),
                  ),
                  OutlinedButton.icon(
                    key: const Key('wallet-copy'),
                    icon: const Icon(BrandIcons.copy),
                    label: Text(l.walletCopy),
                    onPressed: () async {
                      await Clipboard.setData(ClipboardData(text: wallet.address));
                      if (context.mounted) {
                        ScaffoldMessenger.of(context)
                            .showSnackBar(SnackBar(content: Text(l.walletCopied)));
                      }
                    },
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
