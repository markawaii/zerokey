fn main() {
    match zerokey::Keyboard::open().and_then(|k|k.settings()) {
        Ok(settings)=>println!("{}",serde_json::to_string_pretty(&settings).unwrap()),
        Err(error)=>{eprintln!("{error}");std::process::exit(1);}
    }
}
