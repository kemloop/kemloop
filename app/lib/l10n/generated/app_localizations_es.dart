// ignore: unused_import
import 'package:intl/intl.dart' as intl;

import 'app_localizations.dart';

// ignore_for_file: type=lint

/// The translations for Spanish Castilian (`es`).
class AppLocalizationsEs extends AppLocalizations {
  AppLocalizationsEs([String locale = 'es']) : super(locale);

  @override
  String get appName => 'Kemloop';

  @override
  String get welcomeTitle => 'Bienvenido a Kemloop';

  @override
  String get welcomeBody =>
      'Chats privados con tu familia, protegidos con cifrado poscuántico. Tus claves quedan en este teléfono: no hace falta número de teléfono ni correo.';

  @override
  String get welcomeTestNotice =>
      'Versión de prueba: todavía no la uses para nada importante.';

  @override
  String get createAccount => 'Crear mi cuenta';

  @override
  String get creatingAccount => 'Creando tu cuenta…';

  @override
  String get tabChats => 'Chats';

  @override
  String get tabSettings => 'Ajustes';

  @override
  String get chatsEmptyTitle => 'Todavía no tienes contactos';

  @override
  String get chatsEmptyBody =>
      'Agrega a alguien con su enlace o código de Kemloop, y comparte el tuyo para que te agreguen.';

  @override
  String get addContact => 'Agregar contacto';

  @override
  String get myCode => 'Mi código';

  @override
  String get contactLinkLabel => 'Enlace o código';

  @override
  String get contactLinkHint => 'https://kemloop.com/add#kem1…';

  @override
  String get contactNameLabel => 'Nombre';

  @override
  String get contactNameHint => 'Cómo le dices a esta persona';

  @override
  String get save => 'Guardar';

  @override
  String get cancel => 'Cancelar';

  @override
  String get paste => 'Pegar';

  @override
  String get rename => 'Cambiar nombre';

  @override
  String get remove => 'Quitar';

  @override
  String removeContactQuestion(String name) {
    return '¿Quitar a $name de tus contactos?';
  }

  @override
  String contactAdded(String name) {
    return '$name agregado';
  }

  @override
  String get chatComingSoon =>
      'Los mensajes llegan en la próxima versión de prueba. Por ahora puedes ir juntando tus contactos.';

  @override
  String get myCodeTitle => 'Mi código de Kemloop';

  @override
  String get myCodeBody =>
      'Muestra este código a alguien, o mándale el enlace, para que te agregue.';

  @override
  String get shareLink => 'Compartir enlace';

  @override
  String get copyLink => 'Copiar enlace';

  @override
  String get linkCopied => 'Enlace copiado';

  @override
  String shareText(String link) {
    return 'Agrégame en Kemloop: $link';
  }

  @override
  String get securityCode => 'Código de seguridad';

  @override
  String get securityCodeHelp =>
      'Compáralo en persona para estar seguro de que de verdad eres tú.';

  @override
  String get textSize => 'Tamaño del texto';

  @override
  String get textSizeNormal => 'Normal';

  @override
  String get textSizeLarge => 'Grande';

  @override
  String get textSizeLargest => 'Muy grande';

  @override
  String get textSizePreview => 'Así se verán los mensajes.';

  @override
  String get about => 'Acerca de';

  @override
  String get aboutBody =>
      'Kemloop es de código abierto (Apache-2.0) y no tiene dueño. Esta es una versión de prueba que no fue auditada.';

  @override
  String version(String app, String core) {
    return 'Versión $app · núcleo $core';
  }

  @override
  String get linkedDevice => 'Dispositivo vinculado';

  @override
  String get errorInvalidContact =>
      'Eso no es un enlace ni un código de Kemloop.';

  @override
  String get errorOwnAddress => 'Ese es tu propio código.';

  @override
  String get errorAlreadyAdded => 'Ese contacto ya está en tu lista.';

  @override
  String get errorEmptyName => 'Escribe un nombre para este contacto.';

  @override
  String get errorGeneric => 'Algo salió mal. Vuelve a intentarlo.';

  @override
  String get retry => 'Reintentar';
}
