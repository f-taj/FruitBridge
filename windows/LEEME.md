# FruitBridge para Windows (vista previa experimental)

Android en el teléfono del juego, en Windows. Usa tu propio teléfono por USB, o un Android 16 con Google Play que funciona en tu PC.

**Es una primera vista previa.** Solo se ha jugado en una carpeta de juego: LarpCity 1.4-rc.3 con VISE 0.9.8 y una gráfica AMD. Los archivos no usan nada propio de un port concreto, así que otros ports de Windows con VISE deberían funcionar, pero nadie los ha probado todavía. Cuéntame en un [issue](https://github.com/f-taj/FruitBridge/issues) cuál usas.

[English](README.md)

## Qué necesitas

- Windows 11 y un port que tenga **VISE 0.9.8 o más nuevo**.
- **Android virtual:** la virtualización activada en la BIOS, la característica de Windows **Plataforma de hipervisor de Windows**, unos 16 GB libres en el disco y 3 GB de memoria libre.
- **Tu propio teléfono:** mejor con Android 11 o más nuevo, un cable USB y la depuración USB activada.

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

## Teclas

| Tecla | Qué hace |
|---|---|
| **Arriba / Abajo, Enter** | Elegir en el menú de FruitBridge |
| **Tab** o **cruceta arriba** | Volver al menú |
| **8** | Cursor táctil. Botón izquierdo: tocar. Derecho: atrás. Rueda: inicio |
| **F12** | Android virtual en una ventana grande que usa tu teclado, ratón y mando. Púlsala otra vez, o mantén **L3 + R3** 4 segundos, para salir |
| **Ctrl + V** | En la ventana grande: pegar lo que copiaste en el PC |
| **F5** | Micrófono del PC, para el Android virtual |
| **3 / 4** | Bajar / subir el volumen |
| **5 / 6 / 7** | Anterior / reproducir o pausar / siguiente |

## Qué hace

| | Android virtual | Tu teléfono por USB |
|---|---|---|
| Imagen en el teléfono 3D, toque, Atrás e Inicio | Sí | Sí |
| Teclas de volumen y música, también con el teléfono guardado | Sí | Sí |
| Sonido en el PC | Sí | No, suena en el teléfono |
| Ventana grande, teclado y mando | Sí | No |
| Cámaras: la trasera comparte la pantalla del juego; la frontal muestra a tu personaje | Sí | No |
| Micrófono del PC | Sí | No |
| Copiar y pegar con el PC | Sí | No |
| Avisos de Android en el juego | Sí | No |
| Llamadas y SMS que otros mods de VISE mandan al teléfono del juego | Sí | No |

**Cámaras.** Abre cualquier app de cámara o videollamada. La trasera comparte el juego tal como lo ves. Con la frontal, la cámara del juego gira hacia tu personaje y Android pasa al lado derecho de la pantalla. Sal de la app para volver.

**Micrófono.** Siempre empieza apagado. Mientras está encendido, se ve **MIC ON** en la pantalla, también con el teléfono guardado.

**Los avisos** muestran el texto de tus mensajes en el juego. Si transmites, pon `Notifications=0` en `plugins\FruitBridge\FruitBridge.ini`. El brillo también está ahí.

**Minecraft y algunos otros juegos** usan OpenGL, porque Vulkan puede bloquear todo Android en el emulador. Para probar Vulkan, pon `GameVulkan=1` en `[Virtual]`, en el mismo archivo, e inicia Android otra vez (experimental).

## Qué no funciona todavía

- El teléfono 3D no se pone de lado. Las apps horizontales se ven pequeñas; usa la ventana grande.
- Si copias en Android exactamente el mismo texto que ya tenía, no llega al PC.
- El micrófono solo se ha probado con un sonido generado, no con una voz en una llamada.
- Un vídeo grabado dentro de Android puede quedarse sin sonido si el PC está muy cargado.
- Los juegos, las llamadas y las apps protegidas dependen de cada app.

## Si algo falla

- **El juego entero se cierra con "GPU device removed".** Ocurre en algunas gráficas AMD con LarpCity solo, también sin FruitBridge. En mi PC no ha vuelto a pasar desde que añadí la línea `LARP_RT_WHOLE=1` al `user.env` de LarpCity, en algo más de una hora de juego. Es buena señal, no una promesa. Después de un cierre así, LarpCity arranca en modo seguro y sin mods: cierra el juego de forma normal y ábrelo otra vez.
- **"Setup required".** Falta un archivo. Vuelve a usar el instalador, o `setup-android.ps1` para el Android virtual.
- **"VISE is too old".** Actualiza VISE.
- **El Android virtual no arranca.** Mira `virtual.log` en `plugins\FruitBridge` y `emulator.log` en `plugins\FruitBridge\android\home`. Revísalos antes de compartirlos: pueden contener el nombre de tu usuario.

## Privacidad

Las imágenes, el sonido y los toques se quedan en tu PC. No se graba nada y FruitBridge no envía nada. El micrófono solo se abre entre dos pulsaciones de F5. Las cámaras solo ven la ventana del juego, y solo mientras una app de Android las usa. Lo que copiaste en el PC llega a Android solo cuando pulsas Ctrl + V en la ventana grande. Lo que copias en Android pasa al portapapeles del PC. Las apps de Android y los servicios de Google siguen sus propias reglas.

FruitBridge es independiente del desarrollador y del editor del juego, de los ports, de VISE y de Google. Código: GPL-3.0-or-later. Consulta [NOTICES](NOTICES.md).
