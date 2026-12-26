import 'package:flutter/services.dart';
import 'package:material_ui/material_ui.dart';
import 'package:qr_flutter/qr_flutter.dart';
import 'package:share_plus/share_plus.dart';

import '../brand_icons.dart';
import '../core.dart';
import '../l10n/generated/app_localizations.dart';
import '../theme.dart';

/// This account's QR code and contact link, and the security code to compare in person.
class MyCodeScreen extends StatelessWidget {
  const MyCodeScreen({super.key, required this.account});

  final AccountInfo account;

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
                data: account.contactLink,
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
                onPressed: () =>
                    SharePlus.instance.share(ShareParams(text: l.shareText(account.contactLink))),
              ),
              OutlinedButton.icon(
                icon: const Icon(BrandIcons.copy),
                label: Text(l.copyLink),
                onPressed: () async {
                  await Clipboard.setData(ClipboardData(text: account.contactLink));
                  if (context.mounted) {
                    ScaffoldMessenger.of(context)
                        .showSnackBar(SnackBar(content: Text(l.linkCopied)));
                  }
                },
              ),
            ],
          ),
          const SizedBox(height: 32),
          Text(l.securityCode, style: theme.textTheme.titleMedium),
          const SizedBox(height: 4),
          Text(l.securityCodeHelp),
          const SizedBox(height: 8),
          SelectableText(
            account.fingerprint,
            key: const Key('fingerprint'),
            style: theme.textTheme.bodyLarge?.copyWith(fontFamily: brandMono, height: 1.6),
          ),
        ],
      ),
    );
  }
}
