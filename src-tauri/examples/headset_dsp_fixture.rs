//! Synthetic-output test harness. Never accepts a real headset identity/output.
use std::io::{BufRead,Write};
fn main()->Result<(),String>{
 let id=std::env::var("ZEROKEY_DSP_FIXTURE_ID").map_err(|e|e.to_string())?;
 let name=std::env::var("ZEROKEY_DSP_FIXTURE_OUTPUT").map_err(|e|e.to_string())?;
 let root=std::path::PathBuf::from(std::env::var("ZEROKEY_DSP_FIXTURE_ROOT").map_err(|e|e.to_string())?);
 if !id.starts_with("cloud-flight-s:/sys/devices/zerokey-fixture-")||!name.starts_with("zerokey.fixture.")||!root.starts_with(std::env::temp_dir()){return Err("Synthetic fixture identifiers required".into());}
 let state=zerokey::headset_audio::read(&id);
 if !state.outputs.iter().any(|e|e.name==name){return Err("Fixture output missing".into());}
 let service=zerokey::headset_dsp::Service::default();
 println!("{}",serde_json::json!({"ready":true,"endpoint":state.outputs.iter().find(|e|e.name==name).unwrap().id}));std::io::stdout().flush().unwrap();
 for line in std::io::stdin().lock().lines(){let line=line.map_err(|e|e.to_string())?;if line=="quit"{break;}let result=serde_json::from_str::<zerokey::headset_dsp::Change>(&line).map_err(|e|serde_json::json!({"error":e.to_string()})).and_then(|c|service.change(&root,&id,c).map_err(|e|serde_json::json!({"error":e})));
  println!("{}",match result{Ok(s)=>serde_json::to_value(s).unwrap(),Err(e)=>e});std::io::stdout().flush().unwrap();
 }
 service.shutdown();Ok(())
}
