fn main() {
    println!("=== ZEROKEY HARDWARE PROBE ===");
    match zerokey::Keyboard::list() {
        Ok(list) => {
            println!("Detected {} supported device(s):", list.len());
            for dev in &list {
                println!("  -> {dev:?}");
            }
        }
        Err(e) => println!("Error listing devices: {e}"),
    }

    match zerokey::Keyboard::open() {
        Ok(kb) => {
            println!("Opened active keyboard: {} ({})", kb.spec.name, kb.uid);
            match kb.settings() {
                Ok(s) => println!("Settings: {s:?}"),
                Err(e) => println!("Settings error: {e}"),
            }
        }
        Err(e) => println!("Open error: {e}"),
    }
}
