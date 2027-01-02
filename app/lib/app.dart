import 'dart:async';
import 'dart:math' as math;

import 'package:material_ui/material_ui.dart';

import 'always_on.dart';
import 'backup.dart';
import 'core.dart';
import 'links.dart';
import 'messenger.dart';
import 'node.dart';
import 'notifications.dart';
import 'l10n/generated/app_localizations.dart';
import 'screens/home.dart';
import 'screens/welcome.dart';
import 'settings.dart';
import 'test_chain.dart';
import 'theme.dart';
import 'update.dart';
import 'voice.dart';
import 'wallet.dart';

/// The Kemloop app: the welcome screen until an account exists, then home.
class KemloopApp extends StatefulWidget {
  const KemloopApp({
    super.key,
    required this.core,
    required this.settings,
    this.locale,
    this.links,
    this.updates = const NoUpdates(),
    this.notifications = const NoNotifications(),
    this.computer = const NoComputer(),
    this.background = false,
    this.files = const DeviceBackupFiles(),
    this.voice,
    this.now = DateTime.now,
    this.syncInterval = const Duration(seconds: 15),
  });

  final Core core;
  final AppSettings settings;

  /// Fixed locale for tests; the language chosen in Settings otherwise.
  final Locale? locale;

  /// Contact links that open the app (none in tests).
  final IncomingLinks? links;

  /// Where new versions of the app come from (none in tests).
  final UpdateSource updates;

  /// How the device shows notifications (none in tests).
  final NotificationSystem notifications;

  /// What keeps a computer's node on (nothing on phones and in tests).
  final ComputerSystem computer;

  /// Windows opened the app, next to the clock and without showing its window.
  final bool background;

  /// Where backups of the account are saved (memory in tests).
  final BackupFiles files;

  /// The microphone and the speaker (fake in tests).
  final VoiceDevice? voice;

  /// The clock; fixed in tests.
  final DateTime Function() now;

  /// How often to read new messages while the app is on screen (null in tests).
  final Duration? syncInterval;

  @override
  State<KemloopApp> createState() => _KemloopAppState();
}

class _KemloopAppState extends State<KemloopApp> {
  late Future<AccountInfo?> _account;
  late final Messenger _messenger = Messenger(
    widget.core,
    widget.settings,
    interval: widget.syncInterval,
    background: widget.background,
  );
  late final NodeController _node = NodeController(widget.core, widget.settings);
  late final AlwaysOnController _alwaysOn = AlwaysOnController(
    widget.computer,
    widget.settings,
    _node,
    onShown: () => _messenger.background = false,
  );

  late final NotificationController _notices = NotificationController(
    widget.notifications,
    widget.core,
    widget.settings,
    _messenger,
    locale: widget.locale,
  );

  late final TestChainController _chain = TestChainController(widget.core, widget.settings);
  late final WalletController _wallet = WalletController(
    widget.core,
    interval: widget.syncInterval == null ? null : const Duration(minutes: 1),
  );

  late final UpdateController _updates = UpdateController(
    widget.updates,
    widget.settings,
    beforeInstall: () async {
      await _chain.stop();
      await _node.stop();
    },
    afterFailure: () async {
      await _chain.start();
      await _node.start();
    },
    now: widget.now,
  );

  late final VoiceDevice _voice = widget.voice ?? SystemVoiceDevice();

  @override
  void initState() {
    super.initState();
    _account = _load();
    _updates.start();
    _notices.start();
    _alwaysOn.start();
  }

  @override
  void dispose() {
    _node.removeListener(_nodeChanged);
    _alwaysOn.dispose();
    _notices.dispose();
    _messenger.dispose();
    _node.dispose();
    _updates.dispose();
    _chain.dispose();
    _wallet.dispose();
    _voice.dispose();
    super.dispose();
  }

  Future<AccountInfo?> _load() async {
    if (!widget.core.hasAccount) return null;
    final info = await widget.core.loadAccount();
    unawaited(_run());
    return info;
  }

  bool _running = false;
  late NodeState _nodeWas;

  /// Starts what works for the account. It does not wait for a screen, because
  /// Flutter may draw none while the window is hidden. The node goes first, so
  /// that this computer connects to it right away.
  Future<void> _run() async {
    if (_running || !mounted) return;
    _running = true;
    _nodeWas = _node.state;
    _node.addListener(_nodeChanged);
    unawaited(_chain.start());
    unawaited(_wallet.start());
    await _node.start();
    await _messenger.start();
  }

  void _nodeChanged() {
    final now = _node.state;
    if (now == _nodeWas) return;
    final was = _nodeWas;
    _nodeWas = now;
    if (now == NodeState.on || was == NodeState.on) _messenger.reconnect();
  }

  void _created(AccountInfo info) {
    unawaited(_run());
    setState(() {
      _account = Future.value(info);
    });
  }

  @override
  Widget build(BuildContext context) {
    return ListenableBuilder(
      listenable: widget.settings,
      builder: (context, _) => MaterialApp(
        onGenerateTitle: (context) => AppLocalizations.of(context).appName,
        debugShowCheckedModeBanner: false,
        locale: widget.locale ?? widget.settings.language.locale,
        localizationsDelegates: const [
          AppLocalizations.delegate,
          ...GlobalMaterialLocalizations.delegates,
        ],
        supportedLocales: AppLocalizations.supportedLocales,
        theme: brandTheme(BrandColors.light),
        darkTheme: brandTheme(BrandColors.dark),
        themeMode: widget.settings.themeMode,
        // The chosen size never makes text smaller than the phone's own setting.
        builder: (context, child) {
          final media = MediaQuery.of(context);
          final scale = math.max(media.textScaler.scale(1), widget.settings.textSize.scale);
          return MediaQuery(
            data: media.copyWith(textScaler: TextScaler.linear(scale)),
            child: VoiceScope(device: _voice, child: child!),
          );
        },
        home: FutureBuilder<AccountInfo?>(
          future: _account,
          builder: (context, snap) {
            if (snap.connectionState != ConnectionState.done) {
              return const Scaffold(body: Center(child: CircularProgressIndicator()));
            }
            if (snap.hasError) {
              return _LoadError(
                onRetry: () {
                  final next = _load();
                  setState(() {
                    _account = next;
                  });
                },
              );
            }
            final info = snap.data;
            return info == null
                ? WelcomeScreen(
                    core: widget.core,
                    settings: widget.settings,
                    files: widget.files,
                    onCreated: _created,
                  )
                : HomeScreen(
                    core: widget.core,
                    settings: widget.settings,
                    messenger: _messenger,
                    node: _node,
                    alwaysOn: _alwaysOn,
                    updates: _updates,
                    notices: _notices,
                    wallet: _wallet,
                    chain: _chain,
                    account: info,
                    files: widget.files,
                    links: widget.links,
                  );
          },
        ),
      ),
    );
  }
}

class _LoadError extends StatelessWidget {
  const _LoadError({required this.onRetry});

  final VoidCallback onRetry;

  @override
  Widget build(BuildContext context) {
    final l = AppLocalizations.of(context);
    return Scaffold(
      body: Center(
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            Text(l.errorGeneric),
            const SizedBox(height: 16),
            FilledButton(onPressed: onRetry, child: Text(l.retry)),
          ],
        ),
      ),
    );
  }
}
