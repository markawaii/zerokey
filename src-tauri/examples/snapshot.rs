fn main() -> Result<(),String> {
    let snapshot=zerokey::Keyboard::open()?.snapshot()?;
    println!("{}",serde_json::to_string_pretty(&snapshot).map_err(|e|e.to_string())?);
    Ok(())
}
