import 'dart:async';

import 'package:flutter/foundation.dart';
import 'package:intl/intl.dart';

import 'core.dart';

/// The wallets of test coins as the app shows them: which one is in use, what
/// it has, and what this computer's node earns.
class WalletController extends ChangeNotifier {
  WalletController(this.core, {this.interval = const Duration(minutes: 1)});

  final Core core;

  /// How often to report the node for its reward; null to report only when
  /// asked (tests). A period of the test chain lasts five minutes.
  final Duration? interval;

  List<Wallet> _wallets = const [];
  List<Wallet> get wallets => _wallets;

  Map<String, String> _names = const {};

  /// The names of other people's wallets, by address.
  Map<String, String> get names => _names;

  Wallet? get current => _wallets.where((w) => w.current).firstOrNull;

  /// The one that collects the rewards.
  Wallet? get collecting => _wallets.where((w) => w.rewards).firstOrNull;

  /// What the wallet in use has; null until the chain says it.
  Funds? _funds;
  Funds? get funds => _funds;

  /// Why the last reading of the wallet failed.
  CoreFailure? _failure;
  CoreFailure? get failure => _failure;

  Rewards? _rewards;
  Rewards? get rewards => _rewards;

  bool _reading = false;
  bool _readingRewards = false;
  bool _disposed = false;
  Timer? _timer;

  /// Reads the wallets, and reports the node from time to time from now on.
  Future<void> start() async {
    await load();
    final every = interval;
    if (every != null) _timer = Timer.periodic(every, (_) => _report());
  }

  Future<void> _report() async {
    if (collecting != null) await refreshRewards();
  }

  /// Reads the list of wallets, which are on this device.
  Future<void> load() async {
    try {
      _wallets = await core.wallets();
      _names = await core.walletNames();
    } on CoreException catch (e) {
      _failure = e.failure;
    }
    _notify();
  }

  /// Reads again what the wallet in use has.
  Future<void> refresh() async {
    final wallet = current;
    if (_reading || wallet == null) return;
    _reading = true;
    try {
      final funds = await core.funds();
      // Another wallet may be in use by now.
      if (current?.number == wallet.number) {
        _funds = funds;
        _failure = null;
      }
    } on CoreException catch (e) {
      _failure = e.failure;
    } finally {
      _reading = false;
    }
    _notify();
    if (current?.number != wallet.number) await refresh();
  }

  /// Reads what nodes earn now, and reports this one if a wallet collects.
  Future<void> refreshRewards() async {
    if (_readingRewards) return;
    _readingRewards = true;
    try {
      _rewards = await core.rewards();
    } on CoreException {
      _rewards = null;
    } finally {
      _readingRewards = false;
    }
    _notify();
  }

  /// Makes a wallet and starts using it.
  Future<void> create() async {
    await core.createWallet();
    await _changed();
  }

  Future<void> choose(int number) async {
    await core.chooseWallet(number);
    await _changed();
  }

  Future<void> _changed() async {
    _funds = null;
    _failure = null;
    await load();
    await refresh();
  }

  /// Collects the node's rewards in the wallet in use, which is made if there
  /// is none.
  Future<void> collect() async {
    if (current == null) await create();
    await core.collectRewards(current?.number);
    await load();
    await refreshRewards();
  }

  Future<void> stopCollecting() async {
    await core.collectRewards(null);
    await load();
    await refreshRewards();
  }

  /// Names someone else's wallet on this device; an empty name takes it away.
  Future<void> name(String address, String name) async {
    await core.nameWallet(address, name);
    await load();
  }

  /// The chat accounts this device knows. Their addresses look like those of
  /// wallets, but nobody can use coins sent there.
  Future<Set<String>> accounts() async => {
    if (core.hasAccount) (await core.loadAccount()).address,
    for (final c in await core.contacts()) c.address,
    for (final p in await core.blocked()) p.address,
  };

  Future<void> pay(String to, int amount) async {
    final known = await accounts();
    if (core.walletsIn(to).any(known.contains)) {
      throw const CoreException(CoreFailure.invalidWallet);
    }
    await core.pay(to, amount);
    await refresh();
  }

  Future<void> getTestCoins() async {
    await core.getTestCoins();
    await refresh();
  }

  Future<void> useNewChain() async {
    await core.useNewChain();
    await _changed();
    await refreshRewards();
  }

  void _notify() {
    if (!_disposed) notifyListeners();
  }

  @override
  void dispose() {
    _disposed = true;
    _timer?.cancel();
    super.dispose();
  }
}

/// `1,234.5`, with the separators of [locale]. [amount] is in units ([coin]).
String formatCoins(int amount, String locale) =>
    NumberFormat('#,##0.######', locale).format(amount / coin);

/// The units in an amount as the user writes it, with a comma or a point for
/// decimals; null if it is not a clear amount above zero. `1.000` where the
/// point separates thousands is not clear: it could be one or a thousand.
int? parseCoins(String text, String locale) {
  final m = RegExp(r'^(\d{1,10})(?:([.,])(\d{1,6}))?$').firstMatch(text.trim());
  if (m == null) return null;
  final decimals = m.group(3) ?? '';
  final usual = NumberFormat.decimalPattern(locale).symbols.DECIMAL_SEP;
  if (m.group(2) != null && m.group(2) != usual && decimals.length == 3) return null;
  final amount = int.parse(m.group(1)!) * coin + int.parse(decimals.padRight(6, '0'));
  return amount == 0 ? null : amount;
}

/// `kem1qxyz…abcd`: enough to tell a wallet from others.
String shortAddress(String address) => address.length < 18
    ? address
    : '${address.substring(0, 9)}…${address.substring(address.length - 4)}';
