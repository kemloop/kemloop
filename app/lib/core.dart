// The app's view of the Rust core. Screens talk to [Core]; [FfiCore] calls
// the Rust library through flutter_rust_bridge, and tests use a fake.

import 'src/rust/api/account.dart' as account;
import 'src/rust/api/contacts.dart' as rc;

/// What the app shows about the account on this phone.
class AccountInfo {
  const AccountInfo({
    required this.address,
    required this.fingerprint,
    required this.contactLink,
    required this.linkedDevice,
  });

  final String address;
  final String fingerprint;
  final String contactLink;
  final bool linkedDevice;
}

/// A contact kept on this phone.
class Contact {
  const Contact({required this.name, required this.address});

  final String name;
  final String address;
}

/// Why a core call failed. Screens turn each value into their own message.
enum CoreFailure { invalidContact, ownAddress, alreadyAdded, emptyName, other }

class CoreException implements Exception {
  const CoreException(this.failure, [this.detail = '']);

  final CoreFailure failure;
  final String detail;

  @override
  String toString() => 'CoreException($failure${detail.isEmpty ? '' : ': $detail'})';
}

/// Everything the screens need from the core.
abstract class Core {
  bool get hasAccount;
  Future<AccountInfo> createAccount();
  Future<AccountInfo> loadAccount();
  Future<List<Contact>> contacts();
  Future<Contact> addContact(String name, String link);
  Future<Contact> renameContact(String address, String name);
  Future<void> removeContact(String address);
  String get coreVersion;
}

/// The real core: the Rust library, with the account stored in [dir]
/// (the app's private storage).
class FfiCore implements Core {
  FfiCore(this.dir);

  final String dir;

  static AccountInfo _info(account.AccountInfo a) => AccountInfo(
    address: a.address,
    fingerprint: a.fingerprint,
    contactLink: a.contactLink,
    linkedDevice: a.linkedDevice,
  );

  static Contact _contact(rc.Contact c) => Contact(name: c.name, address: c.address);

  static Future<T> _guard<T>(Future<T> Function() call) async {
    try {
      return await call();
    } on rc.CoreError catch (e) {
      final failure = switch (e.code) {
        rc.ErrorCode.invalidContact => CoreFailure.invalidContact,
        rc.ErrorCode.ownAddress => CoreFailure.ownAddress,
        rc.ErrorCode.alreadyAdded => CoreFailure.alreadyAdded,
        rc.ErrorCode.emptyName => CoreFailure.emptyName,
        _ => CoreFailure.other,
      };
      throw CoreException(failure, '${e.code.name}: ${e.detail}');
    }
  }

  @override
  bool get hasAccount => account.hasAccount(dir: dir);

  @override
  Future<AccountInfo> createAccount() =>
      _guard(() async => _info(await account.createAccount(dir: dir)));

  @override
  Future<AccountInfo> loadAccount() =>
      _guard(() async => _info(await account.loadAccount(dir: dir)));

  @override
  Future<List<Contact>> contacts() =>
      _guard(() async => (await rc.listContacts(dir: dir)).map(_contact).toList());

  @override
  Future<Contact> addContact(String name, String link) =>
      _guard(() async => _contact(await rc.addContact(dir: dir, name: name, link: link)));

  @override
  Future<Contact> renameContact(String address, String name) =>
      _guard(() async => _contact(await rc.renameContact(dir: dir, address: address, name: name)));

  @override
  Future<void> removeContact(String address) =>
      _guard(() => rc.removeContact(dir: dir, address: address));

  @override
  String get coreVersion => account.coreVersion();
}
