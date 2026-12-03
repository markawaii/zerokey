# ZeroKey

**Tus teclados y tu ratón, en un solo lugar. Sin cuentas ni telemetría.**

Configura tus teclados mecánicos desde una aplicación de escritorio para **Linux y Windows**: iluminación RGB, asignación de teclas, macros y pantalla, según el modelo. También permite configurar el Logitech G PRO X Superlight en Linux y consultar el estado del HyperX Cloud Flight S de forma experimental.

[Descargas](https://github.com/markawaii/zerokey/releases) · [Guía de uso](docs/USAGE.md) · [Reportar un problema](https://github.com/markawaii/zerokey/issues)

## Qué puedes hacer

- Personalizar efectos, brillo y colores por tecla.
- Reasignar teclas, crear atajos y editar macros.
- Cambiar entre tres perfiles y varios teclados conectados.
- Personalizar la pantalla del X85 Pro con imágenes, GIF y reloj.
- Guardar copias locales y deshacer cambios en los modelos compatibles.
- Configurar DPI, frecuencia de sondeo, perfiles y botones del Superlight en Linux.

Todo se procesa en tu PC. Los teclados requieren **conexión por cable USB**. El Superlight utiliza el servicio local `ratbagd` en Linux.

## Dispositivos compatibles

| Modelo | Funciones disponibles |
| --- | --- |
| **Attack Shark X85 Pro** | RGB, teclas, macros, perfiles, pantalla y copias. |
| **GamaKay LK67** | RGB, teclas, macros, perfiles y copias. |
| **Skyloong / Semitek GK61X Wired** | Envío de iluminación y selección de perfil. |
| **Logitech G PRO X Superlight** | DPI, frecuencia, perfiles, botones y atajos. Linux con `ratbagd`. |
| **HyperX Cloud Flight S** | Estado, batería, volumen, balance, ecualizador software y perfiles en Linux con PipeWire. Soporte experimental y validación física parcial. |

**ZeroKey está en desarrollo.** En el GK61X todavía no se implementan remapeo, macros ni copias; los valores mostrados de iluminación y perfil no se leen del teclado. La respuesta y persistencia de los ajustes pueden variar con el firmware.

Para el ratón, consulta [Superlight en Linux](docs/USAGE.md#logitech-g-pro-x-superlight-en-linux). Consulta la [compatibilidad detallada](docs/USAGE.md#compatibilidad) para identificar tu dispositivo y revisar las limitaciones.

## Instalación

Busca el paquete para tu sistema en [GitHub Releases](https://github.com/markawaii/zerokey/releases):

| Sistema | Formato |
| --- | --- |
| Linux · Fedora y similares | `.rpm` |
| Linux · Debian, Ubuntu y similares | `.deb` |
| Windows | `.msi` o `.exe` |

En Linux, los paquetes incluyen las reglas de acceso USB. Después de instalar, vuelve a conectar el teclado. Si la aplicación lo solicita, pulsa **Habilitar acceso USB** y autoriza el cambio en el diálogo del sistema.

## Empieza a usarlo

1. Conecta el teclado por cable y activa el modo USB.
2. Abre ZeroKey y selecciónalo en **Mis dispositivos**.
3. Elige un perfil y personaliza la iluminación, las teclas, las macros o la pantalla.
4. Aplica los cambios y comprueba el resultado en el teclado.

Las funciones que aún no están implementadas para tu modelo aparecen deshabilitadas. Si desconectas el teclado seleccionado, ZeroKey no aplica cambios a otro automáticamente.

## Ayuda

- **No aparece tu teclado o no puedes abrirlo:** revisa el modo USB y los [permisos de acceso](docs/USAGE.md#permisos-usb-en-linux).
- **Quieres recuperar un cambio:** consulta [copias y recuperación](docs/USAGE.md#copias-de-seguridad-y-recuperación). Sin número de serie, solo se restauran cambios de la ejecución actual.
- **Encontraste un error:** abre un [issue](https://github.com/markawaii/zerokey/issues) e indica modelo, sistema operativo y pasos para reproducirlo.

Para compilar la aplicación, consulta la [guía de desarrollo](docs/DEVELOPMENT.md). Para colaborar o validar hardware, consulta [cómo contribuir](CONTRIBUTING.md) y la [evidencia de compatibilidad](docs/COMPATIBILITY.md). El [plan de evolución](docs/ROADMAP.md) recoge las prioridades de compatibilidad y colaboración con fabricantes.
