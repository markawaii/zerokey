#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use std::{sync::{Arc, Mutex}, time::{SystemTime, UNIX_EPOCH}};
use tauri::Manager;
use tauri::Emitter;
use zerokey::{Keyboard, Lighting, Settings};
use zerokey::advanced::{MacroData,MacroEvent,validate_action,macro_encode};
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

#[derive(Clone,serde::Serialize,serde::Deserialize)]
enum Undo {
    Matrix{profile:u8,fn_layer:bool,data:Vec<u8>},
    Colors{data:Vec<u8>,lighting:Lighting},
    Macro{index:u8,data:Vec<u8>},
    Profile{profile:u8},
}
#[derive(Default)]
struct Session { baseline: Option<Lighting>, undo:Option<Undo> }
type Shared = Arc<Mutex<Session>>;

fn remember(app:&tauri::AppHandle,session:&mut Session,undo:Undo)->Result<(),String>{
    let dir=app.path().app_data_dir().map_err(|e|e.to_string())?.join("historial");
    std::fs::create_dir_all(&dir).map_err(|e|e.to_string())?;
    let timestamp=SystemTime::now().duration_since(UNIX_EPOCH).map_err(|e|e.to_string())?.as_nanos();
    save_private(&dir.join(format!("revertir-{timestamp}.json")),&undo)?;
    session.undo=Some(undo);Ok(())
}

async fn blocking<T: Send + 'static>(work: impl FnOnce() -> Result<T,String> + Send + 'static) -> Result<T,String> {
    tauri::async_runtime::spawn_blocking(work).await.map_err(|e|e.to_string())?
}

#[tauri::command]
async fn read_settings(state: tauri::State<'_,Shared>) -> Result<Settings,String> {
    let state=state.inner().clone();
    blocking(move || {
        let mut session=state.lock().map_err(|e|e.to_string())?;
        let settings=Keyboard::open()?.settings()?;
        session.baseline.get_or_insert_with(||settings.lighting.clone());
        Ok(settings)
    }).await
}

#[tauri::command]
async fn apply_lighting(app:tauri::AppHandle, state:tauri::State<'_,Shared>, lighting:Lighting) -> Result<Lighting,String> {
    let state=state.inner().clone();
    blocking(move || {
        let mut session=state.lock().map_err(|e|e.to_string())?;
        let keyboard=Keyboard::open()?;
        let current=keyboard.lighting()?;
        let baseline=session.baseline.get_or_insert(current).clone();
        // Do not change a mode that this prototype cannot restore.
        zerokey::lighting_packet(&baseline)?;
        let dir=app.path().app_data_dir().map_err(|e|e.to_string())?;
        std::fs::create_dir_all(&dir).map_err(|e|e.to_string())?;
        let timestamp=SystemTime::now().duration_since(UNIX_EPOCH).map_err(|e|e.to_string())?.as_nanos();
        let recovery=dir.join(format!("iluminacion-original-{timestamp}.json"));
        save_private(&recovery,&baseline)?;
        keyboard.set_lighting(&lighting)
    }).await
}

#[tauri::command]
async fn restore_lighting(state:tauri::State<'_,Shared>) -> Result<Lighting,String> {
    let state=state.inner().clone();
    blocking(move || {
        let session=state.lock().map_err(|e|e.to_string())?;
        let baseline=session.baseline.as_ref().ok_or("Primero lee el teclado")?;
        Keyboard::open()?.set_lighting(baseline)
    }).await
}

#[tauri::command]
async fn export_snapshot(app:tauri::AppHandle,state:tauri::State<'_,Shared>) -> Result<String,String> {
    let state=state.inner().clone();
    blocking(move || {
        let _guard=state.lock().map_err(|e|e.to_string())?;
        let snapshot=Keyboard::open()?.snapshot()?;
        let dir=app.path().app_data_dir().map_err(|e|e.to_string())?.join("copias");
        std::fs::create_dir_all(&dir).map_err(|e|e.to_string())?;
        let timestamp=SystemTime::now().duration_since(UNIX_EPOCH).map_err(|e|e.to_string())?.as_nanos();
        let path=dir.join(format!("x85-pro-{timestamp}.json"));
        save_private(&path,&snapshot)?;
        Ok(path.to_string_lossy().to_string())
    }).await
}

#[tauri::command]
async fn read_matrix(state:tauri::State<'_,Shared>,profile:u8,fn_layer:bool)->Result<Vec<u8>,String>{
    let state=state.inner().clone();blocking(move||{let _guard=state.lock().map_err(|e|e.to_string())?;Keyboard::open()?.read_matrix(profile,fn_layer)}).await
}
#[tauri::command]
async fn set_key(app:tauri::AppHandle,state:tauri::State<'_,Shared>,profile:u8,fn_layer:bool,slot:u8,action:[u8;4])->Result<Vec<u8>,String>{
    validate_action(action)?;
    if slot>91 || (slot==65&&!fn_layer){return Err("La tecla Fn de acceso se conserva; selecciona otra tecla".into());}
    let state=state.inner().clone();blocking(move||{
        let mut session=state.lock().map_err(|e|e.to_string())?;let keyboard=Keyboard::open()?;
        let original=keyboard.read_matrix(profile,fn_layer)?;
        let mut data=original.clone();data[slot as usize*4..slot as usize*4+4].copy_from_slice(&action);
        remember(&app,&mut session,Undo::Matrix{profile,fn_layer,data:original})?;
        keyboard.write_matrix(profile,fn_layer,&data)
    }).await
}
#[tauri::command]
async fn select_profile(app:tauri::AppHandle,state:tauri::State<'_,Shared>,profile:u8)->Result<Settings,String>{
    let state=state.inner().clone();blocking(move||{
        let mut session=state.lock().map_err(|e|e.to_string())?;let keyboard=Keyboard::open()?;
        let old=keyboard.settings()?.profile;remember(&app,&mut session,Undo::Profile{profile:old})?;
        keyboard.set_profile(profile)
    }).await
}
#[tauri::command]
async fn read_colors(state:tauri::State<'_,Shared>)->Result<Vec<u8>,String>{
    let state=state.inner().clone();blocking(move||{let _guard=state.lock().map_err(|e|e.to_string())?;Keyboard::open()?.read_colors()}).await
}
#[tauri::command]
async fn apply_colors(app:tauri::AppHandle,state:tauri::State<'_,Shared>,colors:Vec<u8>)->Result<Vec<u8>,String>{
    if colors.len()!=384{return Err("Mapa RGB inválido".into());}
    let state=state.inner().clone();blocking(move||{
        let mut session=state.lock().map_err(|e|e.to_string())?;let keyboard=Keyboard::open()?;
        let old=keyboard.read_colors()?;let lighting=keyboard.lighting()?;
        remember(&app,&mut session,Undo::Colors{data:old,lighting})?;
        keyboard.write_colors(&colors)
    }).await
}
#[tauri::command]
async fn read_macro(state:tauri::State<'_,Shared>,index:u8)->Result<MacroData,String>{
    let state=state.inner().clone();blocking(move||{let _guard=state.lock().map_err(|e|e.to_string())?;Keyboard::open()?.read_macro(index)}).await
}
#[tauri::command]
async fn save_macro(app:tauri::AppHandle,state:tauri::State<'_,Shared>,index:u8,repeat:u16,events:Vec<MacroEvent>)->Result<MacroData,String>{
    macro_encode(repeat,&events)?;
    let state=state.inner().clone();blocking(move||{
        let mut session=state.lock().map_err(|e|e.to_string())?;let keyboard=Keyboard::open()?;
        let old=keyboard.read_macro(index)?;
        remember(&app,&mut session,Undo::Macro{index,data:old.raw})?;
        keyboard.write_macro(index,repeat,&events)
    }).await
}
#[tauri::command]
async fn undo_last(app:tauri::AppHandle,state:tauri::State<'_,Shared>)->Result<String,String>{
    let state=state.inner().clone();blocking(move||{
        let mut session=state.lock().map_err(|e|e.to_string())?;
        let undo=if let Some(ref undo)=session.undo{undo.clone()}else{
            let dir=app.path().app_data_dir().map_err(|e|e.to_string())?.join("historial");
            let path=std::fs::read_dir(dir).map_err(|_|"No hay cambios guardados para deshacer")?.filter_map(|e|e.ok().map(|x|x.path())).filter(|p|p.extension().is_some_and(|e|e=="json")).max().ok_or("No hay cambios guardados para deshacer")?;
            serde_json::from_slice::<Undo>(&std::fs::read(path).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?
        };
        let keyboard=Keyboard::open()?;
        match undo{
            Undo::Matrix{profile,fn_layer,data}=>{keyboard.write_matrix(profile,fn_layer,&data)?;},
            Undo::Colors{data,lighting}=>{keyboard.write_colors(&data)?;keyboard.set_lighting(&lighting)?;},
            Undo::Macro{index,data}=>{keyboard.write_macro_bytes(index,&data)?;},
            Undo::Profile{profile}=>{keyboard.set_profile(profile)?;},
        }
        session.undo=None;Ok("Cambio anterior restaurado y verificado".into())
    }).await
}
#[tauri::command]
async fn sync_screen_clock(state:tauri::State<'_,Shared>,date:[u16;6])->Result<String,String>{
    let state=state.inner().clone();blocking(move||{let _guard=state.lock().map_err(|e|e.to_string())?;Keyboard::open()?.sync_clock(date)?;Ok("Hora enviada a la pantalla; comprueba el reloj del teclado".into())}).await
}
#[tauri::command]
async fn screen_language(state:tauri::State<'_,Shared>,alternative:bool)->Result<String,String>{
    let state=state.inner().clone();blocking(move||{let _guard=state.lock().map_err(|e|e.to_string())?;Keyboard::open()?.screen_language(alternative)?;Ok("Cambio de idioma enviado a la pantalla".into())}).await
}
#[tauri::command]
async fn upload_screen(app:tauri::AppHandle,state:tauri::State<'_,Shared>,bytes:Vec<u8>,slot:u8,frame_delay:u8)->Result<String,String>{
    if bytes.len()>5*1024*1024{return Err("El archivo supera 5 MB".into());}
    let state=state.inner().clone();blocking(move||{
        let _guard=state.lock().map_err(|e|e.to_string())?;
        let frames=Keyboard::open()?.upload_screen(&bytes,slot,frame_delay,|p|{let _=app.emit("screen-progress",p);})?;
        Ok(format!("Transferencia completada: {frames} fotograma(s). Comprueba la pantalla del teclado"))
    }).await
}

fn main() {
    tauri::Builder::default().manage(Arc::new(Mutex::new(Session::default())))
        .invoke_handler(tauri::generate_handler![read_settings,apply_lighting,restore_lighting,export_snapshot,read_matrix,set_key,select_profile,read_colors,apply_colors,read_macro,save_macro,undo_last,sync_screen_clock,screen_language,upload_screen])
        .run(tauri::generate_context!()).expect("No se pudo iniciar Teclado Local");
}
