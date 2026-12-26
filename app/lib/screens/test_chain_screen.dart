import 'dart:async';
import 'dart:io' show Platform;

import 'package:flutter/services.dart';
import 'package:intl/intl.dart';
import 'package:material_ui/material_ui.dart';

import '../brand_icons.dart';
import '../core.dart';
import '../l10n/generated/app_localizations.dart';
import '../node.dart';
import '../test_chain.dart';
import '../theme.dart';
import '../update.dart';
import 'state_card.dart';

/// The test chain inside the node tab: whether it is on, and the way to it.
class TestChainTile extends StatelessWidget {
  const TestChainTile({super.key, required this.chain, required this.node, required this.live});

  final TestChainController chain;
  final NodeController node;
  final bool live;

  @override
  Widget build(BuildContext context) {
    final l = AppLocalizations.of(context);
    return Card(
      margin: const EdgeInsets.only(bottom: 16),
      clipBehavior: Clip.antiAlias,
      child: ListenableBuilder(
        listenable: chain,
        builder: (context, _) => ListTile(
          key: const Key('chain-open'),
          leading: const Icon(BrandIcons.boxes),
          title: Text(l.chainTitle),
          subtitle: Text(_word(l, chain)),
          trailing: TextButton(onPressed: () => _open(context), child: Text(l.nodeSee)),
          onTap: () => _open(context),
        ),
      ),
    );
  }

  void _open(BuildContext context) => Navigator.of(context).push<void>(
    MaterialPageRoute(
      builder: (_) => TestChainScreen(chain: chain, node: node, live: live),
    ),
  );
}

String _word(AppLocalizations l, TestChainController chain) => switch (chain.state) {
  ChainState.off => l.chainOff,
  ChainState.starting => l.chainStarting,
  ChainState.on => (chain.status?.height ?? 0) == 0 ? l.chainStarting : l.chainOn,
  ChainState.failed => l.chainFailed,
};

/// The errors as text to send to someone who can help: the same in every language.
String chainErrorsText(ChainStatus status) {
  final time = DateFormat('yyyy-MM-dd HH:mm:ss');
  return [
    'Kemloop $appVersion, ${Platform.operatingSystem}, test chain at block ${status.height}',
    for (final e in status.errors)
      [time.format(e.at), e.source.name, if (e.count > 1) 'x${e.count}', e.detail].join(' '),
  ].join('\n');
}

/// Turns this computer's test chain on and off, changes how many nodes the
/// network needs, and lists the errors.
class TestChainScreen extends StatefulWidget {
  const TestChainScreen({super.key, required this.chain, required this.node, required this.live});

  final TestChainController chain;
  final NodeController node;

  /// Whether the screen keeps itself up to date (off in tests).
  final bool live;

  @override
  State<TestChainScreen> createState() => _TestChainScreenState();
}

class _TestChainScreenState extends State<TestChainScreen> {
  Timer? _timer;
  bool _changing = false;

  @override
  void initState() {
    super.initState();
    widget.chain.refresh();
    if (widget.live) {
      _timer = Timer.periodic(const Duration(seconds: 3), (_) => widget.chain.refresh());
    }
  }

  @override
  void dispose() {
    _timer?.cancel();
    super.dispose();
  }

  Future<void> _wanted(int wanted) async {
    setState(() => _changing = true);
    final ok = await widget.chain.setWanted(wanted);
    if (!mounted) return;
    setState(() => _changing = false);
    if (ok) return;
    final l = AppLocalizations.of(context);
    ScaffoldMessenger.of(context).showSnackBar(SnackBar(content: Text(l.errorGeneric)));
  }

  Future<void> _copy(ChainStatus status) async {
    final l = AppLocalizations.of(context);
    await Clipboard.setData(ClipboardData(text: chainErrorsText(status)));
    if (!mounted) return;
    ScaffoldMessenger.of(context).showSnackBar(SnackBar(content: Text(l.chainErrorsCopied)));
  }

  @override
  Widget build(BuildContext context) {
    final l = AppLocalizations.of(context);
    return Scaffold(
      appBar: AppBar(title: Text(l.chainTitle)),
      body: ListenableBuilder(
        listenable: Listenable.merge([widget.chain, widget.node]),
        builder: (context, _) => Align(
          alignment: Alignment.topCenter,
          child: ConstrainedBox(
            constraints: const BoxConstraints(maxWidth: 640),
            child: ListView(padding: const EdgeInsets.all(16), children: _content(context, l)),
          ),
        ),
      ),
    );
  }

  List<Widget> _content(BuildContext context, AppLocalizations l) {
    final chain = widget.chain;
    final status = chain.status;
    final colors = BrandColors.of(context);
    final locale = Localizations.localeOf(context).toString();
    final running = chain.state == ChainState.on && (status?.height ?? 0) > 0;
    return [
      StateCard(
        color: switch (chain.state) {
          ChainState.off => colors.textMuted,
          ChainState.failed => colors.error,
          _ => running ? colors.success : colors.warning,
        },
        word: _word(l, chain),
        explanation: switch (chain.state) {
          ChainState.off => l.chainOffBody,
          ChainState.failed => l.chainFailedBody,
          _ => running ? l.chainOnBody : l.chainStartingBody,
        },
      ),
      const SizedBox(height: 16),
      if (chain.state != ChainState.on)
        FilledButton.icon(
          key: const Key('chain-on'),
          onPressed: chain.state == ChainState.starting ? null : chain.turnOn,
          icon: const Icon(BrandIcons.power),
          label: Text(l.chainTurnOn),
        )
      else ...[
        if (widget.node.state != NodeState.on) NoticeCard(text: l.chainNeedsNode),
        if (running && status != null) ...[
          ListTile(
            leading: const Icon(BrandIcons.boxes),
            title: Text(l.chainBlock),
            trailing: Text(
              NumberFormat.decimalPattern(locale).format(status.height),
              style: Theme.of(context).textTheme.titleMedium,
            ),
          ),
          _demand(context, l, status),
        ],
        const SizedBox(height: 16),
        OutlinedButton(
          key: const Key('chain-off'),
          onPressed: chain.turnOff,
          child: Text(l.chainTurnOff),
        ),
      ],
      const Divider(height: 32),
      ..._errors(context, l, status, locale),
    ];
  }

  Widget _demand(BuildContext context, AppLocalizations l, ChainStatus status) => Card(
    margin: const EdgeInsets.only(top: 8),
    child: Padding(
      padding: const EdgeInsets.all(16),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text(l.chainDemand, style: Theme.of(context).textTheme.titleMedium),
          const SizedBox(height: 4),
          Text(l.chainDemandBody),
          Row(
            mainAxisAlignment: MainAxisAlignment.center,
            children: [
              IconButton(
                key: const Key('chain-less'),
                icon: const Icon(BrandIcons.minus),
                tooltip: l.chainLess,
                onPressed: _changing || status.wanted == 0
                    ? null
                    : () => _wanted(status.wanted - 1),
              ),
              Padding(
                padding: const EdgeInsets.symmetric(horizontal: 24),
                child: Text(
                  '${status.wanted}',
                  key: const Key('chain-wanted'),
                  style: Theme.of(context).textTheme.headlineMedium,
                ),
              ),
              IconButton(
                key: const Key('chain-more'),
                icon: const Icon(BrandIcons.plus),
                tooltip: l.chainMore,
                onPressed: _changing ? null : () => _wanted(status.wanted + 1),
              ),
            ],
          ),
        ],
      ),
    ),
  );

  List<Widget> _errors(
    BuildContext context,
    AppLocalizations l,
    ChainStatus? status,
    String locale,
  ) {
    final errors = status?.errors ?? const <ChainError>[];
    return [
      Row(
        children: [
          Expanded(child: Text(l.chainErrors, style: Theme.of(context).textTheme.titleMedium)),
          if (status != null && errors.isNotEmpty) ...[
            IconButton(
              key: const Key('chain-errors-copy'),
              icon: const Icon(BrandIcons.copy),
              tooltip: l.chainErrorsCopy,
              onPressed: () => _copy(status),
            ),
            IconButton(
              key: const Key('chain-errors-clear'),
              icon: const Icon(BrandIcons.trash2),
              tooltip: l.chainErrorsClear,
              onPressed: widget.chain.clearErrors,
            ),
          ],
        ],
      ),
      Text(l.chainErrorsBody),
      const SizedBox(height: 8),
      if (status == null) Text(l.chainErrorsOff) else if (errors.isEmpty) Text(l.chainErrorsNone),
      for (final e in errors)
        ListTile(
          contentPadding: EdgeInsets.zero,
          leading: Icon(BrandIcons.circleX, color: Theme.of(context).colorScheme.error),
          title: Text(
            switch (e.source) {
                  ChainErrorSource.transaction => l.chainErrorTransaction,
                  ChainErrorSource.testCoins => l.chainErrorTestCoins,
                  ChainErrorSource.program => l.chainErrorProgram,
                } +
                (e.count > 1 ? ' (×${e.count})' : ''),
          ),
          subtitle: Text('${DateFormat.MMMd(locale).add_Hm().format(e.at)}\n${e.detail}'),
          isThreeLine: true,
        ),
    ];
  }
}
