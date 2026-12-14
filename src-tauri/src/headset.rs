//! Cloud Flight S status protocol based on HahUK/gohyper (MIT).
//! Status and 7.1 control; see the MIT licenses in third-party/.
use crate::Result;
use hidapi::{DeviceInfo, HidApi, HidDevice};
use serde::Serialize;
use std::{
    sync::{
        atomic::{AtomicBool, AtomicU64, Ordering},
        Arc, Mutex,
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

const STALE_MS: u64 = 90_000;
fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}
fn matches(d: &DeviceInfo) -> bool {
    d.vendor_id() == 0x0951
        && d.product_id() == 0x16ea
        && d.interface_number() == 5
        && d.usage_page() == 0xff13
        && d.usage() == 1
}
// Linux hidraw numbers change after unplugging. The parent USB interface is stable
// for this port. Reconnection is by physical port, never by a generic serial number.
fn identity(d: &DeviceInfo) -> String {
    #[cfg(target_os = "linux")]
    if let Some(name) = std::path::Path::new(d.path().to_str().unwrap_or("")).file_name() {
        if let Ok(path) = std::fs::canonicalize(
            std::path::Path::new("/sys/class/hidraw")
                .join(name)
                .join("device"),
        ) {
            if let Some(interface) = path.parent() {
                return format!("cloud-flight-s:{}", interface.display());
            }
        }
    }
    format!("cloud-flight-s:{}", d.path().to_string_lossy())
}
#[derive(Clone, Debug, Serialize)]
pub struct Headset {
    pub id: String,
    pub name: String,
    pub access_ok: bool,
}
pub fn discover() -> Result<Vec<Headset>> {
    let api = HidApi::new().map_err(|e| e.to_string())?;
    Ok(api
        .device_list()
        .filter(|d| matches(d))
        .map(|d| Headset {
            id: identity(d),
            name: "HyperX Cloud Flight S".into(),
            access_ok: d.open_device(&api).is_ok(),
        })
        .collect())
}
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Reading<T> {
    pub value: T,
    pub observed_at: u64,
}
#[derive(Clone, Debug, Default, Serialize)]
pub struct Status {
    pub powered: Option<Reading<bool>>,
    pub battery: Option<Reading<u8>>,
    pub charging: Option<Reading<bool>>,
    pub muted: Option<Reading<bool>>,
    pub monitoring: Option<Reading<bool>>,
    pub surround: Option<Reading<bool>>,
    pub game_attenuation: Option<Reading<i16>>,
    pub chat_attenuation: Option<Reading<i16>>,
}
impl Status {
    fn clear_audio(&mut self) {
        self.muted = None;
        self.monitoring = None;
        self.surround = None;
        self.game_attenuation = None;
        self.chat_attenuation = None;
    }
    fn expire(&mut self, time: u64) {
        macro_rules! expire { ($($field:ident),*) => {$(if self.$field.as_ref().is_some_and(|r| time.saturating_sub(r.observed_at) > STALE_MS) {self.$field = None;})*}; }
        expire!(
            powered,
            battery,
            charging,
            muted,
            monitoring,
            surround,
            game_attenuation,
            chat_attenuation
        );
    }
}
fn decode(s: &mut Status, p: &[u8], time: u64) -> bool {
    // Status queries return a 0x07 envelope containing the 0x0a audio report.
    // Protocol observation: TERABAYTYCH/hyperx-cloud-flight-s-macos (MIT).
    if p.len() >= 22 && p[0] == 7 && p[4] == 0xff && p[10] == 0x0a {
        return decode(s, &p[10..], time);
    }
    if p.len() < 12 {
        return false;
    }
    let boolean = |value| {
        Some(Reading {
            value,
            observed_at: time,
        })
    };
    match (p[0], p[3]) {
        (0x0b, 1) if matches!(p[4], 0 | 1 | 3) => {
            let powered = p[4] == 1;
            if !powered || s.powered.as_ref().is_some_and(|r| !r.value) {
                s.battery = None;
                s.charging = None;
                s.clear_audio();
            }
            s.powered = boolean(powered);
        }
        (0x0b, 2) if p[7] <= 100 && !s.powered.as_ref().is_some_and(|r| !r.value) => {
            s.battery = Some(Reading {
                value: p[7],
                observed_at: time,
            })
        }
        (0x0b, 3) if p[4] <= 1 => s.charging = boolean(p[4] == 1),
        (0x0a, 3) if !s.powered.as_ref().is_some_and(|r| !r.value) => {
            if !matches!(p[4], 0 | 2 | 16 | 18) || !matches!(p[2], 0 | 2) {
                return false;
            }
            s.muted = boolean(p[4] & 2 != 0);
            s.monitoring = boolean(p[4] & 16 != 0);
            s.surround = boolean(p[2] == 2);
            s.chat_attenuation = Some(Reading {
                value: p[6] as i8 as i16,
                observed_at: time,
            });
            s.game_attenuation = Some(Reading {
                value: p[10] as i8 as i16,
                observed_at: time,
            });
        }
        _ => return false,
    }
    true
}
#[derive(Clone, Debug, Serialize)]
pub struct MonitorError {
    pub code: &'static str,
    pub detail: String,
}
impl MonitorError {
    fn new(code: &'static str, detail: impl ToString) -> Self {
        Self {
            code,
            detail: detail.to_string(),
        }
    }
}
#[derive(Clone, Debug, Serialize)]
pub struct Snapshot {
    pub connection: &'static str,
    pub status: Status,
    pub error: Option<MonitorError>,
    pub last_response_at: Option<u64>,
    pub sampled_at: u64,
    pub can_undo_surround: bool,
    pub surround_control_available: bool,
    #[serde(skip)]
    previous_surround: Option<bool>,
}
impl Default for Snapshot {
    fn default() -> Self {
        Self {
            connection: "checking",
            status: Status::default(),
            error: None,
            last_response_at: None,
            sampled_at: now(),
            can_undo_surround: false,
            surround_control_available: std::env::var("ZEROKEY_ALLOW_HEADSET_WRITE").as_deref()
                == Ok("1"),
            previous_surround: None,
        }
    }
}
impl Snapshot {
    fn unavailable(&mut self, connection: &'static str, error: Option<MonitorError>) {
        self.connection = connection;
        self.status = Status::default();
        self.last_response_at = None;
        self.error = error;
        self.can_undo_surround = false;
        self.previous_surround = None;
    }
    fn packet(&mut self, packet: &[u8]) {
        let time = now();
        if decode(&mut self.status, packet, time) {
            self.last_response_at = Some(time);
            self.connection = "connected";
            self.error = None;
        }
    }
}
fn request(device: &HidDevice, command: Option<u8>) -> std::result::Result<Vec<u8>, MonitorError> {
    let mut feature = [0u8; 62];
    feature[0] = 7;
    let received = device
        .get_feature_report(&mut feature)
        .map_err(|e| MonitorError::new("protocol", e))?;
    let mut packet = [0u8; 62];
    packet[..10].copy_from_slice(&[6, 0, 2, 0, 0x9a, 0, 0, 0x68, 0x4a, 0x8e]);
    if let Some(c) = command {
        packet[10] = 0x0a;
        packet[14] = 0xbb;
        packet[15] = c;
    } else {
        packet[2] = 0;
        packet[4] = 0xff;
    }
    device
        .send_feature_report(&packet)
        .map_err(|e| MonitorError::new("protocol", e))?;
    Ok(feature[..received].to_vec())
}
fn resolve(api: &HidApi, id: &str) -> std::result::Result<DeviceInfo, MonitorError> {
    let mut candidates = api
        .device_list()
        .filter(|d| matches(d) && identity(d) == id);
    let first = candidates
        .next()
        .cloned()
        .ok_or_else(|| MonitorError::new("disconnected", "Receiver not present"))?;
    if candidates.next().is_some() {
        return Err(MonitorError::new("ambiguous", "Select the receiver again"));
    }
    Ok(first)
}
fn open(api: &HidApi, d: &DeviceInfo) -> std::result::Result<HidDevice, MonitorError> {
    #[cfg(target_os = "linux")]
    std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(std::path::Path::new(d.path().to_str().unwrap_or("")))
        .map_err(|e| {
            MonitorError::new(
                if e.kind() == std::io::ErrorKind::PermissionDenied {
                    "permission"
                } else {
                    "transport"
                },
                e,
            )
        })?;
    d.open_device(api)
        .map_err(|e| MonitorError::new("transport", e))
}
#[derive(Clone, Debug, serde::Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum HardwareChange {
    Surround { enabled: bool },
    UndoSurround,
}
struct Operation {
    change: HardwareChange,
    epoch: u64,
    expires: Instant,
    reply: std::sync::mpsc::SyncSender<std::result::Result<Snapshot, MonitorError>>,
}
trait SurroundIo {
    fn write(&mut self, packet: &[u8; 62]) -> std::result::Result<(), MonitorError>;
    fn status(&mut self) -> std::result::Result<Vec<u8>, MonitorError>;
}
fn surround_packets(enabled: bool) -> [[u8; 62]; 3] {
    [1, 2, 8].map(|channel| {
        let mut packet = [0u8; 62];
        packet[..15].copy_from_slice(&[
            6,
            0,
            0x0d,
            0,
            0x9b,
            1,
            0,
            0x68,
            0x4a,
            0x8e,
            channel,
            0,
            0,
            0,
            u8::from(enabled),
        ]);
        packet
    })
}
fn audio_status(io: &mut impl SurroundIo) -> std::result::Result<Status, MonitorError> {
    let mut status = Status::default();
    let packet = io.status()?;
    if !decode(&mut status, &packet, now()) || status.surround.is_none() {
        return Err(MonitorError::new(
            "unconfirmed",
            format!(
                "Receiver did not return audio state: {:02x?}",
                &packet[..packet.len().min(24)]
            ),
        ));
    }
    Ok(status)
}
fn merge_audio(snapshot: &mut Snapshot, status: Status) {
    snapshot.status.muted = status.muted;
    snapshot.status.monitoring = status.monitoring;
    snapshot.status.surround = status.surround;
    snapshot.status.game_attenuation = status.game_attenuation;
    snapshot.status.chat_attenuation = status.chat_attenuation;
    snapshot.last_response_at = Some(now());
}
fn set_and_confirm(
    io: &mut impl SurroundIo,
    enabled: bool,
) -> std::result::Result<Status, MonitorError> {
    for packet in surround_packets(enabled) {
        io.write(&packet)?;
    }
    for _ in 0..4 {
        if let Ok(status) = audio_status(io) {
            if status.surround.as_ref().is_some_and(|r| r.value == enabled) {
                return Ok(status);
            }
        }
    }
    Err(MonitorError::new(
        "unconfirmed",
        "The receiver did not confirm the 7.1 change",
    ))
}
fn apply_surround(
    io: &mut impl SurroundIo,
    snapshot: &mut Snapshot,
    change: HardwareChange,
) -> std::result::Result<Snapshot, MonitorError> {
    snapshot.status.expire(now());
    if snapshot.connection != "connected"
        || !snapshot.status.powered.as_ref().is_some_and(|r| r.value)
    {
        return Err(MonitorError::new(
            "disconnected",
            "Turn on the selected headset before changing 7.1",
        ));
    }
    let current = audio_status(io)?;
    let previous = current
        .surround
        .as_ref()
        .ok_or_else(|| MonitorError::new("protocol", "The headset did not report its 7.1 state"))?
        .value;
    let (enabled, undo) = match change {
        HardwareChange::Surround { enabled } => (enabled, false),
        HardwareChange::UndoSurround => (
            snapshot.previous_surround.ok_or_else(|| {
                MonitorError::new("no_undo", "No 7.1 change to undo in this connection")
            })?,
            true,
        ),
    };
    merge_audio(snapshot, current);
    if previous != enabled {
        match set_and_confirm(io, enabled) {
            Ok(status) => merge_audio(snapshot, status),
            Err(original) => {
                if let Ok(status) = set_and_confirm(io, previous) {
                    merge_audio(snapshot, status);
                    return Err(MonitorError::new("restored", original.detail));
                }
                snapshot.status.surround = None;
                snapshot.previous_surround = Some(previous);
                snapshot.can_undo_surround = true;
                return Err(MonitorError::new("rollback_failed", "7.1 change and restoration could not be confirmed; reload and retry restoration"));
            }
        }
        snapshot.previous_surround = if undo { None } else { Some(previous) };
        snapshot.can_undo_surround = !undo;
    } else if undo {
        snapshot.previous_surround = None;
        snapshot.can_undo_surround = false;
    }
    snapshot.sampled_at = now();
    Ok(snapshot.clone())
}
struct DeviceControls<'a> {
    device: &'a HidDevice,
}
impl SurroundIo for DeviceControls<'_> {
    fn write(&mut self, packet: &[u8; 62]) -> std::result::Result<(), MonitorError> {
        self.device
            .send_feature_report(packet)
            .map_err(|e| MonitorError::new("transport", e))?;
        // DSP restart occurs after the final channel and takes about one second.
        thread::sleep(Duration::from_millis(if packet[10] == 8 {
            1200
        } else {
            80
        }));
        Ok(())
    }
    fn status(&mut self) -> std::result::Result<Vec<u8>, MonitorError> {
        // The reply is an asynchronous input report, not the feature-report ACK.
        // Drain queued packets so a reply from before this query cannot confirm it.
        for _ in 0..16 {
            let mut old = [0u8; 64];
            if self
                .device
                .read_timeout(&mut old, 0)
                .map_err(|e| MonitorError::new("transport", e))?
                == 0
            {
                break;
            }
        }
        let _ = request(self.device, None)?;
        let end = Instant::now() + Duration::from_millis(700);
        while Instant::now() < end {
            let mut packet = [0u8; 64];
            let n = self
                .device
                .read_timeout(&mut packet, 50)
                .map_err(|e| MonitorError::new("transport", e))?;
            let mut state = Status::default();
            if n > 0 && decode(&mut state, &packet[..n], now()) && state.surround.is_some() {
                return Ok(packet[..n].to_vec());
            }
        }
        Err(MonitorError::new(
            "unconfirmed",
            "No fresh audio response to the status query",
        ))
    }
}

struct Control {
    stop: AtomicBool,
    refresh: AtomicBool,
    heartbeat: Mutex<Instant>,
    snapshot: Mutex<Snapshot>,
    pending: Mutex<Option<Operation>>,
    epoch: AtomicU64,
}
impl Control {
    fn active(&self) -> bool {
        !self.stop.load(Ordering::Relaxed)
            && self
                .heartbeat
                .lock()
                .is_ok_and(|h| h.elapsed() < Duration::from_secs(15))
    }
    fn update(&self, f: impl FnOnce(&mut Snapshot)) {
        if let Ok(mut s) = self.snapshot.lock() {
            f(&mut s);
        }
    }
}
fn listen(id: String, control: Arc<Control>) {
    while control.active() {
        let result = (|| {
            let api = HidApi::new().map_err(|e| MonitorError::new("transport", e))?;
            let info = resolve(&api, &id)?;
            let device = open(&api, &info)?;
            control.epoch.fetch_add(1, Ordering::Relaxed);
            control.update(|s| s.unavailable("checking", None));
            let mut commands = [Some(1), Some(0x11), None, Some(2), Some(3)].into_iter();
            let mut next_command = Instant::now();
            let mut next_poll = Instant::now() + Duration::from_secs(30);
            let mut next_presence = Instant::now() + Duration::from_secs(2);
            let opened = Instant::now();
            while control.active() {
                let operation = control
                    .pending
                    .lock()
                    .ok()
                    .and_then(|mut pending| pending.take());
                if let Some(operation) = operation {
                    let result = if operation.epoch != control.epoch.load(Ordering::Relaxed)
                        || Instant::now() > operation.expires
                    {
                        Err(MonitorError::new(
                            "disconnected",
                            "Connection changed before applying 7.1",
                        ))
                    } else {
                        // Only this worker owns the HID handle. Do not hold the snapshot
                        // mutex across USB I/O: the UI must keep receiving its heartbeat.
                        let mut snapshot = control
                            .snapshot
                            .lock()
                            .map_err(|e| MonitorError::new("transport", e))?
                            .clone();
                        let result = apply_surround(
                            &mut DeviceControls { device: &device },
                            &mut snapshot,
                            operation.change,
                        );
                        control.update(|s| *s = snapshot);
                        result
                    };
                    let _ = operation.reply.send(result);
                }
                if control.refresh.swap(false, Ordering::Relaxed) || Instant::now() >= next_poll {
                    commands = [Some(1), Some(0x11), None, Some(2), Some(3)].into_iter();
                    next_command = Instant::now();
                    next_poll = Instant::now() + Duration::from_secs(30);
                }
                if Instant::now() >= next_command {
                    if let Some(command) = commands.next() {
                        let feature = request(&device, command)?;
                        control.update(|s| s.packet(&feature));
                    }
                    next_command = Instant::now() + Duration::from_millis(500);
                }
                let mut packet = [0u8; 64];
                let n = device
                    .read_timeout(&mut packet, 50)
                    .map_err(|e| MonitorError::new("transport", e))?;
                if n > 0 {
                    control.update(|s| s.packet(&packet[..n]));
                }
                if Instant::now() >= next_presence {
                    let current = HidApi::new().map_err(|e| MonitorError::new("transport", e))?;
                    let found = resolve(&current, &id)?;
                    if found.path() != info.path() {
                        return Err(MonitorError::new("disconnected", "Receiver changed path"));
                    }
                    next_presence = Instant::now() + Duration::from_secs(2);
                }
                control.update(|s| {
                    let time = now();
                    s.status.expire(time);
                    if s.last_response_at
                        .map_or(opened.elapsed() > Duration::from_secs(5), |t| {
                            time.saturating_sub(t) > STALE_MS
                        })
                    {
                        s.connection = "no_response";
                    }
                });
            }
            Ok::<_, MonitorError>(())
        })();
        if let Some(operation) = control
            .pending
            .lock()
            .ok()
            .and_then(|mut pending| pending.take())
        {
            let _ = operation.reply.send(Err(MonitorError::new(
                "disconnected",
                "Headset connection ended",
            )));
        }
        if let Err(e) = result {
            control.update(|s| {
                s.unavailable(
                    if e.code == "disconnected" {
                        "disconnected"
                    } else {
                        "error"
                    },
                    Some(e),
                )
            });
        }
        for _ in 0..20 {
            if !control.active() {
                return;
            }
            thread::sleep(Duration::from_millis(100));
        }
    }
}
struct Monitor {
    token: u64,
    control: Arc<Control>,
    thread: Option<JoinHandle<()>>,
}
impl Drop for Monitor {
    fn drop(&mut self) {
        self.control.stop.store(true, Ordering::Relaxed);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}
#[derive(Default)]
pub struct Service {
    monitor: Mutex<Option<Monitor>>,
    next: AtomicU64,
}
impl Service {
    pub fn start(&self, id: String) -> Result<u64> {
        // Only a discovered supported receiver may create a monitor. A missing receiver
        // is allowed after selection so the worker can wait for reconnection.
        if !id.starts_with("cloud-flight-s:") || id.len() > 4096 {
            return Err("Invalid headset identity".into());
        }
        let mut slot = self.monitor.lock().map_err(|e| e.to_string())?;
        drop(slot.take());
        let token = self.next.fetch_add(1, Ordering::Relaxed) + 1;
        let control = Arc::new(Control {
            stop: AtomicBool::new(false),
            refresh: AtomicBool::new(false),
            heartbeat: Mutex::new(Instant::now()),
            snapshot: Mutex::new(Snapshot::default()),
            pending: Mutex::new(None),
            epoch: AtomicU64::new(0),
        });
        let worker = control.clone();
        let thread = thread::Builder::new()
            .name("headset-monitor".into())
            .spawn(move || listen(id, worker))
            .map_err(|e| e.to_string())?;
        *slot = Some(Monitor {
            token,
            control,
            thread: Some(thread),
        });
        Ok(token)
    }
    pub fn snapshot(&self, token: u64, refresh: bool) -> Result<Snapshot> {
        let slot = self.monitor.lock().map_err(|e| e.to_string())?;
        let m = slot
            .as_ref()
            .filter(|m| m.token == token)
            .ok_or("Headset session expired")?;
        if m.thread.as_ref().is_some_and(|t| t.is_finished()) {
            return Err("Headset session expired".into());
        }
        *m.control.heartbeat.lock().map_err(|e| e.to_string())? = Instant::now();
        if refresh {
            m.control.refresh.store(true, Ordering::Relaxed);
        }
        let mut s = m
            .control
            .snapshot
            .lock()
            .map_err(|e| e.to_string())?
            .clone();
        s.sampled_at = now();
        s.status.expire(s.sampled_at);
        Ok(s)
    }
    pub fn apply(
        &self,
        token: u64,
        change: HardwareChange,
    ) -> std::result::Result<Snapshot, MonitorError> {
        if std::env::var("ZEROKEY_ALLOW_HEADSET_WRITE").as_deref() != Ok("1") {
            return Err(MonitorError::new(
                "unsupported",
                "7.1 writing is not validated for this unit; use diagnostic opt-in only",
            ));
        }
        let (reply, receiver) = std::sync::mpsc::sync_channel(1);
        {
            let slot = self
                .monitor
                .lock()
                .map_err(|e| MonitorError::new("session", e))?;
            let monitor = slot
                .as_ref()
                .filter(|m| m.token == token && m.control.active())
                .ok_or_else(|| MonitorError::new("session", "Headset session expired"))?;
            let mut pending = monitor
                .control
                .pending
                .lock()
                .map_err(|e| MonitorError::new("session", e))?;
            if pending.is_some() {
                return Err(MonitorError::new("busy", "A headset change is pending"));
            }
            *pending = Some(Operation {
                change,
                epoch: monitor.control.epoch.load(Ordering::Relaxed),
                expires: Instant::now() + Duration::from_secs(2),
                reply,
            });
        }
        receiver
            .recv_timeout(Duration::from_secs(12))
            .map_err(|e| MonitorError::new("unconfirmed", e))?
    }
    pub fn stop(&self, token: u64) -> Result<()> {
        let mut slot = self.monitor.lock().map_err(|e| e.to_string())?;
        if slot.as_ref().is_some_and(|m| m.token == token) {
            drop(slot.take());
        }
        Ok(())
    }
}
/// Bounded diagnostic using the same listener as the desktop UI.
pub fn read(id: &str) -> Result<Snapshot> {
    let service = Service::default();
    let token = service.start(id.into())?;
    thread::sleep(Duration::from_millis(3000));
    service.snapshot(token, false)
}
#[cfg(test)]
mod tests {
    use super::*;
    fn packet(kind: u8, value: u8) -> [u8; 12] {
        let mut p = [0; 12];
        p[0] = 11;
        p[3] = kind;
        p[4] = value;
        p
    }
    struct FakeControls {
        enabled: bool,
        writes: Vec<[u8; 62]>,
        ignore: bool,
        fail: bool,
    }
    impl SurroundIo for FakeControls {
        fn write(&mut self, packet: &[u8; 62]) -> std::result::Result<(), MonitorError> {
            self.writes.push(*packet);
            if self.fail {
                return Err(MonitorError::new("transport", "Synthetic write failure"));
            }
            if !self.ignore && packet[10] == 8 {
                self.enabled = packet[14] != 0;
            }
            Ok(())
        }
        fn status(&mut self) -> std::result::Result<Vec<u8>, MonitorError> {
            let mut report = vec![0u8; 62];
            report[0] = 7;
            report[4] = 0xff;
            report[10..22].copy_from_slice(&[
                10,
                0,
                if self.enabled { 2 } else { 0 },
                3,
                0,
                0,
                0,
                1,
                0,
                0,
                0,
                1,
            ]);
            Ok(report)
        }
    }
    fn controllable() -> Snapshot {
        let mut s = Snapshot::default();
        s.packet(&packet(1, 1));
        s
    }
    fn controls() -> FakeControls {
        FakeControls {
            enabled: false,
            writes: vec![],
            ignore: false,
            fail: false,
        }
    }
    #[test]
    fn surround_uses_documented_channels_and_undo_restores_the_read_baseline() {
        let mut io = controls();
        let mut snapshot = controllable();
        let result = apply_surround(
            &mut io,
            &mut snapshot,
            HardwareChange::Surround { enabled: true },
        )
        .unwrap();
        assert!(result.can_undo_surround);
        assert!(result.status.surround.unwrap().value);
        assert_eq!(
            io.writes.iter().map(|p| p[10]).collect::<Vec<_>>(),
            vec![1, 2, 8]
        );
        assert_eq!(
            &io.writes[0][..15],
            &[6, 0, 13, 0, 155, 1, 0, 104, 74, 142, 1, 0, 0, 0, 1]
        );
        let result = apply_surround(&mut io, &mut snapshot, HardwareChange::UndoSurround).unwrap();
        assert!(!result.can_undo_surround);
        assert!(!result.status.surround.unwrap().value);
        assert!(!io.enabled);
    }
    #[test]
    fn ignored_surround_changes_are_not_success_and_restore_is_confirmed() {
        let mut io = controls();
        io.ignore = true;
        let mut snapshot = controllable();
        let error = apply_surround(
            &mut io,
            &mut snapshot,
            HardwareChange::Surround { enabled: true },
        )
        .unwrap_err();
        assert_eq!(error.code, "restored");
        assert!(!snapshot.status.surround.unwrap().value);
        assert_eq!(io.writes.len(), 6);
    }
    #[test]
    fn failed_restoration_preserves_recovery_and_does_not_claim_a_mode() {
        let mut io = controls();
        io.fail = true;
        let mut snapshot = controllable();
        assert_eq!(
            apply_surround(
                &mut io,
                &mut snapshot,
                HardwareChange::Surround { enabled: true }
            )
            .unwrap_err()
            .code,
            "rollback_failed"
        );
        assert!(snapshot.can_undo_surround);
        assert!(snapshot.status.surround.is_none());
    }
    #[test]
    fn unknown_power_and_missing_undo_never_write_configuration() {
        let mut io = controls();
        let mut snapshot = Snapshot::default();
        assert!(apply_surround(
            &mut io,
            &mut snapshot,
            HardwareChange::Surround { enabled: true }
        )
        .is_err());
        snapshot = controllable();
        assert_eq!(
            apply_surround(&mut io, &mut snapshot, HardwareChange::UndoSurround)
                .unwrap_err()
                .code,
            "no_undo"
        );
        assert!(io.writes.is_empty());
    }
    #[test]
    fn decodes_audio_inside_status_envelope_and_shutdown_event() {
        let mut s = Status::default();
        let mut report = [0u8; 62];
        report[0] = 7;
        report[4] = 0xff;
        report[10..22].copy_from_slice(&[10, 0, 2, 3, 18, 0, 0xf6, 1, 0, 0, 0, 1]);
        assert!(decode(&mut s, &report, 100));
        assert!(s.surround.as_ref().unwrap().value);
        assert!(s.muted.as_ref().unwrap().value);
        assert_eq!(s.chat_attenuation.as_ref().unwrap().value, -10);
        assert_eq!(s.game_attenuation.as_ref().unwrap().value, 0);
        assert!(!decode(&mut s, &report[..21], 200));
        assert!(decode(&mut s, &packet(1, 3), 300));
        assert!(!s.powered.unwrap().value);
        assert!(s.game_attenuation.is_none());
    }
    #[test]
    fn partial_packets_preserve_other_readings_and_reject_invalid_data() {
        let mut s = Status::default();
        let mut battery = packet(2, 0);
        battery[7] = 30;
        assert!(decode(&mut s, &battery, 100));
        assert!(decode(&mut s, &packet(3, 1), 200));
        assert_eq!(s.battery.as_ref().unwrap().observed_at, 100);
        assert_eq!(s.charging.as_ref().unwrap().value, true);
        battery[7] = 255;
        assert!(!decode(&mut s, &battery, 300));
        assert!(!decode(&mut s, &[11, 0, 0, 2], 300));
        assert_eq!(s.battery.unwrap().value, 30);
    }
    #[test]
    fn powering_off_invalidates_battery_and_audio_until_new_updates() {
        let mut s = Status::default();
        let audio = [10, 0, 2, 3, 18, 0, 0, 0, 0, 0, 0, 0];
        decode(&mut s, &audio, 100);
        assert!(s.muted.as_ref().unwrap().value);
        decode(&mut s, &packet(1, 0), 200);
        assert!(s.muted.is_none());
        assert!(!decode(&mut s, &audio, 300));
        decode(&mut s, &packet(1, 1), 400);
        assert!(s.muted.is_none());
        assert!(decode(&mut s, &audio, 500));
        assert!(s.monitoring.unwrap().value);
    }
    #[test]
    fn readings_expire_individually() {
        let mut s = Status::default();
        decode(&mut s, &packet(1, 1), 1);
        decode(&mut s, &packet(3, 1), 50_000);
        s.expire(91_000);
        assert!(s.powered.is_none());
        assert!(s.charging.is_some());
    }
    #[test]
    fn connection_failures_clear_previous_device_state() {
        let mut s = Snapshot::default();
        s.packet(&packet(1, 1));
        s.unavailable("disconnected", None);
        assert!(s.status.powered.is_none());
        assert!(s.last_response_at.is_none());
    }
    #[test]
    fn old_view_cannot_stop_or_read_new_session() {
        let service = Service::default();
        let old = service.start("cloud-flight-s:missing-one".into()).unwrap();
        let new = service.start("cloud-flight-s:missing-two".into()).unwrap();
        service.stop(old).unwrap();
        assert!(service.snapshot(old, false).is_err());
        assert!(service.snapshot(new, false).is_ok());
        service.stop(new).unwrap();
    }
}
