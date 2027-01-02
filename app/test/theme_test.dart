import 'dart:convert';
import 'dart:io';
import 'dart:ui' as ui;

import 'package:flutter/rendering.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:kemloop/brand_icons.dart';
import 'package:kemloop/theme.dart';
import 'package:material_ui/material_ui.dart';

/// WCAG contrast between two opaque colors.
double contrast(Color a, Color b) {
  final x = a.computeLuminance() + 0.05, y = b.computeLuminance() + 0.05;
  return x > y ? x / y : y / x;
}

void main() {
  const modes = {'dark': BrandColors.dark, 'light': BrandColors.light};

  test('the colors are those of brand/tokens.json', () {
    final tokens = jsonDecode(File('../brand/tokens.json').readAsStringSync()) as Map;
    for (final MapEntry(key: mode, value: c) in modes.entries) {
      final colors = (tokens['color'] as Map)[mode] as Map;
      // `#RRGGBB` or `#RRGGBBAA`.
      Color token(String name) {
        final hex = (colors[name] as String).substring(1);
        final alpha = hex.length == 8 ? hex.substring(6) : 'FF';
        return Color(int.parse('$alpha${hex.substring(0, 6)}', radix: 16));
      }

      final used = {
        'background': c.background,
        'surface': c.surface,
        'surfaceRaised': c.surfaceRaised,
        'accent': c.accent,
        'accentText': c.accentText,
        'accentContainer': c.accentContainer,
        'info': c.info,
        'infoContainer': c.infoContainer,
        'text': c.text,
        'textMuted': c.textMuted,
        'textDisabled': c.textDisabled,
        'border': c.border,
        'borderStrong': c.borderStrong,
        'success': c.success,
        'warning': c.warning,
        'error': c.error,
      };
      for (final MapEntry(:key, :value) in used.entries) {
        expect(value, token(key), reason: '$mode $key');
      }
    }
  });

  test('text reads well in both modes', () {
    for (final MapEntry(key: mode, value: c) in modes.entries) {
      for (final text in [c.text, c.textMuted, c.accentText, c.info, c.warning, c.error]) {
        for (final background in [c.background, c.surface, c.surfaceRaised, c.accentContainer]) {
          expect(contrast(text, background), greaterThanOrEqualTo(4.5), reason: '$mode $text');
        }
      }
      expect(contrast(c.info, c.infoContainer), greaterThanOrEqualTo(4.5), reason: mode);
      // Button labels on orange are 19 px bold: large text.
      expect(contrast(Colors.white, c.accent), greaterThanOrEqualTo(3), reason: mode);
    }
  });

  // A font cut with the wrong margins moves every icon to one side.
  testWidgets('the icons are drawn in the middle of their box', (tester) async {
    const box = 96;
    final icons = [
      BrandIcons.arrowUp,
      BrandIcons.mic,
      BrandIcons.pause,
      BrandIcons.plus,
      BrandIcons.trash2,
      BrandIcons.settings,
    ];
    await tester.runAsync(() async {
      final bytes = File('assets/fonts/Lucide.ttf').readAsBytesSync();
      await (FontLoader('Lucide')..addFont(Future.value(ByteData.sublistView(bytes)))).load();
    });
    for (final icon in icons) {
      final key = GlobalKey();
      await tester.pumpWidget(
        Directionality(
          textDirection: TextDirection.ltr,
          child: Center(
            child: RepaintBoundary(
              key: key,
              child: Icon(icon, size: box.toDouble(), color: const Color(0xFF000000)),
            ),
          ),
        ),
      );
      final pixels = await tester.runAsync(() async {
        final boundary = key.currentContext!.findRenderObject()! as RenderRepaintBoundary;
        final image = await boundary.toImage();
        return (await image.toByteData(format: ui.ImageByteFormat.rawRgba))!;
      });
      var left = box, right = 0, top = box, bottom = 0;
      for (var y = 0; y < box; y++) {
        for (var x = 0; x < box; x++) {
          if (pixels!.getUint8((y * box + x) * 4 + 3) < 128) continue;
          if (x < left) left = x;
          if (x + 1 > right) right = x + 1;
          if (y < top) top = y;
          if (y + 1 > bottom) bottom = y + 1;
        }
      }
      // One pixel of these 96 is a quarter of one at the usual 24.
      expect((left + right) / 2, closeTo(box / 2, 1), reason: '$icon');
      expect((top + bottom) / 2, closeTo(box / 2, 1), reason: '$icon');
    }
  });
}
