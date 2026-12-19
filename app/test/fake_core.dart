import 'package:kemloop/core.dart';

/// An in-memory [Core] for widget tests: same rules as the Rust core, no FFI.
class FakeCore implements Core {
  FakeCore({bool withAccount = false}) {
    if (withAccount) _account = me;
  }

  static const me = AccountInfo(
    address: 'kem1me00000000000000000000000000000000000',
    fingerprint: '0123 4567 89ab cdef 0123 4567 89ab cdef 0123 4567 89ab cdef 0123 4567 89ab cdef',
    contactLink: 'https://kemloop.com/add#kem1me00000000000000000000000000000000000',
    linkedDevice: false,
  );
  static const bob = 'kem1bob0000000000000000000000000000000000';

  AccountInfo? _account;
  final List<Contact> _contacts = [];
  bool failCreate = false;

  String? _parse(String link) {
    final t = link.trim();
    final a = t.startsWith('https://kemloop.com/add#') ? t.substring(24) : t;
    return a.startsWith('kem1') && a.length == 41 ? a : null;
  }

  @override
  bool get hasAccount => _account != null;

  @override
  Future<AccountInfo> createAccount() async {
    if (failCreate) throw const CoreException(CoreFailure.other, 'storage');
    return _account = me;
  }

  @override
  Future<AccountInfo> loadAccount() async => _account!;

  @override
  Future<List<Contact>> contacts() async =>
      [..._contacts]..sort((a, b) => a.name.toLowerCase().compareTo(b.name.toLowerCase()));

  @override
  Future<Contact> addContact(String name, String link) async {
    final a = _parse(link);
    if (a == null) throw const CoreException(CoreFailure.invalidContact);
    if (a == me.address) throw const CoreException(CoreFailure.ownAddress);
    if (name.trim().isEmpty) throw const CoreException(CoreFailure.emptyName);
    if (_contacts.any((c) => c.address == a)) throw const CoreException(CoreFailure.alreadyAdded);
    final c = Contact(name: name.trim(), address: a);
    _contacts.add(c);
    return c;
  }

  @override
  Future<Contact> renameContact(String address, String name) async {
    final i = _contacts.indexWhere((c) => c.address == address);
    return _contacts[i] = Contact(name: name.trim(), address: address);
  }

  @override
  Future<void> removeContact(String address) async =>
      _contacts.removeWhere((c) => c.address == address);

  @override
  String get coreVersion => '0.0.1';
}
