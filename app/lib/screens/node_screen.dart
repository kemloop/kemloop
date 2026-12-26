import 'dart:async';

import 'package:flutter/services.dart';
import 'package:intl/intl.dart';
import 'package:material_ui/material_ui.dart';

import '../activity.dart';
import '../brand_icons.dart';
import '../core.dart';
import '../l10n/generated/app_localizations.dart';
import '../messenger.dart';
import '../node.dart';
import '../theme.dart';
import '../update.dart';
import 'activity_screen.dart';
import 'network_map.dart';
import 'update_card.dart';

/// The state of the user's node. On a computer: turn it on or off and see what
/// it does. On a phone: the node the phone uses.
class NodeScreen extends StatefulWidget {
  const NodeScreen({
    super.key,
    required this.node,
    required this.messenger,
    required this.updates,
    required this.visible,
  });

  final NodeController node;
  final Messenger messenger;
  final UpdateController updates;

  /// Whether the tab is on screen; the numbers are read again only then.
  final bool visible;

  @override
  State<NodeScreen> createState() => _NodeScreenState();
}

class _NodeScreenState extends State<NodeScreen> {
  Timer? _timer;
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

  void _schedule() {
    _timer?.cancel();
    if (!widget.visible) return;
    _refresh();
    // Follows the messenger, which has no timer in tests.
    if (widget.messenger.interval != null) {
      _timer = Timer.periodic(const Duration(seconds: 3), (_) => _refresh());
    }
  }

  void _refresh() {
    widget.node.refresh();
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
        listenable: Listenable.merge([widget.node, widget.messenger, widget.node.settings]),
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
                NetworkMap(messenger: widget.messenger, visible: widget.visible),
                const Divider(),
                RecentActivity(log: _log, live: widget.messenger.interval != null),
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
        NodeState.off => _StateCard(
          color: BrandColors.of(context).textMuted,
          word: l.nodeOff,
          explanation: l.nodeOffBody,
        ),
        NodeState.starting => _StateCard(
          color: BrandColors.of(context).warning,
          word: l.nodeStarting,
          explanation: l.nodeStartingBody,
        ),
        NodeState.on => _StateCard(
          color: reachable ? BrandColors.of(context).success : BrandColors.of(context).warning,
          word: l.nodeOn,
          explanation: switch (status?.outside) {
            true => l.nodeOnBody,
            _ when !reachable => l.nodeOnAloneBody,
            false => l.nodeOnWaitingBody,
            null => l.nodeOnLocalBody,
          },
        ),
        NodeState.failed => _StateCard(
          color: colors.error,
          word: l.nodeFailed,
          explanation: l.nodeFailedBody,
        ),
      },
      const SizedBox(height: 16),
      if (node.state != NodeState.on)
        FilledButton.icon(
          key: const Key('node-on'),
          onPressed: node.state == NodeState.starting ? null : node.turnOn,
          icon: const Icon(BrandIcons.power),
          label: Text(l.nodeTurnOn),
        )
      else ...[
        if (!node.firewallOpen)
          _Notice(
            text: l.nodeFirewall,
            action: FilledButton(
              key: const Key('node-firewall'),
              onPressed: node.allowDevices,
              child: Text(l.nodeFirewallAllow),
            ),
          )
        else if (!reachable)
          _Notice(text: l.nodePortTaken),
        if (status != null) ..._numbers(context, l, status),
        const Divider(),
        ListTile(
          leading: const Icon(BrandIcons.smartphone),
          title: Text(l.nodeAddPhone),
          subtitle: Text(l.nodeAddPhoneBody),
        ),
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
        NetworkStatus.online => _StateCard(
          color: BrandColors.of(context).success,
          word: l.networkOnline(messenger.nodeCount),
          explanation: l.nodeUsedBody,
        ),
        NetworkStatus.connecting => _StateCard(
          color: BrandColors.of(context).warning,
          word: l.nodeSearching,
          explanation: l.nodeSearchingBody,
        ),
        NetworkStatus.noNodes || NetworkStatus.offline => _StateCard(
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

/// A dot, a word and one line that explains it.
class _StateCard extends StatelessWidget {
  const _StateCard({required this.color, required this.word, required this.explanation});

  final Color color;
  final String word;
  final String explanation;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    return Semantics(
      liveRegion: true,
      child: Card(
        margin: EdgeInsets.zero,
        child: Padding(
          padding: const EdgeInsets.all(20),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Row(
                children: [
                  DecoratedBox(
                    decoration: BoxDecoration(color: color, shape: BoxShape.circle),
                    child: const SizedBox.square(dimension: 14),
                  ),
                  const SizedBox(width: 12),
                  Expanded(child: Text(word, style: theme.textTheme.headlineSmall)),
                ],
              ),
              const SizedBox(height: 8),
              Text(explanation),
            ],
          ),
        ),
      ),
    );
  }
}

class _Notice extends StatelessWidget {
  const _Notice({required this.text, this.action});

  final String text;
  final Widget? action;

  @override
  Widget build(BuildContext context) {
    final colors = Theme.of(context).colorScheme;
    return Card(
      margin: const EdgeInsets.only(bottom: 8),
      color: colors.surfaceContainerHigh,
      child: Padding(
        padding: const EdgeInsets.all(16),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Row(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Icon(BrandIcons.triangleAlert, color: BrandColors.of(context).warning),
                const SizedBox(width: 12),
                Expanded(child: Text(text)),
              ],
            ),
            if (action != null) ...[
              const SizedBox(height: 12),
              Align(alignment: AlignmentDirectional.centerEnd, child: action),
            ],
          ],
        ),
      ),
    );
  }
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
