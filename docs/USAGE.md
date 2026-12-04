# Guía de uso de ZeroKey

[Volver al README](../README.md)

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

Cuando una publicación incluya `SHA256SUMS.txt`, puedes utilizarlo para comprobar la integridad de los archivos descargados. Para compilar la aplicación desde el código fuente, consulta [la guía de desarrollo](DEVELOPMENT.md).

### Permisos USB en Linux

Los paquetes `.deb` y `.rpm` incluyen las reglas `udev` de ZeroKey. Después de instalar, desconecta y vuelve a conectar el teclado en modo USB.

Si la aplicación detecta el dispositivo sin permisos de acceso, utiliza **Habilitar acceso USB**. Esta acción abre el diálogo de autorización del sistema; la aplicación de escritorio puede ejecutarse como usuario normal.

Para instalar las reglas manualmente desde una copia del repositorio:

```bash
sudo install -m 644 linux/70-zerokey.rules /etc/udev/rules.d/70-zerokey.rules
sudo udevadm control --reload-rules
sudo udevadm trigger --subsystem-match=hidraw
```

Vuelve a conectar el teclado si el acceso no se actualiza inmediatamente. Las [reglas incluidas](../linux/70-zerokey.rules) delimitan los permisos por identificador USB e interfaz de cada modelo.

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

ZeroKey configura los dispositivos sin cuentas y no incorpora telemetría ni analítica. La configuración de los teclados y los archivos de recuperación se procesan localmente. Para avisar de nuevas versiones, la aplicación instalada consulta la última release estable de GitHub al abrirse y cada seis horas; esta consulta comunica a GitHub la dirección IP y la versión de ZeroKey en el agente de usuario, sin enviar datos de los dispositivos ni configuraciones. Sin conexión, las funciones locales siguen disponibles.

La grabación de macros se realiza en el área de grabación de la aplicación. Las reglas USB incluidas conceden acceso a las interfaces especificadas para los modelos soportados; puedes revisarlas en [`linux/70-zerokey.rules`](../linux/70-zerokey.rules).

## Solución de problemas

| Situación | Qué comprobar |
| --- | --- |
| El teclado no aparece | Conexión por cable, modo USB e identificador del modelo en la tabla de compatibilidad. |
| Se detecta, pero no permite abrirlo en Linux | Permisos USB; utiliza **Habilitar acceso USB** y vuelve a conectar el cable. |
| Teclas o macros están deshabilitadas en GK61X | Son funciones pendientes de implementación; no es un problema de permisos. |
| Los valores mostrados no coinciden con el GK61X | Su controlador mantiene una referencia de la sesión y no lee la configuración real. |
| No se restaura una copia anterior | Comprueba que corresponde al dispositivo; sin número de serie, solo se admiten cambios de la ejecución actual. |
| Un ajuste cambia al reconectar | Comprueba su persistencia con el modelo y firmware concretos; no se garantiza para todos los comandos. |

## Idioma de la interfaz

El selector de idioma está disponible en la vista principal y en la cabecera del configurador. ZeroKey utiliza inglés inicialmente y permite cambiar a español. La elección se conserva localmente para la siguiente apertura de la aplicación.

## Configuración de la aplicación

El botón de engranaje de la barra superior abre **Configuración de la aplicación**, disponible desde Mis dispositivos y desde los configuradores. En el primer inicio, ZeroKey pregunta qué comportamiento prefieres; ambas opciones están desactivadas inicialmente. **Continuar sin activar** guarda esa elección y evita repetir la pregunta en el siguiente inicio.

- **Mantener en la bandeja al cerrar:** cerrar la ventana la oculta y deja ZeroKey funcionando. El menú del icono ofrece **Abrir ZeroKey / Open ZeroKey** y **Salir / Quit**. Salir termina la aplicación y ejecuta la limpieza del procesamiento de audio. Si esta opción está desactivada, cerrar la ventana cierra la aplicación normalmente.
- **Iniciar con el sistema:** abre la ventana de ZeroKey al iniciar tu sesión de usuario. Es independiente de la bandeja y puede desactivarse desde la misma configuración. No aplica ajustes a los dispositivos ni activa el DSP automáticamente.

Los cambios se aplican al pulsar **Guardar cambios**. Cancelar descarta lo que todavía no hayas guardado. Volver a abrir ZeroKey cuando ya está ejecutándose muestra la ventana existente en lugar de crear otra instancia.

En Linux necesitas un escritorio con soporte de bandeja StatusNotifier/AppIndicator; en GNOME puede ser necesaria una extensión de AppIndicator. Los paquetes declaran la dependencia de la biblioteca de indicadores. Si no hay una bandeja disponible, ZeroKey no permite activar el cierre a bandeja; si desaparece durante la ejecución, cerrar la ventana vuelve al cierre normal para evitar dejarla inaccesible.

Las preferencias se guardan en `preferences.json` dentro del directorio de configuración de ZeroKey (`${XDG_CONFIG_HOME:-~/.config}/io.zerokey.app/` en Linux). El inicio automático utiliza `${XDG_CONFIG_HOME:-~/.config}/autostart/io.zerokey.app.desktop` en Linux y el registro de inicio del usuario mediante el plugin de Tauri en Windows. No se requieren permisos de administrador. Utiliza la aplicación instalada en una ubicación estable antes de activar el inicio automático; mover o borrar el ejecutable puede invalidar el registro.

En la vista previa del navegador, estos controles solo simulan las preferencias y no modifican el sistema operativo.

## Encuadrar imágenes y GIF

En **Pantalla**, selecciona un PNG, JPG o GIF. Utiliza **Tamaño**, **Posición horizontal** y **Posición vertical** para ajustar el área visible antes de enviarla. **Restablecer encuadre** devuelve el tamaño al 100 % y centra la imagen.

La vista previa conserva la animación. El mismo encuadre se aplica a todos los fotogramas al enviarlos, sin deformar la imagen; las áreas vacías son negras. Se admiten archivos de hasta 5 MB, dimensiones de hasta 2048 × 2048 píxeles y GIF de hasta 20 fotogramas.

El reloj de la vista previa muestra la hora local del PC. Para enviarla al teclado físico, utiliza **Sincronizar reloj**.

## Imagen y GIF enviados

Después de completar un envío, ZeroKey limpia el formulario y muestra la última imagen enviada a esa ranura. La galería distingue dos destinos, **Imagen** y **GIF animado**, y permite abrir la última copia de cada uno; **Cerrar vista previa** vuelve a la vista local del reloj sin modificar la pantalla física.

Las copias se conservan en el directorio de datos de la aplicación, dentro de `screen-images/`, separadas por identidad del teclado. Son registros locales de transferencias completadas: no leen ni verifican el contenido actual de la memoria del teclado. Las imágenes enviadas antes de esta función o desde otros programas no aparecen automáticamente; para registrarlas, hay que seleccionar y enviar el archivo original desde ZeroKey.

## Logitech G PRO X Superlight en Linux

ZeroKey utiliza el servicio local `ratbagd` de libratbag, mediante D-Bus. No requiere instalar Piper, crear cuentas ni conectarse a servidores externos.

```bash
# Fedora
sudo dnf install libratbag-ratbagd

# Debian / Ubuntu
sudo apt install ratbagd
```

El servicio se activa mediante D-Bus cuando la aplicación lo consulta. Conecta el ratón, abre **Mis dispositivos** y selecciona **PRO X SUPERLIGHT**. El soporte actual reconoce los modelos HID++ `usb:046d:c094:0` y `usb:046d:4093:0`; se verificó la lectura física por cable del primero. La configuración de ratones aún no está implementada en Windows.

- **Rendimiento:** elegir el perfil que se quiere editar, cambiar sus niveles de DPI y su frecuencia de sondeo utilizando únicamente los valores que informa el dispositivo. Seleccionar un perfil para editarlo no lo activa automáticamente.
- **Botones:** ver las asignaciones y macros existentes, asignar clics, acciones DPI/perfil, controles multimedia o atajos de teclado. Guardar cambia únicamente el botón seleccionado. El clic principal está protegido.
- **Apariencia:** elegir la imagen negra o blanca del Superlight. Es una preferencia visual guardada en ese PC, sin efecto sobre el hardware.
- **Perfiles deshabilitados:** ZeroKey conserva el estado informado por ratbagd, incluso si un perfil figura activo y deshabilitado a la vez. Es necesario habilitarlo explícitamente antes de editarlo; no se reemplazan sus asignaciones automáticamente.
- **Copias y deshacer:** se guarda una copia privada en `mouse-history/` antes de cada escritura. **Deshacer último cambio** restaura la operación anterior de la misma ejecución y conexión. Las copias en disco conservan la configuración previa, pero no tienen un importador general.

Los cambios se envían al pulsar **Guardar**, **Activar** o **Habilitar**. `ratbagd` escribe de forma asíncrona; ZeroKey comprueba errores de resincronización durante la operación y vuelve a leer el estado del servicio. ZeroKey compara el ajuste devuelto por ratbagd con el solicitado y muestra un error si no coincide, conservando la copia de recuperación. Esta lectura del servicio no sustituye la comprobación física del ratón. Si se desconecta, cambia la conexión o se reinicia ratbagd, vuelve a seleccionarlo en Mis dispositivos.

### Vista del X85 Pro

La vista **Foto / Esquema** permite seleccionar las mismas 81 teclas sobre la imagen blanca y morada o sobre el dibujo. En **Iluminación → Por tecla**, los bordes muestran el color RGB y puedes seleccionar grupos, usar Shift o arrastrar para pintar. En **Teclas**, selecciona una tecla para editar su función; la pantalla de la foto abre su configuración.

### Estado del Superlight

La vista de rendimiento muestra el tipo de conexión, porcentaje de batería y estado de carga cuando Linux proporciona esos datos. Si no están disponibles se muestra «—», sin estimarlos. En la versión normal, si se desconecta el teclado o el ratón, ZeroKey vuelve a Mis dispositivos. Conéctalo de nuevo y selecciónalo para configurar sus ajustes. En desarrollo, la vista permanece abierta con los controles bloqueados; la reconexión automática del ratón exige una única coincidencia de modelo y número de serie, vuelve a leer los ajustes y descarta los cambios sin guardar.

## HyperX Cloud Flight S (experimental)

ZeroKey detecta el receptor USB `0951:16ea`. El menú separa **Dispositivo** (batería, conexión, volumen, micrófono y estados), **Ajustes de sonido** (balance, ecualizador y perfiles) y **Detalles del estado** (compatibilidad y diagnóstico). El selector de idioma y el acceso al repositorio son los mismos del resto de la aplicación.

Mientras esta vista está abierta, un lector HID continuo escucha los eventos y consulta el estado cada 30 segundos. La interfaz recoge los resultados automáticamente cada segundo. Cada campo caduca a los 90 segundos sin datos nuevos; sus horas de recepción se consultan en **Detalles del estado**. Un evento parcial conserva los demás campos hasta que caduquen. El apagado o la pérdida del receptor limpia los datos anteriores. «Sin datos» no significa «Inactivo»; algunos estados solo llegan al accionar un botón físico.

Se distinguen receptor conectado, audífono encendido/apagado, falta de respuesta, desconexión y fallo de acceso. En Linux, reconectar en el mismo puerto USB permite recuperar el receptor aunque cambie su número `hidraw`. Cambiarlo de puerto requiere seleccionarlo de nuevo. No se usa el número de serie genérico para elegir entre unidades. El monitor se cierra al salir de la vista y tiene una caducidad de sesión por si se interrumpe la interfaz.

En Linux, pulsa **Habilitar acceso USB** si se solicitan permisos; instala la regla de la interfaz HID 5 mediante el diálogo del sistema y verifica nuevamente el acceso. Si es necesario, reconecta el receptor. Los paquetes incluyen esta regla. Las consultas del headset no requieren ejecutar ZeroKey como root.

En **Dispositivo** puedes ajustar volumen de salida, nivel del micrófono y silencio de cada uno en Linux con PipeWire y `pactl`. Los cambios se aplican al soltar el deslizador y se confirman mediante lectura del servicio. Los cambios hechos en Fedora se actualizan cada tres segundos. No se cambian los dispositivos predeterminados ni otros periféricos. El silencio del sistema se distingue del botón físico del audífono.

Los estados de micrófono, escucha, 7.1 y atenuación juego/chat incluyen las respuestas anidadas del receptor. Su lectura se ha comprobado físicamente en Fedora. La mezcla se muestra como atenuación en dB, con juego primero y chat después; `0 dB` significa sin atenuación y «Silenciado» indica que el canal está apagado. Usa los botones físicos para modificar estas funciones. La ecualización se aplica por software; la asignación de botones y el control de escucha desde la aplicación siguen pendientes. El controlador de cambio 7.1 está en diagnóstico: esta unidad no confirmó el cambio durante las pruebas y conserva el estado original apagado. Por ello su interruptor permanece deshabilitado en ejecuciones normales, con la lectura de estado disponible.

El protocolo procede de [gohyper](https://github.com/HahUK/gohyper), con licencia MIT conservada en `third-party/gohyper-LICENSE.txt`. Se han observado físicamente encendido, batería, carga USB, micrófono, escucha, 7.1 y balance juego/chat en Fedora. La actualización por botones, el ciclo completo de reconexión y Windows requieren validación física adicional. Las pruebas simuladas cubren datos parciales, caducidad, permisos y el ciclo de vida de la vista; no sustituyen esa validación.


### Ajustes de sonido del HyperX

En Linux con PipeWire, abre **Ajustes de sonido** y activa **Procesamiento de audio** para escuchar el balance izquierda/derecha y el ecualizador de seis bandas (60 Hz–16 kHz, ±12 dB). El balance atenúa un canal; es independiente de la mezcla juego/chat del audífono. Los ajustes se aplican al soltar el deslizador. La compensación automática reduce el nivel cuando se refuerzan bandas para evitar saturación.

Puedes partir de **Plano**, **Graves** o **Voz**, guardar perfiles propios y restablecer el perfil plano. Los perfiles y el último ajuste se guardan localmente, pero el procesamiento debe activarse de nuevo después de reiniciar ZeroKey. Si aparecen varias salidas del receptor, elige una antes de activarlo.

ZeroKey procesa las aplicaciones que reproducen en la salida HyperX seleccionada, incluidas las nuevas reproducciones. No cambia la salida predeterminada ni procesa el micrófono. Al desactivarlo o cerrar ZeroKey devuelve las reproducciones que movió a su salida original. El procesamiento requiere mantener ZeroKey abierto y no se guarda en el firmware del audífono. No incluye control software de la mezcla juego/chat ni del 7.1 nativo.

### Idioma y actualizaciones

Abre **Configuración de la aplicación** con el engranaje de la barra superior. Allí puedes elegir **English** o **Español**; el cambio se guarda automáticamente.

En **Actualizaciones** se muestra la versión instalada y puedes pulsar **Buscar actualizaciones**. Si existe una versión estable posterior con un instalador para tu sistema, aparece un aviso en la barra superior. **Descargar nueva versión** abre su página de GitHub en el navegador para elegir el instalador de Windows o Linux. La aplicación no instala ni reinicia automáticamente. Las versiones preliminares y la release de desarrollo `latest` no se anuncian.

### Distribución física del G513

En la vista del G513, elige **Distribución física**: inglés (US) ANSI, español de España ISO o español latinoamericano ISO. La elección se guarda para ese teclado y no depende del idioma de la interfaz. Hasta elegirla aparece **Distribución sin confirmar**. La selección por sí sola no modifica el dispositivo. Las variantes ISO usan un esquema con Ñ, Enter alto y la tecla junto a Shift izquierdo; su RGB se envía únicamente al aplicar iluminación o guardar colores. La validación física de estas variantes sigue pendiente.

Si el G903 aparece pero falla la lectura de ajustes, su vista permanece abierta con el error y el botón **Reintentar**. Conserva ese mensaje para reportar el fallo; los controles se habilitan después de una lectura válida.

### Alertas y notificaciones

Los errores se presentan en una ventana de alerta común, con **Aceptar**, detalles técnicos cuando existen y acciones de recuperación como **Reintentar**. Las advertencias usan el mismo diálogo con su categoría correspondiente. Si varios errores ocurren a la vez, se muestran en orden. Un fallo repetido de una consulta automática no vuelve a abrir el aviso mientras siga siendo el mismo problema.

Tras cerrar una alerta, **Ver alertas** permite consultar problemas que continúan pendientes. Las confirmaciones de operaciones se muestran como notificaciones flotantes que desaparecen después de cinco segundos y se pueden cerrar manualmente. Las indicaciones normales sobre conexión, vista previa o funciones disponibles permanecen junto a sus controles.

### Copiar un diagnóstico

Usa **Copiar diagnóstico** en la vista del mouse, en una alerta o en Configuración. Desde una alerta del mouse se incluye la identidad de la conexión seleccionada para consultar ese mismo dispositivo. La operación solo lee información: no aplica ajustes ni inicializa perfiles.

El informe contiene versión, sistema, conexión, interfaces y errores de lectura. En Windows incluye una traza de las consultas HID++ y la descripción del formato de memoria. No incorpora contenido de perfiles, macros ni campos de número de serie. Se anonimizan las rutas conocidas. Si la copia nativa falla, **Ver diagnóstico** permite seleccionar y copiar el texto manualmente.
