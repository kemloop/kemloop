import 'dart:ui' as ui;

import 'package:file_picker/file_picker.dart';
import 'package:flutter/foundation.dart';
import 'package:material_ui/material_ui.dart';

import '../brand_icons.dart';
import '../core.dart';
import '../l10n/generated/app_localizations.dart';
import '../photo.dart';
import '../theme.dart';
import 'chat_file.dart';

/// The largest photo that is opened to send it: it is made smaller first.
const _maxOriginal = 80 * 1024 * 1024;

/// Lets the user choose a photo or a file, shows it, and queues it for
/// [address] if they send it. Returns the chat it is in; null if nothing was sent.
Future<String?> attachTo(
  BuildContext context, {
  required Core core,
  required String address,
  required String name,
  String? chat,
}) async {
  final l = AppLocalizations.of(context);
  final messages = ScaffoldMessenger.of(context);
  final navigator = Navigator.of(context);
  void say(String text) => messages.showSnackBar(SnackBar(content: Text(text)));

  // Computers have one dialog for everything.
  final phone = defaultTargetPlatform == TargetPlatform.android;
  final type = phone ? await _ask(context) : FileType.any;
  if (type == null) return null;
  try {
    final picked = await FilePicker.pickFile(type: type);
    if (picked == null) return null;
    final Uint8List bytes;
    try {
      final size = await picked.length() ?? 0;
      if (size > _maxOriginal) {
        say(l.fileTooLarge);
        return null;
      }
      bytes = await picked.readAsBytes();
    } finally {
      // Android hands over a copy, with the place where a photo was taken.
      if (phone) await FilePicker.clearTemporaryFiles();
    }
    final looks = looksLike(bytes);
    if (looks != FileLooks.photo && bytes.length > maxFileSize) {
      say(l.fileTooLarge);
      return null;
    }
    PreparedPhoto? photo;
    if (looks == FileLooks.photo) {
      // Never sent as it is when it cannot be opened: it may tell the place.
      try {
        photo = await preparePhoto(bytes);
      } on Exception {
        say(l.photoUnreadable);
        return null;
      }
    }
    final send = await navigator.push<bool>(
      MaterialPageRoute(
        fullscreenDialog: true,
        builder: (_) => AttachmentScreen(
          to: name,
          photo: photo,
          fileName: picked.name,
          size: bytes.length,
          video: looks == FileLooks.video,
        ),
      ),
    );
    if (send != true) return null;
    return photo == null
        ? await core.queueFile(address, chat, picked.name, bytes)
        : await core.queuePhoto(
            address,
            chat,
            photo.pixels,
            width: photo.width,
            height: photo.height,
          );
  } on CoreException catch (e) {
    say(e.failure == CoreFailure.fileTooLarge ? l.fileTooLarge : l.errorGeneric);
  } on Exception {
    say(l.errorGeneric);
  }
  return null;
}

Future<FileType?> _ask(BuildContext context) {
  final l = AppLocalizations.of(context);
  return showModalBottomSheet<FileType>(
    context: context,
    showDragHandle: true,
    builder: (context) => SafeArea(
      child: Column(
        mainAxisSize: MainAxisSize.min,
        children: [
          ListTile(
            leading: const Icon(BrandIcons.image),
            title: Text(l.attachPhoto),
            onTap: () => Navigator.pop(context, FileType.image),
          ),
          ListTile(
            leading: const Icon(BrandIcons.file),
            title: Text(l.attachFile),
            onTap: () => Navigator.pop(context, FileType.any),
          ),
        ],
      ),
    ),
  );
}

/// What is about to be sent, and the button to send it. Pops with true.
class AttachmentScreen extends StatefulWidget {
  const AttachmentScreen({
    super.key,
    required this.to,
    required this.photo,
    required this.fileName,
    required this.size,
    required this.video,
  });

  final String to;

  /// Null for a file, which goes as it is.
  final PreparedPhoto? photo;
  final String fileName;
  final int size;
  final bool video;

  @override
  State<AttachmentScreen> createState() => _AttachmentScreenState();
}

class _AttachmentScreenState extends State<AttachmentScreen> {
  ui.Image? _image;

  @override
  void initState() {
    super.initState();
    final photo = widget.photo;
    if (photo == null) return;
    // These pixels are what is sent.
    ui.decodeImageFromPixels(photo.pixels, photo.width, photo.height, ui.PixelFormat.rgba8888, (
      image,
    ) {
      if (!mounted) return image.dispose();
      setState(() => _image = image);
    });
  }

  @override
  void dispose() {
    _image?.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final l = AppLocalizations.of(context);
    final theme = Theme.of(context);
    final photo = widget.photo != null;
    final note = photo ? l.photoPrivate : (widget.video ? l.videoPlace : null);
    return Scaffold(
      appBar: AppBar(title: Text(widget.to, overflow: TextOverflow.ellipsis)),
      body: SafeArea(
        child: Column(
          children: [
            Expanded(
              child: Padding(
                padding: const EdgeInsets.all(16),
                child: Center(
                  child: photo
                      ? ClipRRect(
                          borderRadius: BorderRadius.circular(16),
                          child: RawImage(image: _image, fit: BoxFit.contain),
                        )
                      : FileCard(name: widget.fileName, size: widget.size),
                ),
              ),
            ),
            Padding(
              padding: const EdgeInsets.fromLTRB(20, 4, 12, 12),
              child: Row(
                children: [
                  Expanded(
                    child: note == null
                        ? const SizedBox()
                        : Row(
                            children: [
                              Icon(
                                photo ? BrandIcons.shieldCheck : BrandIcons.info,
                                size: 18,
                                color: BrandColors.of(context).textMuted,
                              ),
                              const SizedBox(width: 8),
                              Expanded(
                                child: Text(
                                  note,
                                  style: theme.textTheme.bodySmall?.copyWith(
                                    color: BrandColors.of(context).textMuted,
                                  ),
                                ),
                              ),
                            ],
                          ),
                  ),
                  const SizedBox(width: 12),
                  IconButton.filled(
                    key: const Key('send-file'),
                    icon: const Icon(BrandIcons.send),
                    tooltip: l.send,
                    onPressed: () => Navigator.pop(context, true),
                  ),
                ],
              ),
            ),
          ],
        ),
      ),
    );
  }
}
