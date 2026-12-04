# Compatibility evidence

[User guide](USAGE.md#compatibilidad) · [Contributing](../CONTRIBUTING.md) · [Roadmap](ROADMAP.md)

This page distinguishes code coverage from physical verification. It records development evidence available on 2026-11-16; it is not a certification of every feature, firmware revision or operating system.

## Current evidence

| Exact model / USB ID | Connection / OS | Implemented scope | Available physical evidence | Still needed |
| --- | --- | --- | --- | --- |
| Attack Shark X85 Pro · `3151:4015` | USB / Linux | RGB, key mapping, macros, profiles, screen, local backups | User confirmed the RGB test matched Esc red, W green, Space blue and four orange arrows; native app connection confirmed | Reproducible reports per function and firmware, persistence/recovery, independent tester, Windows checks |
| Logitech G PRO X Superlight, first generation · `046d:c094` | USB / Linux with ratbagd | DPI, report rate, profiles, buttons/shortcuts, battery, local undo | Readout and local battery; controlled 1000 → 500 → 1000 Hz round trip, with all profiles compared after restoration | Physical DPI/button/shortcut/profile checks and second unit; firmware and environment recorded in a report |
| Same Superlight · ratbag model `usb:046d:4093:0` | Wireless receiver / Linux | Discovery path implemented through ratbagd | Not physically verified; receiver was unavailable | Receiver identity, discovery, reconnect, writes and recovery on the actual receiver |
| Logitech G903 · `046d:c086`, ratbag `046d:4067` | USB / wireless, Linux + ratbagd; Windows + native HID++ | DPI, report rate, profiles, buttons/shortcuts, battery, local undo | Private D-Bus and native HID++ emulator round trips; no physical device | Per-connection physical read/write, persistence and recovery |
| Logitech G903 HERO · `046d:c091`, ratbag `046d:4087` | USB / wireless, Linux + ratbagd; Windows + native HID++ | Same adapter, separate model identity | Private D-Bus and native HID++ emulator round trips; no physical device | Revision and connection validation |
| Logitech G513 · `046d:c33c` | USB / Linux and Windows, experimental | Static RGB, brightness, per-key RGB, manually selected ANSI 104-key or Spanish/Latin American ISO 105-key layout | Recording and split HID transports; packet/error tests, no hardware readback | Physical endpoint/RGB verification on both OSes and ISO layouts |
| GamaKay LK67 · `0461:4002` | USB | RGB, key mapping, macros, profiles, backups | No independent physical report recorded here | Hardware/revision/OS report before claiming verification |
| Skyloong / Semitek GK61X Wired · `1ea7:0907` | USB | Lighting and profile writes; no readback | No physical report recorded here | Validate exact revision and persistence; key mapping, macros and backups remain unavailable |

The physical observations above come from the development session, not a complete signed test report. No firmware-specific compatibility claim is made until a report identifies the firmware. Windows compilation and packaging do not establish Windows hardware compatibility. Product images identify or illustrate devices; they are not evidence of protocol support.

## Automated coverage

- Rust and TypeScript unit tests exercise protocol encoding, input limits, capabilities and recovery rules.
- `npm run test:mouse` exercises the Linux D-Bus client against a private fake ratbagd, synthetic kernel identity and battery files. It covers DPI, report rate, buttons/macros, profile activation, undo, rejected/ignored writes and stale identities after replacement.
- `npm run test:ui` checks development/production device visibility, read-only workspaces, disconnect handling, language persistence, sticky headers and RGB group selection. Native commands are intercepted or the explicit preview is used.

These checks do not establish physical behavior, persistence across power cycles, display upload correctness, native minimum-window enforcement or installer correctness. Run their documented physical/native checks separately.

## Physical test report

Copy this into an issue or a PR. Test one function at a time and record a failure even when a later retry succeeds.

```text
Model and hardware revision:
VID:PID / receiver ID (when relevant):
Firmware (or unknown):
OS / version / desktop session:
ZeroKey version or commit:
ratbagd version (mouse / Linux):
Connection (USB / receiver):
Function and exact change:
Initial state and local backup created:
Steps and expected result:
Observed hardware result:
Readback result (or unavailable):
Persisted after reconnect/restart (tested / not tested / failed):
Original configuration restored and compared:
Result (pass / partial / fail):
Date / tester / related issue:
```

Do not post serial numbers, passwords, private backup contents or personal paths. A function can be marked independently confirmed when a second tester repeats the report on identified hardware. Keep different firmware/connection/OS results separate.

### HyperX Cloud Flight S — incorporación experimental

- USB `0951:16ea`, interfaz HID 5, usage page `ff13`, usage `0001`.
- Receptor detectado físicamente en Fedora; audio y micrófono registrados por PipeWire.
- Consulta física con el nuevo monitor en Fedora: encendido `true`, batería `30%`, carga USB `false`. Tras añadir las respuestas anidadas `0x07`, otra consulta devolvió batería `29%`, micrófono sin silenciar, escucha y 7.1 apagados, y atenuación juego/chat `0/0 dB`.
- La implementación actual mantiene un lector HID mientras la vista está activa, con consulta periódica y caducidad por campo. Los eventos de botones y la reconexión completa todavía necesitan validación física.
- Pruebas automatizadas de decodificación parcial, datos caducados, apagado, errores, cierre de sesión, recuperación visual y cambio de idioma. La reconexión Linux usa la ubicación del puerto USB; no el número `hidraw` ni el número de serie genérico.
- Audio del sistema: volumen y silencio de salida/micrófono implementados, selección física de endpoints comprobada y escrituras verificadas con simulaciones. No se cambiaron ajustes del audífono real durante la validación. Las escrituras propietarias y Windows siguen pendientes.
- Balance izquierda/derecha, ecualizador software de seis bandas y perfiles locales implementados en Linux/PipeWire. Prueba de señal en salida nula: −6 dB a 1 kHz dio una relación RMS de 0,5012; balance al 50 % dio 0,2506 en el canal atenuado. Al desactivar se recuperó la señal original. Se comprobaron persistencia, limpieza tras cierre abrupto y conservación de la salida predeterminada y flujos ajenos. Falta evaluación auditiva en el audífono físico; no es ecualización del firmware.


#### Control nativo 7.1 del Cloud Flight S

Se implementó un controlador de diagnóstico con los tres reportes descritos por hyperx-cloud-flight-s-macos, lectura posterior, deshacer y restauración tras errores. En la unidad Fedora conectada (`0951:16ea`) los envíos Output y Feature **no produjeron un cambio confirmado del estado 7.1**. El estado original apagado se confirmó tras las pruebas; micrófono, escucha y mezcla permanecieron en sus valores anteriores en las lecturas disponibles. No se declara soporte de escritura 7.1 en esta unidad.

El control se mantiene deshabilitado en ejecuciones normales y solo se habilita con `ZEROKEY_ALLOW_HEADSET_WRITE=1` para diagnóstico explícito. La vista previa lo simula para probar el flujo. Las pruebas simuladas verifican confirmación, deshacer y recuperación; no sustituyen el resultado físico anterior. Para resolverlo hacen falta capturas del software del fabricante con este receptor/revisión.

See [hardware-free integration workflow](DEVICE_INTEGRATIONS.md) for exact limits, fixtures and contribution steps.

### Windows Logitech backend correction (prepared for 0.2.2)

The v0.2.1 release did not enable G513 or implement G903 discovery on Windows. The new native HID++ backend and paired G513 HID collections remove that software limitation. Protocol emulator and Windows-target compilation checks are separate from physical verification. Native G903 operations require readable, initialized onboard profiles with valid CRC; unsupported formats fail explicitly. Native macro memory and special-action reassignment remain outside this backend's editing scope. See the [integration limits and test commands](DEVICE_INTEGRATIONS.md#windows-detección-y-configuración-nativas).
