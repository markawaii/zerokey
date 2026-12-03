# Propuestas de diseño · Notas acumuladas

## Ronda 3 · Fotos reales de dispositivos + Eliminación de sección inferior
Archivo actualizado: `design/propuestas/02-consola-flujo.html`.

### Decisiones cerradas con el usuario
1. **Eliminada la franja inferior completa**: Se quitaron tanto la leyenda de atajos (`Clic`, `Shift`, `Ctrl Z`) como el cajón de `Registro de transporte local`. Resultado: ~160 px extra de altura vertical; vistas como `Dispositivo y copias`, `Superlight` y `Cloud Flight S` caben enteras a `1440×900` sin scroll vertical.
2. **Cómo conviven las imágenes reales (`src/assets/*-cutout.png`) con el estilo Consola**:
   - **Hub de dispositivos**: Cada tarjeta muestra la foto recortada real del periférico sobre un pedestal oscuro punteado (`--well` + iluminación radial suave); los desconectados atenúan ligeramente la saturación (`grayscale(.35)`) y recuperan el color al pasar el cursor.
   - **Teclado (X85 Pro)**: Conmutador `Esquema | Foto real` en la cabecera de Iluminación. `Esquema` prioriza legibilidad de color LED sobre fondo negro; `Foto real` muestra el recorte fotográfico real (y en Svelte conserva las áreas clicables de `x85-photo-layout.json`).
   - **Vista de Dispositivo, Superlight y Cloud Flight S**: Columna/pedestal de identidad con la foto real recortada (incluyendo el selector `Negro | Blanco` del Superlight) acompañada de telemetría monoespaciada.

### Verificación en navegador
- Revisado en Chrome a `1440×900`, con las 5 imágenes reales cargadas desde `../../src/assets/` (`naturalWidth > 1200 px`) y `0` errores/advertencias de consola.
- Pendiente para cuando se pase a código real: anchos `< 1100 px`, idioma inglés (`en`), empaquetar `IBM Plex Sans` e `IBM Plex Mono` localmente en el proyecto y redactar `DESIGN.md`.
