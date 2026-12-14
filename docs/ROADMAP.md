# Hoja de ruta de ZeroKey

Plan propuesto el 16 de noviembre de 2026. Los hitos describen trabajo pendiente; no son anuncios de compatibilidad ni compromisos de entrega.

## Objetivo

Convertir ZeroKey en una aplicación mantenible para configurar periféricos de varias marcas y facilitar que usuarios y fabricantes incorporen dispositivos, documentación y funciones mediante contribuciones públicas.

La primera etapa se centra en teclados y ratones. Linux es el entorno de referencia de las pruebas físicas actuales. La validación en Windows se registra por separado; el ratón mediante ratbagd sigue siendo una integración de Linux. macOS y nuevas categorías se evaluarán cuando haya equipo y colaboradores para mantenerlos.

Supuestos: un mantenedor principal, hardware limitado y colaboradores voluntarios. El horizonte inicial es de 8–12 semanas de trabajo sostenido, sujeto a disponibilidad y dificultad de los protocolos. Los criterios de salida tienen prioridad sobre las fechas.

## Punto de partida y carencias observadas

| Área | Evidencia disponible | Qué falta |
| --- | --- | --- |
| X85 Pro | Pruebas físicas por USB durante el desarrollo; mapa RGB confirmado por el usuario | Convertir esas comprobaciones en una ficha reproducible por función, firmware y SO; probar persistencia y recuperación de forma sistemática |
| Superlight de primera generación | Lectura física por USB, batería local y prueba real de frecuencia 1000 → 500 → 1000 Hz, con restauración de todos los perfiles | Receptor inalámbrico; pruebas físicas independientes de DPI, botones, atajos, perfiles y deshacer; segunda unidad |
| GamaKay LK67 | Soporte implementado en código | Documentar evidencia física independiente antes de presentarlo como verificado |
| GK61X Wired | Envío de RGB y selección de perfil implementados, sin lectura de confirmación | Validación física por revisión; investigar lectura y funciones restantes sin habilitarlas anticipadamente |
| Calidad | CI de compilación y pruebas Rust/TypeScript; comprobaciones locales de interfaz y servicio simulado | Versionar las pruebas de interfaz y hacerlas portables; eliminar la dependencia de hardware real del fixture D-Bus de pruebas |
| Colaboración | Repositorio, licencia MIT, guías de uso y desarrollo | Revisión de condiciones de terceros, guía de contribución, plantillas de solicitudes y reglas de revisión |
| Mantenimiento | Contrato `KeyboardDriver` para los tres protocolos de teclado; `App.svelte` dividido en componentes; módulo de ratón aparte | Extender el contrato a ratones y audífonos |

El archivo `src/assets/octicons-LICENSE` corresponde al icono de GitHub; no sustituye una licencia del código de ZeroKey. El código de ZeroKey se publica bajo la [licencia MIT](../LICENSE); los avisos y excepciones se detallan en [THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md). Las fotos de producto requieren su propia procedencia y condiciones de uso.

## Secuencia de trabajo

| Fase | Ventana orientativa | Resultado esperado | Condición de salida |
| --- | --- | --- | --- |
| 1. Base pública y validación | Semanas 1–2 | Repositorio preparado para recibir aportes y estado de soporte preciso | Licencia elegida, guía para contribuir y matriz de evidencia publicadas; pruebas de instalación y dispositivos actuales registradas |
| 2. Facilitar nuevos controladores | Semanas 2–4 | Añadir un dispositivo sin modificar toda la aplicación | Contrato de controlador, capacidades por función y un ejemplo documentado, ejercitados con los dispositivos actuales |
| 3. Compatibilidad piloto | Semanas 4–8 | Primeros modelos adicionales con evidencia real | Objetivo: un teclado y un ratón nuevos, con lectura/escritura y funciones comprobadas según lo que realmente permitan |
| 4. Comunidad y colaboración con marcas | Preparación desde semana 1; pilotos desde semanas 4–8 | Usuarios prueban hardware y fabricantes pueden aportar muestras, documentación o código | Solicitud de dispositivo reproducible; paquete de colaboración listo; primer piloto técnico cuando una marca acepte |
| 5. Consolidación | Semanas 8–12 | Publicación estable de alcance limitado y mantenimiento sostenible | Release reproducible, cambios documentados, responsables de soporte y ninguna regresión crítica conocida en las funciones anunciadas |

Las fases se solapan: se puede recoger interés de usuarios y marcas desde el inicio. Los acuerdos y aportes externos dependen de terceros y no se cuentan como entregas garantizadas.

## 1. Preparar el proyecto para recibir contribuciones

- Mantener la licencia MIT publicada; revisar las condiciones de las dependencias y separar las de las imágenes. No copiar controladores de otros proyectos sin revisar su licencia.
- Crear `CONTRIBUTING.md` en inglés, con referencia breve en español: instalación, pruebas, estructura, propuesta de cambios y criterios para aceptar un dispositivo.
- Añadir plantillas de issue para error, solicitud de dispositivo, resultado de prueba y propuesta de fabricante; una plantilla de PR debe exigir alcance y evidencia de validación.
- Publicar un canal de contacto para fabricantes y responsables de revisión. Mantener la dirección de envío de hardware fuera del repositorio público.
- Introducir una matriz de compatibilidad por modelo exacto, revisión/firmware, conexión, SO y función. Distinguir **implementado**, **verificado físicamente**, **confirmado por otra persona** y **pendiente**.
- Crear un protocolo de prueba: leer estado inicial, guardar copia, cambiar una función, comprobar respuesta, restaurar y comparar. Registrar si el ajuste persiste tras reiniciar o reconectar.
- Incorporar a CI las pruebas locales de interfaz: conexión/desconexión, selección del dispositivo, bloqueo de funciones, recuperación, idiomas, instalación y tamaño mínimo de ventana.
- Hacer que el fixture D-Bus pueda ejecutarse sin un Superlight conectado, manteniendo la validación estricta de identidad en producción. Comprobar explícitamente las dependencias de cada job de empaquetado.

**Entrega:** una versión preliminar con instrucciones breves, evidencia repetible y una lista pública de limitaciones. El catálogo de desarrollo y las simulaciones no cuentan como dispositivos probados.

## 2. Facilitar aportes técnicos de usuarios y marcas

Definir un contrato interno para descubrimiento, identidad del dispositivo, capacidades, lectura, cambios y recuperación. El backend debe validar acciones y límites; la interfaz solo muestra las funciones disponibles. Un modelo no debe heredar funciones únicamente por pertenecer a la misma marca.

Separar la interfaz de selección de dispositivos, teclado, iluminación, macros y pantalla. Mantener una ruta para añadir descriptores y controladores sin ampliar continuamente `App.svelte`. Empezar con módulos integrados y PR revisadas; evaluar un sistema de plugins externos solo cuando exista una necesidad demostrada.

Preparar un ejemplo de incorporación que incluya identificación VID:PID e interfaz HID, revisión conocida, capacidades, mensajes del protocolo, fixture, pruebas de error y ficha de validación. Las imágenes deben identificar el modelo correcto o quedar documentadas como ilustrativas; no sirven como prueba de compatibilidad.

**Entrega:** guía «Añadir un dispositivo» que otra persona pueda seguir y una contribución pequeña completada siguiendo esa guía.

## 3. Ampliar compatibilidad por familias

| Ruta | Prioridad | Trabajo propuesto |
| --- | --- | --- |
| Ratones mediante ratbagd | Alta | Sustituir gradualmente la restricción específica del Superlight por adaptadores guiados por capacidades y una lista de modelos validados. Probar una familia adicional, errores y recuperación. Que ratbagd enumere un ratón no prueba todas sus funciones en ZeroKey. |
| Teclados con los protocolos existentes | Alta | Investigar modelos cercanos a los controladores YC3121 y Semitek ya implementados. Validar interfaz, comandos y memoria por modelo y revisión; un VID:PID parecido no basta. |
| Dispositivos documentados por un fabricante | Alta cuando haya documentación y muestra | Acordar un único modelo y un conjunto inicial de funciones; incorporar datos y pruebas del fabricante por PR. |
| QMK/VIA u otros protocolos documentados | Evaluación posterior | Revisar la interfaz de configuración disponible, las licencias y el coste de mantenimiento antes de comprometer soporte. No asumir compatibilidad universal. |
| Integración RGB con OpenRGB | Evaluación opcional | Estudiar su SDK como una vía para iluminación adicional, con configuración local explícita y coordinación del acceso al dispositivo. No equivale a remapeo o macros. |
| Auriculares y otras categorías | Posterior | Abrir una línea nueva cuando teclados y ratones tengan un proceso de mantenimiento sólido y alguien responsable de esa categoría. |

Elegir los dos primeros modelos nuevos con esta puntuación interna: hardware disponible 0–3, reutilización de protocolo 0–3, demanda de usuarios 0–2 y colaborador técnico identificado 0–2. Priorizar mayor puntuación. Sin unidad física o persona que pueda ejecutar las pruebas, la solicitud permanece en investigación.

Mantener como máximo dos incorporaciones activas a la vez. Empezar por una mejora comprobable —por ejemplo, lectura de estado y DPI— y ampliar sus capacidades con pruebas específicas.

## 4. Programa de colaboración con fabricantes

### Qué solicitar

| Aporte | Petición concreta | Resultado que facilita |
| --- | --- | --- |
| Hardware | Una unidad de un modelo acordado, receptor y cable, firmware/revisión identificados | Desarrollo, pruebas físicas y regresiones posteriores |
| Documentación | Protocolo HID, descriptores, límites, persistencia, códigos de error y condiciones de uso de esa información | Implementación verificable y menor dependencia de ingeniería inversa |
| Ingeniería | Una persona técnica de contacto y PRs pequeñas con pruebas | Incorporación de funciones y respuesta a cambios de firmware |
| Validación | Repetir la ficha en otras revisiones y comunicar cambios de firmware o IDs | Compatibilidad más precisa y detección de regresiones |
| Presentación | Fotos del modelo y autorización para utilizarlas en la aplicación | Identificación visual coherente |

Aceptar distintos niveles de participación: aportar una muestra, documentación, pruebas o código. El envío de hardware no implica una fecha garantizada ni una declaración de soporte. Publicar el reconocimiento del aporte con consentimiento y describir quién implementó y quién verificó cada función.

### Primeras conversaciones

- **Attack Shark:** presentar el caso del X85 Pro y proponer validar otro modelo de protocolo cercano o una revisión adicional.
- **GamaKay y Skyloong:** proponer convertir el soporte existente en código en compatibilidad comprobada sobre unidades concretas.
- **Ecosistema de ratones/ratbagd:** colaborar primero con usuarios y mantenedores del controlador existente; preparar una propuesta a marcas sobre resultados reales.

Esta lista es una prioridad sugerida por el trabajo ya realizado. No hay acuerdos ni interés confirmado de estas empresas.

### Qué ofrecer y cómo revisar aportes

Ofrecer una integración pública con alcance acordado, ficha de compatibilidad, instrucciones para usuarios y reconocimiento de contribuciones. La propuesta de valor es facilitar el uso y mantenimiento de sus periféricos en Linux; los resultados iniciales deben demostrarlo.

Las aportaciones pasan por issue técnico, PR, revisión, pruebas automáticas y validación física. Para un controlador nuevo se requiere evidencia en el hardware correspondiente; una corrección de documentación no necesita disponer de él. El mantenedor conserva la decisión sobre la arquitectura y las versiones publicadas. Mantener el procesamiento local y la ausencia de telemetría como principios del proyecto.

Antes de recibir cada unidad, registrar si es préstamo o donación, quién cubre envío/devolución, el alcance del piloto y la disponibilidad para futuras pruebas. Buscar documentación utilizable para una implementación pública y redistribuible; revisar por separado cualquier restricción antes de aceptarla.

### Material para presentar ZeroKey

Preparar una página breve en inglés, un vídeo de 60–90 segundos mostrando aplicación y hardware, enlace a una release, matriz de pruebas y guía de contribución. Incluir un modelo deseado y una petición concreta de unidad, documentación y contacto técnico.

Borrador de primer mensaje, para adaptar y revisar antes de enviar:

> Hello, I maintain ZeroKey, a local desktop application for configuring keyboards and mice. We have tested the Attack Shark X85 Pro and the first-generation Logitech Superlight over USB during development, and are building a documented device-support process. We would like to explore a pilot for [exact model and revision], initially covering [specific features]. Would your engineering team be open to providing a test unit, its receiver/cable, protocol documentation and a technical contact? The integration would be developed through public pull requests with a published compatibility report. Repository: https://github.com/markawaii/zerokey

## 5. Comunidad y mantenimiento

- Conseguir primero un grupo pequeño de personas que prueben unidades concretas: objetivo inicial de cinco probadores externos, sin convertirlo en requisito para empezar.
- Crear un diagnóstico de solo lectura que el usuario pueda revisar y exportar: modelo, IDs, firmware cuando se conozca, sistema, conexión, capacidades y errores pertinentes. Excluir números de serie y rutas personales por defecto; no enviar nada automáticamente.
- Mantener una lista de hardware buscado, pruebas pendientes y tareas aptas para una primera contribución. Evitar que todas las colaboraciones requieran ingeniería inversa.
- Registrar el origen del hardware y el responsable de repetir las pruebas. Reservar tiempo para mantener modelos anteriores y revisar PRs, no solo para añadir nuevos.
- Informar a proyectos de los que dependemos de los fallos y mejoras de sus controladores cuando corresponda. Medir periódicamente qué dependencias y versiones se han probado.
- Mantener las guías para usuarios breves; las limitaciones técnicas, protocolos y resultados detallados pertenecen a la documentación y fichas de soporte.

## Entregas de software y avance

### Entrega 1 — Base implementada y comprobada localmente

- [x] Hacer portable la prueba D-Bus del ratón con HID/sysfs sintéticos y bus privado, sin debilitar la identidad en producción.
- [x] Versionar pruebas de interfaz para desarrollo y producción: selección, desconexión, solo lectura, idiomas, cabeceras y selección RGB.
- [x] Configurar CI para ejecutar ambas suites y conservar evidencia de interfaz.
- [x] Confirmar la primera ejecución de estas nuevas comprobaciones en GitHub Actions.
- [x] Preparar [guía de contribución](../CONTRIBUTING.md), plantillas y [matriz de evidencia](COMPATIBILITY.md).

**Validación local (2026-11-16):** compilación web sin errores ni advertencias, 27 pruebas Rust, 9 TypeScript, 10 de interfaz y una integración D-Bus aislada superadas. Chromium local seleccionado con la variable documentada; CI instala su versión correspondiente. No se ejecutaron escrituras en hardware para esta entrega.

**Cierre:** comandos documentados que pasan sin periféricos y estado de soporte explícito. La licencia MIT está publicada; las imágenes y otros materiales de terceros conservan sus condiciones propias.

### Entrega 2 — Capacidades y contrato de controladores

1. Inventariar funciones y separar disponibilidad, lectura, escritura y confirmación; incluir pantalla, perfiles, recuperación, DPI y frecuencia.
2. Introducir un contrato interno mínimo en Rust para identidad, capacidades, lectura, validación, aplicación y recuperación. Empezar con los protocolos actuales y mantener el registro estático de modelos.
3. Añadir pruebas que impidan anunciar funciones que un controlador no implementa. Adaptar la interfaz de forma gradual y mantener sus flujos existentes.

**Estado (2026-12-14):** contrato `KeyboardDriver` en `src-tauri/src/drivers/` implementado por YC3121, Semitek GK6x y Logitech G513, con capacidades por driver y pruebas (PR #3). Pendiente: inventario completo de funciones (pantalla, DPI, frecuencia) y extender el contrato a ratones.

**Cierre:** dos protocolos existentes cumplen el contrato y pasan las regresiones; un dispositivo puede añadirse con un descriptor/controlador y pruebas, sin condiciones específicas repartidas por la interfaz. No requiere un SDK ni plugins binarios externos.

### Entrega 3 — Mantenimiento y diagnóstico

- [x] Extraer de `App.svelte` el hub y después los espacios de teclado/iluminación/pantalla, en cambios pequeños con las mismas pruebas. Hecho en PR #2 (componentes y `KeyboardSession`).
- [x] Añadir un diagnóstico exportable de solo lectura, sin números de serie ni rutas personales por defecto y sin envío automático. Publicado en 0.2.3.
- [ ] Revisar cierre/reinicio durante escrituras y recuperación de errores, con pruebas de fallos e interrupciones antes de ampliar funciones.

**Cierre:** responsabilidades separadas, diagnóstico revisable y comportamiento de interrupciones documentado y probado. Las pruebas nativas siguen siendo independientes de las de navegador.

### Entrega 4 — Pilotos de compatibilidad y fabricantes

- Crear una guía de incorporación y un ejemplo basado en un controlador existente.
- Seleccionar un teclado y un ratón adicionales según disponibilidad, reutilización de protocolo, demanda y responsable de pruebas.
- Preparar una presentación breve en inglés con la evidencia real y una petición concreta de documentación, muestra o contribución técnica.

**Cierre de preparación por software:** guía, fixtures, documentación y propuesta revisables. **Cierre de compatibilidad:** validación física por modelo/revisión/conexión, restauración y persistencia registradas. No se declara soporte por compilar o aparecer en ratbagd.

### Dependencias externas

| Dependencia | Acción necesaria |
| --- | --- |
| Licencia general | MIT publicada en `LICENSE`; materiales de terceros con sus condiciones y atribuciones por separado |
| Superlight inalámbrico | Disponer del receptor para comprobar su conexión y recuperación |
| LK67, GK61X y nuevos modelos | Unidad o probador que complete la ficha física |
| Validación Windows | Equipo y periféricos para repetir las pruebas por función |
| Colaboración de marcas | Aceptación de la propuesta y alcance acordado; no hay acuerdos confirmados |

Preparar materiales no autoriza enviar mensajes ni formalizar acuerdos. Se mantienen como máximo dos incorporaciones de dispositivos activas. El editor completo de macros del ratón, configuraciones compartidas y nuevas categorías quedan después de esta base.

## Cómo medir el avance

Revisar cada dos semanas: combinaciones modelo/firmware/conexión/SO verificadas, funciones realmente comprobadas, regresiones abiertas, tiempo necesario para añadir un dispositivo, probadores externos activos y contribuciones aceptadas. Registrar muestras recibidas y pilotos técnicos por separado de acuerdos o respaldos oficiales.

Objetivo del primer ciclo: una release pequeña y fiable, pruebas portables, dos modelos adicionales con evidencia y un proceso que permita completar una contribución externa. Una conversación técnica con un fabricante sería un buen resultado adicional; no depende solo del proyecto.

## Referencias que orientan el plan

- [GitHub: licencias de repositorios](https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/customizing-your-repository/licensing-a-repository): aclara la importancia de elegir y publicar una licencia.
- [libratbag](https://github.com/libratbag/libratbag) y [añadir un dispositivo](https://github.com/libratbag/libratbag/wiki/Adding-a-device): distinguen reutilizar un protocolo existente de implementar uno nuevo. La propuesta de priorizar familias se apoya en esa distinción.
- [OpenRGB](https://openrgb.org/): utiliza una abstracción de hardware para ampliar dispositivos y ofrece un SDK para iluminación. Es una referencia de arquitectura e integración; no evidencia de interés de fabricantes en ZeroKey.
