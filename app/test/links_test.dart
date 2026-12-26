import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:kemloop/app.dart';
import 'package:kemloop/links.dart';
import 'package:kemloop/settings.dart';
import 'package:material_ui/material_ui.dart';

import 'fake_core.dart';

void main() {
  TestWidgetsFlutterBinding.ensureInitialized();
  const channel = MethodChannel('kemloop/links');

  testWidgets('a contact link that opened the app fills in the add screen', (tester) async {
    final link = 'https://kemloop.com/add#${FakeCore.bob}';
    tester.binding.defaultBinaryMessenger.setMockMethodCallHandler(channel, (call) async {
      return call.method == 'initialLink' ? link : null;
    });
    await tester.pumpWidget(
      KemloopApp(
        core: FakeCore(withAccount: true),
        settings: AppSettings(MemoryPreferenceStore())..global = true,
        locale: const Locale('en'),
        links: IncomingLinks(channel),
      ),
    );
    await tester.pumpAndSettle();
    final field = tester.widget<TextField>(find.byKey(const Key('contact-link')));
    expect(field.controller!.text, link);
    await tester.enterText(find.byKey(const Key('contact-name')), 'Bob');
    await tester.tap(find.text('Save'));
    await tester.pumpAndSettle();
    expect(find.text('Bob added'), findsOneWidget);
    expect(find.widgetWithText(ListTile, 'Bob'), findsOneWidget);
    tester.binding.defaultBinaryMessenger.setMockMethodCallHandler(channel, null);
  });
}
