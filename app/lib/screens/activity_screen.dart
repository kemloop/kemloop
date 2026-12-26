import 'dart:async';
import 'dart:io' show Platform;

import 'package:flutter/services.dart';
import 'package:intl/intl.dart';
import 'package:material_ui/material_ui.dart';

import '../activity.dart';
import '../brand_icons.dart';
import '../core.dart';
import '../l10n/generated/app_localizations.dart';
import '../theme.dart';
import '../update.dart';

/// What an event is called on screen.
String activityTitle(AppLocalizations l, ActivityEntry e) {
  final n = int.tryParse(e.detail) ?? 1;
  return switch (e.kind) {
    ActivityKind.nodeStarted => l.activityNodeStarted,
    ActivityKind.nodeStopped => l.activityNodeStopped,
    ActivityKind.nodeFailed => l.activityNodeFailed,
    ActivityKind.deviceConnected => l.activityDeviceConnected,
    ActivityKind.deviceLeft => l.activityDeviceLeft,
    ActivityKind.otherNodeConnected => l.activityOtherNodeConnected,
    ActivityKind.otherNodeLeft => l.activityOtherNodeLeft,
    ActivityKind.messageStored => l.activityMessageStored,
    ActivityKind.messageDelivered => l.activityMessageDelivered,
    ActivityKind.messagesExpired => l.activityMessagesExpired(n),
    ActivityKind.requestRefused => l.activityRequestRefused,
    ActivityKind.connected => l.networkOnline(n),
    ActivityKind.connectionFailed => l.activityConnectionFailed,
    ActivityKind.noNodeFound => l.networkNoNodes,
    ActivityKind.messageSent => l.activityMessageSent,
    ActivityKind.messagesReceived => l.activityMessagesReceived(n),
    ActivityKind.sendFailed => l.activitySendFailed,
    ActivityKind.receiveFailed => l.activityReceiveFailed,
    ActivityKind.chainStarted => l.activityChainStarted,
    ActivityKind.chainStopped => l.activityChainStopped,
    ActivityKind.chainFailed => l.activityChainFailed,
    ActivityKind.paymentSent => l.activityPaymentSent,
    ActivityKind.paymentFailed => l.activityPaymentFailed,
    ActivityKind.rewardFailed => l.activityRewardFailed,
    ActivityKind.appError => l.activityAppError,
  };
}

IconData _icon(ActivityKind kind) => switch (kind) {
  ActivityKind.nodeStarted || ActivityKind.nodeStopped => BrandIcons.power,
  ActivityKind.deviceConnected || ActivityKind.deviceLeft => BrandIcons.monitorSmartphone,
  ActivityKind.otherNodeConnected || ActivityKind.otherNodeLeft => BrandIcons.server,
  ActivityKind.messageStored => BrandIcons.clock,
  ActivityKind.messageDelivered => BrandIcons.checkCheck,
  ActivityKind.messagesExpired => BrandIcons.trash2,
  ActivityKind.requestRefused => BrandIcons.triangleAlert,
  ActivityKind.connected => BrandIcons.wifi,
  ActivityKind.noNodeFound => BrandIcons.wifiOff,
  ActivityKind.messageSent => BrandIcons.send,
  ActivityKind.messagesReceived => BrandIcons.messagesSquare,
  ActivityKind.chainStarted || ActivityKind.chainStopped => BrandIcons.boxes,
  ActivityKind.paymentSent => BrandIcons.arrowUpRight,
  ActivityKind.nodeFailed ||
  ActivityKind.chainFailed ||
  ActivityKind.paymentFailed ||
  ActivityKind.rewardFailed ||
  ActivityKind.connectionFailed ||
  ActivityKind.sendFailed ||
  ActivityKind.receiveFailed ||
  ActivityKind.appError => BrandIcons.circleX,
};

/// The log as text to send to someone who can help: the same in every language.
String activityText(List<ActivityEntry> entries) {
  final time = DateFormat('yyyy-MM-dd HH:mm:ss');
  return [
    'Kemloop $appVersion, ${Platform.operatingSystem}',
    for (final e in entries)
      [
        time.format(e.at),
        e.problem ? 'PROBLEM' : 'ok',
        e.kind.name,
        if (e.count > 1) 'x${e.count}',
        if (e.detail.isNotEmpty) '(${e.detail})',
      ].join(' '),
  ].join('\n');
}

/// One event.
class ActivityTile extends StatelessWidget {
  const ActivityTile({super.key, required this.entry, this.showDetail = false});

  final ActivityEntry entry;

  /// The technical detail of a problem, which is in English.
  final bool showDetail;

  @override
  Widget build(BuildContext context) {
    final l = AppLocalizations.of(context);
    final theme = Theme.of(context);
    final locale = Localizations.localeOf(context).toString();
    final now = DateTime.now();
    final at = entry.at;
    final today = at.year == now.year && at.month == now.month && at.day == now.day;
    final title = activityTitle(l, entry);
    return ListTile(
      dense: true,
      leading: Icon(
        _icon(entry.kind),
        size: 20,
        color: entry.problem ? theme.colorScheme.error : null,
      ),
      title: Text(entry.count > 1 ? '$title (×${entry.count})' : title),
      subtitle: showDetail && entry.problem && entry.detail.isNotEmpty ? Text(entry.detail) : null,
      trailing: Text(
        today ? DateFormat.Hms(locale).format(at) : DateFormat.MMMd(locale).add_Hm().format(at),
        style: theme.textTheme.bodySmall?.copyWith(color: BrandColors.of(context).textMuted),
      ),
    );
  }
}

/// The last events, inside the node tab.
class RecentActivity extends StatelessWidget {
  const RecentActivity({super.key, required this.log, required this.live});

  final ActivityLog log;

  /// Whether the full list keeps itself up to date (off in tests).
  final bool live;

  static const _shown = 5;

  @override
  Widget build(BuildContext context) {
    final l = AppLocalizations.of(context);
    return ListenableBuilder(
      listenable: log,
      builder: (context, _) => Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Row(
            children: [
              Expanded(
                child: Padding(
                  padding: const EdgeInsets.only(left: 16),
                  child: Text(l.activityTitle, style: Theme.of(context).textTheme.titleMedium),
                ),
              ),
              if (log.entries.isNotEmpty)
                TextButton(
                  key: const Key('activity-all'),
                  onPressed: () => Navigator.of(context).push(
                    MaterialPageRoute(
                      builder: (_) => ActivityScreen(log: log, live: live),
                    ),
                  ),
                  child: Text(l.activitySeeAll),
                ),
            ],
          ),
          if (log.entries.isEmpty)
            Padding(padding: const EdgeInsets.all(16), child: Text(l.activityEmpty))
          else
            for (final e in log.entries.take(_shown)) ActivityTile(entry: e),
        ],
      ),
    );
  }
}

/// The whole log, to read it as it happens and to copy it.
class ActivityScreen extends StatefulWidget {
  const ActivityScreen({super.key, required this.log, required this.live});

  final ActivityLog log;
  final bool live;

  @override
  State<ActivityScreen> createState() => _ActivityScreenState();
}

class _ActivityScreenState extends State<ActivityScreen> {
  Timer? _timer;
  bool _problemsOnly = false;

  @override
  void initState() {
    super.initState();
    if (widget.live) {
      _timer = Timer.periodic(const Duration(seconds: 1), (_) => widget.log.refresh());
    }
  }

  @override
  void dispose() {
    _timer?.cancel();
    super.dispose();
  }

  Future<void> _copy() async {
    final l = AppLocalizations.of(context);
    await Clipboard.setData(ClipboardData(text: activityText(widget.log.entries)));
    if (!mounted) return;
    ScaffoldMessenger.of(context).showSnackBar(SnackBar(content: Text(l.activityCopied)));
  }

  @override
  Widget build(BuildContext context) {
    final l = AppLocalizations.of(context);
    return Scaffold(
      appBar: AppBar(
        title: Text(l.activityTitle),
        actions: [
          IconButton(
            key: const Key('activity-copy'),
            icon: const Icon(BrandIcons.copy),
            tooltip: l.activityCopy,
            onPressed: _copy,
          ),
          IconButton(
            key: const Key('activity-clear'),
            icon: const Icon(BrandIcons.trash2),
            tooltip: l.activityClear,
            onPressed: widget.log.clear,
          ),
        ],
      ),
      body: ListenableBuilder(
        listenable: widget.log,
        builder: (context, _) {
          final entries = [
            for (final e in widget.log.entries)
              if (e.problem || !_problemsOnly) e,
          ];
          return Align(
            alignment: Alignment.topCenter,
            child: ConstrainedBox(
              constraints: const BoxConstraints(maxWidth: 640),
              child: ListView.builder(
                itemCount: entries.isEmpty ? 2 : entries.length + 1,
                itemBuilder: (context, i) {
                  if (i > 0) {
                    return entries.isEmpty
                        ? Padding(
                            padding: const EdgeInsets.all(16),
                            child: Text(_problemsOnly ? l.activityNoProblems : l.activityEmpty),
                          )
                        : ActivityTile(entry: entries[i - 1], showDetail: true);
                  }
                  return Column(
                    children: [
                      Padding(
                        padding: const EdgeInsets.fromLTRB(16, 8, 16, 0),
                        child: Text(l.activityPrivacy),
                      ),
                      SwitchListTile(
                        key: const Key('activity-problems'),
                        title: Text(l.activityProblemsOnly),
                        value: _problemsOnly,
                        onChanged: (v) => setState(() => _problemsOnly = v),
                      ),
                    ],
                  );
                },
              ),
            ),
          );
        },
      ),
    );
  }
}
