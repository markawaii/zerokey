# ZeroKey 0.2.4

## Cambios

- Interfaz: el inspector de iluminación, teclas y macros usa todo el ancho del panel (selector de efecto, lista, fila Multicolor/color, sliders y sus marcas). El teclado escala al lienzo disponible manteniendo la proporción, y los diagramas de GK61X y LK67 ya no dejan una franja vacía bajo las teclas.
- Pie de página fijo con la versión de ZeroKey y el enlace al repositorio. La versión bajo el logo y el botón de GitHub de la barra superior se retiran.
- Traducciones: PRINCIPAL, Volumen, Ayuda, Compatibilidad y Multimedia aparecían en español con la interfaz en inglés. El aviso de cambio de perfil usa la frase traducida completa.
- Estados: los selectores de asignación de teclas se bloquean durante una operación en curso, y los botones Efectos/Por tecla y Principal/Capa Fn también mientras se graba una macro. Al cambiar de teclado ya no se arrastran la capa Fn ni la ranura de macro del anterior.
- Accesibilidad: el selector de imagen de la pantalla TFT se puede usar con el teclado; las pestañas de dispositivo y los botones segmentados anuncian su estado. El botón secundario deshabilitado tiene contraste legible.
- Interno: `App.svelte` dividido en componentes con la lógica del teclado en `KeyboardSession`; contrato `KeyboardDriver` para los protocolos YC3121, Semitek GK6x y Logitech G513; el código del audífono ya no se cierra con `unwrap()` ante respuestas inesperadas; se eliminan reglas CSS sin uso.

## Validación y límites

Las suites de Rust, TypeScript e interfaz (Playwright) pasan en CI. Las pruebas de interfaz usan el servicio simulado y comprueban dimensiones entre 1060×600 y 1920×1080; no acreditan funcionamiento físico. Los cambios de esta versión no se probaron con hardware real.

El remapeo y las macros siguen sin implementarse en GK61X y G513. Siguen vigentes los límites de la [0.2.3](RELEASE_0.2.3.md): G903 experimental, distribuciones ISO del G513 sin comprobación física de sus LED y actualización manual de ZeroKey.
