# FruitBridge para Windows (experimental)

Android en el teléfono del juego, en Windows. Usa tu propio teléfono por USB o Wi-Fi, o un Android 16 con Google Play que funciona en tu PC.

**Es experimental.** Solo se ha jugado en una carpeta de juego: LarpCity 1.4-rc.3 con VISE 0.9.8 y una gráfica AMD. Los archivos no usan nada propio de un port concreto, así que otros ports de Windows con VISE deberían funcionar, pero nadie los ha probado todavía. Cuéntame en un [issue](https://github.com/f-taj/FruitBridge/issues) cuál usas.

[English](README.md)

## Qué necesitas

- Windows 11 y un port que tenga **VISE 0.9.8 o más nuevo**.
- **Android virtual:** la virtualización activada en la BIOS, la característica de Windows **Plataforma de hipervisor de Windows**, unos 16 GB libres en el disco y 3 GB de memoria libre.
- **Tu propio teléfono:** mejor con Android 11 o más nuevo, y un cable USB con la depuración USB activada, o [Wi-Fi](#tu-teléfono-sin-cable).

## Instalación

1. Cierra el juego. Extrae el zip donde quieras, por ejemplo en Descargas.
2. En la carpeta extraída, haz clic derecho en un hueco y elige **Abrir en Terminal**. Escribe esto con la carpeta de tu juego:

   ```powershell
   powershell -ExecutionPolicy Bypass -File .\install.ps1 -Game "C:\Juegos\Mi port"
   ```

3. Para el Android virtual, escribe también:

   ```powershell
   powershell -ExecutionPolicy Bypass -File .\setup-android.ps1 -Game "C:\Juegos\Mi port"
   ```

   Te pide aceptar los términos de Google, baja tres archivos de Google (2,4 GB), los comprueba y los prepara. Esos archivos no forman parte de FruitBridge. Contesta `yes` para aceptar.
4. Abre el juego, saca el teléfono y entra en **FruitBridge**.

`install.ps1` guarda la versión que tenías en `FruitBridge-previous`. Para quitar FruitBridge usa el mismo comando con `-Remove`. Tus ajustes y los datos de Android se quedan.

## Tu teléfono sin cable

Es nuevo en Windows y **aquí todavía no se ha probado con un teléfono real**. En Linux lo uso con el mío. Necesita Android 11 o más nuevo, y el teléfono y el PC en la misma red de casa. Windows puede preguntar si ADB puede usar la red: permítelo en redes privadas.

1. En el teléfono, activa las opciones de desarrollador y la **Depuración inalámbrica**, y permítela en tu red.
2. En el juego, entra en **FruitBridge** y elige **Physical Android**. En **Waiting for your phone**, pulsa **Enter**.
3. En el teléfono, toca las palabras **Depuración inalámbrica** y luego **Vincular dispositivo con código de vinculación**. Deja esa ventana abierta.
4. Escribe sus seis cifras en el juego, con las teclas de los números.

Solo se vincula una vez. FruitBridge usa solo los teléfonos que vinculaste en el juego, o cuya dirección escribiste: si vinculaste el tuyo con ADB por tu cuenta, vincúlalo una vez aquí. Si hay un cable, se usa primero.

## Teclas

| Tecla | Qué hace |
|---|---|
| **Arriba / Abajo, Enter** | Elegir en el menú de FruitBridge |
| **Tab** o **cruceta arriba** | Volver al menú |
| **8** | Cursor táctil. Botón izquierdo: tocar. Derecho: atrás. Rueda: inicio |
| **Ratón** o **stick derecho** | Mientras una app usa una cámara: mirar alrededor. Con el cursor táctil o la ventana grande, mantén el botón derecho y mueve el ratón |
| **9** | Girar la pantalla de Android, y volver |
| **F12** | Android en una ventana grande que usa tu teclado, ratón y mando. Púlsala otra vez, o mantén **L3 + R3** 4 segundos, para salir |
| **Ctrl + V** | En la ventana grande: pegar lo que copiaste en el PC |
| **F5** | Micrófono del PC, para el Android virtual |
| **3 / 4** | Bajar / subir el volumen |
| **5 / 6 / 7** | Anterior / reproducir o pausar / siguiente |
| **RePág**, o **L1 (LB) + cruceta derecha** | Abrir el aviso de la tarjeta, durante 8 segundos, o contestar la llamada |
| **AvPág**, o **L1 (LB) + cruceta izquierda** | Rechazar la llamada |

Estas teclas son de Android solo mientras hacen algo. Sin Android, las recibe el juego. Para elegir otras, abre el menú de VISE y entra en **Extensions & Custom Menus → FruitBridge → Keys**: elige una fila y pulsa la tecla nueva. **Esc** la deja como estaba y **Retroceso** la deja sin tecla. Si otra fila tenía esa tecla, se intercambian. También están en `[Keys]`, en `plugins\FruitBridge\FruitBridge.ini`.

## Qué hace

| | Android virtual | Tu propio teléfono |
|---|---|---|
| Imagen en el teléfono 3D, toque, Atrás e Inicio | Sí | Sí |
| Teclas de volumen y música, también con el teléfono guardado | Sí | Sí |
| Sonido en el PC | Sí | Sí, desde Android 11. Mientras tanto el teléfono no suena |
| Ventana grande, teclado y mando | Sí | Sí |
| Cámaras: la trasera comparte la pantalla del juego; la frontal muestra a tu personaje | Sí | No |
| Micrófono del PC | Sí | No |
| Copiar y pegar con el PC | Sí | Sí |
| Avisos y llamadas de Android como tarjetas en el juego | Sí | Sí |
| Llamadas y SMS que otros mods de VISE mandan al teléfono del juego | Sí | No |

**Las apps horizontales** ponen de lado el teléfono 3D en la mano del personaje, con los dos tipos de Android. Si lo apagas en el menú de VISE, o con una versión del juego distinta de la 1.0.2.1, se abren en una ventana a un lado de la pantalla.

El giro es suave, y la mano sujeta el teléfono por un extremo con los dedos. **Hold the turned phone with the fingers**, en el mismo menú, quita lo segundo.

**Cámaras.** Abre cualquier app de cámara o videollamada. La trasera comparte el juego tal como lo ves. Android se pone horizontal para ella. Con la frontal, la cámara del juego gira hacia tu personaje y Android pasa al lado derecho de la pantalla. Sal de la app para volver.

**Micrófono.** Siempre empieza apagado. Elige cuál usar con **Microphone** en el menú de FruitBridge. Si ese no está conectado, no se abre ningún otro. Mientras está encendido, se ve **MIC ON** en la pantalla, también con el teléfono guardado.

**Los avisos** muestran el texto de tus mensajes en el juego. Si transmites, quítalos en el menú de VISE, en **Extensions & Custom Menus → FruitBridge**. El brillo también está ahí. Los dos ajustes están además en `plugins\FruitBridge\FruitBridge.ini`.

**Minecraft y algunos otros juegos** usan OpenGL, porque Vulkan puede bloquear todo Android en el emulador. Para probar Vulkan, actívalo en ese mismo menú e inicia Android otra vez (experimental).

**Radio del coche.** Si Android suena cuando subes a un coche, la radio se apaga una vez. Puedes encenderla de nuevo.

## Qué no funciona todavía

- El sonido llega después de la imagen: unos 0,4 segundos desde que tocas hasta que suena en Chrome. Casi todo ocurre dentro de Android. Los auriculares Bluetooth añaden su propio retraso.
- Si copias en Android exactamente el mismo texto que ya tenía, no llega al PC.
- Sin probar todavía en Windows: un teléfono real por Wi-Fi, los avisos y llamadas de un teléfono real, y las combinaciones con L1 en un mando real (las probé con el simulado de LarpCity).
- Un vídeo grabado dentro de Android puede quedarse sin sonido si el PC está muy cargado.
- Los juegos, las llamadas y las apps protegidas dependen de cada app.

## Si algo falla

- **El juego entero se cierra con "GPU device removed".** Ocurre en algunas gráficas AMD con LarpCity solo, también sin FruitBridge. Todavía no sé si con FruitBridge ocurre más. Al probar la 0.2.2 se cerró 3 de las 4 primeras veces, un minuto y medio después de abrirlo, y luego ninguna en otros 9 arranques y una hora de juego. Con la 0.3.1 solo ocurrió en pruebas con la cámara del juego en primera persona, 3 veces en 3 sesiones. En esa vista, cuenta con ello. Con la 0.3.2 ocurrió en 2 de 2 sesiones con la vista normal, a los 3-5 minutos, y alrededor de un minuto después de la segunda, con el juego ya cerrado, el PC se reinició solo. No sé la causa. Guarda lo que tengas abierto en otros programas antes de jugar. La línea `LARP_RT_WHOLE=1` en el `user.env` de LarpCity puede ayudar, pero ya estaba puesta cuando se cerró. Después de un cierre así, LarpCity arranca en modo seguro y sin mods: cierra el juego de forma normal y ábrelo otra vez.
- **"Setup required".** Falta un archivo. Vuelve a usar el instalador, o `setup-android.ps1` para el Android virtual.
- **"VISE is too old".** Actualiza VISE.
- **El Android virtual no arranca.** Mira `virtual.log` en `plugins\FruitBridge` y `emulator.log` en `plugins\FruitBridge\android\home`. Revísalos antes de compartirlos: pueden contener el nombre de tu usuario.

## Privacidad

Las imágenes, el sonido y los toques se quedan en tu PC. No se graba nada y FruitBridge no envía nada. El micrófono solo se abre entre dos pulsaciones de F5. Las cámaras solo ven la ventana del juego, y solo mientras una app de Android las usa. Lo que copiaste en el PC llega a Android solo cuando pulsas Ctrl + V en la ventana grande. Lo que copias en Android pasa al portapapeles del PC solo mientras Android se ve en el juego. Las apps de Android y los servicios de Google siguen sus propias reglas.

FruitBridge es independiente del desarrollador y del editor del juego, de los ports, de VISE y de Google. Código: GPL-3.0-or-later. Consulta [NOTICES](NOTICES.md).
