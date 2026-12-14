# Desarrollo de ZeroKey

[Volver al README](../README.md)

### Tecnologías

| Componente | Tecnología |
| --- | --- |
| Aplicación de escritorio | Tauri 2 |
| Controladores y comunicación USB HID | Rust y `hidapi` |
| Interfaz | Svelte 5 y TypeScript |
| Compilación de la interfaz | Vite |

### Requisitos

- **Node.js 22.12 o posterior** y npm.
- **Rust estable** y Cargo.
- Dependencias de compilación de Tauri para el sistema de destino.
- En Linux, bibliotecas de desarrollo de WebKitGTK 4.1 y udev, entre otras dependencias del escritorio.

El [flujo de CI](../.github/workflows/ci-release.yml) contiene la lista de paquetes utilizada para compilar en Ubuntu 24.04 y la configuración de compilación para Windows.

### Preparar el proyecto

```bash
git clone https://github.com/markawaii/zerokey.git
cd zerokey
npm ci
npm run desktop
```

`npm run desktop` inicia la aplicación Tauri con el servidor de desarrollo de la interfaz.

Para trabajar únicamente en la interfaz:

```bash
npm run dev
```

Abre `http://127.0.0.1:1420/?preview=1` para utilizar dispositivos simulados. La vista previa no escribe en teclados ni genera copias reales; la comunicación USB requiere la aplicación de escritorio.

### Comprobaciones

Ejecuta desde la raíz del repositorio:

```bash
# Restricciones de capacidades de la interfaz
npm test

# Tipos Svelte/TypeScript y compilación de producción
npm run build

# Pruebas unitarias de protocolo, selección y recuperación
cargo test --manifest-path src-tauri/Cargo.toml --no-default-features --locked

# Compilación de los ejemplos de diagnóstico
cargo check --manifest-path src-tauri/Cargo.toml --no-default-features --examples --locked

# Pruebas portables de interfaz (instalar Chromium una vez)
npx playwright install chromium
npm run test:ui

# Integración Linux con ratbagd simulado, sin periféricos
npm run test:mouse

# Compilación de la aplicación de escritorio
cargo check --manifest-path src-tauri/Cargo.toml --locked
```

Las pruebas unitarias anteriores no requieren un teclado conectado. El comando de comprobación de escritorio requiere las dependencias gráficas de Tauri.

### Generar instaladores

Ejecuta el comando correspondiente en el sistema de destino:

```bash
# Linux
npm run tauri -- build --bundles deb,rpm

# Windows
npm run tauri -- build --bundles msi,nsis
```

Los paquetes se generan dentro de `src-tauri/target/release/bundle/`. La automatización de GitHub ejecuta las comprobaciones y compila los instaladores de Linux y Windows; consulta sus resultados en [Actions](https://github.com/markawaii/zerokey/actions).

### Estructura del repositorio

```text
src/                    Interfaz Svelte, modelos y capacidades
src-tauri/src/lib.rs    Detección USB y tipo Keyboard
src-tauri/src/drivers/  Contrato KeyboardDriver y un módulo por protocolo de teclado
src-tauri/src/advanced.rs
                        Mapas de teclas, macros, RGB y pantalla
src-tauri/src/main.rs   Comandos Tauri y estado de la aplicación
src-tauri/src/safety.rs Selección de dispositivo y recuperación identificada
src-tauri/examples/     Herramientas de diagnóstico y verificación
linux/                  Reglas udev y scripts de instalación
tests/                  Pruebas de capacidades de la interfaz
.github/workflows/      Verificación y generación de paquetes
```


## Contribuciones

Consulta [CONTRIBUTING.md](../CONTRIBUTING.md) y la [matriz de evidencia](COMPATIBILITY.md). Puedes informar de errores o proponer mejoras en [Issues](https://github.com/markawaii/zerokey/issues) y enviar cambios mediante pull requests.

Para un problema de hardware, incluye el modelo exacto, `VID:PID`, firmware si está disponible, sistema operativo, tipo de conexión, pasos para reproducirlo y resultado esperado. Al añadir soporte para un teclado, distingue las operaciones enviadas al hardware de las que permiten lectura y confirmación; las funciones incompletas deben permanecer deshabilitadas.

Antes de abrir un pull request, ejecuta las comprobaciones correspondientes al cambio y describe qué se validó mediante pruebas y qué se comprobó en un dispositivo físico.

## Controlador del Superlight

En Linux, el módulo `src-tauri/src/mouse.rs` utiliza la API D-Bus 2 de ratbagd a través de `dbus`. La compilación requiere `libdbus-1-dev` en Debian/Ubuntu o `dbus-devel` en Fedora. El código queda condicionado a Linux para mantener la compilación de los teclados en Windows.

`cargo run --manifest-path src-tauri/Cargo.toml --example mouse_probe --no-default-features --locked` lee el ratón sin modificar sus preferencias. Una ruta adicional permite guardar una instantánea privada con `create_new`, sin sobrescribir archivos existentes.

En desarrollo, **Mis dispositivos** contiene las unidades conectadas. La sección **Desconectados** muestra los modelos restantes para revisar sus pantallas en modo de solo lectura; el buscador del encabezado filtra ambas secciones por nombre o marca. Los valores de estas vistas son ejemplos, no datos leídos del hardware. Esta sección no aparece en la compilación de producción. `?preview=1` mantiene el simulador explícito, independiente de estas vistas bloqueadas.

La batería se lee del sistema local (`/sys/class/power_supply/hidpp_battery_*`) y se asocia por número de serie. Si falta el dato o hay coincidencias ambiguas, la interfaz muestra que no está disponible. El estado de conexión se consulta cada cinco segundos; la reconexión solo se acepta si hay una única unidad del mismo modelo y número de serie. Se descartan los borradores y se vuelve a leer la configuración sin enviar cambios.

`mouse_live_check` requiere una instantánea previa creada por `mouse_probe` y la variable explícita `ZEROKEY_ALLOW_MOUSE_WRITE=1`. Cambia temporalmente la frecuencia entre 500 y 1000 Hz, conserva copias privadas antes de cada escritura y restaura la frecuencia original incluso si falla la confirmación de la prueba. Al terminar compara todos los perfiles con la instantánea. Es una prueba física optativa; no forma parte de los tests automáticos.

`npm run test:mouse` reemplaza el antiguo ejemplo `mouse_mock_check`. Ejecuta una prueba Rust con `tests/ratbagd_mock.py` en un bus D-Bus privado, identidad HID y batería sintéticas. No necesita un Superlight conectado: el bus de sistema queda inaccesible al proceso de prueba y sus copias se guardan en un directorio temporal. Requiere `dbus-run-session` y GIO para Python (`python3-gi` en Debian/Ubuntu; `python3-gobject` en Fedora). `ZEROKEY_TEST_PYTHON` permite elegir el intérprete que tenga GIO.

`npm run test:ui` compila la interfaz y lanza servidores propios de desarrollo y producción en los puertos 4173 y 4174. Rechaza puertos ocupados. Intercepta comandos nativos o utiliza el simulador explícito, sin tocar hardware. Guarda capturas y trazas en `test-results/` y el informe en `playwright-report/`; `npx playwright show-report` permite revisarlo. En Linux mínimo, `npx playwright install --with-deps chromium` instala también las bibliotecas necesarias. Se puede indicar un navegador existente con `PLAYWRIGHT_CHROMIUM_EXECUTABLE_PATH`. Estas pruebas no sustituyen la comprobación nativa de GTK ni la validación física.

### Tamaño mínimo de la ventana

El mínimo de contenido se define en `src-tauri/tauri.conf.json` y se aplica al iniciar la ventana. En Linux también se solicita ese mínimo al contenedor GTK del contenido, para que las decoraciones de Wayland no reduzcan el área útil. El módulo `window_sizing` incluye una comprobación nativa optativa en compilaciones de desarrollo: `ZEROKEY_CHECK_WINDOW_MINIMUM` indica una ruta JSON que todavía no exista. Al iniciar, intenta tres tamaños inferiores al mínimo, mide el contenido real de GTK, guarda el resultado privado y devuelve la ventana a su tamaño inicial. No envía órdenes a los dispositivos.


### Controlador del Cloud Flight S

`src-tauri/src/headset.rs` separa descubrimiento, protocolo, lecturas con marca temporal y servicio de monitorización. Los comandos `start_headset_monitor`, `headset_status` y `stop_headset_monitor` usan tokens de sesión: una vista anterior no puede cerrar una sesión nueva. Un trabajador posee el handle HID; escucha continuamente, consulta cada 30 segundos y vuelve a resolver el receptor tras errores. La interfaz recoge instantáneas cada segundo, sin volver a abrir el dispositivo. Tras 15 segundos sin consultas de la interfaz, el trabajador deja de escuchar; el siguiente acceso puede iniciar otra sesión.

Las lecturas caducan individualmente a los 90 segundos. Un error de conexión borra el estado, y un apagado invalida batería y audio hasta nuevas respuestas. Los fallos de permisos, transporte y protocolo tienen códigos separados; los detalles técnicos no se usan como contrato de la interfaz.

En Linux la identidad se deriva del padre USB de sysfs, estable dentro del mismo puerto. En otros sistemas se conserva la ruta HID del dispositivo; Windows no tiene todavía validación física. Solo se abre una coincidencia exacta del modelo, interfaz y usage del dispositivo seleccionado. Las consultas HID proceden de gohyper (MIT); no se incluyen comandos de configuración.

`cargo run --manifest-path src-tauri/Cargo.toml --example headset_probe --no-default-features --locked` ejecuta una lectura de diagnóstico de tres segundos con el mismo monitor. Cierra antes la vista del headset de ZeroKey u otros lectores HID para no repartir los eventos entre procesos. Las pruebas de interfaz interceptan los comandos nativos y nunca consultan hardware real.

### Audio del Cloud Flight S en Linux

`src-tauri/src/headset_audio.rs` consulta el servicio PipeWire/PulseAudio con `pactl -f json`. Requiere `pactl` (`pulseaudio-utils` en Fedora y Debian/Ubuntu). La correspondencia exige VID/PID y el mismo puerto USB de sysfs que el receptor seleccionado; no utiliza el dispositivo predeterminado ni una coincidencia por nombre. Excluye las fuentes de monitor de salida. Las operaciones de escritura requieren generación `object.serial` e índice del nodo; los servicios sin esa generación se muestran en modo de solo lectura. Esto está validado para el servidor compatible con PulseAudio de PipeWire en Fedora; otros servidores y Windows no están validados.

El contrato admite únicamente volumen absoluto entre 0 y 100 y silencio de un endpoint elegido de un inventario reciente. El proceso usa argumentos separados y un tiempo máximo por comando; no ejecuta scripts ni comandos proporcionados por la interfaz. Cada cambio se confirma releyendo el nodo de la misma generación. La interfaz consulta cambios externos cada tres segundos mientras está abierta la sección Dispositivo; los errores de escritura permanecen visibles aunque se vuelva a leer correctamente.

`headset_audio_probe` es un ejemplo de inventario de solo lectura. Las pruebas de selección, generación, confirmación y controles de interfaz usan datos sintéticos. No se modificaron volumen, silencio ni salida predeterminada del sistema al validar esta entrega.

La decodificación del reporte `0x07` que contiene un reporte `0x0a`, la atenuación juego/chat y el evento de apagado `0x03` se contrastaron con [hyperx-cloud-flight-s-macos](https://github.com/TERABAYTYCH/hyperx-cloud-flight-s-macos/blob/main/Sources/HeadsetMonitor.swift). Su licencia MIT se incluye en `third-party/hyperx-cloud-flight-s-macos-LICENSE.txt` y se empaqueta como recurso. Esta referencia describe escrituras de 7.1 y modos de botones. El 7.1 se implementó posteriormente como diagnóstico con recuperación, pero la unidad actual no confirma los cambios; permanece deshabilitado normalmente. Los modos de botones todavía necesitan implementación, recuperación y validación física independientes. No se encontró un protocolo de escritura de ecualización verificado para este modelo en las fuentes revisadas.


### Diagnóstico de escritura 7.1 (no validado para la unidad actual)

`headset_live_check` requiere `ZEROKEY_ALLOW_HEADSET_WRITE=1`, una sola unidad accesible y cerrar antes otros lectores del headset. Guarda una instantánea privada en un archivo nuevo del directorio temporal, solicita el modo opuesto y siempre intenta volver al original, incluso tras error. Compara también micrófono, escucha y mezcla. La prueba física actual falla al confirmar el cambio; la restauración al estado original apagado sí se comprobó. No habilitarlo como capacidad normal hasta resolver la diferencia de protocolo con capturas de NGENUITY.

El monitor serializa las operaciones con su lector HID. La cola lleva generación de conexión y caducidad para no aplicar acciones pendientes a una reconexión. El servicio rechaza escrituras sin la variable de diagnóstico. El controlador exige conocer encendido y estado actual, espera el reinicio del DSP, comprueba una respuesta de audio nueva por el canal de entrada y conserva la posibilidad de recuperación si no consigue confirmar la restauración.


### Procesamiento de sonido en PipeWire

`headset_dsp.rs` administra un proceso `pw-cli` que posee un `libpipewire-module-filter-chain` estéreo: seis filtros peaking por canal y ganancias de balance/compensación. Requiere `pw-cli`, `pw-dump` y `pactl`. Los controles se confirman mediante `pw-dump`. La salida física se valida por identidad USB, índice y generación; cada reproducción movida conserva su índice y generación. No se modifica el dispositivo predeterminado. Un trabajador detecta nuevas reproducciones y desconexiones; al detenerse devuelve únicamente los flujos que todavía pertenecen a su salida virtual. El proceso propietario se cierra explícitamente y utiliza `PR_SET_PDEATHSIG` en Linux para retirar el filtro si ZeroKey termina abruptamente.

Los perfiles se almacenan en `headset-audio-profiles.json` dentro del directorio de datos de la aplicación, con versión, límites y escritura atómica privada. Un archivo corrupto no se sobrescribe. El procesamiento no se reactiva automáticamente tras reiniciar.

`npm run test:dsp` genera una señal estéreo y una salida nula con identidad USB sintética; nunca dirige audio al audífono real. Verifica la atenuación de 1 kHz a −6 dB, balance, restauración de señal, persistencia de perfiles y retirada del filtro tras SIGKILL. Comprueba también que el dispositivo predeterminado y las reproducciones ajenas no cambien. Requiere un servidor PipeWire activo, herramientas Pulse/PipeWire y Python 3. Las pruebas de interfaz cubren navegación independiente, perfiles, balance y activación con comandos nativos simulados.


### Bandeja, primer inicio e inicio automático

`desktop_preferences.rs` gestiona los comandos `read_desktop_preferences` y `save_desktop_preferences`, el icono de bandeja y el cierre de la ventana. `preferences.rs` conserva la elección del primer inicio y el cierre a bandeja mediante un reemplazo atómico privado. El inicio automático se consulta al sistema; no se habilita durante el arranque de ZeroKey. Si falla el guardado, se intenta revertir el cambio del inicio automático y la visibilidad del icono. El menú Salir usa `AppHandle::exit` y conserva la limpieza del DSP en `RunEvent::Exit`.

En Linux, `autostart.rs` escribe únicamente la entrada XDG de ZeroKey dentro del directorio de configuración del usuario y respeta `Hidden=true` y la desactivación desde GNOME. La ruta del ejecutable se escapa como un argumento de Desktop Entry, incluidos espacios y porcentajes. Windows usa `tauri-plugin-autostart` desde Rust. Los comandos del plugin no se exponen al frontend. `tauri-plugin-single-instance` muestra la ventana existente cuando se intenta abrir una segunda instancia.

Referencias: [bandeja de Tauri](https://v2.tauri.app/learn/system-tray/), [inicio automático de Tauri](https://v2.tauri.app/plugin/autostart/), [XDG Autostart](https://specifications.freedesktop.org/autostart/latest/) y [argumentos Exec](https://specifications.freedesktop.org/desktop-entry/latest/exec-variables.html).

```bash
# Requiere Linux, sesión gráfica, dbus-run-session y PyGObject para Python.
npm run test:desktop
```

La prueba compila un ejecutable de desarrollo con los recursos web embebidos y usa un bus D-Bus privado, un anfitrión de bandeja simulado y directorios XDG temporales. Verifica las opciones desactivadas por defecto, registro y retirada de inicio automático, persistencia, cierre y restauración de la ventana nativa, reapertura desde una segunda instancia y reversión del inicio automático tras un error de guardado. El comprobador solo se incluye en compilaciones Linux de desarrollo y exige directorios temporales aislados. No modifica las preferencias reales de inicio de sesión ni comprueba el aspecto de la bandeja del escritorio real.

Las pruebas de Playwright cubren el primer inicio, rechazo explícito, persistencia, configuración desde otro espacio de trabajo, opciones independientes, cancelación y errores de lectura/guardado. Antes de publicar, comprueba también el menú nativo en el escritorio de destino, un ciclo real de cierre/inicio de sesión y el comportamiento en Windows.

## Integraciones Logitech sin hardware

G903/G903 HERO y G513 incluyen fixtures y límites de compatibilidad explícitos. Consulta [el flujo de integración y pruebas sin hardware](DEVICE_INTEGRATIONS.md).

## Versiones de los instaladores

`node scripts/check-release-version.mjs` comprueba que npm, Cargo, sus lockfiles y Tauri tengan la misma versión. En un tag de publicación también exige coincidencia con `v<versión>`, para evitar publicar otro tag con binarios que todavía identifican una versión antigua.
