import 'dart:async';

import 'package:flutter/services.dart';
import 'package:intl/intl.dart';
import 'package:material_ui/material_ui.dart';

import '../activity.dart';
import '../always_on.dart';
import '../brand_icons.dart';
import '../core.dart';
import '../l10n/generated/app_localizations.dart';
import '../messenger.dart';
import '../node.dart';
import '../test_chain.dart';
import '../theme.dart';
import '../update.dart';
import '../wallet.dart';
import 'activity_screen.dart';
import 'network_map.dart';
import 'rewards_card.dart';
import 'state_card.dart';
import 'test_chain_screen.dart';
import 'update_card.dart';

/// The state of the user's node. On a computer: turn it on or off and see what
/// it does. On a phone: the node the phone uses.
class NodeScreen extends StatefulWidget {
  const NodeScreen({
    super.key,
    required this.node,
    required this.alwaysOn,
    required this.messenger,
    required this.updates,
    required this.wallet,
    required this.chain,
    required this.visible,
  });

  final NodeController node;
  final AlwaysOnController alwaysOn;
  final Messenger messenger;
  final UpdateController updates;
  final WalletController wallet;
  final TestChainController chain;

  /// Whether the tab is on screen; the numbers are read again only then.
  final bool visible;

  @override
  State<NodeScreen> createState() => _NodeScreenState();
}

class _NodeScreenState extends State<NodeScreen> {
  Timer? _timer;
  int _ticks = 0;
  late final ActivityLog _log = ActivityLog(widget.node.core);

  @override
  void initState() {
    super.initState();
    _schedule();
  }

  @override
  void didUpdateWidget(NodeScreen old) {
    super.didUpdateWidget(old);
    if (old.visible != widget.visible) _schedule();
  }

  bool get _live => widget.messenger.interval != null;

  void _schedule() {
    _timer?.cancel();
    if (!widget.visible) return;
    _ticks = 0;
    widget.alwaysOn.look();
    _refresh();
    // Follows the messenger, which has no timer in tests.
    if (_live) {
      _timer = Timer.periodic(const Duration(seconds: 3), (_) => _refresh());
    }
  }

  void _refresh() {
    widget.node.refresh();
    // Asking the network takes longer than reading this computer's own node.
    if (widget.node.available && _ticks++ % 5 == 0) widget.wallet.refreshRewards();
    _log.refresh();
  }

  @override
  void dispose() {
    _timer?.cancel();
    _log.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final l = AppLocalizations.of(context);
    final own = widget.node.available;
    return Scaffold(
      appBar: AppBar(title: Text(own ? l.tabMyNode : l.tabNode)),
      body: ListenableBuilder(
        listenable: Listenable.merge([
          widget.node,
          widget.messenger,
          widget.node.settings,
          widget.alwaysOn,
        ]),
        builder: (context, _) => Align(
          alignment: Alignment.topCenter,
          child: ConstrainedBox(
            constraints: const BoxConstraints(maxWidth: 640),
            child: ListView(
              padding: const EdgeInsets.all(16),
              children: [
                // On a computer this may be the only tab the user looks at.
                UpdateCard(updates: widget.updates, margin: const EdgeInsets.only(bottom: 16)),
                ...own ? _ownNode(context, l) : _usedNode(context, l),
                const SizedBox(height: 16),
                if (own) RewardsCard(wallet: widget.wallet, node: widget.node),
                if (widget.chain.available)
                  TestChainTile(chain: widget.chain, node: widget.node, live: _live),
                NetworkMap(messenger: widget.messenger, visible: widget.visible),
                const Divider(),
                RecentActivity(log: _log, live: _live),
              ],
            ),
          ),
        ),
      ),
    );
  }

  List<Widget> _ownNode(BuildContext context, AppLocalizations l) {
    final node = widget.node;
    final colors = Theme.of(context).colorScheme;
    final status = node.status;
    final reachable = node.firewallOpen && (status?.discoverable ?? true);
    return [
      switch (node.state) {
        NodeState.off => StateCard(
          color: BrandColors.of(context).textMuted,
          word: l.nodeOff,
          explanation: l.nodeOffBody,
        ),
        NodeState.starting => StateCard(
          color: BrandColors.of(context).warning,
          word: l.nodeStarting,
          explanation: l.nodeStartingBody,
        ),
        NodeState.on => StateCard(
          color: reachable ? BrandColors.of(context).success : BrandColors.of(context).warning,
          word: l.nodeOn,
          explanation: switch (status?.outside) {
            true => l.nodeOnBody,
            _ when !reachable => l.nodeOnAloneBody,
            false => l.nodeOnWaitingBody,
            null => l.nodeOnLocalBody,
          },
        ),
        NodeState.failed => StateCard(
          color: colors.error,
          word: l.nodeFailed,
          explanation: l.nodeFailedBody,
        ),
      },
      const SizedBox(height: 16),
      if (node.state != NodeState.on) ...[
        FilledButton.icon(
          key: const Key('node-on'),
          onPressed: node.state == NodeState.starting ? null : node.turnOn,
          icon: const Icon(BrandIcons.power),
          label: Text(l.nodeTurnOn),
        ),
        // Whoever turned it on must be able to undo it here.
        if (widget.alwaysOn.startsWithWindows) _startup(l),
      ] else ...[
        if (!node.firewallOpen)
          NoticeCard(
            text: l.nodeFirewall,
            action: FilledButton(
              key: const Key('node-firewall'),
              onPressed: node.allowDevices,
              child: Text(l.nodeFirewallAllow),
            ),
          )
        else if (!reachable)
          NoticeCard(text: l.nodePortTaken),
        if (status != null) ..._numbers(context, l, status),
        const Divider(),
        ListTile(
          leading: const Icon(BrandIcons.smartphone),
          title: Text(l.nodeAddPhone),
          subtitle: Text(l.nodeAddPhoneBody),
        ),
        if (widget.alwaysOn.available)
          ..._alwaysOn(l)
        else
          ListTile(
            leading: const Icon(BrandIcons.laptop),
            title: Text(l.nodeKeepOpen),
            subtitle: Text(l.nodeKeepOpenBody),
          ),
        if (status != null && status.addresses.isNotEmpty) _Addresses(addresses: status.addresses),
        const SizedBox(height: 16),
        OutlinedButton(
          key: const Key('node-off'),
          onPressed: node.turnOff,
          child: Text(l.nodeTurnOff),
        ),
      ],
    ];
  }

  /// The choices that keep the node on, off until the user makes them.
  List<Widget> _alwaysOn(AppLocalizations l) {
    final alwaysOn = widget.alwaysOn;
    return [
      _startup(l),
      SwitchListTile(
        key: const Key('keep-awake'),
        secondary: const Icon(BrandIcons.laptop),
        title: Text(l.keepAwake),
        subtitle: Text(alwaysOn.keepAwake ? l.keepAwakeOn : l.keepAwakeOff),
        value: alwaysOn.keepAwake,
        onChanged: (on) => alwaysOn.keepAwake = on,
      ),
    ];
  }

  Widget _startup(AppLocalizations l) => SwitchListTile(
    key: const Key('starts-with-windows'),
    secondary: const Icon(BrandIcons.power),
    title: Text(l.startup),
    subtitle: Text(widget.alwaysOn.startsWithWindows ? l.startupOn : l.startupOff),
    value: widget.alwaysOn.startsWithWindows,
    onChanged: (on) async {
      if (await widget.alwaysOn.setStartsWithWindows(on) || !mounted) return;
      ScaffoldMessenger.of(context).showSnackBar(SnackBar(content: Text(l.startupRefused)));
    },
  );

  List<Widget> _numbers(BuildContext context, AppLocalizations l, NodeStatus s) {
    final locale = Localizations.localeOf(context).toString();
    final number = NumberFormat.decimalPattern(locale);
    final now = DateTime.now();
    final today = s.since.year == now.year && s.since.month == now.month && s.since.day == now.day;
    final since = today
        ? DateFormat.Hm(locale).format(s.since)
        : DateFormat.MMMd(locale).add_Hm().format(s.since);
    Widget row(IconData icon, String label, String value, [Key? key]) => ListTile(
      key: key,
      leading: Icon(icon),
      title: Text(label),
      trailing: Text(value, style: Theme.of(context).textTheme.titleMedium),
    );
    return [
      row(
        BrandIcons.monitorSmartphone,
        l.nodeDevices,
        number.format(s.devices),
        const Key('node-devices'),
      ),
      row(BrandIcons.server, l.nodeOthers, number.format(s.nodes)),
      row(BrandIcons.clock, l.nodeWaiting, number.format(s.waiting)),
      row(BrandIcons.checkCheck, l.nodeDelivered, number.format(s.delivered)),
      row(BrandIcons.hardDrive, l.nodeSpace, formatBytes(s.storedBytes, locale)),
      row(BrandIcons.calendarClock, l.nodeSince, since),
    ];
  }

  List<Widget> _usedNode(BuildContext context, AppLocalizations l) {
    final messenger = widget.messenger;
    return [
      switch (messenger.status) {
        NetworkStatus.online => StateCard(
          color: BrandColors.of(context).success,
          word: l.networkOnline(messenger.nodeCount),
          explanation: l.nodeUsedBody,
        ),
        NetworkStatus.connecting => StateCard(
          color: BrandColors.of(context).warning,
          word: l.nodeSearching,
          explanation: l.nodeSearchingBody,
        ),
        NetworkStatus.noNodes || NetworkStatus.offline => StateCard(
          color: BrandColors.of(context).textMuted,
          word: l.nodeNotFound,
          explanation: l.nodeNotFoundBody,
        ),
      },
      const SizedBox(height: 16),
      if (messenger.status != NetworkStatus.online)
        FilledButton.icon(
          key: const Key('node-search'),
          onPressed: messenger.status == NetworkStatus.connecting ? null : messenger.reconnect,
          icon: const Icon(BrandIcons.search),
          label: Text(l.nodeSearchAgain),
        ),
    ];
  }
}

/// `1.2 MB`, with the separators of [locale].
String formatBytes(int bytes, String locale) {
  if (bytes < 1000) return '$bytes B';
  var value = bytes / 1000;
  var unit = 0;
  const units = ['kB', 'MB', 'GB', 'TB'];
  while (value >= 1000 && unit < units.length - 1) {
    value /= 1000;
    unit++;
  }
  return '${NumberFormat('0.#', locale).format(value)} ${units[unit]}';
}

/// The node's addresses, for the rare case of typing them in by hand.
class _Addresses extends StatelessWidget {
  const _Addresses({required this.addresses});

  final List<String> addresses;

  @override
  Widget build(BuildContext context) {
    final l = AppLocalizations.of(context);
    return ExpansionTile(
      leading: const Icon(BrandIcons.slidersHorizontal),
      title: Text(l.nodeAdvanced),
      childrenPadding: const EdgeInsets.fromLTRB(16, 0, 16, 16),
      expandedCrossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Text(l.nodeAddressHelp),
        const SizedBox(height: 8),
        SelectableText(
          addresses.join('\n'),
          style: const TextStyle(fontFamily: brandMono, fontSize: 14),
        ),
        const SizedBox(height: 8),
        TextButton.icon(
          onPressed: () async {
            await Clipboard.setData(ClipboardData(text: addresses.join('\n')));
            if (!context.mounted) return;
            ScaffoldMessenger.of(context).showSnackBar(SnackBar(content: Text(l.nodeCopied)));
          },
          icon: const Icon(BrandIcons.copy),
          label: Text(l.nodeCopy),
        ),
      ],
    );
  }
}
