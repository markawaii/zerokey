# ZeroKey

**Un solo lugar para configurar tus teclados. Local y sin telemetría.**

ZeroKey es una aplicación de escritorio para Linux y Windows que permite configurar teclados mecánicos compatibles mediante USB. Reúne iluminación RGB, asignación de teclas, macros y personalización de pantalla en una interfaz que se adapta a cada modelo.

El proyecto está en desarrollo. Las funciones disponibles dependen del protocolo implementado para cada dispositivo; la aplicación bloquea las operaciones que todavía no están soportadas.

[Compatibilidad](#compatibilidad) · [Instalación](#instalación) · [Primeros pasos](#primeros-pasos) · [Desarrollo](#desarrollo) · [Contribuciones](#contribuciones)

## Funciones principales

- **Varios teclados en una aplicación.** Detección USB y selección explícita desde la vista «Mis dispositivos».
- **Iluminación RGB.** Efectos, brillo, velocidad, colores por tecla, paletas y selección por grupos.
- **Asignación de teclas.** Edición de las capas principal y Fn, atajos, controles multimedia y asignación de macros.
- **Editor de macros.** Grabación dentro del área de la aplicación, edición de pulsaciones, retardos y repeticiones.
- **Pantalla del X85 Pro.** Envío de imágenes PNG/JPEG y animaciones GIF, con conversión a 128 × 128 píxeles, y sincronización del reloj.
- **Recuperación de cambios.** Historial separado por dispositivo y comprobación de identidad antes de restaurar, en los controladores que permiten leer la configuración.

Consulta la matriz siguiente antes de utilizar una función con tu teclado.

## Compatibilidad

### Dispositivos reconocidos

| Teclado | Formato | USB `VID:PID` | Protocolo |
| --- | --- | --- | --- |
| Attack Shark X85 Pro | 75 %, 81 teclas, perilla y pantalla TFT | `3151:4015` | ROYUAN YC3121 |
| GamaKay LK67 | 65 %, 67 teclas y perilla | `0461:4002` | ROYUAN YC3121 |
| Skyloong / Semitek GK61X Wired | 60 %, 61 teclas | `1ea7:0907` | Semitek GK6X |

La detección utiliza los identificadores e interfaces USB definidos en el controlador. Un nombre comercial similar no garantiza que otra revisión de hardware utilice el mismo protocolo.

### Funciones implementadas

| Función | X85 Pro | LK67 | GK61X Wired |
| --- | :---: | :---: | :---: |
| Envío de efectos RGB | Sí | Sí | Sí¹ |
| Envío de colores por tecla | Sí | Sí | Sí¹ |
| Selección de tres perfiles | Sí | Sí | Sí¹ |
| Lectura de configuración | Sí | Sí | Pendiente |
| Asignación de teclas y capa Fn | Sí | Sí | Pendiente |
| Lectura y escritura de macros | Sí | Sí | Pendiente |
| Pantalla y reloj | Sí | No aplica | No aplica |
| Exportación de configuración y deshacer | Sí | Sí | Pendiente |

**¹ Limitación del GK61X:** el controlador envía comandos de iluminación y selección de perfil, pero no lee su estado real. Los valores mostrados son una referencia mantenida por dispositivo durante la ejecución. Remapeo, macros, copias y restauración permanecen deshabilitados tanto en la interfaz como en Rust.

Esta tabla describe el soporte implementado en el código; la respuesta del hardware y la persistencia de los ajustes deben comprobarse en cada modelo y firmware.

**Conexión:** la configuración requiere cable USB. No se implementa configuración por Bluetooth ni por receptor de 2,4 GHz. La compatibilidad de macOS no está verificada.

## Instalación

Consulta los paquetes publicados en [GitHub Releases](https://github.com/markawaii/zerokey/releases). El flujo de compilación del repositorio genera estos formatos:

| Sistema | Paquetes |
| --- | --- |
| Linux | `.deb` y `.rpm` |
| Windows | `.msi` y `.exe` mediante NSIS |

Cuando una publicación incluya `SHA256SUMS.txt`, puedes utilizarlo para comprobar la integridad de los archivos descargados. Para compilar la aplicación desde el código fuente, consulta [Desarrollo](#desarrollo).

### Permisos USB en Linux

Los paquetes `.deb` y `.rpm` incluyen las reglas `udev` de ZeroKey. Después de instalar, desconecta y vuelve a conectar el teclado en modo USB.

Si la aplicación detecta el dispositivo sin permisos de acceso, utiliza **Habilitar acceso USB**. Esta acción abre el diálogo de autorización del sistema; la aplicación de escritorio puede ejecutarse como usuario normal.

Para instalar las reglas manualmente desde una copia del repositorio:

```bash
sudo install -m 644 linux/70-zerokey.rules /etc/udev/rules.d/70-zerokey.rules
sudo udevadm control --reload-rules
sudo udevadm trigger --subsystem-match=hidraw
```

Vuelve a conectar el teclado si el acceso no se actualiza inmediatamente. Las [reglas incluidas](linux/70-zerokey.rules) delimitan los permisos por identificador USB e interfaz de cada modelo.

### Windows

ZeroKey utiliza el controlador HID del sistema. Conecta el teclado por cable y abre la aplicación.

## Primeros pasos

1. Conecta un teclado compatible por USB y selecciona el modo cableado, si dispone de un selector de conexión.
2. Abre ZeroKey y elige el dispositivo en **Mis dispositivos**.
3. En Linux, habilita el acceso USB si la aplicación lo solicita.
4. Selecciona un perfil y abre la sección que quieras configurar: **Iluminación**, **Teclas**, **Macros** o **Pantalla**, según el modelo.
5. Aplica el cambio y comprueba el resultado en el teclado. En los controladores con lectura implementada, las escrituras de iluminación, mapas y macros se contrastan con la respuesta del dispositivo.

Si el teclado seleccionado se desconecta, las operaciones fallan sin cambiar automáticamente a otro dispositivo. Vuelve a **Mis dispositivos** para elegir el teclado con el que quieres continuar.

La distribución de escritura —por ejemplo, inglés, español o el acceso a la `ñ`— se configura en el sistema operativo. Es independiente del editor de asignaciones de ZeroKey.

## Copias de seguridad y recuperación

En X85 Pro y LK67, ZeroKey guarda el estado previo antes de modificar iluminación, mapas de teclas, colores, macros o perfil. Cada registro incluye la identidad del dispositivo y se guarda en un historial separado.

- **Con número de serie:** la identidad permite reconocer el mismo dispositivo entre ejecuciones.
- **Sin número de serie:** la restauración se limita a la conexión identificada y a la misma ejecución de la aplicación.
- **Copias antiguas sin identidad:** se conservan en disco y no se restauran automáticamente.
- **Cambios restaurados:** el registro se marca como utilizado después de completar la restauración, para que el siguiente deshacer avance al cambio anterior.

La exportación JSON incluye ajustes, mapas de las capas principal y Fn de los tres perfiles, colores por tecla y macros referenciadas por esos mapas. **No incluye firmware, imágenes de pantalla ni macros sin asignar.** La exportación y el historial de deshacer son mecanismos distintos; actualmente la interfaz no ofrece importación general de archivos JSON.

### Almacenamiento local

| Sistema | Directorio de datos |
| --- | --- |
| Linux | `${XDG_DATA_HOME:-~/.local/share}/io.zerokey.app/` |
| Windows | `%APPDATA%\io.zerokey.app\` |

Los historiales se almacenan dentro de `historial/`, en subdirectorios derivados de la identidad del dispositivo. Los archivos de copia y exportación se crean con permisos `0600` en Unix.

## Privacidad

ZeroKey funciona sin cuentas ni servicios externos y no incorpora telemetría ni analítica. La configuración de los teclados y los archivos de recuperación se procesan localmente.

La grabación de macros se realiza en el área de grabación de la aplicación. Las reglas USB incluidas conceden acceso a las interfaces especificadas para los modelos soportados; puedes revisarlas en [`linux/70-zerokey.rules`](linux/70-zerokey.rules).

## Desarrollo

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

El [flujo de CI](.github/workflows/ci-release.yml) contiene la lista de paquetes utilizada para compilar en Ubuntu 24.04 y la configuración de compilación para Windows.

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

## Solución de problemas

| Situación | Qué comprobar |
| --- | --- |
| El teclado no aparece | Conexión por cable, modo USB e identificador del modelo en la tabla de compatibilidad. |
| Se detecta, pero no permite abrirlo en Linux | Permisos USB; utiliza **Habilitar acceso USB** y vuelve a conectar el cable. |
| Teclas o macros están deshabilitadas en GK61X | Son funciones pendientes de implementación; no es un problema de permisos. |
| Los valores mostrados no coinciden con el GK61X | Su controlador mantiene una referencia de la sesión y no lee la configuración real. |
| No se restaura una copia anterior | Comprueba que corresponde al dispositivo; sin número de serie, solo se admiten cambios de la ejecución actual. |
| Un ajuste cambia al reconectar | Comprueba su persistencia con el modelo y firmware concretos; no se garantiza para todos los comandos. |

## Contribuciones

Puedes informar de errores o proponer mejoras en [Issues](https://github.com/markawaii/zerokey/issues) y enviar cambios mediante pull requests.

Para un problema de hardware, incluye el modelo exacto, `VID:PID`, firmware si está disponible, sistema operativo, tipo de conexión, pasos para reproducirlo y resultado esperado. Al añadir soporte para un teclado, distingue las operaciones enviadas al hardware de las que permiten lectura y confirmación; las funciones incompletas deben permanecer deshabilitadas.

Antes de abrir un pull request, ejecuta las comprobaciones correspondientes al cambio y describe qué se validó mediante pruebas y qué se comprobó en un dispositivo físico.
