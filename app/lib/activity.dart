import 'package:flutter/foundation.dart';

import 'core.dart';

/// The activity log as the screens show it, the newest first.
class ActivityLog extends ChangeNotifier {
  ActivityLog(this.core);

  final Core core;

  List<ActivityEntry> _entries = const [];
  List<ActivityEntry> get entries => _entries;

  bool _disposed = false;

  Future<void> refresh() async {
    _entries = await core.activity();
    if (!_disposed) notifyListeners();
  }

  Future<void> clear() async {
    await core.clearActivity();
    await refresh();
  }

  @override
  void dispose() {
    _disposed = true;
    super.dispose();
  }
}

/// What the log says about a failure of the app itself: the kind of error and
/// where in Kemloop's code. The error's own text is left out, because it could
/// hold something the user wrote.
String describeError(Object error, StackTrace? stack) {
  final where = RegExp(r'package:kemloop/([\w/.]+:\d+)').firstMatch('$stack')?.group(1);
  return where == null ? '${error.runtimeType}' : '${error.runtimeType} at $where';
}
