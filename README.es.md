# FruitBridge para PengVIn

![Selector de FruitBridge en el teléfono frente al Ocean View Hotel de noche](https://raw.githubusercontent.com/f-taj/FruitBridge/8f2e100873cc3ad940cbb5ecbd9713416918e94e/assets/banner/fruitbridge.png)

Usa tu Android por USB o un Android virtual persistente directamente en el teléfono 3D del juego. [English](README.md) · [Descargar](https://github.com/f-taj/FruitBridge/releases/latest) · [Guía de instalación](INSTALL.es.md) · [Novedades](#novedades-de-la-015) · [Guía rápida](#guía-rápida-de-uso) · [Controles y atajos](#controles-y-atajos) · [Capturas](#capturas-dentro-de-pengvin)

Soy ftaj. Diseñé FruitBridge y lo probé en el juego. Mis necesidades autistas incluían, al parecer, tener un teléfono real dentro de uno ficticio. La idea de integrar el teléfono surgió de [Pocket-iOS](https://github.com/FaZeBuns). Estoy aprendiendo a programar y agradezco los informes de errores.

FruitBridge es independiente de los creadores del juego, PengVIn, VISE, Pocket-iOS y Google. Se agradece el crédito visible a ftaj.

## Ahora también en Windows (vista previa experimental)

FruitBridge funciona en ports de Windows que tengan VISE. Yo lo juego en LarpCity; otros ports deberían funcionar con los mismos archivos, pero no se han probado. Es una versión aparte y temprana: [descargar](<https://github.com/f-taj/FruitBridge/releases/tag/v0.2.0-windows-preview.1>) · [guía](https://github.com/f-taj/FruitBridge/blob/windows-preview/windows/LEEME.md).

| **Cámara selfie** | **Cámara trasera** |
|---|---|
| [![La cámara frontal del Android virtual muestra al personaje](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/windows/selfie-camera.jpg)](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/windows/selfie-camera.jpg) | [![La cámara trasera del Android virtual muestra lo que el personaje tiene delante](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/windows/rear-camera.jpg)](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/windows/rear-camera.jpg) |
| **En el teléfono 3D** | **Ventana grande con tu mando** |
| [![Android virtual en el teléfono 3D](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/windows/phone.jpg)](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/windows/phone.jpg) | [![Android virtual en una ventana grande sobre el juego](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/windows/large-window.jpg)](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/windows/large-window.jpg) |

**Llegan allí primero:** copiar y pegar entre el PC y Android, los avisos de Android en el juego, y las llamadas y SMS de otros mods. Llegarán a Linux en la próxima actualización, cuando las dos versiones sean una sola.

[![Un mensaje de Android como tarjeta en el juego](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/windows/notification.jpg)](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/windows/notification.jpg)

## Novedades de la 0.1.7

- **Menos tirones en el juego con Android virtual.** En los PC con tarjeta AMD y gráfica integrada AMD, como la mayoría de los Ryzen 7000 y posteriores de escritorio, Android usa ahora la integrada y deja la memoria de la tarjeta para el juego.
- **Un aviso cuando Android comparte la tarjeta del juego.** Sale mientras arranca Android virtual. Si el juego da tirones, cierra el navegador u otras aplicaciones que usen la gráfica. [Más pasos](INSTALL.es.md#el-juego-da-tirones-o-baja-el-rendimiento).
- **Corregido:** las páginas animadas de Chrome podían congelarse y dejar el emulador gastando unos dos núcleos del procesador, incluso al volver al inicio de Android.
- **Corregido:** la tecla del micrófono podía dejar de funcionar si fallaba un paso de limpieza.

## Novedades de la 0.1.6

- **El móvil 3D gira en horizontal** (experimental). Cuando una app de Android se pone en horizontal, el móvil gira en la mano del personaje y la imagen lo llena. Funciona con Android virtual y físico. El giro está adaptado de [Pocket-iOS](https://github.com/FaZeBuns), de FaZeBuns. Para volver a la ventana flotante pequeña, apaga **Turn the 3D phone for landscape apps** en Settings → PengVIn → Mods → FruitBridge.
- **La ventana grande ahora se abre con F12** en lugar de 0, para que puedas escribir ceros en Android. Si asignaste otra tecla, se conserva.
- **Corregido:** Android virtual se cerraba al arrancar si FFmpeg no tenía codificador H.264. Ahora arranca sin las cámaras.

[![Minecraft en el móvil 3D girado](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/phone-landscape-game.jpg)](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/phone-landscape-game.jpg)

| **YouTube, Android virtual** | **YouTube, móvil por USB** |
|---|---|
| [![Un vídeo a pantalla completa en el móvil 3D, Android virtual](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/phone-landscape-video.jpg)](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/phone-landscape-video.jpg) | [![Un móvil por USB en horizontal sobre el móvil 3D](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/phone-landscape-usb.jpg)](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/phone-landscape-usb.jpg) |

> **Gracias, de corazón, a FaZeBuns y a todas las personas detrás de [Pocket-iOS](https://github.com/FaZeBuns).** Me había comido la cabeza con el modo horizontal, intentando ver por qué no funcionaba. Su código me mostró el camino, y lo compartieron abiertamente para que otros pudiéramos aprender. El móvil gira en FruitBridge gracias a su trabajo. Si te gusta esta función, visita su proyecto y déjale una estrella.

## Novedades de la 0.1.5

**FruitBridge sigue siendo experimental.** Lee [lo que todavía no funciona](#lo-que-todavía-no-funciona) antes de instalarlo. Todo lo de esta tabla es para **Android virtual**.

**El menú de FruitBridge.** Elige Physical Android, Virtual Android o el micrófono. Las teclas predeterminadas salen en la misma pantalla.

<a href="https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/fruitbridge-menu.jpg"><img src="https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/fruitbridge-menu.jpg" alt="Menú de FruitBridge 0.1.7 con los modos y las teclas" width="480"></a>

[![Minecraft en la ventana grande de Android sobre el juego](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/large-window.jpg)](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/large-window.jpg)

**Ventana grande (F12).** Minecraft con el mando, dentro de Android virtual.

| **Cámara selfie** | **Cámara trasera, en horizontal sola** |
|---|---|
| [![La cámara frontal de Android muestra al personaje, con Android en una ventana flotante](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/selfie-camera.jpg)](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/selfie-camera.jpg) | [![El móvil 3D girado, con la cámara trasera de Android mostrando el juego](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/rear-camera.jpg)](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/rear-camera.jpg) |

**Las apps verticales se quedan en el teléfono**

<a href="https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/portrait-video.jpg"><img src="https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/portrait-video.jpg" alt="YouTube en vertical en el teléfono del juego" width="420"></a>

| Novedad | Tecla | Cómo funciona |
|---|---|---|
| **Ventana grande con tus controles** | **F12** | Abre Android en una ventana grande y centrada. El teclado, el ratón y el mando pasan a Android y dejan de mover el juego. Android ve un mando real. Funciona en vertical y horizontal. Para salir pulsa **F12** otra vez, o mantén pulsados **los dos sticks (L3 + R3) 4 segundos**. |
| **Apps en horizontal** | **9** | El móvil 3D gira en horizontal con los vídeos a pantalla completa y otras apps horizontales. Pulsa **9** para girar a mano, y otra vez para volver. |
| **Cámara selfie** (muy experimental) | ninguna | Pensada para videollamadas. Abre una app de Android que use la cámara frontal. Verá a tu personaje, y Android pasa a una ventana flotante a la derecha para que puedas seguir usándolo. |
| **Cámara trasera** (muy experimental) | ninguna | Pensada para videollamadas. La cámara trasera muestra el juego, como si compartieras pantalla. Android se pone en horizontal solo mientras está abierta. |
| **Indicador de micrófono** | **F5** | Muestra en pantalla **MIC ON** con el nivel, **MIC ON - NO SOUND** (no entra sonido) o **MIC OFF**. |
| **Llamadas en segundo plano** | ajuste | Activa **Keep calls in the Android background** para salir de la app de la llamada sin perder el micrófono. Viene desactivado. |
| **Reparación del micrófono** | automática | Si el emulador se atasca y la llamada se queda muda, FruitBridge reabre el micrófono sin colgar. |

Además, la instalación funciona con la versión de VISE que tengas, y `install.py get-image` te lleva a la imagen oficial de Android de Google y comprueba el archivo.

**Sobre las cámaras:** las diseñé principalmente para las videollamadas, para que vean a tu personaje o tu juego en vez de una imagen vacía. De momento siguen siendo muy experimentales.

**Juegos:** jugué a Minecraft en la ventana grande con el mando y funcionó perfectamente. Subway Surfers se podía jugar en la 0.1.4.

**¿Llamas por Fluxer? Usa el navegador.** Abre Fluxer en Chrome dentro de Android en vez de la app. La app limita el sonido a 8 kHz en los emuladores y se te oye mal. Cuelga antes cualquier llamada de la app, o también bajará la calidad del navegador.

### Lo que todavía no funciona

- **La app de Fluxer se oye mal.** FruitBridge no puede cambiarlo. A otras apps de llamadas hechas igual les puede pasar lo mismo.
- **La app de Spotify** no pudo iniciar sesión en el emulador. El [reproductor web](https://open.spotify.com/) funciona en Chrome.
- **La cámara frontal puede salir en magenta** de vez en cuando. Cierra la cámara y vuelve a abrirla. No he encontrado la causa.
- **La vista selfie** todavía puede verse rara en algunas posturas.
- **Las cámaras, la ventana grande, la tecla de giro (9) y el micrófono del PC** no funcionan con Android físico. Sus apps en horizontal sí giran el móvil 3D.
- **Los juegos, las llamadas y las apps con DRM** dependen de cada app. Solo he probado unas pocas.
- **Sin comprobar en la 0.1.7:** los tiempos de cada fotograma uno a uno, la gráfica integrada en otros PC aparte del mío y tres reinicios seguidos.

## ¿Es tu primera instalación?

**FruitBridge está disponible como instalador completo.** Puedes instalarla directamente aunque nunca hayas usado FruitBridge. En **Releases → Assets**, elige el paquete instalable de PengVIn y `SHA256SUMS`, extráelo y abre `INSTALL.es.md`. El ZIP de Android con Google Play se obtiene por separado. El archivo de fuentes está destinado a quienes quieran compilar.


Si no tienes mucha experiencia con Linux, te recomiendo utilizar un agente de IA que te ayude con la instalación. Esto hará que todo sea mucho más sencillo.

**Para desarrolladores:** [compilación independiente](docs/pengvin-release-build.md), [receta del catálogo](docs/pengvin-catalog-request.md) y [cómo contribuir](CONTRIBUTING.md).

## Qué puedes hacer con FruitBridge

| Función | Cómo funciona |
|---|---|
| Physical Android | Refleja tu móvil por USB y controla sus aplicaciones reales desde el teléfono del juego. |
| Virtual Android | Usa un Android 16 persistente con Google Play a partir de una imagen compatible que aportas localmente. Sus apps, cuentas, ajustes y archivos se conservan en el perfil. |
| Control táctil | Mueve el cursor con el ratón, haz clic, mantén pulsado y arrastra para interactuar con Android. |
| Audio y música | Escucha Android en el PC, controla el volumen y la reproducción con el teléfono del juego abierto o guardado. El audio USB requiere Android 11 o posterior. |
| Micrófono del PC | Selecciona la entrada de grabación y actívala expresamente en Android virtual. |
| Segundo plano | Al guardar el teléfono del juego o abrir el menú de pausa se suspende el vídeo mientras Android y el audio continúan funcionando. |
| Radio del vehículo | Apaga la radio al entrar en un vehículo si detecta reproducción reciente de audio en Android. |
| Personalización | Modifica los atajos y el brillo de la pantalla de Android. |

## Instalación y requisitos

1. Instala **FruitBridge**, **FruitBridge Supervisor** y **VISE**. Usa el [último release](https://github.com/f-taj/FruitBridge/releases/latest) para una instalación independiente completa, o selecciona FruitBridge en **Mods → Browse** de PengVIn cuando la versión esté disponible allí.
2. Completa la configuración inicial de Android siguiendo la [guía de instalación en español](INSTALL.es.md) o la [guía en inglés](INSTALL.md). Tú aportas la imagen compatible para el modo virtual. Si solo usarás USB, puedes omitir la imagen virtual y el emulador.
   **Imagen de Android:** Android virtual necesita un archivo de Google, [x86_64-36_r07.zip](https://dl.google.com/android/repository/sys-img/google_apis_playstore/x86_64-36_r07.zip) (1,92 GB, [condiciones](https://developer.android.com/studio/terms)). No viene incluido. `python3 install.py get-image` abre la descarga oficial y la comprueba por ti.
3. Comprueba que los tres mods estén activos e inicia PengVIn desde su lanzador normal. El supervisor arranca el modo Android seleccionado cuando se necesita.
4. Para actualizar una instalación de Browse, actualiza ambos componentes de FruitBridge juntos. Conserva tu perfil Android y las herramientas ya preparadas.

**Requisitos.** Linux x86_64 y una versión compatible de PengVIn y VISE. El modo físico utiliza un Android autorizado por USB, scrcpy y FFmpeg. El modo virtual requiere KVM, aceleración gráfica, Android Emulator, ADB, Python y PipeWire con compatibilidad PulseAudio. La imagen probada es Android 16, API 36, Google Play x86_64, revisión 7. ViceHook es opcional. La imagen y los archivos del juego se obtienen por separado.

**Probado con la 0.1.7:** PengVIn `2aba0df3a036-bbd0d97f`, VISE 0.9.5 y ViceHook 0.29.2, con mi perfil Android ya preparado. VISE 0.9.7 no está probado.

La configuración de referencia original era Nobara Linux, PengVIn bd66bedcb0c3-fe183255, VISE 0.9.1, Ryzen 7 7700 y RX 9070 XT. [Pruebas registradas](PENGVIN-ACCEPTANCE.md) · [Requisitos y condiciones de la imagen](VIRTUAL_ANDROID.md).

## Guía rápida de uso

### Usar Android físico

1. Prepara scrcpy y guarda el dispositivo autorizado con las [instrucciones para USB](INSTALL.es.md#physical-android-usar-tu-propio-móvil).
2. Conecta y desbloquea tu móvil. Acepta la depuración USB si Android lo solicita. Puedes dejarlo conectado antes de iniciar el juego.
3. Abre el teléfono del personaje, selecciona **FruitBridge** y después **Physical Android**.
4. Cuando aparezca la imagen en directo, pulsa **8** para activar el cursor táctil. Mueve el ratón, haz clic izquierdo para tocar una opción o mantén pulsado y arrastra para deslizar. Pulsa **8** otra vez para recuperar el control del ratón en el juego.

Con Android 11 o posterior, el sonido del móvil se redirige al PC durante la captura. El propio móvil utiliza su micrófono. Si ya utilizas Android Studio u otro cliente ADB, FruitBridge puede reutilizar su servidor local compatible. Consulta [cómo acceder a ADB](INSTALL.es.md#opcional-acceder-a-android-mediante-adb) para comprobaciones avanzadas.

### Usar Android virtual

1. Prepara la imagen Android compatible y las herramientas con la [guía de instalación](INSTALL.es.md).
2. Abre el teléfono del juego, selecciona **FruitBridge → Virtual Android** y espera a que aparezca Android. El primer arranque puede tardar algo más.
3. Pulsa **8** para activar el toque. Abre aplicaciones, utiliza los gestos de inicio y retroceso de Android e instala apps desde la tienda de tu imagen cuando sean compatibles.
4. Pulsa **Tab** o arriba en la cruceta para volver al selector. Al cambiar a Physical Android puede apagarse el invitado virtual, cuyos datos se conservan.

Android virtual utiliza la velocidad completa de red y cero latencia simulada. La velocidad real depende de tu conexión, VPN y servicio.

### Música, llamadas y segundo plano

- Inicia música dentro de Android. Puedes guardar el teléfono del juego y seguir jugando. Los atajos de volumen y reproducción funcionan mientras el proveedor Android esté activo y el juego tenga el foco.
- Para utilizar el micrófono del PC, vuelve al selector de FruitBridge y abre **Microphone**. Elige tu dispositivo de grabación, regresa a **Virtual Android** y pulsa **F5** para activarlo. Acepta el permiso de micrófono de la aplicación Android si lo solicita. Pulsa **F5** otra vez para silenciarlo. Elegir el dispositivo por sí solo no activa la grabación.
- Para llamar por Fluxer, usa Fluxer en Chrome en vez de su app. Elige **Voice & video → Voice processing → Direct input**. Confirmé una llamada bidireccional continua con el teléfono del juego guardado. Salir de la aplicación de la llamada dentro de Android puede cortar el micrófono si no está activado **Keep calls in the Android background** en los ajustes del mod. Las llamadas siguen en desarrollo.
- Al abrir el menú de pausa del juego, FruitBridge libera los controles del teléfono y suspende el vídeo. Cuando vuelves al juego, la imagen se reanuda si el teléfono continúa abierto.

## Controles y atajos

Estos son los controles predeterminados. Usa los números de la fila superior del teclado.

| Tecla o botón | Función |
|---|---|
| Flechas arriba/abajo o cruceta arriba/abajo | Navegar por el selector de FruitBridge o la lista de micrófonos. |
| Enter o botón frontal inferior (Xbox A / PlayStation X) | Seleccionar la opción marcada. |
| Tab o cruceta arriba | Volver desde Android al selector de modos. |
| Tab o botón frontal superior (Xbox Y / PlayStation Triángulo) | Salir de la lista de micrófonos. |
| **8** | Activar el cursor táctil y desactivarlo para controlar el juego. |
| Clic izquierdo (con el cursor táctil activo) | Tocar, o mantener pulsado y mover para deslizar o arrastrar. |
| **3** | Bajar el volumen de Android. |
| **4** | Subir el volumen de Android. |
| **5** | Canción anterior. |
| **6** | Pausar/reanudar la reproducción. |
| **7** | Canción siguiente. |
| **9** | Girar la pantalla de Android virtual. Pulsa otra vez para volver a la orientación de la app. |
| **F12** | Abrir Android virtual en una ventana grande que toma el teclado, el ratón y el mando. Pulsa otra vez, o mantén pulsados los dos sticks 4 segundos, para salir. |
| **F5** | Activar o silenciar el micrófono virtual con Android visible. Silenciarlo con el teléfono del juego guardado. |
| Control habitual de volver/guardar el teléfono | Cerrar el teléfono manteniendo el proveedor Android activo. |

Los controles multimedia funcionan incluso con el teléfono del juego guardado. El mod solo intercepta los atajos de teclado cuando la acción correspondiente está disponible. El menú de pausa conserva sus controles normales.

### Cambiar los atajos

**Dónde están:** Settings → PengVIn → Mods → FruitBridge.

[![FruitBridge en el menú Mods de PengVIn](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/mods-menu.jpg)](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/mods-menu.jpg)

| **Puedes cambiar los 10 atajos** | **Ajustes: brillo, cámaras, giro del móvil y llamadas en segundo plano** |
|---|---|
| [![Lista de atajos de FruitBridge](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/hotkeys.jpg)](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/hotkeys.jpg) | [![Ajustes de FruitBridge](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/mod-settings.jpg)](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/mod-settings.jpg) |

1. Abre el menú de pausa del juego y entra en **Settings → PengVIn → Mods → FruitBridge**.
2. Selecciona la acción que quieres modificar, como **Android play / pause**, **Virtual Android microphone**, **Toggle Android touch cursor** o **Return to FruitBridge mode menu**.
3. Pulsa la combinación de teclas o botones del mando que quieras asignar cuando aparezca el aviso. **Esc** cancela la asignación. **Backspace** o **Delete** la elimina.
4. Vuelve al juego. El selector del teléfono muestra los controles predeterminados, así que utiliza tus propias asignaciones después de personalizarlos.

Las flechas, la cruceta de navegación normal y los gestos táctiles con el ratón mantienen sus controles habituales. Consulta [la guía completa de atajos](INSTALL.es.md#configurar-los-atajos-de-fruitbridge).

### Ajustar el brillo de la pantalla

Abre **Settings → PengVIn → Mods → FruitBridge → Android screen brightness (%)** dentro del juego. El valor predeterminado es **75 %**, ajustable de **35 % a 100 %** en pasos de 5 %. Se guarda y afecta a la imagen de ambos modos Android.

## Capturas dentro de PengVIn

<a href="https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/mode-selector.jpg"><img src="https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/mode-selector.jpg" alt="Selector de modos de FruitBridge" width="360"></a>

Selector de modos de FruitBridge.

| FruitBridge en el menú del teléfono | Móvil conectado por USB |
|---|---|
| [![FruitBridge en el menú del teléfono](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/phone-menu.jpg)](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/phone-menu.jpg) | [![Móvil conectado por USB](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/physical-phone.jpg)](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/physical-phone.jpg) |

<details>
<summary>Ver las otras seis capturas</summary>

| Pantalla de inicio de Android virtual | Aplicaciones de Android virtual |
|---|---|
| [![Pantalla de inicio de Android virtual](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/virtual-home.jpg)](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/virtual-home.jpg) | [![Aplicaciones de Android virtual](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/virtual-apps.jpg)](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/virtual-apps.jpg) |

| Esperando un móvil USB | Arranque de Android virtual |
|---|---|
| [![Esperando un móvil USB](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/physical-waiting.jpg)](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/physical-waiting.jpg) | [![Arranque de Android virtual](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/virtual-loading.jpg)](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/virtual-loading.jpg) |

| Selección de micrófono | Versión de Android en Ajustes |
|---|---|
| [![Selección de micrófono](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/microphone.jpg)](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/microphone.jpg) | [![Versión de Android en Ajustes](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/virtual-version.jpg)](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/virtual-version.jpg) |

</details>

## Compatibilidad y límites

**¿El juego da tirones o baja el rendimiento?** Seguramente se está quedando sin memoria de vídeo. Cierra el navegador y otras aplicaciones que usen la gráfica. [Más pasos](INSTALL.es.md#el-juego-da-tirones-o-baja-el-rendimiento).

**¿Solo ves una barra al escribir en Android virtual?** Desactiva la barra de herramientas del teclado físico en Gboard. [Pasos para mostrar el teclado táctil](INSTALL.es.md#gboard-solo-muestra-una-barra-al-tocar-un-campo-de-texto).

**Juegos Android:** Jugué a Minecraft en la ventana grande (**F12**) con el mando, y a Subway Surfers en la 0.1.4. El soporte para juegos sigue en desarrollo y la compatibilidad con el emulador varía según el título. En el modo físico, los juegos se ejecutan en tu propio móvil.

Probé la configuración de referencia en Nobara con PengVIn bd66bedcb0c3-fe183255, VISE 0.9.1, Ryzen 7 7700 y Radeon RX 9070 XT. Ambos modos funcionaron en esa configuración. Durante las pruebas de 0.1.4 confirmé ambos modos, el toque, el audio USB, los atajos configurables, el brillo y la navegación del menú de pausa. El objetivo de vídeo Android es 30 FPS. La autenticación completa de Google aún no se ha comprobado. [Resultados](PENGVIN-ACCEPTANCE.md)

Las llamadas siguen en desarrollo y todavía hay problemas de compatibilidad que corregir. Las llamadas en la aplicación de Fluxer se oyen con baja calidad porque su biblioteca WebRTC limita el audio a 8 kHz en todos los emuladores de Android. Fluxer web en Chrome graba a 48 kHz. En Fluxer web confirmé que **Voice & video → Voice processing → Direct input** evita el corte del micrófono. La llamada continúa al guardar el teléfono del juego. Salir de la aplicación de la llamada dentro de Android puede cortar el micrófono si no está activada la opción experimental de llamadas en segundo plano. [Ayuda de Fluxer](https://fluxer.com/help/noise-suppression). En los emuladores probados falló el inicio de sesión de la aplicación de Spotify. El [reproductor web](https://open.spotify.com/) funcionó en Chrome dentro de Android.

Para pedir ayuda, incluye las versiones, el paso exacto y unas líneas de registro sin datos personales. La guía explica cómo encontrarlas y desinstalar conservando tus datos. [Privacidad](PRIVACY.md) · [Créditos](CREDITS.md) · [Avisos de terceros](THIRD_PARTY_NOTICES.md) · [Condiciones de Android virtual](VIRTUAL_ANDROID.md)

## Contacto

- Fluxer: `Ftaj#4162`
- Discord: `ftaj_`

El código propio de FruitBridge se publica bajo GPL-3.0-or-later. Consulta [LICENSE](LICENSE) y [avisos de terceros](THIRD_PARTY_NOTICES.md).
