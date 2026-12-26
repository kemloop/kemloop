import 'package:material_ui/material_ui.dart';

import '../brand_icons.dart';
import '../core.dart';
import '../l10n/generated/app_localizations.dart';
import '../node.dart';
import '../theme.dart';
import '../wallet.dart';
import 'wallet_screen.dart';

/// What this computer's node earns on the test chain, and why the reward goes
/// up or down (PRP-0004).
class RewardsCard extends StatelessWidget {
  const RewardsCard({super.key, required this.wallet, required this.node});

  final WalletController wallet;
  final NodeController node;

  Future<void> _do(BuildContext context, Future<void> Function() action) async {
    final l = AppLocalizations.of(context);
    final messages = ScaffoldMessenger.of(context);
    try {
      await action();
    } on CoreException catch (e) {
      messages.showSnackBar(SnackBar(content: Text(walletError(l, e.failure))));
    }
  }

  @override
  Widget build(BuildContext context) => ListenableBuilder(
    listenable: Listenable.merge([wallet, node]),
    builder: (context, _) {
      final l = AppLocalizations.of(context);
      final theme = Theme.of(context);
      final locale = Localizations.localeOf(context).toString();
      final r = wallet.rewards;
      final collecting = wallet.collecting;
      final on = node.state == NodeState.on;
      Widget row(IconData icon, String label, String value, [Key? key]) => ListTile(
        key: key,
        contentPadding: EdgeInsets.zero,
        leading: Icon(icon),
        title: Text(label),
        trailing: Text(value, style: theme.textTheme.titleMedium),
      );
      return Card(
        margin: const EdgeInsets.only(bottom: 16),
        child: Padding(
          padding: const EdgeInsets.all(20),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Text(l.rewardsTitle, style: theme.textTheme.titleLarge),
              const SizedBox(height: 8),
              Text(l.rewardsBody),
              if (r != null) ...[
                const SizedBox(height: 8),
                row(
                  BrandIcons.coins,
                  l.rewardsPrice(r.period.inMinutes),
                  l.coins(formatCoins(_round(r.price), locale)),
                  const Key('rewards-price'),
                ),
                row(BrandIcons.server, l.rewardsNodes, l.rewardsNodesOf(r.nodes, r.wanted)),
                if (collecting != null)
                  row(
                    BrandIcons.wallet,
                    l.rewardsEarned(l.walletName(collecting.number)),
                    l.coins(formatCoins(_round(r.earned), locale)),
                    const Key('rewards-earned'),
                  ),
                Text(
                  r.price > r.startPrice
                      ? l.rewardsUp(l.coins(formatCoins(r.startPrice, locale)))
                      : r.price < r.startPrice
                      ? l.rewardsDown(l.coins(formatCoins(r.startPrice, locale)))
                      : l.rewardsSteady,
                ),
              ],
              const SizedBox(height: 12),
              Text(
                collecting == null
                    ? l.rewardsPublic
                    : !on
                    ? l.rewardsNodeOff
                    : r == null
                    ? l.walletNoChain
                    : r.counted
                    ? l.rewardsCounted
                    : l.rewardsNotCounted,
                style: TextStyle(color: BrandColors.of(context).textMuted),
              ),
              const SizedBox(height: 12),
              if (collecting == null)
                FilledButton(
                  key: const Key('rewards-collect'),
                  onPressed: () => _do(context, wallet.collect),
                  child: Text(l.rewardsCollect),
                )
              else
                TextButton(
                  key: const Key('rewards-stop'),
                  onPressed: () => _do(context, wallet.stopCollecting),
                  child: Text(l.rewardsStop),
                ),
            ],
          ),
        ),
      );
    },
  );

  /// To hundredths of a coin: rewards change by small percentages.
  static int _round(int amount) => (amount / (coin / 100)).round() * (coin ~/ 100);
}
