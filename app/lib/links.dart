import 'dart:async';

import 'package:flutter/services.dart';

/// Contact and wallet links that opened the app, from the Android side (MainActivity).
class IncomingLinks {
  IncomingLinks([this._channel = const MethodChannel('kemloop/links')]) {
    _channel.setMethodCallHandler((call) async {
      if (call.method == 'link' && call.arguments is String) _links.add(call.arguments as String);
    });
  }

  final MethodChannel _channel;
  final _links = StreamController<String>.broadcast();

  /// The link that started the app, if any (read once).
  Future<String?> initialLink() async {
    try {
      return await _channel.invokeMethod<String>('initialLink');
    } on MissingPluginException {
      return null;
    }
  }

  /// Links that arrive while the app is open.
  Stream<String> get links => _links.stream;
}
