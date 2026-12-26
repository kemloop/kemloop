import 'dart:convert';
import 'dart:io';

import 'package:flutter_test/flutter_test.dart';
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
}
