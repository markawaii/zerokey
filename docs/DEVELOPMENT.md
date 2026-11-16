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
src-tauri/src/lib.rs    Detección USB y controladores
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
