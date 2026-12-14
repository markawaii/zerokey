# Integraciones sin hardware: G903 y G513

Estas integraciones son experimentales, implementadas a partir de protocolos públicos y verificadas con dispositivos sintéticos. No se conectaron ni configuraron periféricos físicos durante su desarrollo. Pasar estas pruebas no demuestra compatibilidad física, persistencia ni comportamiento del firmware.

## Alcance de esta primera versión

| Modelo | Identidad exacta | Implementación | Pendiente |
| --- | --- | --- | --- |
| Logitech G903 | ratbag `usb:046d:c086:0` (USB), `usb:046d:4067:0` (inalámbrico) | Linux con ratbagd API 2; Windows con HID++ nativo: DPI, frecuencia, perfiles, botones/atajos, batería y recuperación según capacidades informadas | Prueba física de cada conexión, botones instalados, DPI, persistencia y restauración |
| Logitech G903 HERO | ratbag `usb:046d:c091:0`, `usb:046d:4087:0` | Linux con ratbagd y Windows con HID++ nativo; identidad separada del G903 original | Misma validación física, por revisión |
| Logitech G513 | USB `046d:c33c` | Linux y Windows, HID directo: apagado, RGB estático con brillo y RGB por tecla; distribución ANSI de 104 teclas o ISO española/latinoamericana de 105 teclas elegida por el usuario | Prueba física del endpoint y RGB, revisión/firmware, variantes ISO y sus LED; validación física de las colecciones HID de Windows |

El G513 no implementa remapeo, macros, perfiles, efectos animados, lectura de configuración, copias, deshacer ni restauración. No se escriben firmware ni efectos de inicio. Los colores y ajustes mostrados son un estado local del proceso, inicialmente negro/apagado; no describen el estado inicial del teclado. Una escritura correcta solo acredita entrega al sistema operativo. Si se interrumpe un envío puede quedar una actualización parcial: vuelve a enviar el conjunto completo.

El G903 usa los valores y capacidades informados por ratbagd en Linux o por HID++ nativo en Windows, sin fijar en el controlador su cantidad de botones, perfiles o rango DPI. Las fotografías de producto y los datos de vista previa (incluidos once botones) son ilustrativos. RGB del ratón no se implementa en esta versión. El receptor USB compartido por varios productos no autoriza escrituras: la selección final requiere un modelo admitido y la identidad correspondiente al backend. Windows además verifica la unidad individual y el contenedor HID.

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
2. Añadir un descriptor explícito. Ratones: `model_spec` en `src-tauri/src/mouse.rs`. Teclados: `SUPPORTED_DEVICES` y `Protocol` en `src-tauri/src/lib.rs`, con filtro de endpoint que excluya entrada de teclado. Si el protocolo es nuevo, implementar el trait `KeyboardDriver` en un módulo de `src-tauri/src/drivers/` y devolverlo desde `Protocol::driver`; las funciones opcionales (remapeo, macros, copia) conservan su implementación por defecto, que las rechaza sin tocar el hardware. No añadir receptores compartidos a la lista final de modelos por su VID/PID solamente.
3. Declarar capacidades conservadoras en `KeyboardDriver::capabilities` (teclados) o en el descriptor del ratón; rechazar también en Rust las operaciones no implementadas. No habilitar copias/restauración cuando el controlador solo tiene una caché. Para protocolos nuevos, separar el transporte del generador de paquetes, como `src-tauri/src/logitech.rs`.
4. Añadir geometría y direcciones verificables al catálogo `src/devices.ts`. El G513 comparte `src/g513-layout.json` entre la interfaz y Rust: `slot` es un índice de color, `hid` es la dirección del LED, no un índice intercambiable.
5. Crear fixtures del protocolo y pruebas de errores, límites, dos dispositivos, desconexión y recuperación cuando exista lectura. Añadir un dispositivo de demostración y comprobar que la interfaz no muestre funciones no implementadas ni datos de otro modelo.
6. Actualizar `COMPATIBILITY.md` y someter el cambio como PR. Las integraciones son módulos revisados y compilados con ZeroKey; todavía no existe carga de plugins externos ni ejecución de controladores enviados por usuarios.
7. Un propietario del hardware completa el informe de `COMPATIBILITY.md`, por modelo/revisión/conexión. Solo entonces se cambia el estado de validación física; el resultado simulado se conserva como evidencia separada.

## Fuentes del protocolo

- [libratbag: G903](https://github.com/libratbag/libratbag/blob/master/data/devices/logitech-g903.device) y [G903 HERO](https://github.com/libratbag/libratbag/blob/master/data/devices/logitech-g903-hero.device): identidades admitidas.
- [g810-led: Keyboard.h](https://github.com/MatMoul/g810-led/blob/master/src/classes/Keyboard.h): G513 `046d:c33c` y direcciones de teclas. [Keyboard.cpp](https://github.com/MatMoul/g810-led/blob/master/src/classes/Keyboard.cpp): formato de `getKeyGroupAddress`, `setKeys` y `commit`.
- [OpenRGB: LogitechControllerDetect.cpp](https://github.com/CalcProgrammer1/OpenRGB/blob/master/Controllers/LogitechController/LogitechControllerDetect.cpp): colecciones de 20/64 bytes en página `0xff43`, usos `0x0602`/`0x0604`. Linux selecciona interfaz 1, uso `0x0602`; hidraw expone ambos reportes por la misma ruta. Windows abre `0x0602` y `0x0604` del mismo contenedor del sistema y dirige los paquetes de 20 y 64 bytes a su colección correspondiente. No hay fallback a interfaces de entrada.

## Windows: detección y configuración nativas

Desde el código preparado para 0.2.2, G513 se registra también en Windows. No necesita ratbagd: las colecciones HID de 20/64 bytes se emparejan por el Container ID de Windows, nunca solo por nombre, VID/PID o ausencia de número de serie.

G903, G903 HERO y Superlight usan `src-tauri/src/mouse_native.rs` en Windows. El transporte usa HID++ 2.0 directo, descubre los índices de funciones y consulta los slots de receptores Logitech. Un receptor compartido no autoriza cambios: el modelo lógico y la identidad individual reportados por el ratón deben coincidir. Linux conserva ratbagd.

La detección no cambia el modo del ratón. La interfaz permite activar explícitamente la memoria integrada y volver al modo del equipo. DPI, frecuencia, perfiles, asignaciones básicas y atajos se escriben sobre la configuración leída y se comprueban después. Se preservan macros nativas, G-Shift, iluminación y bytes no modificados; no se edita memoria de macros ni se crean secuencias arbitrarias en Windows. Las funciones especiales existentes se conservan, aunque su reasignación nativa aún no se ofrece.

El controlador acepta el formato de memoria 1 y perfiles 1/2/3/5, sectores de 254–256 bytes, con CRC válido y directorio de perfiles inicializado. Rechaza formatos desconocidos o memoria dañada/vacía. Si indica que la memoria no está inicializada, inicializa los perfiles integrados mediante G HUB antes de usar este controlador. Cierra otros programas de configuración durante las escrituras. Antes de cada cambio se guardan tanto el estado interpretado como los sectores originales en un archivo `.hidpp.json` junto a la copia de recuperación. No se sobrescriben sectores ROM ni se reconstruye un perfil omitiendo campos desconocidos.

Las pruebas nativas envían reportes reales de protocolo contra un emulador en memoria: respuestas ajenas o atrasadas, CRC, sectores de 255/256 bytes, desconexión, cambios ignorados, cambios concurrentes, atajos, perfiles, modo y deshacer. El runner Windows de empaquetado ejecuta estas pruebas y las del G513 antes de generar instaladores. Esta evidencia sigue siendo simulada; la validación con los periféricos físicos en Windows está pendiente.

Para comprobar desde Linux que también se compila la ruta Windows:

```sh
rustup target add x86_64-pc-windows-gnu
cargo check --manifest-path src-tauri/Cargo.toml --target x86_64-pc-windows-gnu --no-default-features --tests --locked
```

Referencias de los formatos, sin importar ni relicenciar código externo: [Logitech HID++ 2.0](https://lekensteyn.nl/files/logitech/logitech_hidpp_2.0_specification_draft_2012-06-04.pdf), [libratbag, funciones 0x8100/0x2201/0x8060](https://github.com/libratbag/libratbag/blob/master/src/hidpp20.c) y [descripción de perfiles integrados de Solaar](https://pwr-solaar.github.io/Solaar/capabilities/).

## Distribución física del G513

El identificador USB registrado no distingue de forma fiable las leyendas regionales de cada unidad. ZeroKey muestra la distribución como **sin confirmar** hasta elegirla en la vista del teclado. El selector ofrece inglés (US) ANSI, español de España ISO y español latinoamericano ISO; se guarda localmente por identidad del teclado y es independiente del idioma de la aplicación. Las variantes ISO se muestran como esquema, con Enter alto, Shift izquierdo corto, Ñ y la tecla adicional. La foto disponible corresponde a ANSI. Cambiar la selección no envía comandos al teclado.

Los envíos RGB ISO usan la dirección HID `0x32` en la posición situada junto a Enter y `0x64` para la tecla ISO adicional, conservando los índices RGB existentes y reservando el 104 para la tecla adicional. ANSI conserva sus paquetes anteriores. La geometría y la codificación se comprueban con pruebas sintéticas; la identificación automática de la variante física y la confirmación sobre un G513 ISO real siguen pendientes.

## G903 detectado con error de lectura

Un G903 detectado permanece en su vista si falla la lectura de perfiles o una consulta de estado. Se muestra el error del controlador y **Reintentar**. Los controles permanecen deshabilitados hasta obtener una lectura válida. La aplicación no cambia el modo del ratón ni inicializa perfiles para abrir la vista. Los casos de cable USB y receptor se prueban por separado en la interfaz de producción con comandos simulados; no constituyen una prueba física.
