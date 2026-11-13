# ZeroKey 0.2 — aplicación para Linux / Fedora

Aplicación de escritorio local con Rust, Tauri 2, Svelte 5 y TypeScript. Diseñada para ofrecer una alternativa universal, ligera y con **cero telemetría** al software privativo de teclados mecánicos.

Soporte inicial para **Attack Shark X85 Pro YC3121**, USB `3151:4015`, ID interno `1724`. Probada en Fedora 45 con firmware 1.04.

## Qué puedes configurar

- **Iluminación por tecla:** selecciona una o varias teclas, usa Shift + clic para ampliar la selección, pinta colores, selecciona WASD/fila F/todas, o usa una de las cuatro paletas. Los cambios solo se envían al pulsar Guardar en el teclado.
- **Efectos:** efecto global, color, multicolor, brillo y velocidad. Restauración de la iluminación de inicio de la sesión.
- **Teclas:** asignación por tecla en capa principal y Fn, para cada uno de los tres perfiles. Permite teclas, atajos de hasta dos modificadores y una tecla, multimedia, botones de ratón, macros y desactivación. La tecla Fn principal se conserva como acceso a las funciones del teclado.
- **Macros:** 50 ranuras de 256 bytes. Editor de eventos de pulsar/soltar y tiempos de espera, repetición, incorporación manual de pulsaciones y grabación de teclado únicamente dentro del cuadro enfocado de la aplicación. Las macros deben soltar todas las teclas al terminar. Se asignan a teclas desde Teclas, con reproducción por repeticiones, alternancia o mientras se mantiene la tecla.
- **Pantalla:** selección de PNG/JPEG/GIF locales, ajuste centrado a 128 × 128, cinco ranuras, envío con progreso y sincronización puntual de fecha/hora. Máximo 5 MB y 20 fotogramas por GIF. El valor de intervalo se envía al teclado como parámetro nativo 1–255; valores mayores ralentizan la animación. El protocolo se contrastó con el controlador oficial, pero la transferencia de imágenes sigue pendiente de validación visual en esta unidad. No se envían imágenes hasta pulsar explícitamente Enviar a la pantalla.
- **Perfiles:** cambio entre los tres perfiles internos.
- **Copias:** exportación parcial de mapas, Fn, colores y macros asignadas. No incluye firmware ni imágenes de pantalla.

La vista del teclado usa las posiciones, tamaños y correspondencias de las **81 teclas** de la definición X85 Pro del programa oficial. Incluye la perilla y la pantalla en sus posiciones físicas. La combinación gris/amarillo es una representación de referencia; la pantalla dibujada no es una captura del contenido actual del dispositivo. La perilla es una representación visual, no un editor de sus funciones.

## Instalar y abrir

En Fedora, instala el RPM 0.2 con el gestor de software o con `sudo dnf install /ruta/al/paquete.rpm`. Después abre **ZeroKey** desde el menú de aplicaciones. No necesita Node, npm, Python, navegador, servidor local ni acceso a internet para funcionar.

El RPM incluye el ejecutable, iconos, acceso en el menú y una regla udev limitada a la interfaz de configuración USB 2. Si lo instalas en otro equipo, reconecta el cable tras instalar. La aplicación se ejecuta como usuario normal. El paquete es una compilación de prototipo en perfil de depuración.

Para desinstalar, usa el gestor de software o `sudo dnf remove zerokey` (el nombre exacto puede consultarse con `rpm -qf /usr/bin/zerokey`). Reconecta el cable tras desinstalar para reevaluar permisos. Las copias personales no se borran.

## Copias automáticas y deshacer

Antes de guardar mapas, macros, colores o cambiar de perfil se conserva el estado previo en un archivo privado. Deshacer último cambio restaura esa referencia y verifica la lectura. El historial se conserva entre ejecuciones; este prototipo restaura el último cambio guardado, no ofrece todavía un navegador de todas las versiones.

Los datos se guardan en `$XDG_DATA_HOME/io.zerokey.app/`, normalmente `~/.local/share/io.zerokey.app/`. Las copias exportadas están en `copias/`, las referencias de deshacer en `historial/` y las referencias de iluminación global en archivos `iluminacion-original-*.json`. Se crean con modo 0600. La ruta de la copia exportada se muestra en pantalla.

La pantalla del teclado no ofrece en este protocolo una lectura de su imagen anterior. Enviar una imagen reemplaza el contenido de la ranura seleccionada y no puede incluirse en Deshacer. La aplicación lo indica antes del envío.

## Privacidad

No se incorporaron cuentas, analítica, anuncios, sincronización, comprobaciones de actualización ni envío de pulsaciones. El código HID no lee interfaces de entrada. La grabación de macros solo escucha eventos del cuadro enfocado mientras se activa Grabar. Los recursos y fuentes son locales. La CSP del paquete restringe conexiones al IPC de Tauri y permite imágenes locales de la selección de archivos.

Las pruebas de interfaz no observaron solicitudes a dominios externos. Esto no equivale a una auditoría exhaustiva de las dependencias. No hay un servicio residente aparte de la ventana de la aplicación.

## Verificación realizada

- Compilación de Svelte/TypeScript sin errores ni advertencias.
- Seis pruebas unitarias Rust: listas de comandos y páginas, checksum/paquetes, colores activos, codificación de macros y límites, matrices, RGB565 y transparencia.
- Pruebas físicas con lectura de confirmación: reasignación temporal F12/F13, asignación Fn, escritura y restauración de una macro sin ejecutarla, colores por tecla y selección de perfil. Se restauraron todos los datos originales después de cada prueba.
- Pruebas de interfaz con datos de ejemplo: selección WASD, pincel, guardado, asignación de atajo, edición/grabación/parada de macro, controles de pantalla, ventanas amplias y estrechas y ausencia de puente nativo.
- La pantalla tiene pruebas de formato de imagen y protocolo contrastado, pero todavía no una confirmación física de imagen/GIF ni del reloj.

No se actualiza firmware ni se restablece de fábrica. No se implementa comunicación inalámbrica, información del sistema en pantalla, importación de copias completas, movimientos de ratón en el editor de macros ni iluminación animada personalizada fotograma por fotograma. Las macros originales que el editor no interpreta se conservan intactas hasta elegir Nueva secuencia explícitamente.

## Desarrollo

```bash
npm ci
npm run desktop
npm run build
cd src-tauri
cargo test --no-default-features
cargo run --no-default-features --example probe
```

Empaquetado: `npm run tauri -- build --debug --bundles rpm`. Las dependencias se fijan en ambos archivos de bloqueo.

La vista `http://127.0.0.1:1420/?preview=1` usa datos de ejemplo identificados y nunca accede al hardware. Sin esa opción, un navegador normal muestra que requiere la aplicación nativa.
