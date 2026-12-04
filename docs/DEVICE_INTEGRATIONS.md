# Integraciones sin hardware: G903 y G513

Estas integraciones son experimentales, implementadas a partir de protocolos públicos y verificadas con dispositivos sintéticos. No se conectaron ni configuraron periféricos físicos durante su desarrollo. Pasar estas pruebas no demuestra compatibilidad física, persistencia ni comportamiento del firmware.

## Alcance de esta primera versión

| Modelo | Identidad exacta | Implementación | Pendiente |
| --- | --- | --- | --- |
| Logitech G903 | ratbag `usb:046d:c086:0` (USB), `usb:046d:4067:0` (inalámbrico) | Linux, ratbagd API 2: DPI, frecuencia, perfiles, botones/atajos, batería y recuperación local según capacidades publicadas por el servicio | Prueba física de cada conexión, botones instalados, DPI, persistencia y restauración |
| Logitech G903 HERO | ratbag `usb:046d:c091:0`, `usb:046d:4087:0` | Mismo adaptador; identidad de modelo separada del G903 original | Misma validación física, por revisión |
| Logitech G513 | USB `046d:c33c` | Linux, HID directo: apagado, RGB estático con brillo y RGB por tecla; distribución ANSI de 104 teclas | Prueba física del endpoint y RGB, revisión/firmware, variantes ISO; Windows requiere manejar las colecciones HID por separado |

El G513 no implementa remapeo, macros, perfiles, efectos animados, lectura de configuración, copias, deshacer ni restauración. No se escriben firmware ni efectos de inicio. Los colores y ajustes mostrados son un estado local del proceso, inicialmente negro/apagado; no describen el estado inicial del teclado. Una escritura correcta solo acredita entrega al sistema operativo. Si se interrumpe un envío puede quedar una actualización parcial: vuelve a enviar el conjunto completo.

El G903 usa los valores y capacidades informados por ratbagd, sin fijar en el controlador su cantidad de botones, perfiles o rango DPI. El dibujo del G903 es un esquema; los datos de vista previa (incluidos once botones) son ilustrativos. RGB del ratón no se implementa en esta versión. El receptor USB compartido por varios productos no autoriza escrituras: la selección final requiere una identidad ratbag admitida y la misma generación del servicio y de la conexión.

## Probar la interfaz sin conectar nada

```sh
npm install
npm run dev
```

Abre `http://127.0.0.1:5173/?preview=1`. Selecciona **G903** o **G513**. La vista previa permite interactuar con controles simulados en memoria, sin invocar HID ni D-Bus. Los valores no persisten y no representan mediciones. En desarrollo sin `preview=1`, el catálogo de dispositivos desconectados es de solo lectura. En producción se oculta ese catálogo; el parámetro explícito `preview=1` sigue disponible.

## Pruebas reproducibles

```sh
# G513: transporte grabador, paquetes y errores; ningún HID físico
cargo test --manifest-path src-tauri/Cargo.toml --no-default-features --locked --lib
# G903 y HERO: cliente D-Bus real contra servicio falso y sysfs sintético
npm run test:mouse
# Interfaz, selección y funciones deshabilitadas
npm run build
npx playwright test tests/ui/logitech.spec.ts tests/ui/devices.spec.ts
```

La prueba del ratón necesita `dbus-run-session` y Python con GIO (`python3-gi` en Debian/Ubuntu, `python3-gobject` en Fedora). Usa un bus privado, invalida la dirección del bus de sistema y separa archivos por caso. Ejecuta cambios y sus inversos, errores de escritura, cambios ignorados y sustitución de conexión. No necesita ratbagd instalado ni conectado al sistema real.

Las pruebas del G513 usan `logitech::OutputTransport`: comprueban reportes de 64 bytes, bloques de hasta catorce teclas, direcciones HID únicas, modificadores/numpad y commit de 20 bytes. Rechazan tamaños inválidos, reportes cortos y desconexiones antes de continuar con el commit. La prueba no emula firmware ni confirma luz visible.

## Añadir otro dispositivo mediante una contribución

1. Documentar VID/PID, revisión, transporte, endpoint y fuentes del protocolo. Distinguir evidencia pública, supuestos y observaciones físicas. No reutilizar paquetes de otro fabricante por semejanza visual.
2. Añadir un descriptor explícito. Ratones: `model_spec` en `src-tauri/src/mouse.rs`. Teclados: `SUPPORTED_DEVICES` y `Protocol` en `src-tauri/src/lib.rs`, con filtro de endpoint que excluya entrada de teclado. No añadir receptores compartidos a la lista final de modelos por su VID/PID solamente.
3. Declarar capacidades conservadoras en `safety.rs`; rechazar también en Rust las operaciones no implementadas. No habilitar copias/restauración cuando el controlador solo tiene una caché. Para protocolos nuevos, separar el transporte del generador de paquetes, como `src-tauri/src/logitech.rs`.
4. Añadir geometría y direcciones verificables al catálogo `src/devices.ts`. El G513 comparte `src/g513-layout.json` entre la interfaz y Rust: `slot` es un índice de color, `hid` es la dirección del LED, no un índice intercambiable.
5. Crear fixtures del protocolo y pruebas de errores, límites, dos dispositivos, desconexión y recuperación cuando exista lectura. Añadir un dispositivo de demostración y comprobar que la interfaz no muestre funciones no implementadas ni datos de otro modelo.
6. Actualizar `COMPATIBILITY.md` y someter el cambio como PR. Las integraciones son módulos revisados y compilados con ZeroKey; todavía no existe carga de plugins externos ni ejecución de controladores enviados por usuarios.
7. Un propietario del hardware completa el informe de `COMPATIBILITY.md`, por modelo/revisión/conexión. Solo entonces se cambia el estado de validación física; el resultado simulado se conserva como evidencia separada.

## Fuentes del protocolo

- [libratbag: G903](https://github.com/libratbag/libratbag/blob/master/data/devices/logitech-g903.device) y [G903 HERO](https://github.com/libratbag/libratbag/blob/master/data/devices/logitech-g903-hero.device): identidades admitidas.
- [g810-led: Keyboard.h](https://github.com/MatMoul/g810-led/blob/master/src/classes/Keyboard.h): G513 `046d:c33c` y direcciones de teclas. [Keyboard.cpp](https://github.com/MatMoul/g810-led/blob/master/src/classes/Keyboard.cpp): formato de `getKeyGroupAddress`, `setKeys` y `commit`.
- [OpenRGB: LogitechControllerDetect.cpp](https://github.com/CalcProgrammer1/OpenRGB/blob/master/Controllers/LogitechController/LogitechControllerDetect.cpp): colecciones de 20/64 bytes en página `0xff43`, usos `0x0602`/`0x0604`. Esta implementación Linux selecciona interfaz 1, uso `0x0602`; hidraw expone ambos reportes por la misma ruta. No hay fallback a interfaces de entrada.
