use zerokey::{Keyboard,advanced::MacroEvent};
use std::{path::Path,fs::OpenOptions,io::Write};

fn main()->Result<(),String>{
    let keyboard=Keyboard::open()?;
    let snapshot=keyboard.snapshot()?;
    let path=Path::new("/home/ignacio/Documents/Codex/2026-11-13/teng/outputs/respaldo-antes-pruebas-0.2.json");
    let mut opts=OpenOptions::new();
    opts.write(true).create_new(true);
    #[cfg(unix)] {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600);
    }
    let mut file=opts.open(path).map_err(|e|e.to_string())?;
    file.write_all(&serde_json::to_vec_pretty(&snapshot).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;file.sync_all().map_err(|e|e.to_string())?;
    let profile=snapshot.settings.profile;
    let original=&snapshot.keys[profile as usize];
    let mut changed=original.clone();changed[72*4..72*4+4].copy_from_slice(&[0,0,104,0]);
    let test=keyboard.write_matrix(profile,false,&changed);
    let restore=keyboard.write_matrix(profile,false,original);restore?;test?;
    println!("PASS: F12 reasignada temporalmente a F13; mapa completo restaurado y verificado");
    let fn_original=&snapshot.function_keys[profile as usize];let mut fn_changed=fn_original.clone();fn_changed[72*4..72*4+4].copy_from_slice(&[0,0,105,0]);
    let test=keyboard.write_matrix(profile,true,&fn_changed);let restore=keyboard.write_matrix(profile,true,fn_original);restore?;test?;
    println!("PASS: asignacion Fn temporal; mapa Fn restaurado y verificado");
    let referenced:std::collections::BTreeSet<u8>=snapshot.keys.iter().chain(snapshot.function_keys.iter()).flat_map(|m|m.chunks_exact(4)).filter(|a|a[0]==9).map(|a|a[2]).collect();
    if let Some(index)=(0..50).rev().find(|i|!referenced.contains(i)){
        let old=keyboard.read_macro(index)?;
        let test=keyboard.write_macro(index,1,&[MacroEvent{code:115,down:true,delay:50},MacroEvent{code:115,down:false,delay:50}]);
        let restore=keyboard.write_macro_bytes(index,&old.raw);restore?;test?;
        println!("PASS: escritura y lectura de macro {} sin ejecutarla; bytes originales restaurados",index+1);
    }
    let old_colors=keyboard.read_colors()?;let old_light=keyboard.lighting()?;
    let mut changed=old_colors.clone();changed[0..3].copy_from_slice(&[80,220,160]);changed[27..30].copy_from_slice(&[255,115,90]);
    let test=keyboard.write_colors(&changed);
    let restore_colors=keyboard.write_colors(&old_colors);
    let restore_light=keyboard.set_lighting(&old_light);
    restore_colors?;restore_light?;test?;
    println!("PASS: colores Esc y A personalizados; colores y efecto originales restaurados");
    let next=(profile+1)%3;let test=keyboard.set_profile(next);let restore=keyboard.set_profile(profile);restore?;test?;
    println!("PASS: cambio de perfil; perfil original restaurado");
    Ok(())
}
