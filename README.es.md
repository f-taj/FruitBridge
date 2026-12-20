# FruitBridge para PengVIn

![Selector de FruitBridge en el teléfono frente al Ocean View Hotel de noche](https://raw.githubusercontent.com/f-taj/FruitBridge/8f2e100873cc3ad940cbb5ecbd9713416918e94e/assets/banner/fruitbridge.png)

Usa tu Android por USB o un Android virtual persistente directamente en el teléfono 3D de iFruit. [Guía de instalación](INSTALL.es.md) · [English](README.md) · [Descargar FruitBridge 0.1.1](https://github.com/f-taj/FruitBridge/releases/tag/v0.1.1)

Soy ftaj. Diseñé FruitBridge y lo probé en el juego. Mis necesidades autistas incluían, al parecer, tener un teléfono real dentro de uno ficticio. La idea de integrar el teléfono surgió de [Pocket-iOS](https://github.com/FaZeBuns/Pocket-iOS-GTA6). Estoy aprendiendo a programar y agradezco los informes de errores.

FruitBridge es independiente de Rockstar Games, PengVIn, VISE, Pocket-iOS y Google. Se agradece el crédito visible a ftaj.

## ¿Es tu primera instalación?

**FruitBridge 0.1.1 ya está disponible como instalador completo.** Puedes instalarla directamente aunque nunca hayas usado FruitBridge. En **Releases → Assets**, elige el paquete instalable de PengVIn y `SHA256SUMS`, extráelo y abre `INSTALL.es.md`. El ZIP de Android con Google Play se obtiene por separado. El archivo de fuentes está destinado a quienes quieran compilar.

Si actualizas desde 0.1.0 y ya tienes un perfil Android, consulta la [ruta de actualización](INSTALL.es.md#empieza-aquí) para conservar tus datos.

Si no tienes mucha experiencia con Linux, te recomiendo utilizar un agente de IA que te ayude con la instalación. Esto hará que todo sea mucho más sencillo.

**Para desarrolladores:** [compilación independiente](docs/pengvin-release-build.md), [receta del catálogo](docs/pengvin-catalog-request.md) y [cómo contribuir](CONTRIBUTING.md).

## Capturas dentro de PengVIn

<a href="https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/mode-selector.jpg"><img src="https://raw.githubusercontent.com/f-taj/FruitBridge/main/assets/screenshots/mode-selector.jpg" alt="Selector de modos de FruitBridge (captura de la versión 0.1.0)" width="360"></a>

Selector de modos de FruitBridge (captura de la versión 0.1.0).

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

El selector ofrece Android por USB y un Android virtual con Google Play que conserva las aplicaciones y sus datos. Puedes manejar el teléfono con el cursor táctil, escuchar audio en segundo plano y seleccionar el micrófono del PC. Para el modo virtual necesitas Linux x86_64 con KVM, aceleración gráfica, Android Emulator, ADB, las dependencias de Python y audio compatible con PulseAudio. VISE es obligatorio. ViceHook estaba instalado en las pruebas de 0.1.0.

## Instalar y probar

**Cómo iniciar la versión 0.1.1.** El método actual es experimental: abre **FruitBridge (PengVIn)** desde el menú de aplicaciones de Linux. El acceso directo inicia el supervisor, que prepara las conexiones locales de Android y luego arranca PengVIn con tus mods habilitados. Si arrancas el juego desde el launcher normal, el icono de FruitBridge puede aparecer en iFruit, pero el juego no recibe esas conexiones y el teléfono puede quedarse en espera.

En la rama de desarrollo 0.1.2, los dos componentes del catálogo son **FruitBridge** (requiere VISE y FruitBridge Supervisor) y **FruitBridge Supervisor**. Tras configurar Android, inicia PengVIn normalmente con ambos activados. Elige un proveedor una vez. Con el juego en primer plano, usa las teclas superiores **5** para la canción anterior, **6** para pausar o reanudar y **7** para la siguiente, incluso con iFruit guardado. La aplicación Android debe admitir el comando. La versión publicada 0.1.1 sigue usando su acceso del escritorio.

1. La propuesta para Browse instala el plugin y los archivos de configuración. Una vez disponible, cierra PengVIn tras instalarlo y abre el README del mod para configurar el supervisor. El paquete independiente sigue un recorrido separado.
2. Sigue la [guía de instalación en español](INSTALL.es.md). Explica cómo comprobar KVM, preparar las herramientas y seleccionar el ZIP local de Android 16 con Google Play, API 36, x86_64, revisión 7. Tú aportas la imagen. El paquete no incluye la ROM ni archivos del juego.
3. Inicia **FruitBridge (PengVIn)** desde el menú de aplicaciones. Abre iFruit, elige **FruitBridge** y entra en **Virtual Android**. Pulsa **8** en la fila numérica para activar el cursor y haz clic en una aplicación. **Tab** o la cruceta arriba vuelve al selector. **3** y **4** cambian el volumen incluso con el teléfono guardado, mientras el juego esté en primer plano y **F5** controla el silencio del micrófono virtual.
4. Para usar tu teléfono USB, sigue los pasos de **Physical Android** de la [guía en español](INSTALL.es.md#physical-android-usar-tu-propio-móvil). Puedes elegir el micrófono del PC en el selector del modo virtual. Al guardar el teléfono puede continuar el audio; cambiar de proveedor puede cerrar la sesión virtual. El almacenamiento es persistente.

## Compatibilidad y límites

**¿Solo ves una barra al escribir en Android virtual?** Desactiva la barra de herramientas del teclado físico en Gboard. [Pasos para mostrar el teclado táctil](INSTALL.es.md#gboard-solo-muestra-una-barra-al-tocar-un-campo-de-texto).

**Juegos Android:** El soporte para juegos en Android virtual sigue en desarrollo. La compatibilidad con el emulador varía según el título, así que no puedo garantizar que cada juego arranque o funcione correctamente. En el modo físico, los juegos se ejecutan en tu propio móvil.

Las pruebas de 0.1.0 se hicieron en Nobara con PengVIn bd66bedcb0c3-fe183255, VISE 0.8.0, ViceHook, Ryzen 7 7700 y Radeon RX 9070 XT. El propietario confirmó imagen y toque; se registraron tres arranques. El objetivo de vídeo Android es 30 FPS. La autenticación completa de Google queda pendiente. [Resultados](PENGVIN-ACCEPTANCE.md)

La calidad de las llamadas en la aplicación de Fluxer puede ser baja. En los emuladores probados falló el inicio de sesión de la aplicación de Spotify. El [reproductor web](https://open.spotify.com/) funcionó en Chrome dentro de Android.

Para pedir ayuda, incluye las versiones, el paso exacto y unas líneas de registro sin datos personales. La guía explica cómo encontrarlas y desinstalar conservando tus datos. [Privacidad](PRIVACY.md) · [Créditos](CREDITS.md) · [Avisos de terceros](THIRD_PARTY_NOTICES.md) · [Condiciones de Android virtual](VIRTUAL_ANDROID.md)

## Contacto

- Fluxer: `Ftaj#4162`
- Discord: `ftaj_`
