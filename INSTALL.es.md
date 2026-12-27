# Instalar FruitBridge en Linux

[English](INSTALL.md) · [Qué hace FruitBridge](https://github.com/f-taj/FruitBridge/blob/main/README.es.md)

FruitBridge 0.3.1 pone Android en el teléfono 3D de PengVIn. Puedes preparar el **Android virtual**, que corre en tu PC, **tu propio teléfono por USB o Wi-Fi**, o los dos.

- [1. Revisa tu PC](#1-revisa-tu-pc)
- [2. Instala el mod](#2-instala-el-mod)
- [3. Prepara el Android virtual](#3-prepara-el-android-virtual)
- [4. Prepara tu propio teléfono](#4-prepara-tu-propio-teléfono)
- [5. Pruébalo en el juego](#5-pruébalo-en-el-juego)
- [Actualizar desde la 0.1](#actualizar-desde-la-01) · [Quitarlo](#quitarlo) · [Si algo sale mal](#si-algo-sale-mal)

## 1. Revisa tu PC

Necesitas Linux x86_64 y PengVIn con un juego que ya arranque y se pueda jugar. En la página **Mods** de PengVIn, **VISE** debe estar instalado y activado.

Abre una terminal y pega esto:

```bash
uname -m
[ -r /dev/kvm ] && [ -w /dev/kvm ] && echo "KVM OK" || echo "Falta KVM"
for tool in ffmpeg pactl parec pacat curl unzip; do command -v $tool >/dev/null || echo "Falta: $tool"; done
command -v wl-copy >/dev/null || command -v xclip >/dev/null || echo "Falta: wl-clipboard (o xclip en X11)"
```

Debe salir `x86_64` y `KVM OK`, y que no falte nada.

- **Falta KVM:** activa la virtualización en la BIOS (AMD la llama SVM, Intel VT-x). Si ya está activada, la guía de tu distribución explica cómo dar acceso a tu usuario a `/dev/kvm`. Solo lo necesita el Android virtual.
- **Falta una herramienta:** instálala con el gestor de software de tu distribución. En Fedora y Nobara:

  ```bash
  sudo dnf install /usr/bin/ffmpeg /usr/bin/pactl /usr/bin/parec /usr/bin/pacat unzip wl-clipboard
  ```

El Android virtual también necesita unos 16 GB de espacio libre y 3 GB de memoria libre.

Solo lo probé en Nobara. Otras distribuciones deberían funcionar si pasan la revisión de arriba, pero no las he probado.

## 2. Instala el mod

Primero cierra el juego y PengVIn. Después elige un camino.

**Desde PengVIn:** abre **Mods → Browse**, instala **FruitBridge** y actívalo. Comprueba que diga versión 0.3.1. Si todavía sale una anterior, usa la descarga de abajo.

**Desde la descarga:** baja `FruitBridge-PengVIn-0.3.1.tar.gz` y `SHA256SUMS` de la [página de versiones](https://github.com/f-taj/FruitBridge/releases/latest) a la misma carpeta. Abre una terminal en esa carpeta y escribe:

```bash
sha256sum -c SHA256SUMS
tar -xzf FruitBridge-PengVIn-0.3.1.tar.gz
./FruitBridge-PengVIn-0.3.1/install.sh
```

La primera línea debe responder `OK` (o `La suma coincide`). Después activa **FruitBridge** y **VISE** en la página **Mods** de PengVIn.

## 3. Prepara el Android virtual

Se hace una sola vez. En una terminal:

```bash
"${XDG_DATA_HOME:-$HOME/.local/share}/PengVIn/mods/fruitbridge/setup-android.sh"
```

Te pide leer y aceptar los [términos de Google](https://developer.android.com/studio/terms). Hay que responder `yes`. Después descarga el emulador de Google, sus herramientas y Android 16 con Google Play (2,3 GB), comprueba que sean los archivos de Google y los extrae. Si la descarga se corta, ejecuta otra vez lo mismo: sigue donde se quedó.

También pregunta antes de descargar [scrcpy](https://github.com/Genymobile/scrcpy) 5.1. Responde `yes`: con él, el sonido del Android virtual tiene menos retraso, y un teléfono por USB lo necesita.

Todo queda en `~/.local/share/fruitbridge`. No necesitas Android Studio ni Python.

Si ya tienes los tres archivos zip, indica su carpeta: `setup-android.sh ~/Descargas`. Se llaman `platform-tools_r37.0.3-linux.zip`, `emulator-linux_x64-16970787.zip` y `x86_64-36_r07.zip`.

## 4. Prepara tu propio teléfono

Sáltalo si solo quieres el Android virtual.

1. Si no hiciste el paso 3, consigue las herramientas de scrcpy:

   ```bash
   "${XDG_DATA_HOME:-$HOME/.local/share}/PengVIn/mods/fruitbridge/setup-usb.sh"
   ```

2. En el teléfono, abre **Ajustes → Información del teléfono** y toca siete veces **Número de compilación**. Después activa la **Depuración USB** en **Opciones de desarrollador**.
3. Conecta el teléfono con un cable USB, desbloquéalo y acepta **Permitir depuración USB**.

### Sin cable

Necesitas Android 11 o posterior, y el teléfono y el PC en la misma red. Usa la red de tu casa, no una pública.

1. Haz los pasos 1 y 2 de arriba, pero activa la **Depuración inalámbrica** en lugar de la depuración USB, y permítela en tu red.
2. En el juego, saca el teléfono, abre **FruitBridge** y elige **Physical Android**. En **Waiting for your phone**, pulsa **Enter**.
3. En tu teléfono, toca las palabras **Depuración inalámbrica** y después **Vincular dispositivo con código de vinculación**. Deja esa ventana abierta.
4. Escribe sus seis números en el juego, con las teclas de números. Con mando, cruceta abajo cambia el número y A lo acepta. La imagen llega unos segundos después.

Solo se vincula una vez. Después, activa la **Depuración inalámbrica** y elige **Physical Android**. Android la apaga solo cuando reinicias el teléfono o cambias de red.

### Waydroid

[Waydroid](https://waydro.id) también sirve como tu propio teléfono. Probado con Waydroid 1.6.3 y su Android 13, sin root. Necesitas las herramientas del paso 1 y hacer esto una vez:

```bash
mkdir -p ~/.local/share/fruitbridge
echo "192.168.240.112:5555" >> ~/.local/share/fruitbridge/wireless
```

Esa es la dirección habitual de Waydroid. `waydroid status` muestra la tuya. Después abre Waydroid, elige **Physical Android** en el juego y, en la pantalla de Waydroid, marca **Always allow from this computer** y pulsa **Allow**. Sin esa marca vuelve a preguntar cada vez que se abre Waydroid.

Al principio parece una tableta. Esto le da forma de teléfono a partir del siguiente arranque:

```bash
waydroid prop set persist.waydroid.width 576
waydroid prop set persist.waydroid.height 1024
waydroid session stop
```

Si se oye bajo, sube el volumen con la tecla **4**. Para volver a usar un teléfono por Wi-Fi, cierra Waydroid.

### Conviene saber

FruitBridge usa el único teléfono conectado, y el cable va antes que el Wi-Fi. Si tienes dos por USB, desconecta el otro. Con Android 11 o posterior el sonido va al PC, y el teléfono queda en silencio mientras tanto.

Lo que tocas en el juego ocurre en tu teléfono real. Tenlo en cuenta cuando compartas tu pantalla.

## 5. Pruébalo en el juego

1. Inicia PengVIn como siempre y carga tu partida.
2. Saca el teléfono del personaje, abre **FruitBridge** y elige **Virtual Android** o **Physical Android**.
3. El primer arranque del Android virtual tarda cerca de un minuto y los siguientes unos 20 segundos.
4. Pulsa el **8** de encima de las letras. Mueve el ratón y haz clic en una app. Pulsa **8** otra vez para devolver el ratón al juego.
5. **Tab** o **cruceta arriba** vuelve al menú de FruitBridge, donde están todas las teclas.

No necesitas una cuenta de Google para comprobar que funciona.

**Videollamadas:** la cámara frontal muestra a tu personaje solo mientras el teléfono está abierto. La trasera comparte tu juego y sigue cuando guardas el teléfono. [Más sobre las cámaras](https://github.com/f-taj/FruitBridge/blob/main/README.es.md#cámaras-en-videollamadas).

**Cambiar las teclas:** menú de pausa → **PengVIn → Mods → FruitBridge**. Elige una acción y pulsa la tecla nueva, o un botón de tu mando. Las tarjetas muestran la que elegiste. Retroceso o Supr la dejan sin tecla.

**Notificaciones y llamadas:** con el teléfono guardado, salen como tarjetas. **RePág** (Page Up) abre la notificación o contesta la llamada, **AvPág** (Page Down) la rechaza. Para apagar las tarjetas, escribe la línea `Notifications=0` en `~/.local/share/fruitbridge/FruitBridge.ini` (crea el archivo si no existe).

## Actualizar desde la 0.1

Instala la 0.3.1 como en el paso 2 y después haz el paso 3. Tus archivos anteriores solo se leen:

- Con la descarga, `install.sh` guarda la 0.1 y FruitBridge Supervisor en `~/.local/share/fruitbridge/previous`. Para volver, cierra PengVIn y ejecuta `./install.sh undo` en la carpeta extraída.
- Con **Browse**, desactiva **FruitBridge Supervisor** y quítalo. La 0.3.1 no lo necesita, y solo no hace nada.
- `setup-android.sh` usa las herramientas de Android que ya tienes, sin descargarlas otra vez. Pregunta si quieres **copiar tu Android** con sus apps y cuentas. Di que sí para conservarlas. El anterior queda como está, así que la copia necesita tanto espacio libre como el que ocupa.
- Las teclas que cambiaste en la 0.1 siguen cambiadas.

Cuando la 0.3.1 te convenza, puedes borrar `~/.local/share/fruitbridge-pengvin` y `~/.local/share/fruitbridge/previous` para liberar espacio. La primera contiene tu Android anterior, con sus apps y cuentas: asegúrate antes de haberlo copiado.

## Quitarlo

Quita FruitBridge en la página **Mods** de PengVIn. El Android virtual, con sus apps y cuentas, queda en `~/.local/share/fruitbridge`. Borra también esa carpeta si ya no lo quieres. No se puede deshacer.

## Si algo sale mal

### El juego va a tirones o más lento

Casi siempre la tarjeta gráfica se quedó sin memoria. El juego puede llenarla casi por completo y otros programas también la usan. Prueba en este orden:

1. **Cierra el navegador** y otras apps que usen la tarjeta gráfica.
2. Baja un nivel el **detalle de texturas** en los ajustes gráficos del juego.
3. Inicia el juego otra vez sin abrir el Android virtual, para ver si Android influye.

Con una tarjeta AMD y un procesador AMD con gráficos integrados, como casi todos los Ryzen 7000 de escritorio y posteriores, el Android virtual usa los gráficos integrados y deja la memoria de la tarjeta al juego. Comprueba que estén activados en la BIOS. En los demás casos comparte la tarjeta del juego y usa entre 150 y 250 MB de su memoria.

### Solo sale una barra al tocar un campo de texto

El Android virtual detecta un teclado físico. Dentro de Android, abre **Settings → System → Keyboard → On-screen keyboard → Gboard → Physical keyboard** y apaga **Show physical keyboard toolbar**. Si las teclas siguen sin salir, activa **Show on-screen keyboard** en **Settings → System → Keyboard → Physical keyboard**.

### Otros problemas

| Qué ves | Qué hacer |
|---|---|
| FruitBridge no está en el teléfono del juego | Activa FruitBridge y VISE en la página Mods de PengVIn e inicia el juego otra vez |
| **Setup required** | Haz el paso 3 para el Android virtual, o el 4 para tu propio teléfono |
| Android no arranca | Revisa KVM como en el paso 1. Cierra otros emuladores de Android. El final de `~/.local/share/fruitbridge/home/emulator.log` suele decir la causa |
| Las cámaras no muestran nada | FFmpeg necesita `libx264` o un `libopenh264` que funcione. `setup-android.sh` avisa si faltan los dos. En Fedora, activa [RPM Fusion](https://rpmfusion.org/Configuration) y ejecuta `sudo dnf swap ffmpeg-free ffmpeg --allowerasing` |
| **Waiting for your phone** | Desbloquéalo y acepta la depuración USB. Prueba otro cable o puerto. Por Wi-Fi, comprueba que la **Depuración inalámbrica** siga activada |
| **No phone found** al vincular | Deja abierta en el teléfono la ventana con el código. Los dos deben estar en la misma red. Una red de invitados, una VPN o un cortafuegos pueden separarlos |
| **Not accepted** al vincular | Cierra en el teléfono la ventana con el código, ábrela otra vez y escribe el nuevo |
| Los clics van al juego | Pulsa el **8** de encima de las letras, no el del teclado numérico |
| No hay micrófono | Elígelo en **Microphone**, en el menú de FruitBridge, pulsa **F5** y permite el micrófono en la app de Android |
| La llamada suena mal | Usa Fluxer en Chrome dentro de Android, no su app |
| Minecraft u otro juego va lento o raro | Apaga **Vulkan for Android games** en los ajustes del mod, si lo encendiste, e inicia PengVIn otra vez |
| Quieres que Android use la tarjeta principal | Inicia PengVIn con `FRUITBRIDGE_ANDROID_GPU=main` |

**Registros.** Esto muestra el final de los dos:

```bash
tail -n 30 "${XDG_DATA_HOME:-$HOME/.local/share}/PengVIn/mods/.pengvin/logs/"{fruitbridge,vise}.log
```

Si abres un [issue](https://github.com/f-taj/FruitBridge/issues/new/choose), di tus versiones de FruitBridge, PengVIn y VISE, tu distribución y tarjeta gráfica, y lo último que hiciste. Lee las líneas antes de compartirlas y quita nombres y carpetas privadas. Nunca compartas los archivos de Android ni tu cuenta.
