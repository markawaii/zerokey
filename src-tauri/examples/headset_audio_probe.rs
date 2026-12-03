// Read-only inventory. No volume or mute commands are sent.
fn main() {
 for device in zerokey::headset::discover().unwrap() {
  println!("{}",serde_json::to_string_pretty(&zerokey::headset_audio::read(&device.id)).unwrap());
 }
}
