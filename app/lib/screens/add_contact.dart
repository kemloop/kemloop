import 'package:flutter/services.dart';
import 'package:material_ui/material_ui.dart';

import '../brand_icons.dart';
import '../core.dart';
import '../l10n/generated/app_localizations.dart';

/// Adds a contact from a pasted link or code. Scanning QR codes with the
/// camera comes with the F-Droid-compatible scanner (issue #41, part C);
/// meanwhile the phone's camera app opens contact links in Kemloop.
class AddContactScreen extends StatefulWidget {
  const AddContactScreen({super.key, required this.core, this.initialLink = ''});

  final Core core;
  final String initialLink;

  @override
  State<AddContactScreen> createState() => _AddContactScreenState();
}

class _AddContactScreenState extends State<AddContactScreen> {
  late final _link = TextEditingController(text: widget.initialLink);
  final _name = TextEditingController();
  String? _linkError;
  String? _nameError;
  bool _busy = false;

  @override
  void dispose() {
    _link.dispose();
    _name.dispose();
    super.dispose();
  }

  Future<void> _paste() async {
    final data = await Clipboard.getData(Clipboard.kTextPlain);
    if (data?.text != null) _link.text = data!.text!.trim();
  }

  Future<void> _save() async {
    final l = AppLocalizations.of(context);
    setState(() {
      _busy = true;
      _linkError = null;
      _nameError = null;
    });
    try {
      final c = await widget.core.addContact(_name.text, _link.text);
      if (mounted) Navigator.of(context).pop(c);
    } on CoreException catch (e) {
      setState(() {
        _busy = false;
        switch (e.failure) {
          case CoreFailure.invalidContact:
            _linkError = l.errorInvalidContact;
          case CoreFailure.ownAddress:
            _linkError = l.errorOwnAddress;
          case CoreFailure.alreadyAdded:
            _linkError = l.errorAlreadyAdded;
          case CoreFailure.blocked:
            _linkError = l.errorBlocked;
          case CoreFailure.emptyName:
            _nameError = l.errorEmptyName;
          default:
            _linkError = l.errorGeneric;
        }
      });
    }
  }

  @override
  Widget build(BuildContext context) {
    final l = AppLocalizations.of(context);
    return Scaffold(
      appBar: AppBar(title: Text(l.addContact)),
      body: ListView(
        padding: const EdgeInsets.all(16),
        children: [
          TextField(
            key: const Key('contact-link'),
            controller: _link,
            decoration: InputDecoration(
              labelText: l.contactLinkLabel,
              hintText: l.contactLinkHint,
              errorText: _linkError,
              errorMaxLines: 5,
              suffixIcon: IconButton(
                icon: const Icon(BrandIcons.clipboardPaste),
                tooltip: l.paste,
                onPressed: _paste,
              ),
            ),
            autocorrect: false,
            enableSuggestions: false,
            maxLines: null,
          ),
          const SizedBox(height: 16),
          TextField(
            key: const Key('contact-name'),
            controller: _name,
            decoration: InputDecoration(
              labelText: l.contactNameLabel,
              hintText: l.contactNameHint,
              errorText: _nameError,
            ),
            textCapitalization: TextCapitalization.words,
            onSubmitted: (_) => _save(),
          ),
          const SizedBox(height: 24),
          FilledButton(
            onPressed: _busy ? null : _save,
            child: Padding(padding: const EdgeInsets.symmetric(vertical: 12), child: Text(l.save)),
          ),
        ],
      ),
    );
  }
}
