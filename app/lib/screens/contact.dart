import 'package:material_ui/material_ui.dart';

import '../brand_icons.dart';
import '../core.dart';
import '../l10n/generated/app_localizations.dart';
import '../theme.dart';
import 'block.dart';

/// One contact: name, address, rename, remove and block. Pops with `true` when
/// they are no longer in the list.
class ContactScreen extends StatefulWidget {
  const ContactScreen({super.key, required this.core, required this.contact});

  final Core core;
  final Contact contact;

  @override
  State<ContactScreen> createState() => _ContactScreenState();
}

class _ContactScreenState extends State<ContactScreen> {
  late Contact _contact = widget.contact;

  Future<void> _rename() async {
    final l = AppLocalizations.of(context);
    final controller = TextEditingController(text: _contact.name);
    final name = await showDialog<String>(
      context: context,
      builder: (context) => AlertDialog(
        title: Text(l.rename),
        content: TextField(
          controller: controller,
          autofocus: true,
          decoration: InputDecoration(labelText: l.contactNameLabel),
          textCapitalization: TextCapitalization.words,
        ),
        actions: [
          TextButton(onPressed: () => Navigator.pop(context), child: Text(l.cancel)),
          FilledButton(
            onPressed: () => Navigator.pop(context, controller.text),
            child: Text(l.save),
          ),
        ],
      ),
    );
    if (name == null || name.trim().isEmpty) return;
    final updated = await widget.core.renameContact(_contact.address, name);
    if (mounted) setState(() => _contact = updated);
  }

  Future<void> _remove() async {
    final l = AppLocalizations.of(context);
    final ok = await showDialog<bool>(
      context: context,
      builder: (context) => AlertDialog(
        content: Text(l.removeContactQuestion(_contact.name)),
        actions: [
          TextButton(onPressed: () => Navigator.pop(context, false), child: Text(l.cancel)),
          FilledButton(
            style: destructiveButtonStyle(context),
            onPressed: () => Navigator.pop(context, true),
            child: Text(l.remove),
          ),
        ],
      ),
    );
    if (ok != true) return;
    await widget.core.removeContact(_contact.address);
    if (mounted) Navigator.of(context).pop(true);
  }

  Future<void> _block() async {
    final blocked = await blockPerson(context, widget.core, _contact.address, _contact.name);
    if (blocked && mounted) Navigator.of(context).pop(true);
  }

  @override
  Widget build(BuildContext context) {
    final l = AppLocalizations.of(context);
    final theme = Theme.of(context);
    return Scaffold(
      appBar: AppBar(
        title: Text(_contact.name),
        actions: [
          IconButton(icon: const Icon(BrandIcons.pencil), tooltip: l.rename, onPressed: _rename),
          IconButton(icon: const Icon(BrandIcons.userMinus), tooltip: l.remove, onPressed: _remove),
        ],
      ),
      body: ListView(
        padding: const EdgeInsets.all(24),
        children: [
          Icon(BrandIcons.shieldCheck, size: 56, color: theme.colorScheme.tertiary),
          const SizedBox(height: 16),
          Text(
            l.contactVerifyHint(_contact.name),
            style: theme.textTheme.bodyLarge,
            textAlign: TextAlign.center,
          ),
          const SizedBox(height: 24),
          SelectableText(
            _contact.address,
            style: theme.textTheme.bodyMedium?.copyWith(fontFamily: brandMono),
            textAlign: TextAlign.center,
          ),
          const SizedBox(height: 32),
          Center(
            child: TextButton.icon(
              key: const Key('block'),
              style: TextButton.styleFrom(foregroundColor: BrandColors.of(context).error),
              onPressed: _block,
              icon: const Icon(BrandIcons.ban),
              label: Text(l.block),
            ),
          ),
        ],
      ),
    );
  }
}
