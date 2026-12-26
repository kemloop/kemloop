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
      'Chats privados con tu familia, protegidos con cifrado poscuántico. Tus claves quedan en este dispositivo: no hace falta número de teléfono ni correo.';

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
  String get appearance => 'Apariencia';

  @override
  String get appearanceSystem => 'Automática';

  @override
  String get appearanceLight => 'Clara';

  @override
  String get appearanceDark => 'Oscura';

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

  @override
  String get noMessagesYet => 'Sin mensajes todavía';

  @override
  String youSaid(String text) {
    return 'Tú: $text';
  }

  @override
  String get notAContact => 'No está en tus contactos';

  @override
  String unreadCount(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count mensajes sin leer',
      one: '1 mensaje sin leer',
    );
    return '$_temp0';
  }

  @override
  String get contactInfo => 'Datos del contacto';

  @override
  String contactVerifyHint(String name) {
    return 'Para estar seguro de que es $name, comparen en persona esta dirección con la de su pantalla Mi código.';
  }

  @override
  String chatEmpty(String name) {
    return 'Escribe tu primer mensaje a $name. Solo tú y $name pueden leerlo.';
  }

  @override
  String get messageHint => 'Mensaje';

  @override
  String get send => 'Enviar';

  @override
  String get noticeStarted =>
      'Chat iniciado. Los mensajes están cifrados de extremo a extremo.';

  @override
  String noticeAdded(String who) {
    return '$who se unió';
  }

  @override
  String noticeRemoved(String who) {
    return '$who salió';
  }

  @override
  String get noticeRemovedMe => 'Ya no estás en este chat.';

  @override
  String noticeDevicesChanged(String name) {
    return '$name vinculó o quitó un dispositivo. Si no lo esperabas, confírmalo con $name en persona.';
  }

  @override
  String get noticeDevicesShort =>
      'Cambiaron sus dispositivos: confirma que fue esa persona';

  @override
  String errorUnreachable(String name) {
    return '$name todavía no abrió Kemloop, así que el mensaje no se puede entregar. Prueba más tarde.';
  }

  @override
  String get errorNetwork =>
      'No se puede llegar a la red. Revisa tu conexión y el ajuste de red.';

  @override
  String get network => 'Red';

  @override
  String get networkConnecting => 'Conectando a la red…';

  @override
  String get networkNoNodes => 'No se encontró un nodo en este Wi-Fi.';

  @override
  String get networkOffline =>
      'Sin conexión. Desliza hacia abajo para reintentar.';

  @override
  String networkOnline(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: 'Conectado a través de $count nodos',
      one: 'Conectado a través de 1 nodo',
    );
    return '$_temp0';
  }

  @override
  String get networkNodesHelp =>
      'Normalmente vacío: los nodos de tu Wi-Fi se encuentran solos. Para usar otros, escribe sus direcciones, una por línea.';

  @override
  String get tabNode => 'Nodo';

  @override
  String get tabMyNode => 'Mi nodo';

  @override
  String get nodeOfferTitle => 'Activa tu nodo para empezar a chatear';

  @override
  String get nodeOfferBody =>
      'Tu nodo lleva los mensajes cifrados de los dispositivos de tu Wi-Fi. Ya viene en esta app: no hay que descargar nada más. Windows te pedirá permiso: responde Sí.';

  @override
  String get nodeTurnOn => 'Activar mi nodo';

  @override
  String get nodeTurnOff => 'Apagar mi nodo';

  @override
  String get nodeSee => 'Ver';

  @override
  String get nodeOn => 'Activo';

  @override
  String get nodeOff => 'Apagado';

  @override
  String get nodeStarting => 'Activando…';

  @override
  String get nodeFailed => 'No se pudo activar';

  @override
  String get nodeOnBody =>
      'Los teléfonos y computadoras con Kemloop en este Wi-Fi lo encuentran solos.';

  @override
  String get nodeOnAloneBody =>
      'Funciona en esta computadora, pero los otros dispositivos todavía no lo encuentran.';

  @override
  String get nodeOffBody =>
      'Actívalo para que los dispositivos de este Wi-Fi puedan chatear.';

  @override
  String get nodeStartingBody => 'Si Windows pide permiso, responde Sí.';

  @override
  String get nodeFailedBody =>
      'Revisa que Kemloop no esté abierto dos veces y vuelve a intentarlo.';

  @override
  String get nodeFirewall =>
      'Windows no deja que otros dispositivos lleguen a tu nodo.';

  @override
  String get nodeFirewallAllow => 'Permitir';

  @override
  String get nodePortTaken =>
      'Otro programa de esta computadora usa el puerto donde buscan los teléfonos. Cierra otros nodos de Kemloop y luego apaga y activa el tuyo.';

  @override
  String get nodeDevices => 'Otros dispositivos conectados';

  @override
  String get nodeOthers => 'Otros nodos conectados';

  @override
  String get nodeWaiting => 'Mensajes cifrados en espera';

  @override
  String get nodeDelivered => 'Entregados desde que se activó';

  @override
  String get nodeSpace => 'Espacio usado';

  @override
  String get nodeSince => 'Activo desde';

  @override
  String get nodeAddPhone => 'Suma un teléfono';

  @override
  String get nodeAddPhoneBody =>
      'Instala Kemloop en el teléfono y conéctalo a este mismo Wi-Fi. No hay que configurar nada.';

  @override
  String get nodeKeepOpen => 'Deja Kemloop abierto';

  @override
  String get nodeKeepOpenBody =>
      'El nodo se detiene si cierras la app o la computadora se suspende. Los mensajes en espera se guardan, hasta 72 horas.';

  @override
  String get nodeAdvanced => 'Dirección del nodo';

  @override
  String get nodeAddressHelp =>
      'Solo si un dispositivo no encuentra el nodo: pega esto en Ajustes › Red de ese dispositivo.';

  @override
  String get nodeCopy => 'Copiar';

  @override
  String get nodeCopied => 'Dirección copiada';

  @override
  String get nodeUsedBody => 'Tus mensajes cifrados pasan por ahí.';

  @override
  String get nodeSearching => 'Buscando un nodo…';

  @override
  String get nodeSearchingBody => 'Tarda unos segundos.';

  @override
  String get nodeNotFound => 'No se encontró un nodo';

  @override
  String get nodeNotFoundBody =>
      'Abre Kemloop en una computadora de este mismo Wi-Fi y activa su nodo. Este teléfono lo encontrará solo.';

  @override
  String get nodeAwayBody =>
      'Ningún nodo respondió. Si estás fuera de casa, revisa que tu computadora esté encendida, con Kemloop abierto y su nodo activo. Este teléfono sigue intentándolo solo.';

  @override
  String get nodeSearchAgain => 'Buscar otra vez';

  @override
  String get activityTitle => 'Actividad reciente';

  @override
  String get activitySeeAll => 'Ver todo';

  @override
  String get activityEmpty => 'Todavía nada.';

  @override
  String get activityNoProblems => 'Sin problemas.';

  @override
  String get activityProblemsOnly => 'Solo problemas';

  @override
  String get activityPrivacy =>
      'Se queda en este dispositivo. No incluye tus mensajes ni con quién hablas.';

  @override
  String get activityCopy => 'Copiar';

  @override
  String get activityCopied => 'Actividad copiada';

  @override
  String get activityClear => 'Borrar la lista';

  @override
  String get activityNodeStarted => 'Tu nodo se activó';

  @override
  String get activityNodeStopped => 'Tu nodo se apagó';

  @override
  String get activityNodeFailed => 'Tu nodo no se pudo activar';

  @override
  String get activityDeviceConnected => 'Se conectó un dispositivo';

  @override
  String get activityDeviceLeft => 'Se desconectó un dispositivo';

  @override
  String get activityOtherNodeConnected => 'Se conectó otro nodo';

  @override
  String get activityOtherNodeLeft => 'Se desconectó otro nodo';

  @override
  String get activityMessageStored => 'Llegó un mensaje cifrado a tu nodo';

  @override
  String get activityMessageDelivered => 'Tu nodo entregó un mensaje cifrado';

  @override
  String activityMessagesExpired(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count mensajes vencieron sin que los recogieran',
      one: '1 mensaje venció sin que lo recogieran',
    );
    return '$_temp0';
  }

  @override
  String get activityRequestRefused => 'Tu nodo rechazó un pedido';

  @override
  String get activityConnectionFailed => 'No se pudo conectar a un nodo';

  @override
  String get activityMessageSent => 'Enviaste un mensaje';

  @override
  String activityMessagesReceived(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: 'Recibiste $count mensajes',
      one: 'Recibiste 1 mensaje',
    );
    return '$_temp0';
  }

  @override
  String get activitySendFailed => 'No se pudo enviar un mensaje';

  @override
  String get activityReceiveFailed => 'No se pudieron leer los mensajes nuevos';

  @override
  String get activityAppError => 'La app tuvo un error';

  @override
  String updateTitle(String version) {
    return 'Nueva versión $version';
  }

  @override
  String get updateBody =>
      'Tu cuenta y tus mensajes quedan como están. Kemloop se cierra un momento para actualizarse.';

  @override
  String get updateNow => 'Actualizar';

  @override
  String updateDownloading(int percent) {
    return 'Descargando la nueva versión… $percent %';
  }

  @override
  String get updateInstalling =>
      'Instalando. Si tu dispositivo pregunta, acepta.';

  @override
  String get updateAllowBody =>
      'Android necesita tu permiso una sola vez para que Kemloop se actualice. Actívalo para Kemloop, vuelve aquí y toca Actualizar.';

  @override
  String get updateAllow => 'Dar permiso';

  @override
  String get updateFailed =>
      'No se pudo instalar la nueva versión. Tu Kemloop no cambió. Vuelve a intentarlo.';

  @override
  String get updateCheck => 'Buscar una versión nueva';

  @override
  String get updateChecking => 'Buscando…';

  @override
  String get updateUpToDate => 'Tienes la versión más nueva';

  @override
  String get updateCheckFailed =>
      'No se pudo comprobar. ¿Hay conexión a internet?';

  @override
  String get updateAuto => 'Avisarme de versiones nuevas';

  @override
  String get updateAutoBody =>
      'Pregunta a GitHub, donde se publican las versiones. No envía tu cuenta ni tus mensajes.';

  @override
  String get outsideTitle => '¿Chatear también fuera de este Wi-Fi?';

  @override
  String get outsideBody =>
      'Kemloop usará un puente público para conectarte con personas en otras casas. Tu dirección de internet (IP) será visible para las personas con las que chateas, para otros nodos de Kemloop y para el puente. Solo tu contacto puede leer tus mensajes.';

  @override
  String get outsideAllow => 'Activar';

  @override
  String get outsideNotNow => 'Ahora no';

  @override
  String get outsideSwitch => 'Chatear fuera de este Wi-Fi';

  @override
  String get outsideOff =>
      'Apagado: Kemloop solo funciona en este Wi-Fi. Si lo activas, tu dirección de internet (IP) será visible para tus contactos, para otros nodos y para el puente público.';

  @override
  String get outsideOn =>
      'Activado. Envía tu código a las personas de otras casas para que puedan escribirte.';

  @override
  String get outsideWaiting =>
      'Conectando con el puente público… Sin internet, tu nodo sigue funcionando en este Wi-Fi.';

  @override
  String get myCodeLocal =>
      'Este código solo sirve para personas de tu Wi-Fi. Para alguien de otra casa, activa el chat fuera de este Wi-Fi y conéctate a un nodo; luego comparte tu código otra vez.';
}
