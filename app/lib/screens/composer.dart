import 'dart:async';

import 'package:flutter/foundation.dart';
import 'package:flutter/services.dart';
import 'package:material_ui/material_ui.dart';

import '../brand_icons.dart';
import '../l10n/generated/app_localizations.dart';
import '../theme.dart';
import '../voice.dart';
import 'voice_note.dart';

/// Where a message is written: one rounded box with the text on top and the
/// actions below it, all of the same size. While a voice note is recorded the
/// same box shows its volume and its time.
class Composer extends StatefulWidget {
  const Composer({
    super.key,
    required this.controller,
    required this.recorder,
    required this.onSend,
    required this.onVoice,
    this.onRecord,
    this.onAttach,
    this.above,
    this.focusNode,
  });

  final TextEditingController controller;
  final VoiceRecorder recorder;

  /// Sends the text.
  final VoidCallback onSend;
  final void Function(VoiceClip clip) onVoice;

  /// Called before the microphone opens, to silence what is playing.
  final Future<void> Function()? onRecord;

  /// Adds a photo or a file. Without it there is no button.
  final VoidCallback? onAttach;

  /// The message being edited, shown over the text. While it is there, the box
  /// only saves the change.
  final Widget? above;
  final FocusNode? focusNode;

  @override
  State<Composer> createState() => _ComposerState();
}

class _ComposerState extends State<Composer> with WidgetsBindingObserver {
  late final _focus = widget.focusNode ?? FocusNode();

  @override
  void initState() {
    super.initState();
    WidgetsBinding.instance.addObserver(this);
    _focus.addListener(_changed);
  }

  @override
  void dispose() {
    WidgetsBinding.instance.removeObserver(this);
    _focus.removeListener(_changed);
    if (widget.focusNode == null) _focus.dispose();
    super.dispose();
  }

  void _changed() => setState(() {});

  /// Android silences the microphone of an app that is not on screen.
  @override
  void didChangeAppLifecycleState(AppLifecycleState state) {
    if (state == AppLifecycleState.paused) unawaited(widget.recorder.hold());
  }

  Future<void> _record() async {
    final l = AppLocalizations.of(context);
    final messages = ScaffoldMessenger.of(context);
    await widget.onRecord?.call();
    final text = switch (await widget.recorder.start()) {
      RecordStart.started => null,
      RecordStart.notAllowed => l.voiceNoMicrophone,
      RecordStart.failed => l.voiceFailed,
    };
    if (text != null && mounted) messages.showSnackBar(SnackBar(content: Text(text)));
  }

  Future<void> _sendVoice() async {
    final clip = await widget.recorder.finish();
    if (clip != null) widget.onVoice(clip);
  }

  /// With a real keyboard, Enter sends and Shift+Enter starts a new line.
  KeyEventResult _key(FocusNode _, KeyEvent event) {
    final desktop = switch (defaultTargetPlatform) {
      TargetPlatform.windows || TargetPlatform.linux || TargetPlatform.macOS => true,
      _ => false,
    };
    if (!desktop ||
        event is! KeyDownEvent ||
        event.logicalKey != LogicalKeyboardKey.enter ||
        HardwareKeyboard.instance.isShiftPressed ||
        // Enter also accepts what an input method proposes.
        widget.controller.value.composing.isValid) {
      return KeyEventResult.ignored;
    }
    widget.onSend();
    return KeyEventResult.handled;
  }

  @override
  Widget build(BuildContext context) {
    final l = AppLocalizations.of(context);
    final brand = BrandColors.of(context);
    return SafeArea(
      top: false,
      child: Padding(
        padding: const EdgeInsets.fromLTRB(12, 4, 12, 12),
        child: ListenableBuilder(
          listenable: Listenable.merge([widget.recorder, widget.controller]),
          builder: (context, _) {
            final recording =
                widget.recorder.state == RecorderState.recording ||
                widget.recorder.state == RecorderState.held;
            final editing = widget.above != null;
            final empty = widget.controller.text.trim().isEmpty;
            return Container(
              decoration: BoxDecoration(
                color: brand.surface,
                borderRadius: BorderRadius.circular(24),
                border: Border.all(
                  color: _focus.hasFocus && !recording ? brand.textDisabled : brand.borderStrong,
                ),
              ),
              padding: const EdgeInsets.fromLTRB(6, 14, 6, 6),
              child: Column(
                mainAxisSize: MainAxisSize.min,
                children: [
                  ?widget.above,
                  Padding(
                    // What is above starts where the icon below does.
                    padding: EdgeInsets.symmetric(horizontal: recording ? 12 : 16),
                    child: recording
                        ? _Recording(recorder: widget.recorder)
                        : Focus(
                            onKeyEvent: _key,
                            child: TextField(
                              key: const Key('message'),
                              controller: widget.controller,
                              focusNode: _focus,
                              minLines: 1,
                              maxLines: 6,
                              textCapitalization: TextCapitalization.sentences,
                              decoration: InputDecoration(
                                hintText: l.messageHint,
                                isCollapsed: true,
                                filled: false,
                                border: InputBorder.none,
                                enabledBorder: InputBorder.none,
                                focusedBorder: InputBorder.none,
                              ),
                            ),
                          ),
                  ),
                  const SizedBox(height: 4),
                  Row(
                    children: [
                      if (recording)
                        _Action(
                          key: const Key('voice-discard'),
                          icon: BrandIcons.trash2,
                          label: l.voiceDiscard,
                          onPressed: widget.recorder.discard,
                        )
                      else if (widget.onAttach != null && !editing)
                        _Action(
                          key: const Key('attach'),
                          icon: BrandIcons.plus,
                          label: l.attach,
                          onPressed: widget.onAttach,
                        ),
                      const Spacer(),
                      if (!recording && !editing)
                        _Action(
                          key: const Key('voice-record'),
                          icon: BrandIcons.mic,
                          label: l.voiceRecord,
                          onPressed: _record,
                        ),
                      _Action(
                        key: const Key('send'),
                        icon: editing ? BrandIcons.check : BrandIcons.arrowUp,
                        label: editing ? l.save : l.send,
                        main: true,
                        onPressed: recording
                            ? _sendVoice
                            : empty
                            ? null
                            : widget.onSend,
                      ),
                    ],
                  ),
                ],
              ),
            );
          },
        ),
      ),
    );
  }
}

/// One button of the box: 48 px to touch, 40 px to see.
class _Action extends StatelessWidget {
  const _Action({
    super.key,
    required this.icon,
    required this.label,
    required this.onPressed,
    this.main = false,
  });

  final IconData icon;
  final String label;
  final VoidCallback? onPressed;
  final bool main;

  @override
  Widget build(BuildContext context) {
    final brand = BrandColors.of(context);
    return IconButton(
      icon: Icon(icon, size: 24),
      tooltip: label,
      onPressed: onPressed,
      style: IconButton.styleFrom(
        fixedSize: const Size.square(40),
        minimumSize: const Size.square(40),
        padding: EdgeInsets.zero,
        tapTargetSize: MaterialTapTargetSize.padded,
        shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(14)),
        foregroundColor: main ? Colors.white : brand.text,
        backgroundColor: main ? brand.accent : Colors.transparent,
        disabledForegroundColor: brand.textDisabled,
        disabledBackgroundColor: main ? brand.surfaceRaised : Colors.transparent,
      ),
    );
  }
}

class _Recording extends StatelessWidget {
  const _Recording({required this.recorder});

  final VoiceRecorder recorder;

  @override
  Widget build(BuildContext context) {
    final brand = BrandColors.of(context);
    final l = AppLocalizations.of(context);
    final held = recorder.state == RecorderState.held;
    final style = Theme.of(context).textTheme.bodyLarge!;
    return Semantics(
      label: l.voiceNote,
      child: Row(
        children: [
          Icon(
            held ? BrandIcons.pause : BrandIcons.mic,
            size: 20,
            color: held ? brand.textMuted : brand.error,
          ),
          const SizedBox(width: 8),
          Text(
            formatClock(recorder.elapsed),
            style: style.copyWith(fontFeatures: const [FontFeature.tabularFigures()]),
          ),
          const SizedBox(width: 12),
          Expanded(
            child: SizedBox(
              height: 24,
              child: CustomPaint(
                size: Size.infinite,
                painter: LiveWavePainter(levels: recorder.levels, color: brand.text),
              ),
            ),
          ),
        ],
      ),
    );
  }
}
