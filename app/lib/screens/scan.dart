import 'package:flutter/foundation.dart';
import 'package:material_ui/material_ui.dart';
import 'package:qr_code_scanner_plus/qr_code_scanner_plus.dart';

import '../l10n/generated/app_localizations.dart';

/// Reads a QR code with the camera, on the device alone: no frame is kept or
/// sent. Only on phones; on a computer, addresses are pasted.
class ScanScreen extends StatefulWidget {
  const ScanScreen({super.key, required this.hint, required this.wrong, required this.read});

  /// What to point the camera at.
  final String hint;

  /// What to say about a code that is not of use here.
  final String wrong;

  /// What a code says to this screen's caller; null if it is not of use.
  final String? Function(String code) read;

  static bool get available => defaultTargetPlatform == TargetPlatform.android && !kIsWeb;

  /// Shows the camera until it reads a code of use; null if the user goes back.
  static Future<String?> open(
    BuildContext context, {
    required String hint,
    required String wrong,
    required String? Function(String code) read,
  }) => Navigator.of(context).push<String>(
    MaterialPageRoute(
      builder: (_) => ScanScreen(hint: hint, wrong: wrong, read: read),
    ),
  );

  @override
  State<ScanScreen> createState() => ScanScreenState();
}

class ScanScreenState extends State<ScanScreen> {
  final _view = GlobalKey(debugLabel: 'camera');
  bool _done = false;
  bool _wrong = false;
  bool _denied = false;

  /// The camera read [code]. It reads the same one many times per second.
  void found(String? code) {
    if (_done || code == null || !mounted) return;
    final result = widget.read(code);
    if (result == null) {
      if (!_wrong) setState(() => _wrong = true);
      return;
    }
    _done = true;
    Navigator.of(context).pop(result);
  }

  @override
  Widget build(BuildContext context) {
    final l = AppLocalizations.of(context);
    final theme = Theme.of(context);
    return Scaffold(
      appBar: AppBar(title: Text(l.scanTitle)),
      body: Column(
        children: [
          Expanded(
            child: _denied
                ? Center(
                    child: Padding(
                      padding: const EdgeInsets.all(32),
                      child: Text(l.scanNoPermission, textAlign: TextAlign.center),
                    ),
                  )
                : QRView(
                    key: _view,
                    formatsAllowed: const [BarcodeFormat.qrcode],
                    cameraErrorMessage: l.scanNoCamera,
                    cameraRetryLabel: l.retry,
                    onPermissionSet: (_, allowed) {
                      if (mounted && !allowed) setState(() => _denied = true);
                    },
                    onQRViewCreated: (camera) =>
                        camera.scannedDataStream.listen((code) => found(code.code)),
                  ),
          ),
          if (!_denied)
            SafeArea(
              top: false,
              child: Padding(
                padding: const EdgeInsets.all(24),
                child: Text(
                  _wrong ? widget.wrong : widget.hint,
                  textAlign: TextAlign.center,
                  style: theme.textTheme.bodyLarge,
                ),
              ),
            ),
        ],
      ),
    );
  }
}
