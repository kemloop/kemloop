import 'package:flutter/services.dart';
import 'package:material_ui/material_ui.dart';
import 'package:qr_flutter/qr_flutter.dart';
import 'package:share_plus/share_plus.dart';

import '../brand_icons.dart';
import '../core.dart';
import '../l10n/generated/app_localizations.dart';
import '../settings.dart';
import '../theme.dart';

/// This account's QR code and contact link, and the security code to compare in person.
class MyCodeScreen extends StatefulWidget {
  const MyCodeScreen({
    super.key,
    required this.core,
    required this.settings,
    required this.account,
  });

  final Core core;
  final AppSettings settings;
  final AccountInfo account;

  @override
  State<MyCodeScreen> createState() => _MyCodeScreenState();
}

class _MyCodeScreenState extends State<MyCodeScreen> {
  late String _link = widget.account.contactLink;

  @override
  void initState() {
    super.initState();
    _load();
  }

  /// The nodes in the link change when the user moves to another one.
  Future<void> _load() async {
    try {
      final link = await widget.core.contactLink(outside: widget.settings.global ?? false);
      if (mounted) setState(() => _link = link);
    } on CoreException {
      // The plain link still works on this Wi-Fi.
    }
  }

  @override
  Widget build(BuildContext context) {
    final l = AppLocalizations.of(context);
    final theme = Theme.of(context);
    return Scaffold(
      appBar: AppBar(title: Text(l.myCodeTitle)),
      body: ListView(
        padding: const EdgeInsets.all(24),
        children: [
          Text(l.myCodeBody, style: theme.textTheme.bodyLarge, textAlign: TextAlign.center),
          const SizedBox(height: 24),
          Center(
            child: Container(
              padding: const EdgeInsets.all(16),
              decoration: BoxDecoration(
                color: Colors.white,
                borderRadius: BorderRadius.circular(16),
              ),
              child: QrImageView(
                key: const Key('my-qr'),
                data: _link,
                size: 240,
                semanticsLabel: l.myCode,
              ),
            ),
          ),
          const SizedBox(height: 24),
          Wrap(
            alignment: WrapAlignment.center,
            spacing: 12,
            runSpacing: 12,
            children: [
              FilledButton.icon(
                icon: const Icon(BrandIcons.share2),
                label: Text(l.shareLink),
                onPressed: () => SharePlus.instance.share(ShareParams(text: l.shareText(_link))),
              ),
              OutlinedButton.icon(
                icon: const Icon(BrandIcons.copy),
                label: Text(l.copyLink),
                onPressed: () async {
                  await Clipboard.setData(ClipboardData(text: _link));
                  if (context.mounted) {
                    ScaffoldMessenger.of(context)
                        .showSnackBar(SnackBar(content: Text(l.linkCopied)));
                  }
                },
              ),
            ],
          ),
          if (!(widget.settings.global ?? false)) ...[
            const SizedBox(height: 16),
            Text(l.myCodeLocal, key: const Key('code-local'), textAlign: TextAlign.center),
          ],
          const SizedBox(height: 32),
          Text(l.securityCode, style: theme.textTheme.titleMedium),
          const SizedBox(height: 4),
          Text(l.securityCodeHelp),
          const SizedBox(height: 8),
          SelectableText(
            widget.account.fingerprint,
            key: const Key('fingerprint'),
            style: theme.textTheme.bodyLarge?.copyWith(fontFamily: brandMono, height: 1.6),
          ),
        ],
      ),
    );
  }
}
