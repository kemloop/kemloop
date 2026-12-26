import 'dart:convert';
import 'dart:io';

import 'package:flutter_test/flutter_test.dart';
import 'package:kemloop/theme.dart';
import 'package:material_ui/material_ui.dart';

void main() {
  test('the colors are those of brand/tokens.json', () {
    final tokens = jsonDecode(File('../brand/tokens.json').readAsStringSync()) as Map;
    final colors = tokens['color'] as Map;
    // `#RRGGBB` or `#RRGGBBAA`.
    Color token(String name) {
      final hex = (colors[name] as String).substring(1);
      final alpha = hex.length == 8 ? hex.substring(6) : 'FF';
      return Color(int.parse('$alpha${hex.substring(0, 6)}', radix: 16));
    }

    const used = {
      'background': BrandColors.background,
      'surface': BrandColors.surface,
      'surfaceRaised': BrandColors.surfaceRaised,
      'accent': BrandColors.accent,
      'accentContainer': BrandColors.accentContainer,
      'info': BrandColors.info,
      'infoContainer': BrandColors.infoContainer,
      'text': BrandColors.text,
      'textMuted': BrandColors.textMuted,
      'textDisabled': BrandColors.textDisabled,
      'border': BrandColors.border,
      'borderStrong': BrandColors.borderStrong,
      'success': BrandColors.success,
      'warning': BrandColors.warning,
      'error': BrandColors.error,
    };
    for (final MapEntry(:key, :value) in used.entries) {
      expect(value, token(key), reason: key);
    }
  });
}
