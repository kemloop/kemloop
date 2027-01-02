import 'dart:io';

import 'package:file_picker/file_picker.dart';
import 'package:material_ui/material_ui.dart';

import '../brand_icons.dart';
import '../core.dart';
import '../l10n/generated/app_localizations.dart';
import '../theme.dart';
import 'voice_note.dart';

/// `3.4 MB`, with the decimal mark of the language.
String formatSize(BuildContext context, int bytes) {
  final comma = Localizations.localeOf(context).languageCode == 'es';
  String one(double n) {
    final text = n.toStringAsFixed(n < 10 ? 1 : 0);
    return comma ? text.replaceFirst('.', ',') : text;
  }

  if (bytes < 1024) return '$bytes B';
  if (bytes < 1024 * 1024) return '${one(bytes / 1024)} KB';
  return '${one(bytes / (1024 * 1024))} MB';
}

/// What the list of chats says of a message with [file].
String fileSummary(AppLocalizations l, ChatFile file) => switch (file.kind) {
  ChatFileKind.photo => l.attachPhoto,
  ChatFileKind.voice => '${l.voiceNote} (${formatClock(file.duration)})',
  ChatFileKind.file => file.name,
};

String _fileName(ChatFile file) => file.kind == ChatFileKind.voice ? 'voice.aac' : file.name;

/// Asks where to keep a copy of [file], outside the app.
Future<void> saveChatFile(BuildContext context, ChatFile file, DateTime at) async {
  final l = AppLocalizations.of(context);
  final messages = ScaffoldMessenger.of(context);
  String two(int n) => '$n'.padLeft(2, '0');
  final day = '${at.year}-${two(at.month)}-${two(at.day)}';
  final name = file.kind == ChatFileKind.photo ? 'kemloop-$day.jpg' : _fileName(file);
  try {
    final bytes = await File(file.path).readAsBytes();
    final saved = await FilePicker.saveFile(fileName: name, bytes: bytes);
    if (saved != null) messages.showSnackBar(SnackBar(content: Text(l.fileSaved)));
  } on Exception {
    messages.showSnackBar(SnackBar(content: Text(l.errorGeneric)));
  }
}

/// The photo or file of a message, inside its bubble.
class ChatFileView extends StatefulWidget {
  const ChatFileView({
    super.key,
    required this.file,
    required this.at,
    required this.sender,
    required this.hidden,
  });

  final ChatFile file;
  final DateTime at;
  final String sender;

  /// It is a photo of someone who is not a contact: the user decides whether to
  /// see it, and until then it is not even opened.
  final bool hidden;

  @override
  State<ChatFileView> createState() => _ChatFileViewState();
}

class _ChatFileViewState extends State<ChatFileView> {
  bool _shown = false;

  @override
  Widget build(BuildContext context) {
    final file = widget.file;
    if (file.kind != ChatFileKind.photo) {
      return InkWell(
        key: const Key('file'),
        onTap: () => saveChatFile(context, file, widget.at),
        child: FileCard(name: _fileName(file), size: file.size),
      );
    }
    final l = AppLocalizations.of(context);
    final brand = BrandColors.of(context);
    // Tall and wide ones show their middle: touching them shows the rest.
    final shape = (file.width / file.height).clamp(0.6, 2.2);
    final hidden = widget.hidden && !_shown;
    return ConstrainedBox(
      constraints: BoxConstraints(maxWidth: shape < 1 ? 300 * shape : 300),
      child: AspectRatio(
        aspectRatio: shape,
        child: ClipRRect(
          // Parallel to the corners of the message.
          borderRadius: BorderRadius.circular(14),
          child: hidden
              ? Material(
                  color: brand.surfaceRaised,
                  child: InkWell(
                    key: const Key('show-photo'),
                    onTap: () => setState(() => _shown = true),
                    child: Column(
                      mainAxisAlignment: MainAxisAlignment.center,
                      children: [
                        Icon(BrandIcons.image, color: brand.textMuted),
                        const SizedBox(height: 8),
                        Text(l.photoShow, textAlign: TextAlign.center),
                      ],
                    ),
                  ),
                )
              : GestureDetector(
                  key: const Key('photo'),
                  onTap: () => Navigator.of(context).push(
                    MaterialPageRoute<void>(
                      builder: (_) => PhotoScreen(file: file, at: widget.at, title: widget.sender),
                    ),
                  ),
                  child: Image.file(
                    File(file.path),
                    fit: BoxFit.cover,
                    // No more pixels in memory than a sharp screen shows.
                    cacheWidth: file.width > 900 ? 900 : null,
                    semanticLabel: l.attachPhoto,
                    errorBuilder: (_, _, _) => ColoredBox(
                      color: brand.surfaceRaised,
                      child: Icon(BrandIcons.triangleAlert, color: brand.textMuted),
                    ),
                  ),
                ),
        ),
      ),
    );
  }
}

/// The name and size of a file.
class FileCard extends StatelessWidget {
  const FileCard({super.key, required this.name, required this.size});

  final String name;
  final int size;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final brand = BrandColors.of(context);
    return Row(
      mainAxisSize: MainAxisSize.min,
      children: [
        Container(
          width: 44,
          height: 44,
          decoration: BoxDecoration(
            color: brand.infoContainer,
            borderRadius: BorderRadius.circular(12),
          ),
          child: Icon(BrandIcons.file, color: brand.info),
        ),
        const SizedBox(width: 12),
        Flexible(
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            mainAxisSize: MainAxisSize.min,
            children: [
              Text(
                name,
                maxLines: 2,
                overflow: TextOverflow.ellipsis,
                style: theme.textTheme.bodyLarge,
              ),
              Text(formatSize(context, size), style: theme.textTheme.labelSmall),
            ],
          ),
        ),
      ],
    );
  }
}

/// A photo in full, to zoom in and to save.
class PhotoScreen extends StatelessWidget {
  const PhotoScreen({super.key, required this.file, required this.at, required this.title});

  final ChatFile file;
  final DateTime at;
  final String title;

  @override
  Widget build(BuildContext context) {
    final l = AppLocalizations.of(context);
    return Scaffold(
      appBar: AppBar(
        title: Text(title, overflow: TextOverflow.ellipsis),
        actions: [
          IconButton(
            key: const Key('save-photo'),
            icon: const Icon(BrandIcons.download),
            tooltip: l.save,
            onPressed: () => saveChatFile(context, file, at),
          ),
        ],
      ),
      body: SafeArea(
        child: InteractiveViewer(
          maxScale: 6,
          child: Center(child: Image.file(File(file.path), semanticLabel: l.attachPhoto)),
        ),
      ),
    );
  }
}
