# FruitBridge para PengVIn

![Selector de FruitBridge en el teléfono frente al Ocean View Hotel de noche](https://raw.githubusercontent.com/f-taj/FruitBridge/8f2e100873cc3ad940cbb5ecbd9713416918e94e/assets/banner/fruitbridge.png)

Android de verdad en el teléfono 3D del juego: tu propio teléfono por USB o Wi-Fi, o un Android con Google Play que corre en tu PC. Soy ftaj. Diseñé FruitBridge y lo probé en el juego. La idea surgió de [Pocket-iOS](https://github.com/FaZeBuns).

[English](README.md) · [Descargar](https://github.com/f-taj/FruitBridge/releases/latest) · [Guía de instalación](INSTALL.es.md) · [Novedades de la 0.3.0](#novedades-de-la-030) · [Cámaras en videollamadas](#cámaras-en-videollamadas) · [Controles](#controles) · [Lo que aún no funciona](#lo-que-aún-no-funciona) · [Cambios](CHANGELOG.md)

**¿Usas Windows?** Hay una versión experimental aparte para ports de Windows con VISE, con las mismas funciones: [descarga](https://github.com/f-taj/FruitBridge/releases/tag/v0.3.2-windows) · [guía](windows/LEEME.md).

## Novedades de la 0.3.0

- **0.3.1:** con PengVIn 0.3.3, **R** pone el teléfono de lado en la mano de tu personaje, y Android gira con él.
- **Tu propio teléfono sin cable**, por el Wi-Fi de tu casa. Escribes un código una sola vez, dentro del juego. [Cómo se hace](INSTALL.es.md#sin-cable).
- **Las notificaciones de tu propio teléfono** también salen en el juego, no solo las del Android virtual.
- **RePág (Page Up) abre la notificación** de la tarjeta. Si te llaman, contesta, y **AvPág (Page Down)** rechaza. La tarjeta muestra la tecla, o el botón del mando si eliges uno.

Lo uso con mi propio teléfono por Wi-Fi (Android 17). [Waydroid](INSTALL.es.md#waydroid) también funciona, y es el de la tercera imagen de abajo. Otros teléfonos no se han probado: si lo pruebas con el tuyo, [cuéntamelo](https://github.com/f-taj/FruitBridge/issues). La versión de Windows lo tiene desde la 0.3.1, menos la **R**. Su Wi-Fi aún no se ha probado con un teléfono real.

| **Un mensaje** | **Una llamada** |
|---|---|
| [![La tarjeta de un mensaje, con la tecla que lo abre](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/notification.jpg)](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/notification.jpg) | [![La tarjeta de una llamada, con las teclas para contestar y rechazar](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/incoming-call.jpg)](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/incoming-call.jpg) |

| **Elegir el modo** | **Android virtual** | **Tu propio teléfono** | **Vincular por Wi-Fi** |
|---|---|---|---|
| [![El menú de FruitBridge en el teléfono 3D](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/fruitbridge-menu.jpg)](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/fruitbridge-menu.jpg) | [![La pantalla de inicio del Android virtual](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/virtual-home.jpg)](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/virtual-home.jpg) | [![Physical Android mostrando Waydroid](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/physical-phone.jpg)](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/physical-phone.jpg) | [![La pantalla para el código](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/pairing-code.jpg)](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/pairing-code.jpg) |

## Novedades de la 0.2.0

Escribí de nuevo la versión de Linux para que comparta casi todo su código con la de Windows. Ahora las dos se ven y funcionan casi igual.

- **Un solo mod en vez de dos.** FruitBridge Supervisor desaparece. Ya no hacen falta Python, los paquetes de ayuda ni Android Studio: un solo script prepara Android.
- **Copiar y pegar** entre el PC y Android.
- **Tu teléfono por USB también tiene la ventana grande**, con el teclado, el ratón y el mando del PC. Probado con un segundo Android en lugar de un teléfono, todavía no con uno real.
- **Las notificaciones de Android** salen como tarjetas en el juego, con su texto, mientras el teléfono está guardado. Si transmites, puedes apagarlas: escribe `Notifications=0` en `~/.local/share/fruitbridge/FruitBridge.ini`.
- **Las llamadas y mensajes de otros mods** llegan al Android virtual.
- **La cámara trasera comparte la pantalla del juego y la frontal muestra a tu personaje.** Con una cámara abierta puedes mirar alrededor con el ratón o el stick derecho.
- **Menos retraso en el sonido** del Android virtual. Se nota sobre todo en los juegos.
- **Las llamadas en el navegador conservan tu micrófono** cuando pasas a otra app de Android, sin activar nada.
- **Minecraft se puede abrir una y otra vez.** En la 0.1.7, la segunda vez podía congelar todo Android.
- **Funciona sin controlador Vulkan** en el PC, aunque más lento.

¿Vienes de la 0.1? El instalador guarda tu versión anterior y la preparación te ofrece copiar tu Android con sus apps y cuentas. [Cómo actualizar](INSTALL.es.md#actualizar-desde-la-01).

| **Un vídeo, de lado** | **Un juego, de lado** | **Ventana grande con tu mando** |
|---|---|---|
| [![Un vídeo a pantalla completa en el teléfono 3D girado](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/phone-sideways-video.jpg)](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/phone-sideways-video.jpg) | [![Minecraft en el teléfono 3D girado](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/phone-sideways-game.jpg)](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/phone-sideways-game.jpg) | [![Minecraft en la ventana grande de Android sobre el juego](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/large-window.jpg)](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/large-window.jpg) |

## Cámaras en videollamadas

Las dos cámaras funcionan en el Android virtual, en cualquier app que las use. Se comportan distinto cuando guardas el teléfono:

| | Teléfono abierto en pantalla | Teléfono guardado |
|---|---|---|
| **Cámara frontal** | Te ven como tu personaje | **Se detiene.** Ven una imagen lisa hasta que vuelvas a sacar el teléfono |
| **Cámara trasera** | Ven tu juego, como al compartir pantalla | **Sigue funcionando.** Puedes jugar mientras te miran |

Usa la cámara **frontal** para mostrar a tu personaje mientras tienes el teléfono en la mano, y la **trasera** para compartir tu juego durante toda la llamada. El micrófono y el sonido de la llamada siguen en los dos casos.

La cámara trasera envía todo lo que hay en la pantalla del juego, también los menús. Con una cámara abierta, mueve el ratón o el stick derecho para mirar alrededor. Con el cursor táctil o la ventana grande, mantén pulsado el botón derecho del ratón y muévelo.

| **Cámara frontal** | **Cámara trasera** |
|---|---|
| [![La cámara frontal de Android muestra al personaje](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/selfie-camera.jpg)](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/selfie-camera.jpg) | [![La cámara trasera de Android muestra el juego](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/rear-camera.jpg)](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/rear-camera.jpg) |

**¿Llamas por Fluxer? Usa el navegador.** Abre Fluxer en Chrome dentro de Android en lugar de la app. La app limita el sonido a 8 kHz en los emuladores y todos te oyen mal.

## Instalación

1. Instala FruitBridge desde **Mods → Browse** en PengVIn cuando aparezca la 0.3.2, o descarga `FruitBridge-PengVIn-0.3.2.tar.gz` de la [última versión](https://github.com/f-taj/FruitBridge/releases/latest), extráelo y ejecuta `./install.sh`.
2. Para el Android virtual, ejecuta una vez `setup-android.sh`. Te pide aceptar los términos de Google y descarga tres archivos de Google (2,3 GB). No forman parte de FruitBridge.
3. Activa **FruitBridge** y **VISE** en la página Mods de PengVIn y juega como siempre.

La [guía de instalación](INSTALL.es.md) tiene todos los pasos, también para tu propio teléfono. Si no tienes mucha experiencia con Linux, un agente de IA puede ayudarte.

**Necesitas:** Linux x86_64, PengVIn y VISE. Para el Android virtual: virtualización (KVM), unos 16 GB de espacio libre y 3 GB de memoria libre. Para tu propio teléfono: un cable USB y la depuración USB, o Android 11 o posterior y la misma red Wi-Fi. FFmpeg y las herramientas de PulseAudio (`parec`, `pacat`, `pactl`) para el sonido, las cámaras y los teléfonos por USB.

**Probado con:** Nobara 44, Ryzen 7 7700, RX 9070 XT, PengVIn `d0a98a4987b6`, VISE 0.9.7-pengvin.2 y pengvin.9. No se ha probado con tarjetas NVIDIA ni Intel. Si te funciona, o no, cuéntamelo en un [issue](https://github.com/f-taj/FruitBridge/issues).

## Qué hace

| | Android virtual | Tu propio teléfono |
|---|---|---|
| Imagen en el teléfono 3D, toques, Atrás e Inicio | Sí | Sí |
| El teléfono 3D gira con las apps en horizontal | Sí | Sí |
| Sonido en el PC, también con el teléfono guardado | Sí | Android 11 o posterior |
| Teclas de volumen y reproducción, también con el teléfono guardado | Sí | Sí |
| La radio del auto se apaga al subir si suena Android | Sí | Sí |
| Ventana grande, teclado y mando | Sí | Sí |
| Cámaras frontal y trasera | Sí | No, tu teléfono usa las suyas |
| Micrófono del PC | Sí | No, tu teléfono usa el suyo |
| Copiar y pegar con el PC | Sí | Sí |
| Cable USB o Wi-Fi | No hace falta | Cualquiera de los dos |
| Notificaciones de Android en el juego, y una tecla para abrirlas | Sí | Sí |
| Contestar o rechazar una llamada con una tecla | Sí | Sí, pero hablas y escuchas en el propio teléfono |
| Llamadas y mensajes de otros mods | Sí | No |

El Android virtual es un Android 16 con Google Play. Sus apps, cuentas y archivos se conservan entre sesiones. Arranca cuando lo abres y se apaga con el juego.

**Micrófono.** Siempre empieza apagado. Pulsa **F5** para encenderlo. Elige uno en **Microphone**, en el menú de FruitBridge. **System default** es el de los ajustes de sonido de tu escritorio. Mientras está encendido, **MIC ON** queda en la pantalla, también con el teléfono guardado.

## Controles

| Tecla o botón | Qué hace |
|---|---|
| **Arriba / Abajo, Enter** | Elegir en el menú de FruitBridge |
| **Tab** o **cruceta arriba** | Volver al menú |
| **8** | Activa o quita el cursor táctil. Botón izquierdo: tocar. Derecho: atrás. Rueda: inicio |
| **Ratón** o **stick derecho** | Mirar alrededor mientras una app usa una cámara |
| **R** o **pulsar el stick derecho** | Poner el teléfono de lado, y Android con él. Es una tecla de PengVIn, desde la 0.3.3. Si no hace nada, activa **Phone Extras** en los ajustes de PengVIn, o usa **9** |
| **9** | Girar Android a mano, y volver |
| **F12** | Android en una ventana grande que toma tu teclado, ratón y mando. Púlsala otra vez, o mantén **L3 + R3** 4 segundos, para salir |
| **Ctrl + V** | En la ventana grande: pegar lo que copiaste en el PC |
| **F5** | Micrófono del PC encendido o apagado, para el Android virtual |
| **RePág** (Page Up) | Abrir la notificación de la tarjeta, o contestar la llamada |
| **AvPág** (Page Down) | Rechazar la llamada |
| **3 / 4** | Bajar / subir volumen |
| **5 / 6 / 7** | Anterior / reproducir o pausar / siguiente |

Usa los números de encima de las letras. **Puedes cambiar los 12 atajos** en el menú de pausa: **PengVIn → Mods → FruitBridge**. La lista del menú de FruitBridge muestra después tus teclas.

[![Lista de atajos de FruitBridge](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/hotkeys.jpg)](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/hotkeys.jpg)

En la misma página hay tres ajustes: el brillo de la pantalla de Android, si el teléfono 3D gira (apagado usa una ventana pequeña) y **Vulkan for Android games**. Este último es experimental y viene apagado. Con él, Minecraft se abrió aquí 12 veces seguidas sin congelarse, pero no fue más rápido que sin él, y solo lo probé en mi PC. Se aplica al iniciar el juego otra vez.

## Lo que aún no funciona

- **Las llamadas de apps** no se contestan con la tecla. La tecla las abre, y contestas en su pantalla.
- **La app de Fluxer suena mal** y FruitBridge no puede cambiarlo. Usa Fluxer en Chrome. Otras apps de llamadas hechas igual pueden tener el mismo problema.
- **La app de Spotify** no dejó iniciar sesión. El [reproductor web](https://open.spotify.com/) funciona en Chrome.
- **El sonido aún tiene algo de retraso** en el Android virtual, casi todo dentro del propio Android: unos 0,4 segundos desde un toque hasta su sonido en Minecraft. Los juegos de ritmo se sentirán tarde.
- **Copiar otra vez el mismo texto** en Android no llega al PC.
- **Los juegos, las llamadas y las apps protegidas** dependen de cada app. Solo probé unas pocas.
- **El juego puede ir a tirones** si la tarjeta gráfica se queda sin memoria. [Qué hacer](INSTALL.es.md#el-juego-va-a-tirones-o-más-lento).

¿Otra cosa? Mira [si algo sale mal](INSTALL.es.md#si-algo-sale-mal), o abre un [issue](https://github.com/f-taj/FruitBridge/issues) con tus versiones, tu tarjeta gráfica y lo último que hiciste. Estoy aprendiendo a programar y agradezco los informes de errores.

## Gracias

> **Gracias de corazón a FaZeBuns y a todas las personas detrás de [Pocket-iOS](https://github.com/FaZeBuns).** Me estaba rompiendo la cabeza con el modo horizontal, intentando entender por qué no funcionaba. Su código me mostró el camino, y lo compartieron abiertamente para que otros aprendan. El teléfono gira en FruitBridge gracias a ellos. Si te gusta esta función, visita su proyecto y déjales una estrella.

Gracias también a **bwcon**: su [vice-real-phone](https://github.com/bwcon/vice-real-phone) me dio la idea de las teclas para abrir notificaciones y contestar llamadas.

[Créditos](CREDITS.md) · [Privacidad](PRIVACY.md) · [Avisos de terceros](THIRD_PARTY_NOTICES.md) · [Contribuir](CONTRIBUTING.md) · [Qué se probó](PENGVIN-ACCEPTANCE.md) · [Compilarlo](docs/pengvin-release-build.md)

FruitBridge es independiente de los creadores y la editora del juego, PengVIn, VISE, Google y Pocket-iOS. Su propio código tiene licencia GPL-3.0-or-later. Consulta [LICENSE](LICENSE). Se agradece el crédito visible a ftaj.

**Contacto:** Fluxer `Ftaj#4162` · Discord `ftaj_`
