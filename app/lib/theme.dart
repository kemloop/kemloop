import 'package:flutter/foundation.dart';
import 'package:flutter/services.dart';
import 'package:material_ui/material_ui.dart';

import 'brand_icons.dart';

/// The brand's colors for one mode: the values of brand/tokens.json, explained
/// in docs/brand.md. Widgets take them from [ColorScheme] where it has a role,
/// and from [BrandColors.of] for the rest (success, warning, muted text).
class BrandColors extends ThemeExtension<BrandColors> {
  const BrandColors({
    required this.background,
    required this.surface,
    required this.surfaceRaised,
    required this.accent,
    required this.accentText,
    required this.accentContainer,
    required this.info,
    required this.infoContainer,
    required this.text,
    required this.textMuted,
    required this.textDisabled,
    required this.border,
    required this.borderStrong,
    required this.success,
    required this.warning,
    required this.error,
  });

  static const dark = BrandColors(
    background: Color(0xFF000000),
    surface: Color(0xFF0E0E10),
    surfaceRaised: Color(0xFF1A1A1D),
    accent: Color(0xFFFF4500),
    accentText: Color(0xFFFF4500),
    accentContainer: Color(0xFF331306),
    info: Color(0xFF4CC9F0),
    infoContainer: Color(0xFF06242E),
    text: Color(0xFFFFFFFF),
    textMuted: Color(0xFF9A9AA0),
    textDisabled: Color(0xFF6E6E73),
    border: Color(0x1AFFFFFF),
    borderStrong: Color(0x26FFFFFF),
    success: Color(0xFF34D399),
    warning: Color(0xFFFBBF24),
    error: Color(0xFFFF6B8A),
  );

  static const light = BrandColors(
    background: Color(0xFFFFFFFF),
    surface: Color(0xFFF6F6F7),
    surfaceRaised: Color(0xFFECECEE),
    accent: Color(0xFFFF4500),
    accentText: Color(0xFFC23400),
    accentContainer: Color(0xFFFFE3D8),
    info: Color(0xFF006C8C),
    infoContainer: Color(0xFFD9F2FB),
    text: Color(0xFF0E0E10),
    textMuted: Color(0xFF5C5C62),
    textDisabled: Color(0xFF8E8E94),
    border: Color(0x1A000000),
    borderStrong: Color(0x26000000),
    success: Color(0xFF0B7A4F),
    warning: Color(0xFF8A5A00),
    error: Color(0xFFC2214A),
  );

  static BrandColors of(BuildContext context) => Theme.of(context).extension<BrandColors>()!;

  final Color background;
  final Color surface;
  final Color surfaceRaised;
  final Color accent;
  final Color accentText;
  final Color accentContainer;
  final Color info;
  final Color infoContainer;
  final Color text;
  final Color textMuted;
  final Color textDisabled;
  final Color border;
  final Color borderStrong;
  final Color success;
  final Color warning;
  final Color error;

  @override
  BrandColors copyWith() => this;

  /// The two modes switch at once, without blending.
  @override
  BrandColors lerp(BrandColors? other, double t) => t < 0.5 || other == null ? this : other;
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
);

/// The app's theme in one mode, as docs/brand.md defines it.
ThemeData brandTheme(BrandColors c) {
  final dark = c == BrandColors.dark;
  final caption = _caption.copyWith(color: c.textMuted);
  final scheme = ColorScheme(
    brightness: dark ? Brightness.dark : Brightness.light,
    primary: c.accent,
    onPrimary: Colors.white,
    primaryContainer: c.accentContainer,
    onPrimaryContainer: c.text,
    secondary: c.surfaceRaised,
    onSecondary: c.text,
    secondaryContainer: c.accentContainer,
    onSecondaryContainer: c.text,
    tertiary: c.info,
    onTertiary: c.background,
    tertiaryContainer: c.infoContainer,
    onTertiaryContainer: c.info,
    error: c.error,
    onError: c.background,
    surface: c.background,
    onSurface: c.text,
    onSurfaceVariant: c.textMuted,
    surfaceContainerLowest: c.background,
    surfaceContainerLow: c.surface,
    surfaceContainer: c.surface,
    surfaceContainerHigh: c.surfaceRaised,
    surfaceContainerHighest: c.surfaceRaised,
    outline: c.borderStrong,
    outlineVariant: c.border,
    inverseSurface: c.surfaceRaised,
    onInverseSurface: c.text,
    inversePrimary: c.info,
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
    extensions: [c],
    scaffoldBackgroundColor: c.background,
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
      bodySmall: caption,
      labelLarge: _label,
      labelMedium: caption.copyWith(fontWeight: FontWeight.w600),
      labelSmall: caption,
    ),
    appBarTheme: AppBarTheme(
      backgroundColor: c.background,
      scrolledUnderElevation: 0,
      systemOverlayStyle: dark ? SystemUiOverlayStyle.light : SystemUiOverlayStyle.dark,
    ),
    actionIconTheme: ActionIconThemeData(
      backButtonIconBuilder: (_) => const Icon(BrandIcons.arrowLeft),
      closeButtonIconBuilder: (_) => const Icon(BrandIcons.x),
    ),
    cardTheme: CardThemeData(elevation: 0, color: c.surface, shape: card),
    dialogTheme: DialogThemeData(
      backgroundColor: c.surface,
      elevation: 0,
      shape: card.copyWith(side: BorderSide(color: c.border)),
    ),
    dividerTheme: DividerThemeData(color: c.border),
    filledButtonTheme: FilledButtonThemeData(
      style: FilledButton.styleFrom(
        textStyle: _button,
        shape: control,
        minimumSize: minButton,
        padding: buttonPadding,
        disabledBackgroundColor: c.surfaceRaised,
        disabledForegroundColor: c.textDisabled,
      ),
    ),
    outlinedButtonTheme: OutlinedButtonThemeData(
      style: OutlinedButton.styleFrom(
        textStyle: _button,
        backgroundColor: c.surfaceRaised,
        foregroundColor: c.text,
        side: BorderSide(color: c.borderStrong),
        shape: control,
        minimumSize: minButton,
        padding: buttonPadding,
      ),
    ),
    textButtonTheme: TextButtonThemeData(
      style: TextButton.styleFrom(
        textStyle: _body.copyWith(fontWeight: FontWeight.w700),
        foregroundColor: c.text,
        shape: control,
        minimumSize: const Size(48, 48),
      ),
    ),
    floatingActionButtonTheme: FloatingActionButtonThemeData(
      backgroundColor: c.accent,
      foregroundColor: Colors.white,
      elevation: 0,
      focusElevation: 0,
      hoverElevation: 0,
      highlightElevation: 0,
      shape: control,
      extendedTextStyle: _button,
    ),
    inputDecorationTheme: InputDecorationThemeData(
      filled: true,
      fillColor: c.surfaceRaised,
      hintStyle: _body.copyWith(color: c.textMuted),
      border: field(c.borderStrong),
      enabledBorder: field(c.borderStrong),
      focusedBorder: field(c.info, 2),
      errorBorder: field(c.error),
      focusedErrorBorder: field(c.error, 2),
    ),
    navigationBarTheme: NavigationBarThemeData(
      backgroundColor: c.surface,
      elevation: 0,
      iconTheme: WidgetStateProperty.fromMap({
        WidgetState.selected: IconThemeData(color: c.accentText),
        WidgetState.any: IconThemeData(color: c.textMuted),
      }),
    ),
    listTileTheme: ListTileThemeData(
      titleTextStyle: _body.copyWith(fontWeight: FontWeight.w600, color: c.text),
    ),
    // Small numbers on orange are black (6.1:1; white would be 3.4:1).
    badgeTheme: BadgeThemeData(
      backgroundColor: c.accent,
      textColor: Colors.black,
      textStyle: caption.copyWith(fontWeight: FontWeight.w700),
    ),
    snackBarTheme: SnackBarThemeData(
      backgroundColor: c.surfaceRaised,
      contentTextStyle: _body.copyWith(color: c.text),
      behavior: SnackBarBehavior.floating,
      elevation: 0,
      shape: control,
    ),
    segmentedButtonTheme: const SegmentedButtonThemeData(selectedIcon: Icon(BrandIcons.check)),
    textSelectionTheme: TextSelectionThemeData(
      cursorColor: c.info,
      selectionHandleColor: c.info,
      selectionColor: c.info.withValues(alpha: 0.4),
    ),
  );
}

/// The style of a button that deletes something: gray, with text in the error color.
ButtonStyle destructiveButtonStyle(BuildContext context) {
  final c = BrandColors.of(context);
  return FilledButton.styleFrom(
    backgroundColor: c.surfaceRaised,
    foregroundColor: c.error,
    side: BorderSide(color: c.error),
  );
}

/// Adds the licenses of the bundled fonts and of the photo encoder to the app's license page.
void registerBrandLicenses() {
  LicenseRegistry.addLicense(() async* {
    for (final (name, file) in const [
      ('Plus Jakarta Sans', 'fonts/PlusJakartaSans-OFL.txt'),
      ('IBM Plex Mono', 'fonts/IBMPlexMono-OFL.txt'),
      ('Lucide', 'fonts/Lucide-LICENSE.txt'),
      ('jpeg-encoder', 'licenses/IJG.txt'),
    ]) {
      yield LicenseEntryWithLineBreaks([name], await rootBundle.loadString('assets/$file'));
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
    final fill = Paint()..color = BrandColors.dark.accent;
    final ring = Paint()
      ..color = BrandColors.dark.accent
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
