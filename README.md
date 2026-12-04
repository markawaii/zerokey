<p align="center">
  <img src="src-tauri/icons/icon.png" width="112" height="112" alt="Logo de ZeroKey: una tecla oscura con una Z ámbar">
</p>

<h1 align="center">ZeroKey</h1>

<p align="center"><strong>Tus teclados, tu ratón y tu audio, en un solo lugar.</strong></p>
<p align="center">Una aplicación de escritorio para configurar periféricos compatibles desde tu PC, sin cuentas ni telemetría.</p>

<p align="center">
  <a href="https://github.com/markawaii/zerokey/releases">Descargas</a> ·
  <a href="docs/USAGE.md">Guía de uso</a> ·
  <a href="#compatibilidad">Compatibilidad</a> ·
  <a href="https://github.com/markawaii/zerokey/issues">Reportar un problema</a>
</p>

![Hub de ZeroKey con teclados, ratón y audífono en la interfaz de escritorio](docs/images/dispositivos.png)

ZeroKey permite configurar teclados mecánicos en **Linux y Windows**: iluminación RGB, asignación de teclas, macros, perfiles y pantalla, según el modelo. Los ratones Logitech compatibles usan `ratbagd` en **Linux** y HID++ nativo en **Windows**. En Linux también integra el HyperX Cloud Flight S mediante HID y PipeWire, con soporte experimental.

**Proyecto en desarrollo.** La compatibilidad describe funciones implementadas; las comprobaciones físicas disponibles se indican por separado. Compilar para un sistema operativo no garantiza que cada dispositivo haya sido probado en él.

## Qué puedes hacer

- Ajustar efectos RGB, brillo y colores por tecla, con vista **Foto / Esquema** en el X85 Pro.
- Reasignar teclas y capa Fn, crear atajos y editar macros en los teclados compatibles.
- Cambiar de dispositivo y seleccionar perfiles desde una consola de escritorio.
- Elegir si ZeroKey permanece en la bandeja al cerrar y si se abre al iniciar sesión, desde [Configuración](docs/USAGE.md#configuración-de-la-aplicación).
- Personalizar la pantalla del X85 Pro con imágenes, GIF y reloj.
- Exportar configuración y deshacer cambios donde el controlador permite leer el estado original.
- Configurar DPI, frecuencia de sondeo, perfiles y botones del Superlight en Linux.
- Consultar el estado del Cloud Flight S y ajustar volumen, micrófono, balance y ecualizador software en Linux.

La interfaz está disponible en **español e inglés**. La configuración y las copias se procesan localmente. Los teclados requieren **cable USB**; no se implementa su configuración por Bluetooth ni por receptor de 2,4 GHz.

## Capturas

Las capturas muestran la interfaz actual a **1440 × 940**, con **datos de demostración**. Las conexiones, porcentajes de batería y ajustes ilustran la aplicación; no acreditan pruebas con hardware real.

<details>
<summary><strong>Iluminación del X85 Pro: selección de teclas, colores y paletas</strong></summary>

![Editor RGB del X85 Pro con selección WASD y controles de color](docs/images/teclado-rgb.png)

</details>

<details>
<summary><strong>Logitech Superlight: sensibilidad, perfiles y frecuencia de sondeo</strong></summary>

![Panel del Superlight con niveles DPI, batería y selección de frecuencia de sondeo](docs/images/superlight.png)

</details>

<details>
<summary><strong>HyperX Cloud Flight S: balance y ecualizador software</strong></summary>

![Ajustes de sonido del Cloud Flight S con balance y ecualizador de seis bandas](docs/images/hyperx-sonido.png)

</details>

<details>
<summary><strong>Configuración: cierre a bandeja e inicio con el sistema</strong></summary>

![Preferencias de escritorio con opciones independientes de bandeja e inicio automático](docs/images/configuracion.png)

</details>

## Compatibilidad

### Teclados · conexión USB

| Modelo / USB `VID:PID` | Funciones implementadas | Validación física disponible |
| --- | --- | --- |
| **Attack Shark X85 Pro** · `3151:4015` | Efectos y colores RGB por tecla, remapeo y capa Fn, macros, tres perfiles, pantalla TFT, reloj, exportación y deshacer. | Conexión y prueba de colores RGB comprobadas en Linux. Resto de funciones y Windows pendientes de informes por firmware. |
| **GamaKay LK67** · `0461:4002` | Efectos y colores RGB por tecla, remapeo y capa Fn, macros, tres perfiles, exportación y deshacer. | Sin informe físico independiente registrado. |
| **Skyloong / Semitek GK61X Wired** · `1ea7:0907` | Envío de iluminación y selección de perfil, **sin lectura del estado real**. | Validación de la revisión y persistencia pendiente. Remapeo, macros, copias y restauración no implementados. |

### Ratón y audífono · Linux

| Modelo / conexión | Funciones implementadas | Estado y requisitos |
| --- | --- | --- |
| **Logitech G PRO X Superlight, primera generación** · USB `046d:c094` | DPI, frecuencia de sondeo, perfiles, botones y atajos, batería y deshacer local. | Requiere `ratbagd`. Lectura, batería y cambio de frecuencia 1000 → 500 → 1000 Hz comprobados físicamente. Resto pendiente de validación física. |
| **Mismo Superlight** · receptor, modelo ratbag `usb:046d:4093:0` | Ruta de detección y configuración mediante `ratbagd`. | Implementada, **sin validación física del receptor**. No implica compatibilidad con Superlight 2 u otros modelos. |
| **HyperX Cloud Flight S** · receptor USB `0951:16ea` | Lectura de estado y batería; volumen y silencio de salida/micrófono; balance, ecualizador software de seis bandas y perfiles locales. | **Experimental.** Lecturas HID comprobadas en Fedora; audio requiere PipeWire y `pactl`. Validación física parcial. |

**Limitaciones importantes:**

- Los identificadores y la revisión del hardware importan: un nombre comercial parecido no garantiza compatibilidad.
- En el GK61X, los valores de iluminación y perfil son una referencia de la sesión; no se leen del teclado.
- El ecualizador del HyperX funciona por software mientras ZeroKey está abierto; no modifica su firmware. El **cambio del 7.1 nativo permanece deshabilitado** en uso normal porque no se confirmó físicamente. La mezcla juego/chat y la escucha se modifican con los controles físicos.
- La configuración del ratón y el audio del HyperX no están implementados en Windows. macOS no está verificado.

Consulta la [guía de compatibilidad y uso](docs/USAGE.md#compatibilidad) y la [evidencia de pruebas por dispositivo](docs/COMPATIBILITY.md) para conocer el alcance y las comprobaciones pendientes.

## Instalación

Busca los paquetes para tu sistema en [GitHub Releases](https://github.com/markawaii/zerokey/releases):

| Sistema | Formato |
| --- | --- |
| Linux · Fedora y similares | `.rpm` |
| Linux · Debian, Ubuntu y similares | `.deb` |
| Windows | `.msi` o `.exe` |

En Linux, los paquetes incluyen las reglas de acceso USB. Después de instalar, vuelve a conectar el dispositivo. Si ZeroKey lo solicita, pulsa **Habilitar acceso USB** y autoriza el cambio en el diálogo del sistema.

Para el Superlight necesitas `ratbagd`:

```bash
# Fedora
sudo dnf install libratbag-ratbagd

# Debian / Ubuntu
sudo apt install ratbagd
```

Para el HyperX, consulta los requisitos y límites de [audio y DSP en Linux](docs/USAGE.md#hyperx-cloud-flight-s-experimental).

## Primeros pasos

1. Conecta un dispositivo compatible; para los teclados, activa el modo USB por cable.
2. Abre ZeroKey y selecciónalo en **Mis dispositivos**.
3. Elige la sección y el perfil que quieras editar, según las funciones de tu modelo.
4. Aplica el cambio y comprueba el resultado en el dispositivo.

Las funciones no implementadas aparecen deshabilitadas. Si desconectas el teclado o ratón seleccionado en la versión normal, ZeroKey vuelve a Mis dispositivos y no aplica cambios a otro automáticamente.

## Ayuda y colaboración

- **El dispositivo no aparece o no abre:** revisa el modo de conexión y los [permisos USB en Linux](docs/USAGE.md#permisos-usb-en-linux).
- **Quieres recuperar un cambio:** consulta [copias y recuperación](docs/USAGE.md#copias-de-seguridad-y-recuperación). En teclados sin número de serie, la restauración se limita a la conexión y ejecución identificadas.
- **Encontraste un error:** abre un [issue](https://github.com/markawaii/zerokey/issues) con modelo, sistema, versión de ZeroKey y pasos para reproducirlo.
- **Quieres compilar:** consulta la [guía de desarrollo](docs/DEVELOPMENT.md).
- **Quieres contribuir o probar hardware:** revisa [cómo contribuir](CONTRIBUTING.md), el [formato de informe físico](docs/COMPATIBILITY.md#physical-test-report) y el [plan de evolución](docs/ROADMAP.md).

### Integraciones experimentales sin hardware

Se incorporan **Logitech G903 / G903 HERO** mediante ratbagd en Linux y HID++ nativo en Windows, y **G513** con RGB estático y por tecla en ambos sistemas. Verificados por simulación; **sin validación física**. [Alcance, vista previa y guía para crear integraciones](docs/DEVICE_INTEGRATIONS.md).

## Licencia

El código de ZeroKey se publica bajo la [licencia MIT](LICENSE): permite usarlo, modificarlo y distribuirlo, incluso con fines comerciales, conservando el aviso de autoría y la licencia. No exige publicar las modificaciones.

Las fotografías, marcas, fuentes y componentes de terceros conservan sus condiciones y atribuciones; no quedan relicenciados por la licencia del proyecto. Consulta los [avisos de terceros](THIRD_PARTY_NOTICES.md).

La corrección preparada para **0.2.2** habilita la detección y configuración de estos Logitech en Windows. La release `v0.2.1` todavía contenía la limitación Linux y paquetes identificados internamente como `0.2.0`; hay que generar e instalar los nuevos binarios para recibir el cambio. La verificación física de ambos modelos sigue pendiente.
