# ZeroKey

Configurador de escritorio **local, ligero y con cero telemetría** para teclados mecánicos, construido con **Rust**, **Tauri 2**, **Svelte 5** y **TypeScript**.

ZeroKey reemplaza los programas privativos pesados por una interfaz nativa para **Linux** y **Windows 10/11** con detección automática de dispositivos USB, edición de efectos e iluminación RGB por tecla, remapeo de capas, macros y pantalla TFT.

---

## Teclados compatibles

ZeroKey detecta automáticamente los teclados conectados en la vista principal (**Mis dispositivos**) y adapta el escenario interactivo al formato físico de cada modelo:

| Marca / Modelo | Formato | USB ID (`VID:PID`) | Controlador / Protocolo | ID Interno | Funciones soportadas |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Attack Shark X85 Pro** | 75% (81 teclas + Perilla + TFT) | `3151:4015` | ROYUAN (`YC3121` / `yc500`) | `1724` | Efectos RGB, RGB por tecla, Remapeo (Principal + Fn), 3 Perfiles, Macros, Pantalla TFT (PNG/JPG/GIF + Reloj), Copias y Deshacer |
| **GamaKay LK67** | 65% (67 teclas + Perilla · Tri-Mode) | `0461:4002` | ROYUAN (`YC3121` / `yc500`) | `149` | Efectos RGB, RGB por tecla, Remapeo (Principal + Fn), 3 Perfiles, Macros, Copias y Deshacer |
| **Skyloong / Semitek GK61X Wired** | 60% ANSI (61 teclas · Hot-Swap PCB) | `1ea7:0907` | Semitek (`GK6X` CRC16) | `656801922` | Efectos RGB dinámicos, RGB estático por tecla, 3 Capas/Perfiles, Remapeo y Macros |

> **Nota sobre teclados Tri-Mode (USB / 2.4 GHz / Bluetooth) como el GamaKay LK67 y Attack Shark X85 Pro:**
> El canal de configuración HID de 64 bytes solo se expone al conectar el teclado por **cable USB**. Todos los ajustes aplicados (efectos RGB, colores por tecla, perfiles, remapeos y macros) se graban directamente en la **memoria flash interna del teclado** y permanecen activos al desconectar el cable y usarlo por **Bluetooth** o receptor **2.4 GHz**.

---

## Características principales

- **Detección multi-dispositivo (Hub):** vista principal estilo *G HUB / Wootility* que detecta los teclados conectados por USB en tiempo real y permite cambiar de teclado en cualquier momento desde la barra lateral.
- **Iluminación RGB:**
  - **Efectos globales:** selección de modo, velocidad, brillo y color único o multicolor con aplicación en vivo.
  - **Por tecla:** selección individual o múltiple (`Shift + clic` o arrastrar con *Pintar al tocar*), grupos rápidos (`WASD`, `Flechas`, `Fila F`, `1–0`, `Todas`) y paletas predefinidas.
- **Asignación de teclas y capas:**
  - Edición de la capa **Principal** y **Capa Fn** en cada uno de los **3 perfiles**.
  - Soporte para teclas estándar, atajos con modificadores, controles multimedia, botones de ratón, macros y desactivación de tecla (protegiendo siempre la tecla `Fn`).
- **Editor de macros:**
  - Hasta 50 ranuras de 256 bytes con grabación de secuencias en vivo, edición de retardos (`ms`), número de repeticiones y validación automática de liberación de teclas.
- **Pantalla TFT (modelos con pantalla como X85 Pro):**
  - Subida de imágenes estáticas (`PNG`/`JPEG`) y animaciones `GIF` (ajustadas automáticamente a `128 × 128` en formato `RGB565`) y sincronización de fecha y hora.
- **Seguridad, copias y deshacer:**
  - Antes de sobrescribir matrices, colores, macros o perfiles, ZeroKey guarda automáticamente una copia de respaldo privada que permite **Deshacer** el último cambio con verificación de lectura.
  - Exportación de instantáneas completas (`.json`) en almacenamiento local.

---

## Privacidad y seguridad

- **Cero telemetría:** sin cuentas, analítica, servidores en segundo plano ni conexiones a internet.
- **Aislamiento de entrada:** las reglas `udev` en Linux otorgan acceso únicamente a la interfaz HID de configuración de cada teclado, nunca a las interfaces de captura de escritura normal.
- **Almacenamiento local privado:** los respaldos automáticos y exportaciones se guardan con permisos restringidos (`0600` en Unix) dentro de:
  - **Linux:** `~/.local/share/io.zerokey.app/`
  - **Windows:** `%APPDATA%\io.zerokey.app\`

---

## Instalación y permisos USB en Linux

En Linux, el acceso sin `root` a las interfaces `hidraw` de configuración se habilita mediante la regla incluida en [`linux/70-zerokey.rules`](file:///home/ignacio/GitHub/zerokey/linux/70-zerokey.rules) (o directamente desde el botón **Habilitar acceso USB** dentro de la aplicación):

```bash
sudo cp linux/70-zerokey.rules /etc/udev/rules.d/70-zerokey.rules
sudo udevadm control --reload-rules
sudo udevadm trigger --subsystem-match=hidraw
```

En **Windows 10/11** no se requiere ningún controlador adicional; ZeroKey se comunica directamente mediante el controlador HID nativo del sistema operativo.

---

## Desarrollo y compilación

### Requisitos previos
- **Rust** (`stable`) y Cargo
- **Node.js** 20+ y `npm`
- Dependencias de sistema de Tauri 2 en Linux (`webkit2gtk-4.1`, `libudev-dev` / `systemd-devel`, `libusb`)

### Comandos principales

```bash
# Instalar dependencias de frontend
npm ci

# Ejecutar en modo desarrollo (Tauri + Vite)
npm run desktop

# Verificar tipos (svelte-check) y compilar frontend
npm run build

# Ejecutar pruebas unitarias de protocolo en Rust
cargo test --manifest-path src-tauri/Cargo.toml --no-default-features --locked

# Probar detección y lectura directa del teclado conectado por USB
cargo run --manifest-path src-tauri/Cargo.toml --example probe --no-default-features
```

### Empaquetado de instaladores

- **Linux (`.rpm` / `.deb` / `.AppImage`):**
  ```bash
  npm run tauri -- build
  ```
- **Windows (`.msi` / `.exe` NSIS):**
  ```bash
  npm run tauri -- build --bundles msi,nsis
  ```
