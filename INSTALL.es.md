# Instalar FruitBridge en Linux

[English](INSTALL.md) · [Descripción del proyecto](https://github.com/f-taj/FruitBridge/blob/main/README.es.md)

FruitBridge muestra Android en el **teléfono 3D del juego dentro de PengVIn**. Esta guía configura **Android virtual con Google Play**. Para comprobar la imagen y el toque no necesitas un teléfono físico, acceso root a Android ni una cuenta de Google.


## Empieza aquí

**Instalar FruitBridge 0.1.7.** Usa el paquete completo `FruitBridge-PengVIn-0.1.7-review.tar.gz` con su `SHA256SUMS`, o instala ambos mods desde Browse cuando estén disponibles.

El paquete independiente instala FruitBridge en un PC que nunca ha tenido el mod. Elige tu caso:

| Mi situación | Qué hago |
|---|---|
| Primera instalación, tengo el instalador | Sigue los pasos 1 a 8. En el paso 5 elige **Paquete independiente**. |
| Instalé FruitBridge desde **Mods → Browse** | Cuando el catálogo ofrezca FruitBridge, usa **Desde Browse** en el paso 5. El catálogo instala el mod; tú preparas Android una vez. |
| Ya tengo un perfil Android compatible | Conserva el perfil y reutilízalo en el paso 8. |

**Actualizar desde Browse:** actualiza FruitBridge y FruitBridge Supervisor juntos. Conserva tu perfil Android y las herramientas ya preparadas. Si falta la configuración, sigue los pasos de esta guía.

**Solo la primera vez:** compruebas que el PC puede ejecutar Android, preparas las herramientas y eliges la imagen. **Cada vez que juegues:** abre PengVIn normalmente desde su launcher y deja activados FruitBridge, FruitBridge Supervisor y VISE.

**¿Solo quieres conectar tu móvil por USB?** Consulta [Physical Android](#physical-android-usar-tu-propio-móvil). Puedes omitir los requisitos de KVM y Python 3.14, los pasos 4, 6 y 7, y el comando de Android virtual del paso 8; sigue el procedimiento USB de esa sección. Necesitas Python 3.11 o superior, FFmpeg, las herramientas de audio y PengVIn.

## 1. Abre una terminal y comprueba tu PC

En el escritorio KDE probado, abre el menú de aplicaciones y busca **Konsole**. En otro escritorio, busca **Terminal**. Es una ventana en la que puedes pegar comandos. Pega cada bloque con **Ctrl+Mayús+V** y pulsa **Enter**. Espera a que vuelva a aparecer la línea para escribir antes de pegar el siguiente bloque. Empieza con este comando para usar Bash, el intérprete de esta guía. Normalmente aparecerá una nueva línea para escribir. Si falta Bash, instálalo desde tu distribución antes de continuar.

```bash
bash
```

Desde cualquier carpeta, ejecuta este bloque. Muestra tu distribución, la arquitectura del procesador y si tu usuario puede usar KVM, la función de Linux que permite acelerar Android mediante virtualización por hardware.

```bash
. /etc/os-release
printf '%s\n' "$PRETTY_NAME"
uname -m
if [[ -r /dev/kvm && -w /dev/kvm ]]; then echo "KVM OK"; else echo "Check KVM access"; fi
```

El equipo probado mostró **Nobara 44**, **x86_64** y **KVM OK**. Tenía un Ryzen 7 7700, una RX 9070 XT y 32 GiB de RAM. Son las especificaciones del equipo de prueba. Android usa dos CPU virtuales, 3072 MiB de RAM y un disco de datos que crece con el uso, configurado para 32 GiB. Deja espacio en tu carpeta personal para el ZIP original (1,92 GB), una copia temporal, la imagen extraída y tus aplicaciones. Puedes consultar el espacio libre en las propiedades del disco del gestor de archivos.

Si aparece otra arquitectura, detente: el candidato es para x86_64. Si KVM no está disponible, comprueba que la virtualización esté activada y consulta cómo concede tu distribución acceso a KVM a un usuario normal. FruitBridge se ejecuta sin privilegios de administrador.

## 2. Localiza PengVIn y comprueba la versión

PengVIn ejecuta el juego y VISE carga FruitBridge. Primero abre **PengVIn** desde el menú de aplicaciones y comprueba que tu propia instalación del juego llega a una escena jugable y tiene sonido. Si te falta PengVIn, sigue la sección **Install** del README del proyecto. Las instrucciones de la versión probada obtienen el código firmado mediante Radicle y compilan PengVIn en tu PC. La instalación actual puede elegir una versión más reciente. No se ha verificado una descarga pública de un solo clic para esta compilación histórica concreta. Si no la consigues, consulta al responsable antes de continuar. Repositorio Radicle de PengVIn: `rad:z2K8fticzSEZb5PF9YDFk2GHY3V3b`.

En la página **Mods** de PengVIn, comprueba que **VISE** está instalado y activado. El equipo de referencia original tenía **ViceHook 0.15.0** activado; en la comprobación del 22 de diciembre se usó **ViceHook 0.28.1**. En el gestor de archivos, **Carpeta personal** es tu directorio de usuario. En KDE, pulsa **Ctrl+H** para ver carpetas ocultas y abre `.local → share → PengVIn`. El programa activo está en `current` y los mods están en `mods`. Si usas una ubicación XDG personalizada, el siguiente bloque la localiza.

```bash
game="${XDG_DATA_HOME:-$HOME/.local/share}/PengVIn"
printf 'PengVIn: %s\n' "$game"
readlink -f "$game/current"
grep '^version' "$game/mods/vise/mod.toml"
```

La salida muestra la compilación activa de PengVIn seguida de la versión de VISE instalada. FruitBridge 0.1.7 se usó dentro del juego en `versions/2aba0df3a036-bbd0d97f` con VISE 0.9.5. Se ha confirmado el funcionamiento de los binarios publicados de FruitBridge 0.1.4 en `versions/2aba0df3a036-90b0d47d` con VISE 0.9.5, tras reinstalar ambos mods y reutilizar un perfil Android preparado. La referencia original es `versions/bd66bedcb0c3-fe183255` con VISE 0.9.1. ViceHook es opcional. Otras compilaciones requieren pruebas independientes. Si falta un archivo `mod.toml`, ese mod no está en la carpeta esperada.

**Versión de VISE:** el instalador usa la versión de VISE que PengVIn tenga instalada. Mantén VISE actualizado desde la página **Mods** de PengVIn. El instalador de 0.1.4 solo admite VISE 0.8.0, 0.9.0 y 0.9.1 y se detiene con `Unreviewed VISE version` en las demás; si ves ese mensaje, usa un paquete posterior de FruitBridge. Cierra **el juego y el lanzador de PengVIn** antes de instalar.

## 3. Comprueba las herramientas de Linux

**Nobara / Fedora.** Ejecuta el siguiente bloque en la misma terminal. El instalador usa Python 3.11 o posterior; las descargas preparadas para Android requieren específicamente **CPython 3.14**. FFmpeg procesa vídeo en el modo físico y el instalador comprueba su presencia incluso en el modo solo virtual. PipeWire y las herramientas compatibles con PulseAudio conectan el sonido y el micrófono con la sesión de audio del escritorio.

```bash
python3 --version
python3.14 --version
for tool in ffmpeg pactl pacat parec pw-cli; do command -v "$tool" || echo "Missing: $tool"; done
pactl info
```

Deben aparecer las dos versiones de Python, cinco rutas de programas y datos del servidor de audio. Si `pactl info` no conecta, inicia sesión en tu escritorio habitual y comprueba que allí funciona el sonido. Si falta algún programa, usa el gestor gráfico de software de tu distribución o ejecuta el siguiente comando DNF **solo en Nobara/Fedora**. Pide los programas por su nombre de archivo. Lee los cambios que propone. Puede pedirte la contraseña de Linux; no se verá mientras la escribes. Si los repositorios no ofrecen Python 3.14 o proponen eliminar tus paquetes multimedia, cancela y pide ayuda. Después de instalar, repite las comprobaciones.

```bash
sudo dnf install /usr/bin/python3.14 /usr/bin/ffmpeg /usr/bin/pactl /usr/bin/pacat /usr/bin/parec /usr/bin/pw-cli
```

**Cámaras dentro del juego.** Las cámaras de Android virtual necesitan además un codificador H.264 en FFmpeg. Este comando debe mostrar `libx264` o `libopenh264`:

```bash
ffmpeg -hide_banner -encoders 2>/dev/null | grep -oE 'libx264 |libopenh264 '
```

Si no muestra nada, instala una versión de FFmpeg que incluya uno de los dos. El resto de FruitBridge no lo necesita.

**Otras distribuciones.** Solo se probó el recorrido completo en Nobara. Busca esos mismos ejecutables y el soporte `venv` de Python en el gestor de software de tu distribución. Los nombres de los paquetes, permisos de KVM y ajustes de audio varían. Ejecuta las comprobaciones de lectura anteriores; continúa cuando funcionen y tu compilación de PengVIn ejecute el juego. En Fedora también influye la versión y qué repositorios estén habilitados.

## 4. Obtén las herramientas Android y tu imagen con Google Play

Son dos descargas distintas. **Las herramientas del SDK de Android** son programas que se ejecutan en el PC. **La imagen del sistema** es el ZIP que contiene el sistema operativo del teléfono.

1. Si ya tienes Android Studio, abre **Tools → SDK Manager**. Si te falta, sigue las instrucciones de Google para instalar Android Studio en Linux. En SDK Manager, anota la ruta **Android SDK Location**. En **SDK Tools**, comprueba **Android Emulator** y **Android SDK Platform-Tools** (incluye ADB). Revisa los términos y aplica tú la instalación. Se probó el emulador **37.3.10**; aquí no se ha validado una versión posterior. [Android Studio](https://developer.android.com/studio) · [SDK Manager](https://developer.android.com/studio/intro/update)
2. Lee los términos antes de descargar la imagen. Google publica esta imagen para uso con el SDK. Aportar una copia propia no acredita permiso para cualquier uso dentro de un juego. Si los términos no cubren tu uso, detente aquí. [Términos del SDK de Google](https://developer.android.com/studio/terms)
3. **Consigue la imagen.** Necesitas exactamente un archivo, publicado por Google: **[x86_64-36_r07.zip](https://dl.google.com/android/repository/sys-img/google_apis_playstore/x86_64-36_r07.zip)** (1,92 GB, Android 16 / API 36 / Google Play / x86_64 / revisión 7). Pulsa el enlace o ejecuta `python3 install.py get-image` en el paso 6: muestra las condiciones, abre la descarga de Google en tu navegador y comprueba el archivo. Guárdalo en Descargas y **déjalo comprimido**. FruitBridge no incluye, aloja ni descarga la imagen por su cuenta. No sirven un AVD ya extraído por Android Studio, una imagen Google APIs sin Play, una imagen de fábrica Pixel ni un ZIP que hayas creado tú. [Catálogo de imágenes de Google](https://dl.google.com/android/repository/sys-img/google_apis_playstore/sys-img2-3.xml)

## 5. Verifica y abre el paquete de FruitBridge

### Desde Browse

Cuando FruitBridge esté disponible en el catálogo, abre **Mods → Browse**, instala **FruitBridge** con sus dependencias VISE y FruitBridge Supervisor y cierra el launcher. Comprueba que están los tres en Mods.

Abre una terminal y ejecuta este bloque. Si termina sin errores, continúa en el paso 6. Los párrafos que siguen sobre el archivo comprimido son solo para el paquete independiente.

```bash
cd "${XDG_DATA_HOME:-$HOME/.local/share}/PengVIn/mods/fruitbridge-supervisor/setup" && python3 install.py verify
```

### Paquete independiente

En el gestor de archivos, coloca **FruitBridge-PengVIn-0.1.7-review.tar.gz** y su **SHA256SUMS** correspondiente en una carpeta vacía. Este es el archivo del mod; este **sí** se extrae. Haz clic derecho en un espacio vacío de esa carpeta y elige la opción para abrir allí una terminal. En Dolphin de KDE también puedes pulsar **F4** para abrir el panel de terminal en la carpeta actual. Usa Bash como en el paso 1.

Ejecuta esto en la carpeta que contiene **ambos archivos**. Comprueba que el archivo coincide con la suma de verificación del responsable.

```bash
sha256sum --ignore-missing -c SHA256SUMS
```

Continúa solo si junto al nombre del paquete instalable aparece **OK** o su equivalente local. Si falta un archivo, comprueba la carpeta y los nombres. Si falla la verificación, pide al responsable ambos archivos intactos y correspondientes entre sí. No instales esa copia.

Usa la opción de extraer del gestor de archivos sobre el **.tar.gz de FruitBridge**. Entra en la carpeta extraída que contiene **install.py**, **mod**, **supervisor** y **runtime** juntos. Abre una terminal **en esa carpeta** como antes. Déjala abierta hasta el paso 8. Ejecuta lo siguiente para verificar los archivos extraídos. Si todo va bien, vuelve a la línea de comandos sin imprimir nada. Si Python no encuentra install.py, abre la carpeta correcta; si indica que una suma no coincide, vuelve a extraer el archivo verificado en otra carpeta vacía.

```bash
python3 install.py verify
```

## 6. Prepara el programa auxiliar de Android

Un entorno virtual de Python es una carpeta privada para herramientas del mod. No reemplaza el Python de Linux. En la **terminal de la carpeta de install.py**, ejecuta lo siguiente. Normalmente no imprime nada. Si Python indica que falta venv o pip, instala el soporte venv/pip de Python 3.14 con tu distribución y repite.

```bash
python3.14 -m venv "$HOME/.local/share/fruitbridge-tools-venv"
```

Ahora, en la misma terminal, solicita los cuatro paquetes auxiliares. Lee la fuente y el enlace de licencia de cada uno. Escribe **ACCEPT** y pulsa Enter por cada archivo que decidas descargar. Debe aparecer **Verified:** o **Already verified:**. Pulsar solo Enter omite el archivo. Para esta configuración hacen falta los cuatro. Si falla una descarga, comprueba la conexión y repite; detente si sigue fallando una suma de verificación.

```bash
python3 install.py fetch-virtual-wheels
```

Instala esos archivos verificados en el entorno auxiliar. Este comando busca únicamente en la caché local. Espera ver `Successfully installed` o `Requirement already satisfied`. Si dice que no hay una distribución compatible, comprueba que usaste Python 3.14 en x86_64 y aceptaste las cuatro descargas.

```bash
"$HOME/.local/share/fruitbridge-tools-venv/bin/python" -m pip install --no-index   --find-links "${XDG_DATA_HOME:-$HOME/.local/share}/fruitbridge-pengvin/downloads/cp314-linux-x86_64"   grpcio==1.86.1 grpcio-tools==1.86.1 protobuf==7.37.1 typing-extensions==4.16.0
```

Si aún no has descargado la imagen de Android, este comando abre la descarga oficial de Google y comprueba el archivo:

```bash
python3 install.py get-image
```

## 7. Selecciona tu ZIP de Android

Si ya tienes el perfil android36-play-r7 preparado, consérvalo y pasa al paso 8.

En la misma terminal, ejecuta el siguiente bloque. Cuando aparezca **Android SDK Location:** pega la ruta completa de la carpeta que viste en SDK Manager (empieza por `/`, sin comillas) y pulsa Enter. El bloque guarda la ubicación solo en esta terminal y comprueba el emulador, ADB y el esquema que usa el control de Android. Deben aparecer la versión del emulador, la de Android Debug Bridge y **Schema OK**. Si falta algún elemento, vuelve a SDK Manager, revisa las herramientas y vuelve a introducir la carpeta del SDK. El ZIP no es la ubicación del SDK.

```bash
read -r -p "Android SDK Location: " fb_sdk
```

Ahora comprueba los tres archivos usando esa carpeta.

```bash
"$fb_sdk/emulator/emulator" -version
"$fb_sdk/platform-tools/adb" version
if [[ -r "$fb_sdk/emulator/lib/emulator_controller.proto" ]]; then echo "Schema OK"; else echo "Missing schema"; fi
```

Inicia ahora la importación en esa misma terminal. Usa automáticamente **x86_64-36_r07.zip** de tu carpeta Descargas; si está en otro sitio, se abre una ventana para elegirlo. El instalador lee el archivo localmente y comprueba tamaño (1.924.689.206 bytes), SHA256, versión de Android, arquitectura, etiqueta de Play, revisión y particiones. Después prepara un almacenamiento nuevo. Espera hasta ver **Profile prepared**.

```bash
python3 install.py import-rom --android-sdk "$fb_sdk" --python "$HOME/.local/share/fruitbridge-tools-venv/bin/python"
```

**Solo si no se abre el selector:** en la misma terminal usa este bloque como alternativa. Cuando lo pida, pega la ruta completa del ZIP, incluido el nombre del archivo, sin comillas. En Dolphin puedes seleccionar el ZIP y usar la opción de copiar su ubicación. Debe aparecer el mismo mensaje **Profile prepared**. Si abriste otra terminal, repite primero la comprobación de la ubicación del SDK. Si se rechaza la imagen, compárala con el paso 4. Si ya existe el perfil, reutilízalo en el paso 8 para conservar sus datos.

```bash
read -r -p "ZIP: " fb_rom
```

A continuación, ejecuta el instalador con la ruta indicada.

```bash
python3 install.py import-rom --rom "$fb_rom" --android-sdk "$fb_sdk" --python "$HOME/.local/share/fruitbridge-tools-venv/bin/python"
```

## 8. Instala FruitBridge y pruébalo en el juego

Con el juego y el lanzador cerrados, ejecuta este comando desde la carpeta de configuración que abriste en el paso 5. El paquete independiente instala los dos mods y las herramientas. Si ya los instalaste desde Browse, solo se configuran las herramientas y el perfil Android. Para ambos modos, omite `--skip-physical` y sigue la sección Physical Android.

```bash
python3 install.py install --skip-physical --virtual-lab "${XDG_DATA_HOME:-$HOME/.local/share}/fruitbridge-pengvin/virtual/android36-play-r7"
```

Debe aparecer **Setup complete. Enable FruitBridge, FruitBridge Supervisor and VISE. Launch PengVIn normally.** Si indica que ya hay una instalación, detente y lee la sección de restauración. Si falta una herramienta o VISE no está instalado, corrige lo que indique el mensaje y vuelve a intentar.

1. Abre el launcher de PengVIn y activa **FruitBridge**, **FruitBridge Supervisor** y **VISE** en Mods.
2. Inicia el juego desde el launcher habitual. El supervisor usa la API de PengVIn con permiso de red para Android.
3. Carga una escena jugable y abre el teléfono del personaje con tu control habitual del juego. Abre **FruitBridge**, marca **Virtual Android** con las flechas o la cruceta y confirma con **Enter** o el botón frontal inferior del mando. En el primer arranque pueden aparecer **Starting Virtual Android** y **Waiting for first frame**.
4. Cuando aparezca Android en la pantalla 3D, pulsa **8 en la fila superior del teclado** para activar el cursor táctil. Mueve el ratón y haz clic izquierdo en un icono de Android. Si se abre la aplicación, funcionan tanto la imagen como el toque. Pulsa **8** otra vez para soltar el cursor; **Tab** o **arriba en la cruceta** vuelve al selector de FruitBridge. Puedes terminar la prueba sin iniciar sesión en Google.

## Physical Android: usar tu propio móvil

Este modo muestra en el teléfono del juego la pantalla **en directo de tu Android conectado por USB**. Al tocar una aplicación en el teléfono del juego, esa aplicación se abre en tu móvil real. Las cuentas, aplicaciones, archivos y cambios siguen en ese dispositivo. Tenlo presente si compartes la pantalla. Para usar solo este modo no necesitas una ROM, Google Play en el PC, KVM ni un emulador.

1. **Instala el transporte USB.** En una instalación nueva, cierra PengVIn y abre la terminal en la carpeta de `install.py` del paso 5. Para instalar **solo el modo físico**, ejecuta `python3 install.py install`. Para instalar **ambos modos**, prepara primero el perfil virtual y usa el comando del paso 8 quitando `--skip-physical`. Cuando el instalador te ofrezca scrcpy 5.1, revisa la fuente y escribe `DOWNLOAD` si aceptas. El instalador verifica el archivo e instala las herramientas para tu usuario. Si ya instalaste solo el modo virtual, sigue las instrucciones de desinstalación de esta guía antes de reinstalar ambos modos; conserva tu perfil Android.
2. **Autoriza tu móvil.** Activa las opciones de desarrollador en los ajustes de Android (en muchos modelos, pulsa siete veces **Número de compilación**). Dentro de esas opciones activa **Depuración USB**. Conecta el móvil desbloqueado con un cable que admita datos y acepta **Permitir depuración USB** si reconoces tu PC.
3. **Selecciona el dispositivo.** En una terminal Bash, ejecuta el bloque de abajo. El primer comando enumera los dispositivos mediante un servidor ADB local compatible existente o uno temporal de FruitBridge. Pulsa Enter cuando el móvil esté conectado y autorizado. Puedes dejar el móvil conectado antes de abrir FruitBridge. Busca la fila de tu móvil con estado `device` y un campo `usb:`. Cuando se te pida, pega solo el identificador de la primera columna de esa fila y pulsa Enter. El resto guarda la selección en un archivo privado de tu usuario. Si ves `unauthorized`, cancela con Ctrl+C, desbloquea el móvil y acepta el aviso. Si no hay fila USB, comprueba el cable y el puerto antes de repetir.

```bash
python3 "${XDG_DATA_HOME:-$HOME/.local/share}/fruitbridge-pengvin/runtime/poc/pengvin/private_adb.py"
read -rp 'USB serial: ' serial
cfg="${XDG_CONFIG_HOME:-$HOME/.config}/fruitbridge"
(umask 077 && mkdir -p "$cfg" && printf '%s\n' "$serial" > "$cfg/usb-serial")
```

**Audio USB:** a partir de Android 11, FruitBridge transmite el audio mediante la captura de salida de scrcpy. El PC reproduce el sonido y durante la captura se redirige la reproducción local del móvil. La música puede continuar con el teléfono guardado. Android puede restringir determinadas aplicaciones o llamadas. El móvil utiliza su propio micrófono.

4. **Abre tu móvil en el teléfono del juego.** Activa FruitBridge, FruitBridge Supervisor y VISE, inicia PengVIn normalmente y elige **teléfono del juego → FruitBridge → Physical Android**. Pulsa **8** en la fila superior, haz clic en Ajustes y comprueba que también se abre en el móvil. Pulsa **8** otra vez para soltar el cursor.

## Opcional: acceder a Android mediante ADB

Android virtual inicia un servidor ADB propio en un puerto privado de la interfaz local. Android físico comprueba si ya existe un servidor ADB local compatible y lo reutiliza, incluso si el móvil estaba conectado de antes. Si no existe, inicia uno propio para USB. El comando de detección USB sigue las mismas reglas. FruitBridge solo cierra los servidores que crea.

Para realizar comprobaciones avanzadas mientras FruitBridge está abierto, entra en Android desde el teléfono del juego, abre una terminal de Linux y ejecuta:

```bash
ps -u "$(id -un)" -o pid,args | grep '[a]db -L tcp:.*nodaemon server'
```

Busca el proceso de FruitBridge cuya ruta contenga `fruitbridge-pengvin/runtime/build/pengvin`. En Android virtual contiene `virtual-lab`; en Android físico contiene `scrcpy-linux-x86_64-v5.1`. Copia el número que aparece después de `-L tcp:`. Ese número cambia entre sesiones. Si no aparece el servidor, abre primero el modo Android que quieres consultar. Si aparecen varios, identifica el que corresponda antes de continuar.

Para **Android virtual**, ejecuta este bloque en la misma terminal. Introduce el puerto cuando se te pida. Debe aparecer `emulator-5584` como dispositivo. El último comando comprueba si Android ha terminado de arrancar y debe mostrar `1`.

```bash
read -rp 'Puerto ADB de FruitBridge: ' fb_adb_port
fb_adb="${XDG_DATA_HOME:-$HOME/.local/share}/fruitbridge-pengvin/runtime/build/pengvin/virtual-lab/sdk/platform-tools/adb"
"$fb_adb" -H 127.0.0.1 -P "$fb_adb_port" devices -l
"$fb_adb" -H 127.0.0.1 -P "$fb_adb_port" -s emulator-5584 shell getprop sys.boot_completed
```

Para **Android físico**, usa el ejecutable ADB de scrcpy. Si el registro del supervisor indica que reutiliza un servidor compatible, utiliza el puerto de ese servidor (normalmente 5037); puede no aparecer en el listado de procesos privados.

```bash
read -rp 'Puerto ADB de FruitBridge: ' fb_adb_port
fb_adb="${XDG_DATA_HOME:-$HOME/.local/share}/fruitbridge-pengvin/runtime/build/pengvin/scrcpy-linux-x86_64-v5.1/adb"
"$fb_adb" -H 127.0.0.1 -P "$fb_adb_port" devices -l
```

Para cualquier otro comando ADB, selecciona el identificador de tu propio teléfono autorizado. Si un servidor ADB incompatible está usando el USB, cierra esa aplicación o libera su conexión antes de volver a conectar el móvil. Ejecuta estos comandos solo mientras esté activo el servidor correspondiente de FruitBridge. FruitBridge cierra su servidor al terminar el modo Android. Evita ejecutar `adb kill-server` contra el servidor ADB del sistema o exponer el puerto a la red.

## Si algo sale mal

### El juego da tirones o baja el rendimiento

La causa más común que encontré es que la tarjeta gráfica se queda sin memoria de vídeo. El juego puede llenarla casi por completo, y otros programas también la usan. Prueba esto, en este orden:

1. **Cierra el navegador**, sobre todo si tienes muchas pestañas abiertas, y cualquier otra aplicación que use la gráfica, como chats, reproductores de vídeo o lanzadores.
2. Baja un punto **Texture detail** en los ajustes gráficos del juego.
3. Vuelve a Android físico, o cierra el juego y ábrelo sin entrar en Android virtual, para ver si Android influye.

**Qué gráfica usa Android:** con una tarjeta AMD y un procesador AMD con gráfica integrada, como la mayoría de los Ryzen 7000 y posteriores de escritorio, Android virtual usa la integrada y deja la memoria de la tarjeta para el juego. En los demás casos comparte la tarjeta del juego, ocupa unos 150 a 250 MB de su memoria y muestra un aviso mientras arranca. Si tu procesador tiene gráfica integrada y aun así ves el aviso, comprueba que esté activada en la BIOS.

### El supervisor muestra "Network is unreachable"

En PengVIn, abre **Mods** y comprueba que FruitBridge, FruitBridge Supervisor y VISE estén activos. Si el registro del supervisor sigue indicando que no tiene acceso a la red, usa **Choose folder** (o **Change folder**) para seleccionar explícitamente la carpeta de mods del paso 2 y vuelve a iniciar el juego. El comando equivalente, comprobado con una instalación estándar, es:

```bash
"${XDG_DATA_HOME:-$HOME/.local/share}/PengVIn/current/pengvin" run --set "title.mods=${XDG_DATA_HOME:-$HOME/.local/share}/PengVIn/mods"
```

Selecciona la carpeta existente para esa ejecución y conserva el aislamiento de red del juego. Una vez configurada, usa el lanzador gráfico normalmente.

### Gboard solo muestra una barra al tocar un campo de texto

Android virtual puede detectar un teclado físico. Si al tocar un campo aparece una barra pequeña en lugar de las teclas, cambia estos ajustes **dentro de Android virtual**:

1. Abre **Ajustes → Sistema → Teclado → Teclado en pantalla → Gboard → Teclado físico**. También puedes abrir los ajustes de Gboard desde el engranaje de su barra, si aparece.
2. Desactiva **Mostrar barra de herramientas del teclado físico** (*Show physical keyboard toolbar*). El nombre puede variar según la versión de Gboard.
3. Si siguen sin aparecer las teclas, vuelve a **Ajustes → Sistema → Teclado → Teclado físico** y activa **Mostrar teclado en pantalla**. Este segundo ajuste pertenece a Android.
4. Vuelve a una aplicación y toca de nuevo un campo de texto. Deberías ver el teclado táctil completo.


| Síntoma | Qué hacer |
|---|---|
| El instalador no encuentra PengVIn o VISE | Compara la carpeta y versiones del paso 2. Cierra todas las ventanas de PengVIn antes de instalar. |
| Android se queda esperando o la pantalla está vacía | Activa los tres mods, comprueba KVM y las herramientas del SDK, espera al primer arranque y comprueba que otro emulador no use los puertos 5584/5585 u 8566. Cierra únicamente una instancia que reconozcas. |
| Se ve Android pero los clics afectan al juego | Pon el juego en primer plano, espera a que llegue la imagen de Android y alterna el cursor con el **8** de la fila superior. |
| Se rechaza la imagen | Obtén el ZIP original de revisión 7. Cambiar el nombre, descomprimir o volver a comprimir otra imagen no la hace compatible. |
| El micrófono se corta en Fluxer | En Fluxer web abre **Voice & video → Voice processing → Direct input**. Confirmamos que mantiene la voz continua. Deja Chrome en primer plano dentro de Android; puedes guardar el teléfono del juego y seguir en la llamada. Cambiar a otra aplicación Android puede cortar la captura de Chrome. [Ayuda de Fluxer](https://fluxer.com/help/noise-suppression). |
| Las llamadas suenan mal en la aplicación nativa de Fluxer | Su ruta de audio de 8 kHz para emuladores puede reducir la calidad. Usa la configuración web comprobada. |
| Spotify rechaza el inicio de sesión en Android virtual | La app nativa no funcionó en los perfiles de emulador probados. Abre Chrome **dentro de Android** y usa el [reproductor web de Spotify](https://open.spotify.com/). Así funcionó en las pruebas de ftaj. |

### Configurar los atajos de FruitBridge

Dentro del juego, abre **Settings → PengVIn → Mods → FruitBridge** y selecciona la acción que quieras reasignar. Cuando aparezca el aviso, pulsa una combinación de teclas o botones del mando. Esc cancela la asignación. Backspace o Delete la elimina. Puedes reasignar el volumen, la música, el micrófono virtual, el cursor táctil, el giro de pantalla, la ventana grande y el regreso al selector. El teléfono muestra los controles predeterminados. Los atajos de teclado asignados al mod se interceptan mientras la acción Android correspondiente está disponible; en caso contrario siguen disponibles para el juego. Al abrir el menú de pausa, FruitBridge libera la navegación y suspende el vídeo hasta volver al juego. La navegación normal por los menús usa las flechas, la cruceta y la tecla de confirmación.

En Android virtual, **9** en la fila superior de números gira la pantalla y **F12** abre la ventana grande con tu teclado, ratón y mando. Pulsa **F12** otra vez, o mantén pulsados los dos sticks 4 segundos, para salir. El móvil 3D gira con las apps horizontales; **Turn the 3D phone for landscape apps**, en el mismo menú, lo apaga y usa una ventana flotante pequeña.

**Brillo de pantalla.** Dentro del juego, abre **Settings → PengVIn → Mods → FruitBridge** y cambia **Android screen brightness (%)**. El valor predeterminado es 75 %, ajustable de 35 a 100 % en pasos de 5 %. Se guarda y se aplica a la imagen de ambos modos Android.

**Registros y ayuda.** En el gestor de archivos, abre la carpeta de PengVIn del paso 2 y entra en `mods/.pengvin/logs`. Muestra las carpetas ocultas si hace falta. Abre `fruitbridge.log` y `vise.log` con un editor de texto. También puedes ejecutar lo siguiente desde cualquier terminal después de reproducir el problema. Muestra las últimas 30 líneas de cada registro. Si falta un archivo, revisa la carpeta de datos, que estén activados los mods y que hayas abierto el juego.

```bash
logdir="${XDG_DATA_HOME:-$HOME/.local/share}/PengVIn/mods/.pengvin/logs"
tail -n 30 "$logdir/fruitbridge.log" "$logdir/vise.log"
```

Indica versiones de FruitBridge, PengVIn y VISE, distribución, GPU y controlador, revisión de Android, número del paso y error exacto. Cuenta qué esperabas y qué ocurrió. Comparte solo las líneas relevantes tras ocultar rutas privadas, identificadores de dispositivos, nombres y tokens. Nunca adjuntes la ROM, archivos del juego, credenciales de Google ni el disco del invitado. El instalador no guarda credenciales de Google; Android puede conservar sesiones en sus propios datos. [Privacidad](PRIVACY.md)

**Copias y restauración.** Antes de reemplazar una instalación, cierra el juego y respalda los datos importantes. El invitado se encuentra en `fruitbridge-pengvin/virtual/android36-play-r7` dentro de tu carpeta de datos de usuario. Guarda esa copia en privado. Si hay una instalación previa ajena al instalador, debes decidir expresamente si repetir el comando del paso 8 añadiendo `--replace-existing`; el instalador guarda copias en `fruitbridge-pengvin/previous-…`. Si la instalación ya está gestionada por él, desinstala antes de poner otra versión. Para desinstalar, cierra PengVIn, abre una terminal en la carpeta extraída que contiene **install.py** y ejecuta lo siguiente. Debe aparecer **Uninstalled.** Restaura las entradas anteriores cuando existen y conserva los datos del invitado. Si falla, guarda las copias y comunica el error antes de cambiar archivos.

```bash
python3 install.py uninstall
```

**Descargas y compatibilidad.** Obtén el instalador, las fuentes y las sumas de verificación desde [GitHub Releases](https://github.com/f-taj/FruitBridge/releases). El paso 2 identifica las compilaciones de PengVIn que se probaron. Otras compilaciones requieren pruebas independientes. Otras distribuciones de Linux también requieren pruebas independientes.
