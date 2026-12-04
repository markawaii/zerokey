//! Local six-band processing. Only an explicitly selected USB output is routed.
use crate::headset_audio::{AudioError, Result};
use serde::{Deserialize, Serialize};
#[cfg(any(target_os = "linux", test))]
use serde_json::{json, Value};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    sync::Mutex,
};
pub const FREQUENCIES: [u32; 6] = [60, 250, 1000, 4000, 8000, 16000];
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub balance: i16,
    pub bands: [f32; 6],
}
impl Config {
    pub fn validate(&self) -> Result<()> {
        if !(-100..=100).contains(&self.balance)
            || self
                .bands
                .iter()
                .any(|g| !g.is_finite() || !(-12.0..=12.0).contains(g))
        {
            return Err(AudioError::new(
                "dsp_range",
                "Balance must be -100..100; gains must be finite and -12..12 dB",
            ));
        }
        Ok(())
    }
    pub fn headroom_db(&self) -> f32 {
        -self.bands.iter().map(|g| g.max(0.0)).sum::<f32>()
    }
    #[cfg(any(target_os = "linux", test))]
    fn gains(&self) -> [f64; 2] {
        let gain = 10f64.powf(self.headroom_db() as f64 / 20.0);
        [
            gain * (1.0 - self.balance.max(0) as f64 / 100.0),
            gain * (1.0 + self.balance.min(0) as f64 / 100.0),
        ]
    }
    #[cfg(target_os = "linux")]
    fn controls(&self) -> BTreeMap<String, f64> {
        let mut params = BTreeMap::new();
        for side in ["l", "r"] {
            for (i, gain) in self.bands.iter().enumerate() {
                params.insert(format!("eq_{side}{i}:Gain"), *gain as f64);
            }
        }
        for (side, gain) in ["l", "r"].into_iter().zip(self.gains()) {
            params.insert(format!("gain_{side}:Gain 1"), gain);
        }
        params
    }
}
#[cfg(any(target_os = "linux", test))]
fn graph(config: &Config) -> Value {
    let mut nodes = vec![];
    let mut links = vec![];
    for (channel, side) in ["l", "r"].into_iter().enumerate() {
        for (i, freq) in FREQUENCIES.into_iter().enumerate() {
            let name = format!("eq_{side}{i}");
            nodes.push(json!({"type":"builtin","name":name,"label":"bq_peaking","control":{"Freq":freq,"Q":1.0,"Gain":config.bands[i]}}));
            if i > 0 {
                links.push(
                    json!({"output":format!("eq_{side}{}:Out",i-1),"input":format!("{name}:In")}),
                );
            }
        }
        nodes.push(json!({"type":"builtin","name":format!("gain_{side}"),"label":"mixer","control":{"Gain 1":config.gains()[channel]}}));
        links.push(json!({"output":format!("eq_{side}5:Out"),"input":format!("gain_{side}:In 1")}));
    }
    json!({"nodes":nodes,"links":links,"inputs":["eq_l0:In","eq_r0:In"],"outputs":["gain_l:Out","gain_r:Out"]})
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    pub id: String,
    pub name: String,
    pub config: Config,
    pub builtin: bool,
}
fn builtins() -> Vec<Profile> {
    [
        ("flat", "Plano", [0.; 6]),
        ("bass", "Graves", [4., 2., 0., -1., 0., 0.]),
        ("voice", "Voz", [-3., -2., 2., 3., 0., -1.]),
    ]
    .into_iter()
    .map(|(id, name, bands)| Profile {
        id: id.into(),
        name: name.into(),
        config: Config { balance: 0, bands },
        builtin: true,
    })
    .collect()
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Selection {
    config: Config,
    profile: Option<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Store {
    version: u8,
    profiles: Vec<Profile>,
    devices: BTreeMap<String, Selection>,
}
impl Default for Store {
    fn default() -> Self {
        Self {
            version: 1,
            profiles: vec![],
            devices: BTreeMap::new(),
        }
    }
}
fn file(root: &Path) -> PathBuf {
    root.join("headset-audio-profiles.json")
}
impl Store {
    fn load(root: &Path) -> Result<Self> {
        let path = file(root);
        let metadata = match std::fs::metadata(&path) {
            Ok(m) => m,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Self::default()),
            Err(e) => return Err(AudioError::new("profiles", e)),
        };
        if metadata.len() > 256 * 1024 {
            return Err(AudioError::new("profiles", "Profile file is too large"));
        }
        let store: Self = serde_json::from_slice(
            &std::fs::read(path).map_err(|e| AudioError::new("profiles", e))?,
        )
        .map_err(|e| AudioError::new("profiles", e))?;
        if store.version != 1 || store.profiles.len() > 20 || store.devices.len() > 64 {
            return Err(AudioError::new("profiles", "Unsupported profile file"));
        }
        let mut ids = std::collections::HashSet::new();
        for p in &store.profiles {
            p.config.validate()?;
            valid_name(&p.name)?;
            if p.builtin || !p.id.starts_with("custom-") || !ids.insert(&p.id) {
                return Err(AudioError::new("profiles", "Invalid profile identity"));
            }
        }
        for selection in store.devices.values() {
            selection.config.validate()?;
        }
        Ok(store)
    }
    fn save(&self, root: &Path) -> Result<()> {
        std::fs::create_dir_all(root).map_err(|e| AudioError::new("profiles", e))?;
        let temporary = root.join(format!(".headset-profiles-{}.tmp", nonce()));
        let result = (|| {
            use std::io::Write;
            let mut options = std::fs::OpenOptions::new();
            options.write(true).create_new(true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::OpenOptionsExt;
                options.mode(0o600);
            }
            let mut f = options
                .open(&temporary)
                .map_err(|e| AudioError::new("profiles", e))?;
            f.write_all(
                &serde_json::to_vec_pretty(self).map_err(|e| AudioError::new("profiles", e))?,
            )
            .map_err(|e| AudioError::new("profiles", e))?;
            f.sync_all().map_err(|e| AudioError::new("profiles", e))?;
            std::fs::rename(&temporary, file(root)).map_err(|e| AudioError::new("profiles", e))?;
            Ok(())
        })();
        if result.is_err() {
            let _ = std::fs::remove_file(temporary);
        }
        result
    }
    fn selection(&self, id: &str) -> Selection {
        self.devices.get(id).cloned().unwrap_or(Selection {
            config: Config::default(),
            profile: Some("flat".into()),
        })
    }
    fn all_profiles(&self) -> Vec<Profile> {
        builtins()
            .into_iter()
            .chain(self.profiles.clone())
            .collect()
    }
}
fn nonce() -> String {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(0);
    format!(
        "{}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    )
}
fn valid_name(name: &str) -> Result<()> {
    if name.trim().is_empty() || name.chars().count() > 40 || name.chars().any(char::is_control) {
        return Err(AudioError::new(
            "profile_name",
            "Use a name of 1 to 40 characters",
        ));
    }
    Ok(())
}
#[derive(Clone, Debug, Serialize)]
pub struct State {
    pub config: Config,
    pub selected_profile: Option<String>,
    pub profiles: Vec<Profile>,
    pub enabled: bool,
    pub available: bool,
    pub streams: usize,
    pub error: Option<AudioError>,
}
#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Change {
    Config {
        config: Config,
    },
    Enable {
        enabled: bool,
        endpoint: Option<String>,
    },
    LoadProfile {
        profile: String,
    },
    SaveProfile {
        name: String,
    },
    DeleteProfile {
        profile: String,
    },
}
#[derive(Default)]
struct Inner {
    #[cfg(target_os = "linux")]
    runtime: Option<platform::Runtime>,
    last_error: Option<(String, AudioError)>,
}
#[derive(Default)]
pub struct Service {
    inner: Mutex<Inner>,
}
impl Service {
    pub fn read(&self, root: &Path, id: &str) -> Result<State> {
        let mut inner = self.inner.lock().map_err(|e| AudioError::new("dsp", e))?;
        Self::state(&mut inner, root, id)
    }
    fn state(inner: &mut Inner, root: &Path, id: &str) -> Result<State> {
        let (store, store_error) = match Store::load(root) {
            Ok(s) => (s, None),
            Err(e) => (Store::default(), Some(e)),
        };
        let selection = store.selection(id);
        #[cfg(target_os = "linux")]
        let mut enabled = false;
        #[cfg(not(target_os = "linux"))]
        let enabled = false;
        #[cfg(target_os = "linux")]
        let mut streams = 0;
        #[cfg(not(target_os = "linux"))]
        let streams = 0;
        #[cfg(target_os = "linux")]
        if let Some(runtime) = &inner.runtime {
            if runtime.id == id {
                let status = runtime.status();
                enabled = status.enabled;
                streams = status.streams;
                if let Some(error) = status.error {
                    inner.last_error = Some((id.into(), error));
                }
            }
        }
        #[cfg(target_os = "linux")]
        if inner.runtime.as_ref().is_some_and(|r| r.finished()) {
            inner.runtime.take();
        }
        Ok(State {
            config: selection.config,
            selected_profile: selection.profile,
            profiles: store.all_profiles(),
            enabled,
            available: cfg!(target_os = "linux"),
            streams,
            error: store_error.or_else(|| {
                inner
                    .last_error
                    .as_ref()
                    .filter(|(device, _)| device == id)
                    .map(|(_, e)| e.clone())
            }),
        })
    }
    pub fn change(&self, root: &Path, id: &str, change: Change) -> Result<State> {
        if !id.starts_with("cloud-flight-s:") || id.len() > 4096 {
            return Err(AudioError::new("selection", "Invalid headset identity"));
        }
        let mut inner = self.inner.lock().map_err(|e| AudioError::new("dsp", e))?;
        if matches!(change, Change::Enable { enabled: false, .. }) {
            #[cfg(target_os = "linux")]
            if inner.runtime.as_ref().is_some_and(|r| r.id == id) {
                let mut r = inner.runtime.take().unwrap();
                if let Err(e) = r.stop() {
                    inner.last_error = Some((id.into(), e));
                }
            }
            return Self::state(&mut inner, root, id);
        }
        #[cfg(target_os = "linux")]
        let starting = matches!(change, Change::Enable { enabled: true, .. });
        let mut store = Store::load(root)?;
        if !store.devices.contains_key(id) && store.devices.len() >= 64 {
            return Err(AudioError::new("profiles", "Device profile limit reached"));
        }
        let old = store.selection(id);
        let mut selection = old.clone();
        match change {
            Change::Enable {
                enabled: true,
                endpoint,
            } => {
                #[cfg(not(target_os = "linux"))]
                {
                    let _ = endpoint;
                    return Err(AudioError::new(
                        "unsupported",
                        "Processing currently requires PipeWire on Linux",
                    ));
                }
                #[cfg(target_os = "linux")]
                {
                    if let Some(mut previous) = inner.runtime.take() {
                        if let Err(error) = previous.stop() {
                            inner.last_error = Some((previous.id.clone(), error));
                        }
                    }
                    let target = crate::headset_audio::selected_output(
                        id,
                        endpoint
                            .as_deref()
                            .ok_or_else(|| AudioError::new("selection", "Select an output"))?,
                    )?;
                    if target.channels != ["front-left", "front-right"] {
                        return Err(AudioError::new("stereo", "Select a stereo headset output"));
                    }
                    inner.runtime = Some(platform::Runtime::start(
                        id.into(),
                        target,
                        old.config.clone(),
                    )?);
                    inner.last_error = None;
                }
            }
            Change::Config { config } => {
                config.validate()?;
                selection.config = config;
                selection.profile = store
                    .all_profiles()
                    .into_iter()
                    .find(|p| p.config == selection.config)
                    .map(|p| p.id);
            }
            Change::LoadProfile { profile } => {
                let p = store
                    .all_profiles()
                    .into_iter()
                    .find(|p| p.id == profile)
                    .ok_or_else(|| AudioError::new("profiles", "Profile no longer exists"))?;
                selection = Selection {
                    config: p.config,
                    profile: Some(p.id),
                };
            }
            Change::SaveProfile { name } => {
                let name = name.trim().to_owned();
                valid_name(&name)?;
                if store.profiles.len() >= 20 {
                    return Err(AudioError::new(
                        "profile_limit",
                        "At most 20 custom profiles",
                    ));
                }
                if store
                    .all_profiles()
                    .iter()
                    .any(|p| p.name.to_lowercase() == name.to_lowercase())
                {
                    return Err(AudioError::new(
                        "profile_name",
                        "A profile with this name already exists",
                    ));
                }
                let profile = Profile {
                    id: format!("custom-{}", nonce()),
                    name,
                    config: old.config.clone(),
                    builtin: false,
                };
                selection.profile = Some(profile.id.clone());
                store.profiles.push(profile);
            }
            Change::DeleteProfile { profile } => {
                let previous = store.profiles.len();
                store.profiles.retain(|p| p.id != profile);
                if store.profiles.len() == previous {
                    return Err(AudioError::new(
                        "profiles",
                        "Only a custom profile can be deleted",
                    ));
                }
                for device in store.devices.values_mut() {
                    if device.profile.as_deref() == Some(&profile) {
                        device.profile = None;
                    }
                }
                if selection.profile.as_deref() == Some(&profile) {
                    selection.profile = None;
                }
            }
            Change::Enable { enabled: false, .. } => unreachable!(),
        }
        if selection.config != old.config {
            #[cfg(target_os = "linux")]
            if let Some(runtime) = inner
                .runtime
                .as_mut()
                .filter(|r| r.id == id && r.status().enabled)
            {
                runtime.update(selection.config.clone())?;
            }
        }
        store.devices.insert(id.into(), selection);
        if let Err(error) = store.save(root) {
            #[cfg(target_os = "linux")]
            if starting {
                if let Some(mut runtime) = inner.runtime.take() {
                    let _ = runtime.stop();
                }
            }
            #[cfg(target_os = "linux")]
            if let Some(runtime) = inner
                .runtime
                .as_mut()
                .filter(|r| r.id == id && r.status().enabled)
            {
                if runtime.update(old.config).is_err() {
                    let _ = runtime.stop();
                }
            }
            return Err(error);
        }
        inner.last_error = None;
        Self::state(&mut inner, root, id)
    }
    pub fn shutdown(&self) {
        #[cfg(target_os = "linux")]
        if let Ok(mut inner) = self.inner.lock() {
            if let Some(mut runtime) = inner.runtime.take() {
                let _ = runtime.stop();
            }
        }
    }
}
impl Drop for Service {
    fn drop(&mut self) {
        self.shutdown();
    }
}

#[cfg(target_os = "linux")]
mod platform {
    use super::*;
    use crate::headset_audio::{run_tool, selected_output, Endpoint};
    use std::{
        io::Write,
        process::{Child, ChildStdin, Command, Stdio},
        sync::{mpsc, Arc},
        thread::{self, JoinHandle},
        time::{Duration, Instant},
    };
    #[derive(Clone, Default)]
    pub struct Status {
        pub enabled: bool,
        pub streams: usize,
        pub error: Option<AudioError>,
    }
    enum CommandMessage {
        Update(Config, mpsc::SyncSender<Result<()>>),
        Stop,
    }
    pub struct Runtime {
        pub id: String,
        sender: mpsc::Sender<CommandMessage>,
        thread: Option<JoinHandle<()>>,
        status: Arc<Mutex<Status>>,
    }
    impl Runtime {
        pub fn start(id: String, target: Endpoint, config: Config) -> Result<Self> {
            let (sender, receiver) = mpsc::channel();
            let (ready, wait) = mpsc::sync_channel(1);
            let status = Arc::new(Mutex::new(Status::default()));
            let shared = status.clone();
            let device = id.clone();
            let worker = thread::Builder::new()
                .name("headset-dsp".into())
                .spawn(move || {
                    let mut session = match Session::start(device, target, config) {
                        Ok(s) => s,
                        Err(e) => {
                            let _ = ready.send(Err(e));
                            return;
                        }
                    };
                    if let Ok(mut s) = shared.lock() {
                        s.enabled = true;
                        s.streams = session.moved.len();
                    }
                    let _ = ready.send(Ok(()));
                    let mut error = None;
                    loop {
                        match receiver.recv_timeout(Duration::from_secs(1)) {
                            Ok(CommandMessage::Stop)
                            | Err(mpsc::RecvTimeoutError::Disconnected) => break,
                            Ok(CommandMessage::Update(config, reply)) => {
                                let result = session.update(&config);
                                let failed =
                                    result.as_ref().is_err_and(|e| e.code == "dsp_restore");
                                let _ = reply.send(result);
                                if failed {
                                    error = Some(AudioError::new(
                                        "dsp_restore",
                                        "Filter update and rollback failed",
                                    ));
                                    break;
                                }
                            }
                            Err(mpsc::RecvTimeoutError::Timeout) => {}
                        }
                        if let Err(e) = session.refresh() {
                            error = Some(e);
                            break;
                        }
                        if let Ok(mut s) = shared.lock() {
                            s.streams = session.moved.len();
                        }
                    }
                    if let Err(e) = session.restore() {
                        error = Some(e);
                    }
                    if let Ok(mut s) = shared.lock() {
                        s.enabled = false;
                        s.streams = 0;
                        s.error = error;
                    }
                })
                .map_err(|e| AudioError::new("dsp", e))?;
            let mut runtime = Self {
                id,
                sender,
                thread: Some(worker),
                status,
            };
            match wait.recv_timeout(Duration::from_secs(20)) {
                Ok(Ok(())) => Ok(runtime),
                Ok(Err(e)) => {
                    let _ = runtime.stop();
                    Err(e)
                }
                Err(e) => {
                    let _ = runtime.stop();
                    Err(AudioError::new("dsp", e))
                }
            }
        }
        pub fn finished(&self) -> bool {
            self.thread
                .as_ref()
                .is_none_or(|thread| thread.is_finished())
        }
        pub fn status(&self) -> Status {
            self.status.lock().map(|s| s.clone()).unwrap_or_default()
        }
        pub fn update(&mut self, config: Config) -> Result<()> {
            let (reply, wait) = mpsc::sync_channel(1);
            self.sender
                .send(CommandMessage::Update(config, reply))
                .map_err(|e| AudioError::new("dsp", e))?;
            wait.recv_timeout(Duration::from_secs(20))
                .map_err(|e| AudioError::new("dsp", e))?
        }
        pub fn stop(&mut self) -> Result<()> {
            let _ = self.sender.send(CommandMessage::Stop);
            if let Some(t) = self.thread.take() {
                let _ = t.join();
            }
            if let Some(e) = self.status().error {
                Err(e)
            } else {
                Ok(())
            }
        }
    }
    impl Drop for Runtime {
        fn drop(&mut self) {
            let _ = self.stop();
        }
    }
    fn list(kind: &str) -> Result<Vec<Value>> {
        serde_json::from_str(&run_tool("pactl", &["-f", "json", "list", kind])?)
            .map_err(|e| AudioError::new("dsp", e))
    }
    fn dump() -> Result<Vec<Value>> {
        serde_json::from_str(&run_tool("pw-dump", &[])?).map_err(|e| AudioError::new("dsp", e))
    }
    fn serial(node: &Value) -> Option<String> {
        node["properties"]["object.serial"]
            .as_str()
            .map(str::to_owned)
            .or_else(|| {
                node["properties"]["object.serial"]
                    .as_u64()
                    .map(|s| s.to_string())
            })
    }
    fn pw_node(data: &[Value], name: &str) -> Option<(u64, String)> {
        data.iter().find_map(|n| {
            let p = &n["info"]["props"];
            if p["node.name"].as_str() != Some(name) {
                return None;
            }
            Some((n["id"].as_u64()?, p["object.serial"].as_u64()?.to_string()))
        })
    }
    fn filter_args(name: &str, target: &Endpoint, config: &Config) -> Value {
        json!({"node.description":"ZeroKey · HyperX Cloud Flight S","media.name":"ZeroKey headset processing","audio.channels":2,"audio.position":["FL","FR"],"filter.graph":graph(config),"capture.props":{"node.name":name,"node.description":"ZeroKey · HyperX Cloud Flight S","media.class":"Audio/Sink","node.virtual":true,"priority.session":0},"playback.props":{"node.name":format!("{name}.output"),"node.passive":true,"target.object":target.serial,"node.dont-reconnect":true,"node.dont-fallback":true}})
    }
    struct Session {
        id: String,
        target: Endpoint,
        name: String,
        child: Child,
        input: Option<ChildStdin>,
        node: (u64, String),
        sink: u64,
        config: Config,
        moved: BTreeMap<String, u64>,
        closed: bool,
    }
    impl Session {
        fn start(id: String, target: Endpoint, config: Config) -> Result<Self> {
            config.validate()?;
            let name = format!("zerokey.headset.{}", nonce());
            let args = filter_args(&name, &target, &config);
            use std::os::unix::process::CommandExt;
            let mut command = Command::new("pw-cli");
            command
                .stdin(Stdio::piped())
                .stdout(Stdio::null())
                .stderr(Stdio::null());
            let parent = std::process::id() as libc::pid_t;
            // pw-cli stays alive on stdin EOF. Kill it if its owning thread/process
            // dies, so a crashed host cannot leave an orphan processing graph.
            unsafe {
                command.pre_exec(move || {
                    if libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM) != 0 {
                        return Err(std::io::Error::last_os_error());
                    }
                    if libc::getppid() != parent {
                        libc::raise(libc::SIGTERM);
                    }
                    Ok(())
                });
            }
            let mut child = command
                .spawn()
                .map_err(|e| AudioError::new("missing_pipewire", e))?;
            let input = child.stdin.take();
            let mut s = Self {
                id,
                target,
                name,
                child,
                input,
                node: (0, String::new()),
                sink: 0,
                config,
                moved: BTreeMap::new(),
                closed: false,
            };
            let result = (|| {
                s.input
                    .as_mut()
                    .ok_or_else(|| AudioError::new("dsp", "No control pipe"))?
                    .write_all(
                        format!("load-module libpipewire-module-filter-chain {args}\n").as_bytes(),
                    )
                    .map_err(|e| AudioError::new("dsp", e))?;
                s.input
                    .as_mut()
                    .unwrap()
                    .flush()
                    .map_err(|e| AudioError::new("dsp", e))?;
                let deadline = Instant::now() + Duration::from_secs(5);
                loop {
                    if s.child
                        .try_wait()
                        .map_err(|e| AudioError::new("dsp", e))?
                        .is_some()
                    {
                        return Err(AudioError::new(
                            "dsp",
                            "PipeWire could not create the equalizer",
                        ));
                    }
                    let nodes = dump()?;
                    if let Some(node) = pw_node(&nodes, &s.name) {
                        if let Some(sink) = list("sinks")?
                            .iter()
                            .find(|n| n["name"].as_str() == Some(&s.name))
                            .and_then(|n| n["index"].as_u64())
                        {
                            s.node = node;
                            s.sink = sink;
                            break;
                        }
                    }
                    if Instant::now() > deadline {
                        return Err(AudioError::new("dsp", "Equalizer output did not appear"));
                    }
                    thread::sleep(Duration::from_millis(100));
                }
                s.check_target()?;
                s.confirm_controls(&s.config)?;
                s.refresh()?;
                Ok(())
            })();
            match result {
                Ok(()) => Ok(s),
                Err(e) => {
                    let _ = s.restore();
                    Err(e)
                }
            }
        }
        fn check_target(&self) -> Result<()> {
            let selected = selected_output(&self.id, &self.target.id)?;
            if selected.serial != self.target.serial {
                return Err(AudioError::new(
                    "disconnected",
                    "Headset output generation changed",
                ));
            }
            Ok(())
        }
        fn check_node(&self) -> Result<Vec<Value>> {
            let data = dump()?;
            if pw_node(&data, &self.name) != Some(self.node.clone()) {
                return Err(AudioError::new("dsp", "Processing node disappeared"));
            }
            Ok(data)
        }
        fn confirm_controls(&self, config: &Config) -> Result<()> {
            let data = self.check_node()?;
            let node = data
                .iter()
                .find(|n| n["id"].as_u64() == Some(self.node.0))
                .unwrap();
            let mut actual = BTreeMap::new();
            if let Some(props) = node["info"]["params"]["Props"].as_array() {
                for prop in props {
                    if let Some(values) = prop["params"].as_array() {
                        for pair in values.chunks_exact(2) {
                            if let (Some(name), Some(value)) = (pair[0].as_str(), pair[1].as_f64())
                            {
                                actual.insert(name.to_owned(), value);
                            }
                        }
                    }
                }
            }
            if config
                .controls()
                .iter()
                .all(|(k, v)| actual.get(k).is_some_and(|a| (a - v).abs() < 0.001))
            {
                Ok(())
            } else {
                Err(AudioError::new(
                    "dsp_unconfirmed",
                    "PipeWire did not confirm the filter controls",
                ))
            }
        }
        fn send_config(&self, config: &Config) -> Result<()> {
            self.check_node()?;
            let values: Vec<Value> = config
                .controls()
                .into_iter()
                .flat_map(|(k, v)| [json!(k), json!(v)])
                .collect();
            run_tool(
                "pw-cli",
                &[
                    "set-param",
                    &self.node.0.to_string(),
                    "Props",
                    &json!({"params":values}).to_string(),
                ],
            )?;
            for _ in 0..3 {
                if self.confirm_controls(config).is_ok() {
                    return Ok(());
                }
                thread::sleep(Duration::from_millis(50));
            }
            Err(AudioError::new(
                "dsp_unconfirmed",
                "Processing controls were not confirmed",
            ))
        }
        fn update(&mut self, config: &Config) -> Result<()> {
            config.validate()?;
            self.check_target()?;
            if let Err(e) = self.send_config(config) {
                if self.send_config(&self.config).is_err() {
                    return Err(AudioError::new(
                        "dsp_restore",
                        "Could not restore previous processing controls",
                    ));
                }
                return Err(e);
            }
            self.config = config.clone();
            Ok(())
        }
        fn refresh(&mut self) -> Result<()> {
            self.check_target()?;
            if self
                .child
                .try_wait()
                .map_err(|e| AudioError::new("dsp", e))?
                .is_some()
            {
                return Err(AudioError::new("dsp", "Processing client stopped"));
            }
            self.check_node()?;
            let streams = list("sink-inputs")?;
            let active: std::collections::HashSet<_> = streams.iter().filter_map(serial).collect();
            self.moved
                .retain(|generation, _| active.contains(generation));
            for stream in streams {
                let Some(index) = stream["index"].as_u64() else {
                    continue;
                };
                let Some(generation) = serial(&stream) else {
                    continue;
                };
                if stream["sink"].as_u64() != Some(self.target.index)
                    || stream["properties"]["node.name"]
                        .as_str()
                        .is_some_and(|name| {
                            name.starts_with("zerokey.headset.") && name.ends_with(".output")
                        })
                    || self.moved.contains_key(&generation)
                {
                    continue;
                }
                // Record before moving: a timeout must still be recoverable.
                self.moved.insert(generation.clone(), index);
                run_tool(
                    "pactl",
                    &[
                        "move-sink-input",
                        &index.to_string(),
                        &self.sink.to_string(),
                    ],
                )?;
                if !list("sink-inputs")?.iter().any(|s| {
                    s["index"].as_u64() == Some(index)
                        && serial(s) == Some(generation.clone())
                        && s["sink"].as_u64() == Some(self.sink)
                }) {
                    return Err(AudioError::new(
                        "dsp_route",
                        "An application could not be routed through the equalizer",
                    ));
                }
            }
            Ok(())
        }
        fn restore(&mut self) -> Result<()> {
            if self.closed {
                return Ok(());
            }
            self.closed = true;
            let mut error = None;
            if self.check_target().is_ok() {
                match list("sink-inputs") {
                    Ok(streams) => {
                        for stream in streams {
                            let Some(generation) = serial(&stream) else {
                                continue;
                            };
                            let Some(index) = stream["index"].as_u64() else {
                                continue;
                            };
                            if self.moved.get(&generation) != Some(&index)
                                || stream["sink"].as_u64() != Some(self.sink)
                            {
                                continue;
                            }
                            if let Err(e) = run_tool(
                                "pactl",
                                &[
                                    "move-sink-input",
                                    &index.to_string(),
                                    &self.target.index.to_string(),
                                ],
                            ) {
                                error = Some(e);
                            } else {
                                match list("sink-inputs") {
                                    Ok(current) => {
                                        if current.iter().any(|s| {
                                            s["index"].as_u64() == Some(index)
                                                && serial(s) == Some(generation.clone())
                                                && s["sink"].as_u64() != Some(self.target.index)
                                        }) {
                                            error=Some(AudioError::new("dsp_restore","An application did not return to its original output"));
                                        }
                                    }
                                    Err(e) => error = Some(e),
                                }
                            }
                        }
                    }
                    Err(e) => error = Some(e),
                }
            }
            if let Some(mut input) = self.input.take() {
                let _ = input.write_all(b"quit\n");
                let _ = input.flush();
            }
            let end = Instant::now() + Duration::from_secs(2);
            loop {
                match self.child.try_wait() {
                    Ok(Some(_)) => break,
                    Ok(None) if Instant::now() < end => thread::sleep(Duration::from_millis(20)),
                    _ => {
                        let _ = self.child.kill();
                        let _ = self.child.wait();
                        break;
                    }
                }
            }
            if let Some(e) = error {
                Err(e)
            } else {
                Ok(())
            }
        }
    }
    impl Drop for Session {
        fn drop(&mut self) {
            let _ = self.restore();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn validates_ranges_and_full_pan_is_not_a_volume_boost() {
        let mut c = Config::default();
        assert_eq!(c.gains(), [1., 1.]);
        c.balance = -100;
        assert_eq!(c.gains(), [1., 0.]);
        c.balance = 100;
        assert_eq!(c.gains(), [0., 1.]);
        c.balance = 101;
        assert!(c.validate().is_err());
        c.balance = 0;
        c.bands[0] = f32::NAN;
        assert!(c.validate().is_err());
        c.bands[0] = 13.;
        assert!(c.validate().is_err());
    }
    #[test]
    fn gain_compensation_accounts_for_boosts_and_graph_keeps_channels_separate() {
        let c = Config {
            balance: -50,
            bands: [4., 2., 0., 0., -2., 0.],
        };
        assert_eq!(c.headroom_db(), -6.);
        let g = c.gains();
        assert!((g[1] - g[0] * 0.5).abs() < 1e-9);
        let graph = graph(&c);
        assert_eq!(graph["inputs"], json!(["eq_l0:In", "eq_r0:In"]));
        assert_eq!(graph["outputs"], json!(["gain_l:Out", "gain_r:Out"]));
        assert_eq!(graph["nodes"].as_array().unwrap().len(), 14);
    }
    #[test]
    fn profile_round_trip_is_private_and_corruption_is_not_overwritten() {
        let root = std::env::temp_dir().join(format!("zerokey-dsp-test-{}", nonce()));
        let mut store = Store::default();
        store.profiles.push(Profile {
            id: "custom-test".into(),
            name: "My sound".into(),
            config: Config::default(),
            builtin: false,
        });
        store.save(&root).unwrap();
        assert_eq!(Store::load(&root).unwrap().profiles[0].name, "My sound");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(
                std::fs::metadata(file(&root)).unwrap().permissions().mode() & 0o777,
                0o600
            );
        }
        std::fs::write(file(&root), "bad JSON").unwrap();
        assert!(Store::load(&root).is_err());
        assert_eq!(std::fs::read_to_string(file(&root)).unwrap(), "bad JSON");
        std::fs::remove_dir_all(root).unwrap();
    }
}
