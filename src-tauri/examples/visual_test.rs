use zerokey::{Keyboard,Lighting};
use std::{thread,time::Duration};
fn main() -> Result<(),String> {
    let keyboard=Keyboard::open()?;
    let original=keyboard.lighting()?;
    zerokey::lighting_packet(&original)?;
    println!("Original: {}",serde_json::to_string(&original).unwrap());
    let test=(|| -> Result<(),String> {
        let mut light=Lighting {mode:1,speed:original.speed,brightness:4,option:7,rgb:[80,220,160]};
        keyboard.set_lighting(&light)?;
        println!("Verificado: verde estatico, brillo 4");
        thread::sleep(Duration::from_secs(8));
        light.brightness=0;
        keyboard.set_lighting(&light)?;
        println!("Verificado: brillo 0");
        thread::sleep(Duration::from_secs(5));
        Ok(())
    })();
    let restore=keyboard.set_lighting(&original);
    match restore {Ok(_)=>println!("Iluminacion original restaurada y verificada"),Err(e)=>return Err(format!("La restauracion requiere atencion: {e}"))}
    test
}
