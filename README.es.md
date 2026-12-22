# FruitBridge para PengVIn

![Selector de FruitBridge en el teléfono frente al Ocean View Hotel de noche](https://raw.githubusercontent.com/f-taj/FruitBridge/8f2e100873cc3ad940cbb5ecbd9713416918e94e/assets/banner/fruitbridge.png)

Usa tu Android por USB o un Android virtual persistente directamente en el teléfono 3D de iFruit. [Guía de instalación](INSTALL.es.md) · [English](README.md) · [Descargar FruitBridge](https://github.com/f-taj/FruitBridge/releases/latest)

Soy ftaj. Diseñé FruitBridge y lo probé en el juego. Mis necesidades autistas incluían, al parecer, tener un teléfono real dentro de uno ficticio. La idea de integrar el teléfono surgió de [Pocket-iOS](https://github.com/FaZeBuns/Pocket-iOS-GTA6). Estoy aprendiendo a programar y agradezco los informes de errores.

FruitBridge es independiente de Rockstar Games, PengVIn, VISE, Pocket-iOS y Google. Se agradece el crédito visible a ftaj.

## ¿Es tu primera instalación?

**FruitBridge está disponible como instalador completo.** Puedes instalarla directamente aunque nunca hayas usado FruitBridge. En **Releases → Assets**, elige el paquete instalable de PengVIn y `SHA256SUMS`, extráelo y abre `INSTALL.es.md`. El ZIP de Android con Google Play se obtiene por separado. El archivo de fuentes está destinado a quienes quieran compilar.


Si no tienes mucha experiencia con Linux, te recomiendo utilizar un agente de IA que te ayude con la instalación. Esto hará que todo sea mucho más sencillo.

**Para desarrolladores:** [compilación independiente](docs/pengvin-release-build.md), [receta del catálogo](docs/pengvin-catalog-request.md) y [cómo contribuir](CONTRIBUTING.md).

## Capturas dentro de PengVIn

<a href="https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/mode-selector.jpg"><img src="https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/mode-selector.jpg" alt="Selector de modos de FruitBridge" width="360"></a>

Selector de modos de FruitBridge.

| FruitBridge en el menú de iFruit | Móvil conectado por USB |
|---|---|
| [![FruitBridge en el menú de iFruit](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/ifruit-menu.jpg)](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/ifruit-menu.jpg) | [![Móvil conectado por USB](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/physical-phone.jpg)](https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/physical-phone.jpg) |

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

## Funciones y requisitos

El selector ofrece Android por USB y un Android virtual con Google Play que conserva las aplicaciones y sus datos. Puedes manejar el teléfono con el cursor táctil, escuchar audio en segundo plano y seleccionar el micrófono del PC. Para el modo virtual necesitas Linux x86_64 con KVM, aceleración gráfica, Android Emulator, ADB, las dependencias de Python y PipeWire con compatibilidad PulseAudio. VISE es obligatorio. ViceHook es opcional.

## Instalar y probar

Activa FruitBridge, FruitBridge Supervisor y VISE. Tras la configuración inicial, inicia el juego desde el launcher normal. El supervisor solicita acceso de red para Android mediante la API del runtime.

1. Instala ambos mods mediante el paquete completo o, cuando estén disponibles, desde Browse.
2. Sigue la [guía de instalación en español](INSTALL.es.md). Explica cómo comprobar KVM, preparar las herramientas y seleccionar el ZIP local de Android 16 con Google Play, API 36, x86_64, revisión 7. Tú aportas la imagen. El paquete no incluye la ROM ni archivos del juego.
3. Inicia PengVIn normalmente desde su launcher. Abre iFruit, elige **FruitBridge** y entra en **Virtual Android**. Pulsa **8** en la fila numérica para activar el cursor y haz clic en una aplicación. **Tab** o la cruceta arriba vuelve al selector. **3** y **4** cambian el volumen incluso con el teléfono guardado, mientras el juego esté en primer plano y **F5** controla el silencio del micrófono virtual.
4. Para usar tu teléfono USB, sigue los pasos de **Physical Android** de la [guía en español](INSTALL.es.md#physical-android-usar-tu-propio-móvil). Puedes elegir el micrófono del PC en el selector del modo virtual. Al guardar el teléfono puede continuar el audio; cambiar de proveedor puede cerrar la sesión virtual. El almacenamiento es persistente.

Android virtual utiliza un servidor ADB local propio. Android físico reutiliza un servidor ADB local compatible si está activo, o inicia uno propio para USB. Para jugar no tienes que ejecutar ADB manualmente. Si quieres acceder a Android desde la terminal, sigue las [instrucciones de ADB](INSTALL.es.md#opcional-acceder-a-android-mediante-adb). Puedes cambiar las teclas de volumen, música, micrófono, cursor táctil y regreso al selector en **Hotkeys** de PengVIn. Los atajos se interceptan cuando la acción de FruitBridge está disponible. El menú de pausa recupera los controles mientras Android y su audio siguen activos. Consulta [cómo configurarlos](INSTALL.es.md#configurar-los-atajos-de-fruitbridge).

Ajusta **Android screen brightness (%)** en **Settings → PengVIn → Mods → FruitBridge** dentro del juego. El valor predeterminado es 75 % y se aplica a ambos modos Android.

**Red en 0.1.4:** el emulador utiliza explícitamente la velocidad completa y cero latencia simulada. Una prueba HTTP de conectividad funcionó; la velocidad real depende de tu conexión, VPN y servicios.

## Compatibilidad y límites

**¿Solo ves una barra al escribir en Android virtual?** Desactiva la barra de herramientas del teclado físico en Gboard. [Pasos para mostrar el teclado táctil](INSTALL.es.md#gboard-solo-muestra-una-barra-al-tocar-un-campo-de-texto).

**Juegos Android:** Probé Subway Surfers en Android virtual con 0.1.4 y pude jugar. El soporte para juegos sigue en desarrollo y la compatibilidad con el emulador varía según el título. En el modo físico, los juegos se ejecutan en tu propio móvil.

Probé la configuración de referencia en Nobara con PengVIn bd66bedcb0c3-fe183255, VISE 0.9.1, Ryzen 7 7700 y Radeon RX 9070 XT. Ambos modos funcionaron en esa configuración. Durante las pruebas de 0.1.4 confirmé ambos modos, el toque, el audio USB, los atajos configurables, el brillo y la navegación del menú de pausa. El objetivo de vídeo Android es 30 FPS. La autenticación completa de Google aún no se ha comprobado. [Resultados](PENGVIN-ACCEPTANCE.md)

Las llamadas siguen en desarrollo y todavía hay problemas de compatibilidad que corregir. La calidad de las llamadas en la aplicación de Fluxer puede ser baja debido a su ruta de audio de 8 kHz para emuladores. En Fluxer web confirmé que **Voice & video → Voice processing → Direct input** evita el corte del micrófono. La llamada continúa al guardar iFruit si Chrome sigue en primer plano dentro de Android. Cambiar a otra aplicación Android puede interrumpir la captura de Chrome. [Ayuda de Fluxer](https://fluxer.com/help/noise-suppression). En los emuladores probados falló el inicio de sesión de la aplicación de Spotify. El [reproductor web](https://open.spotify.com/) funcionó en Chrome dentro de Android.

Para pedir ayuda, incluye las versiones, el paso exacto y unas líneas de registro sin datos personales. La guía explica cómo encontrarlas y desinstalar conservando tus datos. [Privacidad](PRIVACY.md) · [Créditos](CREDITS.md) · [Avisos de terceros](THIRD_PARTY_NOTICES.md) · [Condiciones de Android virtual](VIRTUAL_ANDROID.md)

## Contacto

- Fluxer: `Ftaj#4162`
- Discord: `ftaj_`

El código propio de FruitBridge se publica bajo GPL-3.0-or-later. Consulta [LICENSE](LICENSE) y [avisos de terceros](THIRD_PARTY_NOTICES.md).
