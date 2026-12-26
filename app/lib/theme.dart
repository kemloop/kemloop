import 'package:flutter/foundation.dart';
import 'package:flutter/services.dart';
import 'package:material_ui/material_ui.dart';

import 'brand_icons.dart';

/// The colors of docs/brand.md that a [ColorScheme] has no role for, or that
/// the theme below needs by name. The values are those of brand/tokens.json.
abstract final class BrandColors {
  static const background = Color(0xFF000000);
  static const surface = Color(0xFF0E0E10);
  static const surfaceRaised = Color(0xFF1A1A1D);
  static const accent = Color(0xFFFF4500);
  static const accentContainer = Color(0xFF331306);
  static const info = Color(0xFF4CC9F0);
  static const infoContainer = Color(0xFF06242E);
  static const text = Color(0xFFFFFFFF);
  static const textMuted = Color(0xFF9A9AA0);
  static const textDisabled = Color(0xFF6E6E73);
  static const border = Color(0x1AFFFFFF);
  static const borderStrong = Color(0x26FFFFFF);
  static const success = Color(0xFF34D399);
  static const warning = Color(0xFFFBBF24);
  static const error = Color(0xFFFF6B8A);
}

const _sans = 'Plus Jakarta Sans';

/// The typeface for technical data: addresses, codes and versions.
const brandMono = 'IBM Plex Mono';

const _title = TextStyle(
  fontFamily: _sans,
  fontSize: 28,
  fontWeight: FontWeight.w800,
  height: 1.2,
  letterSpacing: -0.7,
);
const _heading = TextStyle(
  fontFamily: _sans,
  fontSize: 20,
  fontWeight: FontWeight.w700,
  height: 1.3,
  letterSpacing: -0.4,
);

/// White on orange is only readable when large, hence 19 px bold.
const _button = TextStyle(
  fontFamily: _sans,
  fontSize: 19,
  fontWeight: FontWeight.w700,
  height: 1.25,
  letterSpacing: 0,
);
const _body = TextStyle(
  fontFamily: _sans,
  fontSize: 16,
  fontWeight: FontWeight.w400,
  height: 1.5,
  letterSpacing: 0,
);
const _label = TextStyle(
  fontFamily: _sans,
  fontSize: 14,
  fontWeight: FontWeight.w600,
  height: 1.4,
  letterSpacing: 0,
);
const _caption = TextStyle(
  fontFamily: _sans,
  fontSize: 12,
  fontWeight: FontWeight.w400,
  height: 1.4,
  letterSpacing: 0,
  color: BrandColors.textMuted,
);

/// The only theme of the app: always dark, as docs/brand.md defines it.
ThemeData brandTheme() {
  const scheme = ColorScheme(
    brightness: Brightness.dark,
    primary: BrandColors.accent,
    onPrimary: BrandColors.text,
    primaryContainer: BrandColors.accentContainer,
    onPrimaryContainer: BrandColors.text,
    secondary: BrandColors.surfaceRaised,
    onSecondary: BrandColors.text,
    secondaryContainer: BrandColors.accentContainer,
    onSecondaryContainer: BrandColors.text,
    tertiary: BrandColors.info,
    onTertiary: BrandColors.background,
    tertiaryContainer: BrandColors.infoContainer,
    onTertiaryContainer: BrandColors.info,
    error: BrandColors.error,
    onError: BrandColors.background,
    surface: BrandColors.background,
    onSurface: BrandColors.text,
    onSurfaceVariant: BrandColors.textMuted,
    surfaceContainerLowest: BrandColors.background,
    surfaceContainerLow: BrandColors.surface,
    surfaceContainer: BrandColors.surface,
    surfaceContainerHigh: BrandColors.surfaceRaised,
    surfaceContainerHighest: BrandColors.surfaceRaised,
    outline: BrandColors.borderStrong,
    outlineVariant: BrandColors.border,
    inverseSurface: BrandColors.surfaceRaised,
    onInverseSurface: BrandColors.text,
    inversePrimary: BrandColors.info,
    surfaceTint: Colors.transparent,
  );
  final control = RoundedRectangleBorder(borderRadius: BorderRadius.circular(12));
  final card = RoundedRectangleBorder(borderRadius: BorderRadius.circular(16));
  const minButton = Size(64, 52);
  const buttonPadding = EdgeInsets.symmetric(horizontal: 24, vertical: 12);
  OutlineInputBorder field(Color color, [double width = 1]) => OutlineInputBorder(
    borderRadius: BorderRadius.circular(8),
    borderSide: BorderSide(color: color, width: width),
  );
  return ThemeData(
    useMaterial3: true,
    colorScheme: scheme,
    scaffoldBackgroundColor: BrandColors.background,
    fontFamily: _sans,
    textTheme: TextTheme(
      displayLarge: _title.copyWith(fontSize: 48, height: 1.08, letterSpacing: -1.2),
      headlineMedium: _title,
      headlineSmall: _heading,
      titleLarge: _heading,
      titleMedium: _body.copyWith(fontWeight: FontWeight.w700),
      titleSmall: _label,
      bodyLarge: _body,
      bodyMedium: _label.copyWith(fontWeight: FontWeight.w400),
      bodySmall: _caption,
      labelLarge: _label,
      labelMedium: _caption.copyWith(fontWeight: FontWeight.w600),
      labelSmall: _caption,
    ),
    appBarTheme: const AppBarTheme(
      backgroundColor: BrandColors.background,
      scrolledUnderElevation: 0,
      systemOverlayStyle: SystemUiOverlayStyle.light,
    ),
    actionIconTheme: ActionIconThemeData(
      backButtonIconBuilder: (_) => const Icon(BrandIcons.arrowLeft),
    ),
    cardTheme: CardThemeData(elevation: 0, color: BrandColors.surface, shape: card),
    dialogTheme: DialogThemeData(
      backgroundColor: BrandColors.surface,
      elevation: 0,
      shape: card.copyWith(side: const BorderSide(color: BrandColors.border)),
    ),
    dividerTheme: const DividerThemeData(color: BrandColors.border),
    filledButtonTheme: FilledButtonThemeData(
      style: FilledButton.styleFrom(
        textStyle: _button,
        shape: control,
        minimumSize: minButton,
        padding: buttonPadding,
        disabledBackgroundColor: BrandColors.surfaceRaised,
        disabledForegroundColor: BrandColors.textDisabled,
      ),
    ),
    outlinedButtonTheme: OutlinedButtonThemeData(
      style: OutlinedButton.styleFrom(
        textStyle: _button,
        backgroundColor: BrandColors.surfaceRaised,
        foregroundColor: BrandColors.text,
        side: const BorderSide(color: BrandColors.borderStrong),
        shape: control,
        minimumSize: minButton,
        padding: buttonPadding,
      ),
    ),
    textButtonTheme: TextButtonThemeData(
      style: TextButton.styleFrom(
        textStyle: _body.copyWith(fontWeight: FontWeight.w700),
        foregroundColor: BrandColors.text,
        shape: control,
        minimumSize: const Size(48, 48),
      ),
    ),
    floatingActionButtonTheme: FloatingActionButtonThemeData(
      backgroundColor: BrandColors.accent,
      foregroundColor: BrandColors.text,
      elevation: 0,
      focusElevation: 0,
      hoverElevation: 0,
      highlightElevation: 0,
      shape: control,
      extendedTextStyle: _button,
    ),
    inputDecorationTheme: InputDecorationThemeData(
      filled: true,
      fillColor: BrandColors.surfaceRaised,
      hintStyle: _body.copyWith(color: BrandColors.textMuted),
      border: field(BrandColors.borderStrong),
      enabledBorder: field(BrandColors.borderStrong),
      focusedBorder: field(BrandColors.info, 2),
      errorBorder: field(BrandColors.error),
      focusedErrorBorder: field(BrandColors.error, 2),
    ),
    navigationBarTheme: const NavigationBarThemeData(
      backgroundColor: BrandColors.surface,
      elevation: 0,
      iconTheme: WidgetStateProperty.fromMap({
        WidgetState.selected: IconThemeData(color: BrandColors.accent),
        WidgetState.any: IconThemeData(color: BrandColors.textMuted),
      }),
    ),
    listTileTheme: ListTileThemeData(
      titleTextStyle: _body.copyWith(fontWeight: FontWeight.w600, color: BrandColors.text),
    ),
    // Small numbers on orange are black (6.1:1; white would be 3.4:1).
    badgeTheme: BadgeThemeData(
      backgroundColor: BrandColors.accent,
      textColor: BrandColors.background,
      textStyle: _caption.copyWith(fontWeight: FontWeight.w700),
    ),
    snackBarTheme: SnackBarThemeData(
      backgroundColor: BrandColors.surfaceRaised,
      contentTextStyle: _body.copyWith(color: BrandColors.text),
      behavior: SnackBarBehavior.floating,
      elevation: 0,
      shape: control,
    ),
    segmentedButtonTheme: const SegmentedButtonThemeData(selectedIcon: Icon(BrandIcons.check)),
    textSelectionTheme: const TextSelectionThemeData(
      cursorColor: BrandColors.info,
      selectionHandleColor: BrandColors.info,
      selectionColor: Color(0x664CC9F0),
    ),
  );
}

/// The style of a button that deletes something: dark, with text in the error color.
ButtonStyle destructiveButtonStyle() => FilledButton.styleFrom(
  backgroundColor: BrandColors.surfaceRaised,
  foregroundColor: BrandColors.error,
  side: const BorderSide(color: BrandColors.error),
);

/// Adds the licenses of the bundled fonts to the app's license page.
void registerBrandLicenses() {
  LicenseRegistry.addLicense(() async* {
    for (final (name, file) in const [
      ('Plus Jakarta Sans', 'PlusJakartaSans-OFL.txt'),
      ('IBM Plex Mono', 'IBMPlexMono-OFL.txt'),
      ('Lucide', 'Lucide-LICENSE.txt'),
    ]) {
      yield LicenseEntryWithLineBreaks([name], await rootBundle.loadString('assets/fonts/$file'));
    }
  });
}

/// The orange symbol of the brand (brand/symbol.svg, on a 12-unit grid).
class BrandSymbol extends StatelessWidget {
  const BrandSymbol({super.key, required this.size});

  final double size;

  @override
  Widget build(BuildContext context) => ExcludeSemantics(
    child: CustomPaint(size: Size.square(size), painter: const _SymbolPainter()),
  );
}

class _SymbolPainter extends CustomPainter {
  const _SymbolPainter();

  @override
  void paint(Canvas canvas, Size size) {
    canvas.scale(size.shortestSide / 12);
    const center = Offset(8, 5);
    const quarter = 1.5707963267948966;
    Rect circle(double r) => Rect.fromCircle(center: center, radius: r);
    final fill = Paint()..color = BrandColors.accent;
    final ring = Paint()
      ..color = BrandColors.accent
      ..style = PaintingStyle.stroke
      ..strokeWidth = 1;
    canvas
      ..drawArc(circle(3), quarter, 3 * quarter, true, fill)
      ..drawArc(circle(4.5), quarter, 2 * quarter, false, ring)
      ..drawArc(circle(6.5), quarter, quarter, false, ring);
  }

  @override
  bool shouldRepaint(_SymbolPainter oldDelegate) => false;
}
