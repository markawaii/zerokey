#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use std::{collections::HashMap, sync::{Arc, Mutex}, time::{SystemTime, UNIX_EPOCH}};
mod window_sizing;
mod desktop_preferences;
#[cfg(all(debug_assertions, target_os = "linux"))]
mod desktop_preferences_check;
use tauri::Manager;
use tauri::Emitter;
use zerokey::{ConnectedDevice, Keyboard, Lighting, Settings};
use zerokey::advanced::{MacroData, MacroEvent, validate_action, macro_encode};
use zerokey::safety::{Undo, StoredUndo, store_undo, load_undo, finish_undo};
use std::io::Write;

fn save_private(path:&std::path::Path, data:&impl serde::Serialize) -> Result<(),String> {
    let mut options=std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)] {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file=options.open(path).map_err(|e|e.to_string())?;
    file.write_all(&serde_json::to_vec_pretty(data).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
    file.sync_all().map_err(|e|e.to_string())
}

#[derive(Default, Clone)]
struct DeviceSession {
    baseline: Option<Lighting>,
    undo: Option<StoredUndo>,
}

struct Session {
    active_device: Option<String>,
    devices: HashMap<String, DeviceSession>,
    session_id: String,
    mouse_undo: HashMap<String,zerokey::mouse::MouseChange>,
}

impl Default for Session {
    fn default() -> Self {
        let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
        Self { active_device: None, devices: HashMap::new(), session_id: format!("{}-{now}", std::process::id()), mouse_undo:HashMap::new() }
    }
}

impl Session {
    fn open_active(&mut self) -> Result<Keyboard, String> {
        let uid = self.active_device.as_deref().ok_or("Selecciona un teclado en Mis dispositivos antes de continuar.")?;
        Keyboard::open_target(Some(uid))
    }

    fn device_state_mut(&mut self, keyboard: &Keyboard) -> Result<&mut DeviceSession, String> {
        let key = keyboard.identity().storage_key()?;
        Ok(self.devices.entry(key).or_default())
    }
}

type Shared = Arc<Mutex<Session>>;

fn remember(app:&tauri::AppHandle, session:&mut Session, keyboard:&Keyboard, undo:Undo)->Result<(),String>{
    let root=app.path().app_data_dir().map_err(|e|e.to_string())?.join("historial");
    let stored=store_undo(&root,keyboard.identity(),&session.session_id,undo)?;
    session.device_state_mut(keyboard)?.undo=Some(stored);
    Ok(())
}

async fn blocking<T: Send + 'static>(work: impl FnOnce() -> Result<T,String> + Send + 'static) -> Result<T,String> {
    tauri::async_runtime::spawn_blocking(work).await.map_err(|e|e.to_string())?
}

#[tauri::command]
async fn list_devices() -> Result<Vec<ConnectedDevice>, String> {
    blocking(Keyboard::list).await
}

#[tauri::command]
async fn grant_usb_access() -> Result<String, String> {
    blocking(move || {
        #[cfg(target_os = "linux")]
        {
            let rules = include_str!("../../linux/70-zerokey.rules");
            let script = format!(
                "printf '%s' '{}' > /etc/udev/rules.d/70-zerokey.rules && udevadm control --reload-rules && udevadm trigger --subsystem-match=hidraw && udevadm settle",
                rules
            );
            let status = std::process::Command::new("pkexec")
                .args(["sh", "-c", &script])
                .status()
                .map_err(|e| format!("No se pudo abrir el diálogo de permisos del sistema (pkexec): {e}"))?;
            if !status.success() {
                return Err("No se otorgaron los permisos USB.".into());
            }
            std::thread::sleep(std::time::Duration::from_millis(250));
            Ok("Acceso USB habilitado.".into())
        }
        #[cfg(not(target_os = "linux"))]
        {
            Ok("Acceso USB listo.".into())
        }
    }).await
}

#[tauri::command]
async fn select_device(state: tauri::State<'_,Shared>, device_id: String) -> Result<Settings, String> {
    let state=state.inner().clone();
    blocking(move || {
        let mut session=state.lock().map_err(|e|e.to_string())?;
        let kb=Keyboard::open_target(Some(&device_id))?;
        let settings=kb.settings()?;
        if settings.capabilities.lighting_readback {
            session.device_state_mut(&kb)?.baseline.get_or_insert_with(||settings.lighting.clone());
        }
        session.active_device=Some(kb.uid.clone());
        Ok(settings)
    }).await
}

#[tauri::command]
async fn read_settings(state: tauri::State<'_,Shared>) -> Result<Settings,String> {
    let state=state.inner().clone();
    blocking(move || {
        let mut session=state.lock().map_err(|e|e.to_string())?;
        let kb=session.open_active()?;
        let settings=kb.settings()?;
        if settings.capabilities.lighting_readback {
            session.device_state_mut(&kb)?.baseline.get_or_insert_with(||settings.lighting.clone());
        }
        Ok(settings)
    }).await
}

#[tauri::command]
async fn apply_lighting(app:tauri::AppHandle, state:tauri::State<'_,Shared>, lighting:Lighting, iso_layout:Option<bool>) -> Result<Lighting,String> {
    let state=state.inner().clone();
    blocking(move || {
        let mut session=state.lock().map_err(|e|e.to_string())?;
        let keyboard=session.open_active()?;
        zerokey::lighting_packet(&lighting)?;
        if keyboard.spec.protocol.capabilities().lighting_readback {
            let current=keyboard.lighting()?;
            session.device_state_mut(&keyboard)?.baseline.get_or_insert_with(||current.clone());
            remember(&app,&mut session,&keyboard,Undo::Lighting{lighting:current})?;
        }
        keyboard.set_lighting_for_layout(&lighting,iso_layout.unwrap_or(false))
    }).await
}

#[tauri::command]
async fn restore_lighting(state:tauri::State<'_,Shared>) -> Result<Lighting,String> {
    let state=state.inner().clone();
    blocking(move || {
        let mut session=state.lock().map_err(|e|e.to_string())?;
        let keyboard=session.open_active()?;
        keyboard.spec.protocol.require_readback()?;
        let baseline=session.device_state_mut(&keyboard)?.baseline.clone().ok_or("Primero lee el teclado")?;
        keyboard.set_lighting(&baseline)
    }).await
}

#[tauri::command]
async fn export_snapshot(app:tauri::AppHandle,state:tauri::State<'_,Shared>) -> Result<String,String> {
    let state=state.inner().clone();
    blocking(move || {
        let mut session=state.lock().map_err(|e|e.to_string())?;
        let keyboard=session.open_active()?;
        let snapshot=keyboard.snapshot()?;
        let dir=app.path().app_data_dir().map_err(|e|e.to_string())?.join("copias");
        std::fs::create_dir_all(&dir).map_err(|e|e.to_string())?;
        let timestamp=SystemTime::now().duration_since(UNIX_EPOCH).map_err(|e|e.to_string())?.as_nanos();
        let path=dir.join(format!("{}-{timestamp}.json", keyboard.spec.model_id));
        save_private(&path,&snapshot)?;
        Ok(path.to_string_lossy().to_string())
    }).await
}

#[tauri::command]
async fn read_matrix(state:tauri::State<'_,Shared>,profile:u8,fn_layer:bool)->Result<Vec<u8>,String>{
    let state=state.inner().clone();
    blocking(move||{
        let mut session=state.lock().map_err(|e|e.to_string())?;
        session.open_active()?.read_matrix(profile,fn_layer)
    }).await
}

#[tauri::command]
async fn set_key(app:tauri::AppHandle,state:tauri::State<'_,Shared>,profile:u8,fn_layer:bool,slot:u8,action:[u8;4])->Result<Vec<u8>,String>{
    validate_action(action)?;
    let state=state.inner().clone();
    blocking(move||{
        let mut session=state.lock().map_err(|e|e.to_string())?;
        let keyboard=session.open_active()?;
        if slot>keyboard.spec.max_slot || (slot==keyboard.spec.fn_slot && !fn_layer){
            return Err("La tecla Fn de acceso se conserva; selecciona otra tecla".into());
        }
        let original=keyboard.read_matrix(profile,fn_layer)?;
        let mut data=original.clone();
        data[slot as usize*4..slot as usize*4+4].copy_from_slice(&action);
        remember(&app,&mut session,&keyboard,Undo::Matrix{profile,fn_layer,data:original})?;
        keyboard.write_matrix(profile,fn_layer,&data)
    }).await
}

#[tauri::command]
async fn select_profile(app:tauri::AppHandle,state:tauri::State<'_,Shared>,profile:u8)->Result<Settings,String>{
    let state=state.inner().clone();
    blocking(move||{
        let mut session=state.lock().map_err(|e|e.to_string())?;
        let keyboard=session.open_active()?;
        if profile>2 { return Err("Perfil inválido".into()); }
        if keyboard.spec.protocol.capabilities().lighting_readback {
            let old=keyboard.settings()?.profile;
            remember(&app,&mut session,&keyboard,Undo::Profile{profile:old})?;
        }
        keyboard.set_profile(profile)
    }).await
}

#[tauri::command]
async fn read_colors(state:tauri::State<'_,Shared>)->Result<Vec<u8>,String>{
    let state=state.inner().clone();
    blocking(move||{
        let mut session=state.lock().map_err(|e|e.to_string())?;
        session.open_active()?.read_colors()
    }).await
}

#[tauri::command]
async fn apply_colors(app:tauri::AppHandle,state:tauri::State<'_,Shared>,colors:Vec<u8>,iso_layout:Option<bool>)->Result<Vec<u8>,String>{
    if colors.len()!=384{return Err("Mapa RGB inválido".into());}
    let state=state.inner().clone();
    blocking(move||{
        let mut session=state.lock().map_err(|e|e.to_string())?;
        let keyboard=session.open_active()?;
        if keyboard.spec.protocol.capabilities().lighting_readback {
            let old=keyboard.read_colors()?;
            let lighting=keyboard.lighting()?;
            remember(&app,&mut session,&keyboard,Undo::Colors{data:old,lighting})?;
        }
        keyboard.write_colors_for_layout(&colors,iso_layout.unwrap_or(false))
    }).await
}

#[tauri::command]
async fn read_macro(state:tauri::State<'_,Shared>,index:u8)->Result<MacroData,String>{
    let state=state.inner().clone();
    blocking(move||{
        let mut session=state.lock().map_err(|e|e.to_string())?;
        session.open_active()?.read_macro(index)
    }).await
}

#[tauri::command]
async fn save_macro(app:tauri::AppHandle,state:tauri::State<'_,Shared>,index:u8,repeat:u16,events:Vec<MacroEvent>)->Result<MacroData,String>{
    macro_encode(repeat,&events)?;
    let state=state.inner().clone();
    blocking(move||{
        let mut session=state.lock().map_err(|e|e.to_string())?;
        let keyboard=session.open_active()?;
        let old=keyboard.read_macro(index)?;
        remember(&app,&mut session,&keyboard,Undo::Macro{index,data:old.raw})?;
        keyboard.write_macro(index,repeat,&events)
    }).await
}

#[tauri::command]
async fn undo_last(app:tauri::AppHandle,state:tauri::State<'_,Shared>)->Result<String,String>{
    let state=state.inner().clone();
    blocking(move||{
        let mut session=state.lock().map_err(|e|e.to_string())?;
        let keyboard=session.open_active()?;
        keyboard.spec.protocol.require_readback()?;
        let identity=keyboard.identity();
        let stored=if let Some(stored)=session.device_state_mut(&keyboard)?.undo.clone() {
            stored
        } else {
            let root=app.path().app_data_dir().map_err(|e|e.to_string())?.join("historial");
            load_undo(&root,&identity,&session.session_id)?
        };
        // Validate memory records as well as disk records before sending USB data.
        stored.record.validate(&identity,&session.session_id)?;
        match stored.record.undo.clone(){
            Undo::Lighting{lighting}=>{keyboard.set_lighting(&lighting)?;},
            Undo::Matrix{profile,fn_layer,data}=>{keyboard.write_matrix(profile,fn_layer,&data)?;},
            Undo::Colors{data,lighting}=>{keyboard.write_colors(&data)?;keyboard.set_lighting(&lighting)?;},
            Undo::Macro{index,data}=>{keyboard.write_macro_bytes(index,&data)?;},
            Undo::Profile{profile}=>{keyboard.set_profile(profile)?;},
        }
        finish_undo(&stored)?;
        session.device_state_mut(&keyboard)?.undo=None;
        Ok("Cambio anterior restaurado y verificado".into())
    }).await
}

#[tauri::command]
async fn sync_screen_clock(state:tauri::State<'_,Shared>,date:[u16;6])->Result<String,String>{
    let state=state.inner().clone();
    blocking(move||{
        let mut session=state.lock().map_err(|e|e.to_string())?;
        let keyboard=session.open_active()?;
        if !keyboard.spec.has_screen { return Err("Este teclado no dispone de pantalla TFT".into()); }
        keyboard.sync_clock(date)?;
        Ok("Hora enviada a la pantalla; comprueba el reloj del teclado".into())
    }).await
}

#[tauri::command]
async fn screen_language(state:tauri::State<'_,Shared>,alternative:bool)->Result<String,String>{
    let state=state.inner().clone();
    blocking(move||{
        let mut session=state.lock().map_err(|e|e.to_string())?;
        let keyboard=session.open_active()?;
        if !keyboard.spec.has_screen { return Err("Este teclado no dispone de pantalla TFT".into()); }
        keyboard.screen_language(alternative)?;
        Ok("Cambio de idioma enviado a la pantalla".into())
    }).await
}

#[derive(serde::Serialize)]
struct ScreenUploadResult {message:String,archive_warning:Option<String>,slot:u8}

#[tauri::command]
async fn list_screen_images(app:tauri::AppHandle,state:tauri::State<'_,Shared>)->Result<Vec<zerokey::screen_archive::ScreenImageSummary>,String>{
    let state=state.inner().clone();
    blocking(move||{
        let mut session=state.lock().map_err(|e|e.to_string())?;
        let keyboard=session.open_active()?;
        let root=app.path().app_data_dir().map_err(|e|e.to_string())?.join("screen-images");
        zerokey::screen_archive::list_images(&root,&keyboard.identity())
    }).await
}
#[tauri::command]
async fn read_screen_image(app:tauri::AppHandle,state:tauri::State<'_,Shared>,slot:u8)->Result<Option<zerokey::screen_archive::SavedScreenImage>,String>{
    let state=state.inner().clone();
    blocking(move||{
        let mut session=state.lock().map_err(|e|e.to_string())?;
        let keyboard=session.open_active()?;
        let root=app.path().app_data_dir().map_err(|e|e.to_string())?.join("screen-images");
        zerokey::screen_archive::read_image(&root,&keyboard.identity(),slot)
    }).await
}

#[tauri::command]
async fn upload_screen(app:tauri::AppHandle,state:tauri::State<'_,Shared>,bytes:Vec<u8>,slot:u8,frame_delay:u8,transform:Option<zerokey::screen::ScreenTransform>,name:Option<String>)->Result<ScreenUploadResult,String>{
    if bytes.len()>5*1024*1024{return Err("El archivo supera 5 MB".into());}
    if slot>1{return Err("El X85 Pro usa los destinos Imagen y GIF.".into());}
    let state=state.inner().clone();
    blocking(move||{
        let mut session=state.lock().map_err(|e|e.to_string())?;
        let keyboard=session.open_active()?;
        if !keyboard.spec.has_screen { return Err("Este teclado no dispone de pantalla TFT".into()); }
        let transform=transform.unwrap_or_default();
        let saved=zerokey::screen_archive::SavedScreenImage::prepare(keyboard.identity(),name.as_deref().unwrap_or("image"),bytes.clone(),frame_delay,transform)?;
        let frames=keyboard.upload_screen_adjusted(&bytes,0,frame_delay,transform,|p|{let _=app.emit("screen-progress",p);})?;
        let archive_warning=(||->Result<(),String>{
            let root=app.path().app_data_dir().map_err(|e|e.to_string())?.join("screen-images");
            saved.save(&root)
        })().err();
        Ok(ScreenUploadResult {message:format!("Transferencia completada: {frames} fotograma(s). Comprueba la pantalla del teclado"),archive_warning,slot:saved.slot})
    }).await
}

#[tauri::command]
async fn headset_dsp(app:tauri::AppHandle,service:tauri::State<'_,Arc<zerokey::headset_dsp::Service>>,id:String)->Result<zerokey::headset_dsp::State,zerokey::headset_audio::AudioError>{
    let root=app.path().app_data_dir().map_err(|e|zerokey::headset_audio::AudioError{code:"profiles",detail:e.to_string()})?;
    let service=service.inner().clone();
    tauri::async_runtime::spawn_blocking(move||service.read(&root,&id)).await.map_err(|e|zerokey::headset_audio::AudioError{code:"dsp",detail:e.to_string()})?
}
#[tauri::command]
async fn apply_headset_dsp(app:tauri::AppHandle,service:tauri::State<'_,Arc<zerokey::headset_dsp::Service>>,id:String,change:zerokey::headset_dsp::Change)->Result<zerokey::headset_dsp::State,zerokey::headset_audio::AudioError>{
    let root=app.path().app_data_dir().map_err(|e|zerokey::headset_audio::AudioError{code:"profiles",detail:e.to_string()})?;
    let service=service.inner().clone();
    tauri::async_runtime::spawn_blocking(move||service.change(&root,&id,change)).await.map_err(|e|zerokey::headset_audio::AudioError{code:"dsp",detail:e.to_string()})?
}

#[tauri::command]
async fn headset_audio(id:String)->Result<zerokey::headset_audio::AudioState,String>{blocking(move||Ok(zerokey::headset_audio::read(&id))).await}
#[tauri::command]
async fn apply_headset_audio(id:String,change:zerokey::headset_audio::Change)->Result<zerokey::headset_audio::AudioState,zerokey::headset_audio::AudioError>{
    tauri::async_runtime::spawn_blocking(move||zerokey::headset_audio::apply(&id,change)).await.map_err(|e|zerokey::headset_audio::AudioError{code:"service",detail:e.to_string()})?
}

#[tauri::command]
async fn list_headsets()->Result<Vec<zerokey::headset::Headset>,String>{blocking(zerokey::headset::discover).await}
#[tauri::command]
async fn start_headset_monitor(service:tauri::State<'_,Arc<zerokey::headset::Service>>,id:String)->Result<u64,String>{
    let service=service.inner().clone();blocking(move||service.start(id)).await
}
#[tauri::command]
async fn headset_status(service:tauri::State<'_,Arc<zerokey::headset::Service>>,token:u64,refresh:bool)->Result<zerokey::headset::Snapshot,String>{
    let service=service.inner().clone();blocking(move||service.snapshot(token,refresh)).await
}
#[tauri::command]
async fn apply_headset_control(service:tauri::State<'_,Arc<zerokey::headset::Service>>,token:u64,change:zerokey::headset::HardwareChange)->Result<zerokey::headset::Snapshot,zerokey::headset::MonitorError>{
    let service=service.inner().clone();
    tauri::async_runtime::spawn_blocking(move||service.apply(token,change)).await.map_err(|e|zerokey::headset::MonitorError{code:"session",detail:e.to_string()})?
}

#[tauri::command]
async fn stop_headset_monitor(service:tauri::State<'_,Arc<zerokey::headset::Service>>,token:u64)->Result<(),String>{
    let service=service.inner().clone();blocking(move||service.stop(token)).await
}

#[tauri::command]
async fn list_mice()->Result<zerokey::mouse::MouseDiscovery,String>{blocking(||Ok(zerokey::mouse::discovery())).await}
#[tauri::command]
async fn mouse_status(device:zerokey::mouse::MouseIdentity)->Result<zerokey::mouse::MouseStatus,String>{
    blocking(move||zerokey::mouse::status(&device)).await
}
#[derive(serde::Serialize)]
struct MouseReadResult {#[serde(flatten)] state:zerokey::mouse::MouseState,can_undo:bool}
#[tauri::command]
async fn read_mouse(state:tauri::State<'_,Shared>,device:zerokey::mouse::MouseIdentity)->Result<MouseReadResult,String>{
    let state=state.inner().clone();
    blocking(move||{
        let session=state.lock().map_err(|e|e.to_string())?;
        Ok(MouseReadResult{state:zerokey::mouse::read(&device)?,can_undo:session.mouse_undo.contains_key(&device.key()?)})
    }).await
}
#[derive(serde::Serialize)]
struct MouseChangeResult {state:zerokey::mouse::MouseState,backup:String}
#[tauri::command]
async fn apply_mouse_change(app:tauri::AppHandle,state:tauri::State<'_,Shared>,device:zerokey::mouse::MouseIdentity,change:zerokey::mouse::MouseChange)->Result<MouseChangeResult,String>{
    let state=state.inner().clone();
    blocking(move||{
        let mut session=state.lock().map_err(|e|e.to_string())?;
        let root=app.path().app_data_dir().map_err(|e|e.to_string())?.join("mouse-history");
        let applied=zerokey::mouse::apply(&device,change,&root,false)?;
        session.mouse_undo.insert(device.key()?,applied.inverse);
        Ok(MouseChangeResult{state:applied.state,backup:applied.backup})
    }).await
}
#[tauri::command]
async fn undo_mouse_change(app:tauri::AppHandle,state:tauri::State<'_,Shared>,device:zerokey::mouse::MouseIdentity)->Result<MouseChangeResult,String>{
    let state=state.inner().clone();
    blocking(move||{
        let mut session=state.lock().map_err(|e|e.to_string())?;
        let key=device.key()?;
        let change=session.mouse_undo.get(&key).cloned().ok_or("No mouse change to undo in this app session.")?;
        let root=app.path().app_data_dir().map_err(|e|e.to_string())?.join("mouse-history");
        let applied=zerokey::mouse::apply(&device,change,&root,true)?;
        session.mouse_undo.remove(&key);
        Ok(MouseChangeResult{state:applied.state,backup:applied.backup})
    }).await
}

fn open_browser(url: &str) -> Result<(), String> {
    let mut command = match std::env::consts::OS {
        "linux" => { let mut c=std::process::Command::new("xdg-open"); c.arg(url); c },
        "windows" => { let mut c=std::process::Command::new("rundll32.exe"); c.args(["url.dll,FileProtocolHandler",url]); c },
        "macos" => { let mut c=std::process::Command::new("open"); c.arg(url); c },
        _ => return Err("No se pudo abrir el navegador del sistema.".into()),
    };
    let status=command.status().map_err(|e|format!("No se pudo abrir el navegador: {e}"))?;
    if !status.success() { return Err("No se pudo abrir el navegador del sistema.".into()); }
    Ok(())
}

#[tauri::command]
async fn open_repository() -> Result<(), String> {
    blocking(|| open_browser("https://github.com/markawaii/zerokey")).await
}

#[tauri::command]
async fn check_app_update() -> Result<zerokey::updates::UpdateStatus, String> {
    zerokey::updates::check().await
}

#[tauri::command]
async fn open_update_release(version: String) -> Result<(), String> {
    let url=zerokey::updates::release_url(&version)?;
    blocking(move || open_browser(&url)).await
}

#[tauri::command]
async fn collect_diagnostics(mouse:Option<zerokey::mouse::MouseIdentity>,context:Option<String>)->Result<String,String>{
    blocking(move||zerokey::diagnostics::collect(mouse,context)).await
}
#[tauri::command]
fn copy_diagnostics(app:tauri::AppHandle,text:String)->Result<(),String>{
    use tauri_plugin_clipboard_manager::ClipboardExt;
    if text.len()>256*1024{return Err("El diagnóstico supera el tamaño permitido.".into());}
    app.clipboard().write_text(text).map_err(|error|format!("No se pudo copiar el diagnóstico: {error}"))
}

fn main() {
    let builder = tauri::Builder::default()
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_single_instance::init(|app, _, _| desktop_preferences::show_main(app)));
    #[cfg(target_os = "windows")]
    let builder = builder.plugin(tauri_plugin_autostart::Builder::new().app_name("ZeroKey").build());
    builder
        .manage(Arc::new(Mutex::new(Session::default())))
        .manage(Arc::new(zerokey::headset::Service::default()))
        .manage(Arc::new(zerokey::headset_dsp::Service::default()))
        .setup(|app| {
            window_sizing::configure(app)?;
            desktop_preferences::setup(app)?;
            #[cfg(all(debug_assertions, target_os = "linux"))]
            desktop_preferences_check::start(app);
            Ok(())
        })
        .on_window_event(desktop_preferences::close_to_tray)
        .invoke_handler(tauri::generate_handler![desktop_preferences::read_desktop_preferences, desktop_preferences::save_desktop_preferences, headset_dsp, apply_headset_dsp, apply_headset_control, headset_audio, apply_headset_audio, list_headsets, start_headset_monitor, stop_headset_monitor, headset_status,
            list_devices,
            list_mice,
            mouse_status,
            read_mouse,
            apply_mouse_change,
            undo_mouse_change,
            collect_diagnostics,
            copy_diagnostics,
            open_repository,
            check_app_update,
            open_update_release,
            grant_usb_access,
            select_device,
            read_settings,
            apply_lighting,
            restore_lighting,
            export_snapshot,
            read_matrix,
            set_key,
            select_profile,
            read_colors,
            apply_colors,
            read_macro,
            save_macro,
            undo_last,
            sync_screen_clock,
            screen_language,
            upload_screen,
            list_screen_images,
            read_screen_image
        ])
        .build(tauri::generate_context!()).expect("No se pudo iniciar ZeroKey")
        .run(|app,event|{if matches!(event,tauri::RunEvent::Exit){app.state::<Arc<zerokey::headset_dsp::Service>>().shutdown();}});
}
