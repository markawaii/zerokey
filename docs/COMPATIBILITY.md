# Compatibility evidence

[User guide](USAGE.md#compatibilidad) · [Contributing](../CONTRIBUTING.md) · [Roadmap](ROADMAP.md)

This page distinguishes code coverage from physical verification. It records development evidence available on 2026-11-16; it is not a certification of every feature, firmware revision or operating system.

## Current evidence

| Exact model / USB ID | Connection / OS | Implemented scope | Available physical evidence | Still needed |
| --- | --- | --- | --- | --- |
| Attack Shark X85 Pro · `3151:4015` | USB / Linux | RGB, key mapping, macros, profiles, screen, local backups | User confirmed the RGB test matched Esc red, W green, Space blue and four orange arrows; native app connection confirmed | Reproducible reports per function and firmware, persistence/recovery, independent tester, Windows checks |
| Logitech G PRO X Superlight, first generation · `046d:c094` | USB / Linux with ratbagd | DPI, report rate, profiles, buttons/shortcuts, battery, local undo | Readout and local battery; controlled 1000 → 500 → 1000 Hz round trip, with all profiles compared after restoration | Physical DPI/button/shortcut/profile checks and second unit; firmware and environment recorded in a report |
| Same Superlight · ratbag model `usb:046d:4093:0` | Wireless receiver / Linux | Discovery path implemented through ratbagd | Not physically verified; receiver was unavailable | Receiver identity, discovery, reconnect, writes and recovery on the actual receiver |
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
