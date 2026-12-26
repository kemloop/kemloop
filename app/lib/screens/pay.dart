import 'package:flutter/services.dart';
import 'package:material_ui/material_ui.dart';

import '../brand_icons.dart';
import '../core.dart';
import '../l10n/generated/app_localizations.dart';
import '../wallet.dart';
import 'wallet_screen.dart';

/// Pays test coins from the wallet in use.
class PayScreen extends StatefulWidget {
  const PayScreen({super.key, required this.wallet, this.to = ''});

  final WalletController wallet;

  /// The link or address to pay, if it is already known.
  final String to;

  /// Shows the screen, and says when the payment has arrived.
  static Future<void> open(BuildContext context, WalletController wallet, {String to = ''}) async {
    final l = AppLocalizations.of(context);
    final messages = ScaffoldMessenger.of(context);
    final paid = await Navigator.of(context).push<bool>(
      MaterialPageRoute(
        builder: (_) => PayScreen(wallet: wallet, to: to),
      ),
    );
    if (paid ?? false) messages.showSnackBar(SnackBar(content: Text(l.walletSent)));
  }

  @override
  State<PayScreen> createState() => _PayScreenState();
}

class _PayScreenState extends State<PayScreen> {
  late final _to = TextEditingController(text: widget.to);
  final _amount = TextEditingController();
  String? _toError;
  String? _amountError;
  String? _error;
  bool _busy = false;

  @override
  void dispose() {
    _to.dispose();
    _amount.dispose();
    super.dispose();
  }

  Future<void> _paste() async {
    final data = await Clipboard.getData(Clipboard.kTextPlain);
    if (data?.text != null) _to.text = data!.text!.trim();
  }

  Future<void> _send() async {
    final l = AppLocalizations.of(context);
    final locale = Localizations.localeOf(context).toString();
    final amount = parseCoins(_amount.text, locale);
    setState(() {
      _toError = null;
      _error = null;
      _amountError = amount == null
          ? l.walletAmountError(formatCoins(coin * 5 ~/ 2, locale))
          : null;
      _busy = amount != null;
    });
    if (amount == null) return;
    try {
      await widget.wallet.pay(_to.text, amount);
      if (mounted) Navigator.of(context).pop(true);
    } on CoreException catch (e) {
      if (!mounted) return;
      final text = walletError(l, e.failure);
      setState(() {
        _busy = false;
        switch (e.failure) {
          case CoreFailure.invalidWallet:
            _toError = text;
          case CoreFailure.notEnough:
            _amountError = text;
          default:
            _error = text;
        }
      });
    }
  }

  @override
  Widget build(BuildContext context) {
    final l = AppLocalizations.of(context);
    final locale = Localizations.localeOf(context).toString();
    final theme = Theme.of(context);
    final wallet = widget.wallet.current;
    final funds = widget.wallet.funds;
    final others = widget.wallet.wallets.where((w) => !w.current).toList();
    return Scaffold(
      appBar: AppBar(title: Text(l.walletSend)),
      body: Align(
        alignment: Alignment.topCenter,
        child: ConstrainedBox(
          constraints: const BoxConstraints(maxWidth: 640),
          child: ListView(
            padding: const EdgeInsets.all(16),
            children: [
              const TestCoinsNotice(),
              const SizedBox(height: 16),
              if (wallet != null)
                Text(
                  funds == null
                      ? l.walletName(wallet.number)
                      : '${l.walletName(wallet.number)} · ${l.coins(formatCoins(funds.balance, locale))}',
                  style: theme.textTheme.titleMedium,
                ),
              const SizedBox(height: 16),
              TextField(
                key: const Key('pay-to'),
                controller: _to,
                decoration: InputDecoration(
                  labelText: l.walletPayTo,
                  hintText: 'https://kemloop.com/pay#kem1…',
                  errorText: _toError,
                  errorMaxLines: 3,
                  suffixIcon: IconButton(
                    icon: const Icon(BrandIcons.clipboardPaste),
                    tooltip: l.paste,
                    onPressed: _paste,
                  ),
                ),
                autocorrect: false,
                enableSuggestions: false,
                maxLines: null,
              ),
              if (others.isNotEmpty) ...[
                const SizedBox(height: 8),
                Wrap(
                  spacing: 8,
                  runSpacing: 8,
                  children: [
                    for (final w in others)
                      ActionChip(
                        avatar: const Icon(BrandIcons.wallet, size: 18),
                        label: Text(l.walletName(w.number)),
                        onPressed: () => _to.text = w.address,
                      ),
                  ],
                ),
                const SizedBox(height: 4),
                Text(l.walletOwnLinked, style: theme.textTheme.bodySmall),
              ],
              const SizedBox(height: 16),
              TextField(
                key: const Key('pay-amount'),
                controller: _amount,
                decoration: InputDecoration(
                  labelText: l.walletAmount,
                  suffixText: 'TKEM',
                  errorText: _amountError,
                  errorMaxLines: 3,
                ),
                keyboardType: const TextInputType.numberWithOptions(decimal: true),
                onSubmitted: (_) => _busy ? null : _send(),
              ),
              if (_error != null) ...[
                const SizedBox(height: 16),
                Text(_error!, style: TextStyle(color: theme.colorScheme.error)),
              ],
              const SizedBox(height: 24),
              FilledButton(
                key: const Key('pay-send'),
                onPressed: _busy ? null : _send,
                child: Padding(
                  padding: const EdgeInsets.symmetric(vertical: 12),
                  child: Text(_busy ? l.walletSending : l.walletSend),
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }
}
