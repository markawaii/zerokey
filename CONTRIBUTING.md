# Contributing to ZeroKey

ZeroKey configures keyboards and mice locally. Contributions can improve existing devices, add documented support, reproduce bugs, translate the interface or validate hardware.

Para compilar y ejecutar las pruebas, consulta también la [guía de desarrollo en español](docs/DEVELOPMENT.md).

## Before starting

Open an issue for a new driver or a substantial feature, describing the exact model and the first functions you want to support. Small fixes and documentation changes can go directly to a pull request.

ZeroKey source code is available under the [MIT License](LICENSE). Unless explicitly stated otherwise, contributions submitted for inclusion are offered under the same license. Submit only work you have permission to contribute, and preserve third-party copyright and license notices. Product photos, trademarks, fonts and other third-party assets retain their own terms; see [third-party notices](THIRD_PARTY_NOTICES.md).

## Development

Use Node.js 22.12+, npm and stable Rust. Linux builds need the development libraries listed in [CI](.github/workflows/ci-release.yml), including udev and D-Bus; the desktop build also needs WebKitGTK. Mouse integration tests require Linux, `dbus-run-session` and Python GIO (`python3-gi` on Debian/Ubuntu, `python3-gobject` on Fedora).

```bash
npm ci
npm run desktop
```

For UI work without devices, run `npm run dev` and open `http://127.0.0.1:1420/?preview=1`. This explicit simulator does not configure hardware. Development builds also show disconnected models as read-only previews; production builds hide them.

## Validation

```bash
npm test
npm run build
cargo test --manifest-path src-tauri/Cargo.toml --no-default-features --locked
cargo check --manifest-path src-tauri/Cargo.toml --no-default-features --examples --locked

# Browser regression tests: development and production, no native device access
npx playwright install chromium
npm run test:ui

# Linux only: isolated D-Bus service, fake HID identity and battery filesystem
npm run test:mouse
```

On a minimal Linux host, install Chromium's system libraries with `npx playwright install --with-deps chromium`. UI servers use ports 4173 and 4174 and refuse to reuse unrelated servers. `PLAYWRIGHT_CHROMIUM_EXECUTABLE_PATH` can select an existing browser; CI installs Playwright's matching Chromium. Reports and screenshots are written to `playwright-report/` and `test-results/`.

The mouse test launches a new private session bus and makes the system-bus address inaccessible to its child processes. Its synthetic identity, battery and backups live in a temporary directory. The production application continues to use the system bus and real sysfs; it has no test-path setting.

Run checks relevant to your change and state the exact commands and results in the PR. Automated simulation is separate from physical-device evidence. Browser tests do not verify GTK window sizing, installer behavior or physical RGB/display output. Hardware tests such as `mouse_live_check` are opt-in and must never run in CI.

## Platform requirement

New device integrations must include functional Linux and Windows implementations of detection and every feature claimed for both platforms. A Windows installer, shared UI, successful Linux tests or a platform stub does not establish Windows device support. Declare any feature differences explicitly in the compatibility matrix; keep unsupported commands disabled. Exercise native transports through injectable fixtures and execute portable controller tests on the Windows build runner before publishing. Physical verification is recorded separately for each OS, connection and revision.

## Adding device support

1. Identify the exact model, hardware revision, firmware if available, VID:PID, connection and operating system. Different receivers and revisions need separate evidence.
2. Determine whether an existing protocol applies. Similar branding or USB IDs do not prove that commands, memory layout or persistence match.
3. Declare only implemented capabilities. Validate operations and limits in Rust; disable unsupported actions in the UI. Keep discovery, protocol handling and presentation separate.
4. Add synthetic fixtures and tests for encoding, invalid values, device replacement, service errors, confirmation failures and recovery where relevant.
5. Run controlled hardware checks and add a report using [the compatibility template](docs/COMPATIBILITY.md#physical-test-report). Start with a narrow function set and restore the original configuration.
6. Document limits and asset sources. Do not list a simulated model as physically verified. Code from other projects needs compatible licensing and preserved attribution.

Start with an internal driver reviewed through a PR. An external plugin SDK is not required for contributions at this stage. The next architectural milestone is a shared capability/driver contract exercised by existing protocols, before adding more families.

## Reporting hardware results

Use [device support issues](https://github.com/markawaii/zerokey/issues/new/choose) and include the test report. Remove serial numbers, personal paths and unrelated logs before posting. Never include passwords. Diagnostics stay local; attaching them is your choice.

Documentation, translations, reproducible bug reports and independent hardware checks are useful contributions even without protocol experience.

## Manufacturer collaboration

A useful pilot covers one exact model and a small initial feature set. Manufacturers can contribute a unit with receiver/cable, publicly usable protocol documentation, engineering time, validation across revisions or permission to use product images.

Use the manufacturer issue template to describe the proposal without shipping addresses or confidential documents. The maintainer and contributor should agree on the scope and any loan/return terms separately. A sample does not guarantee support or a release date. Contributions use the same review and verification process as other changes; no outreach or agreement is implied by this document.
