import 'dart:math' as math;

import 'package:material_ui/material_ui.dart';

import 'core.dart';
import 'links.dart';
import 'l10n/generated/app_localizations.dart';
import 'screens/home.dart';
import 'screens/welcome.dart';
import 'settings.dart';

/// The Kemloop app: the welcome screen until an account exists, then home.
class KemloopApp extends StatefulWidget {
  const KemloopApp({
    super.key,
    required this.core,
    required this.settings,
    this.locale,
    this.links,
  });

  final Core core;
  final AppSettings settings;

  /// Fixed locale for tests; the phone's language otherwise.
  final Locale? locale;

  /// Contact links that open the app (none in tests).
  final IncomingLinks? links;

  @override
  State<KemloopApp> createState() => _KemloopAppState();
}

class _KemloopAppState extends State<KemloopApp> {
  late Future<AccountInfo?> _account;

  @override
  void initState() {
    super.initState();
    _account = _load();
  }

  Future<AccountInfo?> _load() async => widget.core.hasAccount ? widget.core.loadAccount() : null;

  void _created(AccountInfo info) {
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
        locale: widget.locale,
        localizationsDelegates: const [
          AppLocalizations.delegate,
          ...GlobalMaterialLocalizations.delegates,
        ],
        supportedLocales: AppLocalizations.supportedLocales,
        theme: ThemeData(colorSchemeSeed: const Color(0xFF1B6E6A), useMaterial3: true),
        darkTheme: ThemeData(
          colorSchemeSeed: const Color(0xFF1B6E6A),
          brightness: Brightness.dark,
          useMaterial3: true,
        ),
        // The chosen size never makes text smaller than the phone's own setting.
        builder: (context, child) {
          final media = MediaQuery.of(context);
          final scale = math.max(media.textScaler.scale(1), widget.settings.textSize.scale);
          return MediaQuery(
            data: media.copyWith(textScaler: TextScaler.linear(scale)),
            child: child!,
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
                ? WelcomeScreen(core: widget.core, onCreated: _created)
                : HomeScreen(
                    core: widget.core,
                    settings: widget.settings,
                    account: info,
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
