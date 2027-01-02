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
  String get moreOptions => 'Más opciones';

  @override
  String get chatsEmptyBody =>
      'Invita a alguien a chatear contigo, o agrégalo con su enlace o código de Kemloop.';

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
  String get inviteFriends => 'Invitar amigos';

  @override
  String get inviteHelp =>
      'Reciben un enlace para descargar la app y agregarte';

  @override
  String inviteText(String link) {
    return 'Chateemos en Kemloop, un chat privado que no pide número de teléfono. Descarga la app y agrégame: $link';
  }

  @override
  String get inviteCopied =>
      'Invitación copiada. También puedes pegarla en cualquier chat.';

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
  String get language => 'Idioma';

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
  String get block => 'Bloquear';

  @override
  String get unblock => 'Desbloquear';

  @override
  String blockQuestion(String name) {
    return '¿Bloquear a $name?';
  }

  @override
  String get blockExplanation =>
      'Dejarás de recibir sus mensajes y este chat saldrá de tu lista. No se le avisa. Lo que escriba mientras esté bloqueado se pierde, aunque después lo desbloquees.';

  @override
  String blockDone(String name) {
    return 'Bloqueaste a $name. Puedes deshacerlo en Ajustes.';
  }

  @override
  String get blockedPeople => 'Personas bloqueadas';

  @override
  String get blockedNone => 'No bloqueaste a nadie.';

  @override
  String get blockedHelp =>
      'Sus mensajes no te llegan y no se les avisa. Si desbloqueas a alguien, el chat vuelve con lo que ya tenías.';

  @override
  String get errorBlocked =>
      'Bloqueaste a esta persona. Para chatear, desbloquéala primero en Ajustes › Personas bloqueadas.';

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
  String get attach => 'Agregar una foto o un archivo';

  @override
  String get today => 'Hoy';

  @override
  String get yesterday => 'Ayer';

  @override
  String get voiceNote => 'Nota de voz';

  @override
  String get voiceRecord => 'Grabar nota de voz';

  @override
  String get voiceDiscard => 'Descartar';

  @override
  String get voicePlay => 'Reproducir';

  @override
  String get voicePause => 'Pausar';

  @override
  String get voiceSpeed => 'Velocidad';

  @override
  String get voiceNoMicrophone =>
      'Permite el micrófono en los ajustes de tu dispositivo para grabar.';

  @override
  String get voiceFailed => 'No se pudo grabar la nota de voz.';

  @override
  String get voicePlayFailed => 'No se puede reproducir esta nota de voz.';

  @override
  String get attachPhoto => 'Foto';

  @override
  String get attachFile => 'Archivo';

  @override
  String get photoPrivate => 'Se envía sin la ubicación ni otros datos.';

  @override
  String get videoPlace => 'Un video puede llevar la ubicación donde se grabó.';

  @override
  String get photoUnreadable => 'Esta foto no se puede abrir aquí.';

  @override
  String get photoShow => 'Ver foto';

  @override
  String get fileTooLarge => 'Los archivos pueden tener hasta 10 MB.';

  @override
  String get fileSaved => 'Guardado';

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
    return '$name no puede recibir mensajes por ahora. Quizás todavía no abrió Kemloop, o hace un mes que no lo abre. Prueba más tarde.';
  }

  @override
  String get notSent => 'No enviado';

  @override
  String get stateQueued => 'Esperando para enviarse';

  @override
  String get stateSent => 'Enviado';

  @override
  String get stateExpired => 'Sin confirmar';

  @override
  String expiredNotice(String name) {
    return '$name no confirmó en 3 días los mensajes marcados, y la red ya no los guarda. Si los envías de nuevo y ya habían llegado, los verá dos veces.';
  }

  @override
  String get messageCopy => 'Copiar';

  @override
  String get messageEdit => 'Editar';

  @override
  String get messageDelete => 'Borrar';

  @override
  String get messageEdited => 'Editado';

  @override
  String get messageDeleted => 'Mensaje borrado';

  @override
  String get editing => 'Editando mensaje';

  @override
  String get deleteQuestion => '¿Borrar este mensaje?';

  @override
  String deleteExplanation(String name) {
    return 'También se borra para $name. Las copias que ya haya hecho no se pueden quitar.';
  }

  @override
  String get sendAgain => 'Enviar de nuevo';

  @override
  String get stateDelivered => 'Recibido';

  @override
  String get stateRead => 'Leído';

  @override
  String get network => 'Red';

  @override
  String get networkConnecting => 'Conectando a la red…';

  @override
  String get networkNoNodes =>
      'Ningún nodo de la red responde. Kemloop sigue intentándolo.';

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
      'Normalmente vacío: Kemloop encuentra los nodos solo. Para usar además otros, escribe sus direcciones, una por línea.';

  @override
  String get tabNode => 'Red';

  @override
  String get tabMyNode => 'Mi nodo';

  @override
  String get nodeOfferTitle => 'Activa tu nodo para reforzar la red';

  @override
  String get nodeOfferLine =>
      'Lleva mensajes cifrados de otras personas y guarda hasta 5 GB.';

  @override
  String get nodeOfferBody =>
      'Ahora no responde ningún otro nodo, así que necesitas el tuyo para chatear. Guarda los mensajes solo por un tiempo. Ya viene en esta app. Windows te pedirá permiso: responde Sí.';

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
      'Tu nodo es parte de la red y lleva mensajes cifrados para ti y para otras personas.';

  @override
  String get nodeOnAloneBody =>
      'Funciona, pero los dispositivos cercanos a esta computadora todavía no lo encuentran directamente.';

  @override
  String get nodeOffBody =>
      'Actívalo para llevar mensajes cifrados para ti y para otras personas. Usa hasta 5 GB de disco y tu conexión a internet.';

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
      'Instala Kemloop en el teléfono y ábrelo. No hay que configurar nada.';

  @override
  String get nodeKeepOpen => 'Deja Kemloop abierto';

  @override
  String get nodeKeepOpenBody =>
      'El nodo se detiene si cierras la app o la computadora se suspende. Los mensajes en espera se guardan, hasta 72 horas.';

  @override
  String get startup => 'Abrir con Windows';

  @override
  String get startupOff =>
      'Si reinicias la computadora o cierras Kemloop del todo, tu nodo queda apagado hasta que la abras otra vez.';

  @override
  String get startupOn =>
      'Cuando inicias sesión en Windows, Kemloop se abre junto al reloj y activa tu nodo. Cerrar su ventana no lo apaga.';

  @override
  String get startupRefused =>
      'Windows no permitió el cambio. Busca Kemloop en Configuración de Windows › Aplicaciones › Inicio.';

  @override
  String get keepAwake => 'Mantener la computadora despierta';

  @override
  String get keepAwakeOff =>
      'Tu nodo se detiene cuando la computadora se suspende. Los mensajes en espera se guardan, hasta 72 horas.';

  @override
  String get keepAwakeOn =>
      'Mientras tu nodo esté activo y la computadora enchufada, no se suspende sola. La pantalla sí se apaga. Gasta más energía y datos. Si cierras la tapa, se suspende igual.';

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
      'Ningún nodo de la red responde. Funcionan en computadoras de personas que usan Kemloop: ábrelo en una y activa su nodo. Este dispositivo sigue intentándolo solo.';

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
  String get updateLine => 'Tu cuenta y mensajes no cambian.';

  @override
  String get updateBody => 'Kemloop se cierra un momento para actualizarse.';

  @override
  String get updateNews => 'Qué trae';

  @override
  String get updateNow => 'Actualizar';

  @override
  String updateDownloading(int percent) {
    return 'Descargando… $percent %';
  }

  @override
  String get updateInstalling =>
      'Instalando. Si tu dispositivo pregunta, acepta.';

  @override
  String get updateAllowBody =>
      'Android necesita tu permiso, una sola vez. Actívalo para Kemloop y vuelve aquí.';

  @override
  String get updateAllow => 'Dar permiso';

  @override
  String get updateFailed => 'No se pudo instalar. Vuelve a intentarlo.';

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
  String get myCodeLocal =>
      'La red global está apagada, así que este código solo sirve para personas cercanas, en tu misma red.';

  @override
  String get nodeOnLocalBody =>
      'Tu nodo solo funciona en tu propia red. Para abrirlo a todos, activa la red global en Ajustes.';

  @override
  String get nodeOnWaitingBody =>
      'Está activo y todavía se está uniendo a la red global. Revisa que esta computadora tenga internet.';

  @override
  String get globalTitle => 'Conéctate a la red global';

  @override
  String get globalLine =>
      'Un puente público, de otra empresa, ve tu dirección de internet (IP). Los nodos ven qué cuenta le escribe a cuál.';

  @override
  String get globalBody =>
      'Kemloop se conecta solo a los nodos de la red global, desde cualquier internet. Los nodos y las demás personas no ven tu IP. Solo tus contactos pueden leer tus mensajes. Si tienes un nodo, llevará mensajes de otras personas.';

  @override
  String get globalConnect => 'Conectar';

  @override
  String get globalNotNow => 'Ahora no';

  @override
  String get globalSwitch => 'Red global';

  @override
  String get globalOn =>
      'Activada: puedes escribirle a cualquiera, desde cualquier internet. El puente público ve tu dirección de internet (IP).';

  @override
  String get globalOff =>
      'Apagada: Kemloop solo funciona con dispositivos de tu misma red, y nadie ve tu dirección de internet (IP).';

  @override
  String get welcomeNetwork =>
      'Al crear o recuperar tu cuenta, Kemloop se conecta solo a su red global. Un puente público, de otra empresa, ve tu dirección de internet (IP); los nodos y las demás personas no. Los nodos no pueden leer tus mensajes, pero sí ver qué cuenta le escribe a cuál. Puedes apagarlo en Ajustes.';

  @override
  String get mapTitle => 'La red global';

  @override
  String mapCount(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count nodos activos ahora',
      one: '1 nodo activo ahora',
    );
    return '$_temp0';
  }

  @override
  String get mapLooking => 'Mirando la red…';

  @override
  String get mapYou => 'Tú';

  @override
  String get mapMine => 'Tu nodo';

  @override
  String get mapConnected => 'Conectados contigo';

  @override
  String get mapOthers => 'Otros nodos';

  @override
  String get mapPrivacy =>
      'El dibujo no muestra dónde están los nodos: Kemloop no lo sabe.';

  @override
  String get mapOnlyOne =>
      'Con un solo nodo, los mensajes se detienen mientras esté apagado. Cada computadora que activa su nodo hace más fuerte la red.';

  @override
  String get tabWallet => 'Billetera';

  @override
  String coins(String amount) {
    return '$amount TKEM';
  }

  @override
  String get walletTestCoins =>
      'Monedas de prueba (TKEM): no tienen valor y no se compran ni se venden.';

  @override
  String get walletFirstTitle => 'Prueba los pagos';

  @override
  String get walletFirstBody =>
      'La billetera es independiente de tu cuenta de chat. Se crea en este dispositivo y a nadie se le dice de quién es. Puedes tener todas las que quieras.';

  @override
  String get walletCreate => 'Crear una billetera';

  @override
  String walletName(int number) {
    return 'Billetera $number';
  }

  @override
  String get walletNew => 'Nueva billetera';

  @override
  String get walletNewBody =>
      'Se crea al instante, sin relación con las otras.';

  @override
  String get walletCollects => 'cobra recompensas';

  @override
  String get walletSend => 'Enviar';

  @override
  String get walletSending => 'Enviando…';

  @override
  String get walletSent => 'Pago hecho';

  @override
  String get walletReceive => 'Recibir';

  @override
  String get walletReceiveBody =>
      'Muestra este código o comparte la dirección para que te paguen con monedas de prueba.';

  @override
  String get walletGift => 'Pedir 100 monedas de prueba';

  @override
  String get walletGiftDone => 'Llegaron las monedas de prueba';

  @override
  String get walletGiftReceived => 'Monedas de prueba';

  @override
  String get walletPayments => 'Pagos';

  @override
  String get walletNoPayments => 'Todavía no hay pagos.';

  @override
  String walletFrom(String wallet) {
    return 'De $wallet';
  }

  @override
  String walletTo(String wallet) {
    return 'A $wallet';
  }

  @override
  String get walletFailed => 'no se hizo';

  @override
  String get walletPublic =>
      'Los pagos son públicos: qué billetera pagó a cuál, cuándo y cuánto. Nunca dicen de quién son las billeteras ni dónde están las personas.';

  @override
  String get walletOwnLinked =>
      'Pasar monedas entre tus propias billeteras también es público: cualquiera puede ver que están relacionadas.';

  @override
  String get walletPayTo => 'Billetera de destino';

  @override
  String get walletAmount => 'Monto';

  @override
  String walletAmountError(String example) {
    return 'Escribe un monto, por ejemplo $example.';
  }

  @override
  String get walletInvalid => 'Esa no es la dirección de otra billetera.';

  @override
  String get walletNotEnough => 'Esta billetera no tiene suficientes monedas.';

  @override
  String get walletNoChain =>
      'La cadena de prueba no responde. Funciona mientras la computadora que la guarda está encendida, con Kemloop abierto y su nodo encendido. Tus billeteras y monedas no se pierden.';

  @override
  String get walletOtherChain =>
      'Responde otra cadena de prueba. Puedes usar tus billeteras en ella; lo que tenían en la anterior se queda allí.';

  @override
  String get walletUseNewChain => 'Usar la cadena nueva';

  @override
  String get walletRefused =>
      'La cadena de prueba no lo aceptó. La computadora que guarda la cadena tiene el detalle en su lista de errores.';

  @override
  String get walletUnconfirmed =>
      'Se envió, pero la cadena no lo confirmó. Mira tus pagos en un minuto antes de volver a enviarlo.';

  @override
  String get walletStorage =>
      'No se pudieron leer o guardar las billeteras en este dispositivo. Actividad reciente dice por qué.';

  @override
  String get walletShare => 'Otras apps';

  @override
  String get shareInChat => 'Enviar por un chat';

  @override
  String get shareNoContacts =>
      'Primero agrega un contacto en Chats, y después podrás enviarlo por aquí.';

  @override
  String get walletCopy => 'Copiar dirección';

  @override
  String get walletCopied => 'Dirección copiada';

  @override
  String get walletNameTitle => 'Ponle nombre a esta billetera';

  @override
  String get walletNameHelp =>
      'Solo lo ves tú, en este dispositivo. Déjalo vacío para quitarlo.';

  @override
  String get walletPayFromChat => 'Enviar TKEM';

  @override
  String walletPayFromChatTo(String wallet) {
    return 'Enviar TKEM a $wallet';
  }

  @override
  String get scanTitle => 'Escanear un código';

  @override
  String get scanWalletBody =>
      'Apunta la cámara al código de la billetera que vas a pagar.';

  @override
  String get scanNotWallet => 'Ese código no es de una billetera.';

  @override
  String get scanNoCamera => 'No se pudo encender la cámara.';

  @override
  String get scanNoPermission =>
      'Kemloop necesita permiso para usar la cámara. Puedes darlo en los ajustes del teléfono, o pegar la dirección.';

  @override
  String get rewardsTitle => 'Recompensas (prueba)';

  @override
  String get rewardsBody =>
      'Los nodos ganan monedas de prueba por estar encendidos. Cuando la red necesita más capacidad, cada nodo gana más; cuando sobra, menos.';

  @override
  String rewardsPrice(int minutes) {
    return 'Cada nodo, cada $minutes minutos';
  }

  @override
  String get rewardsNodes => 'Nodos encendidos y necesarios';

  @override
  String rewardsNodesOf(int nodes, int wanted) {
    return '$nodes / $wanted';
  }

  @override
  String rewardsEarned(String wallet) {
    return 'Recibido en $wallet';
  }

  @override
  String rewardsUp(String start) {
    return 'La red necesita capacidad: la recompensa subió desde $start.';
  }

  @override
  String rewardsDown(String start) {
    return 'A la red le sobra capacidad: la recompensa bajó desde $start.';
  }

  @override
  String get rewardsSteady => 'Es la recompensa con la que empezó la cadena.';

  @override
  String get rewardsPublic =>
      'Las recompensas llegan a una billetera, y la cadena muestra que es de alguien con un nodo. Usa una aparte si lo prefieres.';

  @override
  String get rewardsNodeOff => 'Enciende tu nodo para ganar.';

  @override
  String get rewardsCounted =>
      'Tu nodo ya se contó. La recompensa llega cuando termina el período.';

  @override
  String get rewardsNotCounted =>
      'Tu nodo todavía no se contó en este período.';

  @override
  String get rewardsCollect => 'Cobrar en mi billetera';

  @override
  String get rewardsStop => 'Dejar de cobrar';

  @override
  String get chainTitle => 'Cadena de prueba';

  @override
  String get chainFailed => 'No arrancó';

  @override
  String get chainOffBody =>
      'Enciéndela para probar los pagos y las recompensas. Esta computadora guarda la cadena, y tus otros dispositivos la usan a través de tu nodo.';

  @override
  String get chainStartingBody =>
      'La cadena de prueba está arrancando. Tarda unos segundos.';

  @override
  String get chainOnBody =>
      'Los pagos y las recompensas funcionan mientras esta computadora está encendida con Kemloop abierto. Los saldos se guardan al cerrar.';

  @override
  String get chainFailedBody =>
      'Inténtalo de nuevo. Si sigue fallando, Actividad reciente dice por qué.';

  @override
  String get chainTurnOn => 'Encender la cadena de prueba';

  @override
  String get chainTurnOff => 'Apagar la cadena de prueba';

  @override
  String get chainNeedsNode =>
      'Tu nodo está apagado, así que solo esta computadora puede usar la cadena. Enciéndelo en Mi nodo para que tu teléfono pueda pagar.';

  @override
  String get chainBlock => 'Último bloque';

  @override
  String get chainDemand => 'Nodos que la red necesita';

  @override
  String get chainDemandBody =>
      'Súbelo para simular que más gente usa la red, y mira cómo sube la recompensa cada 5 minutos. En la red real esto se mediría, con períodos de un día.';

  @override
  String get chainLess => 'Uno menos';

  @override
  String get chainMore => 'Uno más';

  @override
  String get chainErrors => 'Errores de la cadena';

  @override
  String get chainErrorsBody =>
      'Lo que falla durante las pruebas. Se quedan en esta computadora; cópialos si quieres enviarlos. No nombran billeteras ni montos.';

  @override
  String get chainErrorsOff => 'Enciende la cadena para verlos.';

  @override
  String get chainErrorsNone => 'Sin errores.';

  @override
  String get chainErrorsCopy => 'Copiar los errores';

  @override
  String get chainErrorsCopied => 'Errores copiados';

  @override
  String get chainErrorsClear => 'Borrar los errores';

  @override
  String get chainErrorTransaction => 'No se aceptó una transacción';

  @override
  String get chainErrorTestCoins => 'No se pudieron dar monedas de prueba';

  @override
  String get chainErrorProgram => 'Falló el programa de la cadena';

  @override
  String get activityChainStarted => 'Cadena de prueba encendida';

  @override
  String get activityChainStopped => 'Cadena de prueba apagada';

  @override
  String get activityChainFailed => 'Falló la cadena de prueba';

  @override
  String get activityPaymentSent => 'Pago hecho';

  @override
  String get activityPaymentFailed => 'Falló un pago';

  @override
  String get activityRewardFailed =>
      'No se pudo contar el nodo para su recompensa';

  @override
  String get chainOn => 'Encendida';

  @override
  String get chainOff => 'Apagada';

  @override
  String get chainStarting => 'Arrancando…';

  @override
  String get notices => 'Avisos de mensajes';

  @override
  String get noticesLinePhone => 'Usa un ícono fijo y algo de batería.';

  @override
  String get noticesLineComputer =>
      'Al cerrar la ventana, Kemloop queda junto al reloj.';

  @override
  String get noticesBodyPhone =>
      'Kemloop sigue funcionando para avisarte de los mensajes nuevos aunque esté cerrada; por eso verás un ícono pequeño fijo. Lo hace sin Google ni otra empresa de por medio. Android te pedirá permiso.';

  @override
  String get noticesBodyComputer =>
      'Kemloop te avisa de los mensajes nuevos mientras haces otra cosa, y tu nodo sigue funcionando. Para cerrarla del todo, haz clic derecho en su ícono.';

  @override
  String get noticesTurnOn => 'Activar';

  @override
  String get noticesOff =>
      'Apagados: solo ves los mensajes nuevos al abrir Kemloop.';

  @override
  String get noticesOnPhone => 'Activados. Nunca dicen quién escribió ni qué.';

  @override
  String get noticesOnComputer =>
      'Activados. Nunca dicen quién escribió ni qué. Al cerrar la ventana, Kemloop queda junto al reloj.';

  @override
  String get noticesFast => 'Avisos rápidos';

  @override
  String get noticesFastOn =>
      'Kemloop revisa cada 2 minutos, más o menos. Muestra un ícono fijo y gasta algo más de batería.';

  @override
  String get noticesFastOff =>
      'Sin ícono fijo y con menos batería, pero pueden tardar 15 minutos, u horas si no usas el teléfono.';

  @override
  String get noticesBlocked =>
      'Tu teléfono no está mostrando los avisos de Kemloop.';

  @override
  String get noticesLimited =>
      'Tu teléfono limita a Kemloop para ahorrar batería, así que los avisos pueden tardar mientras duerme.';

  @override
  String get noticesAllow => 'Permitir';

  @override
  String get noticeMore => 'Más detalles';

  @override
  String get noticeLess => 'Menos detalles';

  @override
  String newMessages(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: 'Tienes $count mensajes nuevos',
      one: 'Tienes un mensaje nuevo',
    );
    return '$_temp0';
  }

  @override
  String get trayOpen => 'Abrir Kemloop';

  @override
  String get trayQuit => 'Cerrar Kemloop';

  @override
  String get haveAccount => 'Ya tengo una cuenta';

  @override
  String get backupTitle => 'Copia de tu cuenta';

  @override
  String get backupHelp => 'Para seguir con tu cuenta en otro dispositivo';

  @override
  String get backupNone =>
      'No tienes ninguna copia: si pierdes este dispositivo, pierdes la cuenta';

  @override
  String backupLast(String date) {
    return 'Última copia: $date';
  }

  @override
  String backupOutdated(String date) {
    return 'Última copia: $date. Le faltan tus últimos contactos o billeteras';
  }

  @override
  String get backupBody =>
      'Guarda un archivo con tu cuenta y tus contactos, protegido con una contraseña. Si pierdes o cambias este dispositivo, lo abres en el nuevo y sigues con la misma cuenta.';

  @override
  String get backupNoMessages =>
      'Los mensajes no van en la copia: quedan solo en este dispositivo.';

  @override
  String get backupPassword => 'Contraseña de la copia';

  @override
  String get backupPasswordAgain => 'Escríbela otra vez';

  @override
  String get copy => 'Copiar';

  @override
  String get backupSuggest => 'Sugerir una';

  @override
  String get backupPasswordCopied => 'Contraseña copiada';

  @override
  String get backupPasswordDifferent => 'Las dos contraseñas son distintas.';

  @override
  String get backupPasswordShort =>
      'Usa al menos 12 caracteres. Varias palabras juntas sirven.';

  @override
  String backupWallets(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: 'Incluir mis $count billeteras',
      one: 'Incluir mi billetera',
    );
    return '$_temp0';
  }

  @override
  String get backupWalletsHelp =>
      'Si no las incluyes, no se pueden recuperar. Sin la contraseña, nadie puede ver cuáles son tuyas.';

  @override
  String get backupWarning =>
      'Guarda la contraseña en un lugar seguro, separada del archivo. Nadie puede recuperarla por ti, tampoco Kemloop. Quien tenga el archivo y la contraseña puede usar tu cuenta.';

  @override
  String get backupSave => 'Guardar la copia';

  @override
  String get backupMaking => 'Preparándola…';

  @override
  String get backupSaved =>
      'Copia guardada. Ten una fuera de este dispositivo.';

  @override
  String get backupNotSaved =>
      'No se pudo guardar ahí. Prueba en otra carpeta.';

  @override
  String get restoreTitle => 'Recuperar mi cuenta';

  @override
  String get restoreBody =>
      'Elige el archivo de la copia que guardaste y escribe su contraseña.';

  @override
  String get restorePick => 'Elegir el archivo';

  @override
  String get restoreNotRead => 'No se pudo leer ese archivo.';

  @override
  String get restoreNotABackup =>
      'Ese archivo no es una copia de Kemloop, o es de una versión más nueva de la app.';

  @override
  String get restoreWrongPassword => 'Esa no es la contraseña de esta copia.';

  @override
  String get restoreOneDevice =>
      'Usa la cuenta en un solo dispositivo a la vez. Si todavía tienes el anterior, deja de usar Kemloop ahí: los mensajes llegarán solo a este.';

  @override
  String get restoring => 'Recuperando…';

  @override
  String noticeRenewed(String name) {
    return '$name ahora usa su cuenta en un dispositivo nuevo. Si no lo esperabas, confírmalo con $name en persona.';
  }

  @override
  String get show => 'Mostrar';

  @override
  String get hide => 'Ocultar';
}
