fn main() {
    let devices=zerokey::headset::discover().unwrap();
    println!("{}",serde_json::to_string_pretty(&devices).unwrap());
    for d in devices {if d.access_ok {match zerokey::headset::read(&d.id) {Ok(s)=>println!("{}",serde_json::to_string_pretty(&s).unwrap()),Err(e)=>eprintln!("{e}")}}}
}
