# ZeroKey 0.2.3

## Cambios

- G903: la vista permanece abierta cuando falla la lectura. Presenta el error y permite reintentar; los controles quedan bloqueados hasta obtener una lectura válida. Casos de cable y receptor verificados por simulación.
- Diagnóstico local desde el mouse, las alertas y Configuración: versión, sistema, interfaces, conexión, etapa de lectura y consultas HID++ en Windows. No modifica los ajustes. El informe omite contenido de perfiles, macros y campos de identidad privada; anonimiza las rutas conocidas. Incluye copia nativa al portapapeles y alternativa de texto seleccionable.
- G513: selección manual persistente de ANSI estadounidense, español de España ISO y español latinoamericano ISO. Geometría ISO y direcciones RGB específicas. Si falla el almacenamiento, informa que la selección solo se aplica a la sesión.
- Descubrimiento de dispositivos: una sola consulta en curso, compartida por las solicitudes simultáneas.
- Errores y advertencias en alertas comunes, con cola, detalles, recuperación y reapertura de problemas pendientes. Las confirmaciones usan notificaciones flotantes. Los errores inesperados repetidos se agrupan durante 30 segundos.
- Avisos de releases estables de GitHub al iniciar y cada seis horas; búsqueda manual y descarga desde Configuración.
- Selector de idioma trasladado a Configuración.
- Vite excluye los archivos generados del backend Rust del seguimiento de cambios.

## Validación y límites

La suite comprueba protocolos, errores, recuperación y ausencia de escrituras en el diagnóstico con datos sintéticos. Las pruebas de interfaz interceptan comandos nativos; no acreditan funcionamiento físico.

La lectura del G903 que falló en el equipo del usuario necesita un informe generado sobre esa unidad para identificar su causa. El soporte permanece experimental. No se inicializan automáticamente memorias de perfiles ni se alteran modos al abrir la vista.

Las distribuciones ISO del G513 aún requieren comprobación física de sus LED. No existe detección automática fiable de la variante regional a partir del identificador USB registrado. El envío RGB no implica lectura de confirmación del hardware.

La actualización de ZeroKey avisa y abre la descarga en el navegador; la instalación es manual. Los instaladores estables se publican únicamente al crear el tag correspondiente.
