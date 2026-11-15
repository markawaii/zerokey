use super::{gk6x_crc16, gk6x_state, Keyboard, Lighting, Protocol, Result};
use serde::{Deserialize,Serialize};
use std::{thread,time::Duration,io::Cursor};
use image::{AnimationDecoder,ImageDecoder,DynamicImage};

pub const DEFAULT_MATRIX_JSON:&str=include_str!("default_matrix.json");

#[derive(Clone,Copy,Serialize,Deserialize,Debug,PartialEq)]
pub struct MacroEvent { pub code:u8, pub down:bool, pub delay:u16 }
#[derive(Clone,Serialize,Deserialize)]
pub struct MacroData {pub repeat:u16,pub events:Vec<MacroEvent>,pub editable:bool,pub raw:Vec<u8>}

pub fn macro_encode(repeat:u16,events:&[MacroEvent])->Result<Vec<u8>> {
    if repeat==0&&!events.is_empty(){return Err("El número de repeticiones debe ser al menos uno".into());}
    let mut data=repeat.to_le_bytes().to_vec();
    let mut held=std::collections::BTreeSet::new();
    for event in events {
        if !(4..=244).contains(&event.code) || (0xa5..=0xdf).contains(&event.code) {
            return Err("Código de tecla o botón no admitido en la macro".into());
        }
        if event.down {if !held.insert(event.code){return Err("La macro pulsa dos veces una tecla sin soltarla".into());}}
        else if !held.remove(&event.code){return Err("La macro suelta una tecla que no estaba pulsada".into());}
        data.push(event.code);
        if event.delay>0 && event.delay<=127 {data.push(event.delay as u8 | if event.down{128}else{0});}
        else {data.push(if event.down{128}else{0});data.extend(event.delay.to_le_bytes());}
    }
    if !held.is_empty(){return Err("La macro debe soltar todas las teclas antes de terminar".into());}
    if data.len()+4>256 {return Err("La macro excede los 256 bytes de memoria de su ranura".into());}
    data.resize(256,0);Ok(data)
}

pub fn macro_decode(data:Vec<u8>)->MacroData {
    let repeat=if data.len()>=2{u16::from_le_bytes([data[0],data[1]])}else{0};
    let mut result=MacroData {repeat,events:vec![],editable:true,raw:data.clone()};
    let mut pos=2;
    while pos+1<data.len() {
        if data[pos..].iter().take(4).all(|v|*v==0){break;}
        let code=data[pos];let flags=data[pos+1];
        if !(4..=244).contains(&code){result.editable=false;break;}
        let short=flags&127;
        let delay=if short>0 {pos+=2;short as u16}else{
            if pos+3>=data.len(){result.editable=false;break;}
            let d=u16::from_le_bytes([data[pos+2],data[pos+3]]);pos+=4;d
        };
        result.events.push(MacroEvent{code,down:flags&128!=0,delay});
    }
    if result.editable && macro_encode(repeat,&result.events).is_err(){result.editable=false;}
    result
}

fn packet(header:&[u8],tail:&[u8])->Result<[u8;65]> {
    if header.len()>7 || tail.len()>56{return Err("Paquete fuera de rango".into());}
    let mut p=[0u8;65];p[1..1+header.len()].copy_from_slice(header);
    p[8]=255u8.wrapping_sub(p[1..8].iter().fold(0u8,|a,b|a.wrapping_add(*b)));
    p[9..9+tail.len()].copy_from_slice(tail);Ok(p)
}

pub fn matrix_packets(profile:u8,fn_layer:bool,data:&[u8])->Result<Vec<[u8;65]>> {
    if profile>2||data.len()!=512||data[504..].iter().any(|v|*v!=0){return Err("Mapa no compatible con esta revisión".into());}
    let mut packets=Vec::new();
    for page in 0..9 {let start=page*56;let end=(start+56).min(504);
        packets.push(packet(&[if fn_layer{0x10}else{0x09},profile,0xf8,1,page as u8],&data[start..end])?);
    }Ok(packets)
}

impl Keyboard {
    fn send_advanced(&self,header:&[u8],tail:&[u8])->Result<()> {
        self.device.send_feature_report(&packet(header,tail)?).map_err(super::hid_error)
    }

    pub const GK61X_LOCATIONS: [usize; 61] = [
        // Row 0: Esc, 1..0, -, =, Backspace
        0, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14,
        // Row 1: Tab, Q..P, [, ], \
        22, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36,
        // Row 2: Caps, A..L, ;, ', Enter
        44, 46, 47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 58,
        // Row 3: LShift, Z..M, ,, ., /, RShift
        66, 68, 69, 70, 71, 72, 73, 74, 75, 76, 77, 80,
        // Row 4: LCtrl, LWin, LAlt, Space, RAlt, App, RCtrl, Fn
        88, 89, 90, 92, 98, 99, 101, 102,
    ];

    pub fn gk6x_write_stream(&self, op1: u8, op2: u8, op3: u8, data: &[u8], long_offset: bool) -> Result<()> {
        let num_packets = if data.is_empty() { 1 } else { data.len().div_ceil(0x38) };
        let mut offset = 0usize;
        for _ in 0..num_packets {
            let mut report = [0u8; 65];
            report[1] = op1;
            report[2] = op2;
            if op3 > 0 {
                report[3] = op3;
            }
            if !data.is_empty() {
                let count = 0x38.min(data.len().saturating_sub(offset));
                report[9..9 + count].copy_from_slice(&data[offset..offset + count]);
                report[3] = offset as u8;
                report[4] = (offset >> 8) as u8;
                if long_offset {
                    report[5] = (offset >> 16) as u8;
                    report[6] = count as u8;
                } else {
                    report[5] = count as u8;
                }
            }
            let crc = gk6x_crc16(&report[1..65]);
            report[7] = crc as u8;
            report[8] = (crc >> 8) as u8;
            self.device.write(&report).map_err(super::hid_error)?;
            for _ in 0..8 {
                let mut resp = [0u8; 65];
                let n = self.device.read_timeout(&mut resp, 300).map_err(super::hid_error)?;
                if n == 0 {
                    break;
                }
                let start = if resp[0] == 0 { 1 } else { 0 };
                if resp[start] == op1 {
                    break;
                }
            }
            offset += 0x38;
        }
        Ok(())
    }

    pub fn gk6x_write_static_lighting(&self, layer: u8, colors: &[u8]) -> Result<()> {
        // Group keys by unique non-black [r, g, b] color into Monochrome (ColorType = 0) params
        // inside a 1-frame Dynamic (Type = 3) effect, matching official GK61X .le files (e.g. 61 Arrow-Key.le).
        let mut color_groups: std::collections::BTreeMap<[u8; 3], [u8; 22]> = std::collections::BTreeMap::new();
        let mut all_lit = [0u8; 22];

        for (slot, &loc) in Self::GK61X_LOCATIONS.iter().enumerate() {
            if slot * 3 + 2 < colors.len() && loc < 176 {
                let rgb = [colors[slot * 3], colors[slot * 3 + 1], colors[slot * 3 + 2]];
                if rgb != [0, 0, 0] {
                    let mask = color_groups.entry(rgb).or_insert([0u8; 22]);
                    mask[loc / 8] |= 1 << (loc % 8);
                    all_lit[loc / 8] |= 1 << (loc % 8);
                    if slot == 56 {
                        for extra in [94usize, 95, 97] {
                            mask[extra / 8] |= 1 << (extra % 8);
                            all_lit[extra / 8] |= 1 << (extra % 8);
                        }
                    }
                }
            }
        }

        for &target_layer in &[1u8, 2u8] {
            let mut reset_report = [0u8; 65];
            reset_report[1] = 0x21;
            reset_report[2] = target_layer;
            reset_report[4] = 6; // KeyboardLayerDataType::Lighting = 6 at report[4] (packet.Index = 3)
            let crc = gk6x_crc16(&reset_report[1..65]);
            reset_report[7] = crc as u8;
            reset_report[8] = (crc >> 8) as u8;
            self.device.write(&reset_report).map_err(super::hid_error)?;
            let mut resp = [0u8; 65];
            let _ = self.device.read_timeout(&mut resp, 300);

            if color_groups.is_empty() {
                self.gk6x_write_stream(0x0b, target_layer, 0, &[], false)?;
                continue;
            }

            let mut packet = vec![0u8; 512];
            let data1_offset: i32 = 512;
            let data1_count: i32 = 1;

            // 1 Frame (26 bytes): Type = 3 (Dynamic), Size = 22, Bitmask = all_lit
            packet.extend_from_slice(&3u16.to_le_bytes());
            packet.extend_from_slice(&22u16.to_le_bytes());
            packet.extend_from_slice(&all_lit);

            let data2_offset = packet.len() as i32;
            let data2_count = color_groups.len() as i32;

            for (rgb, mask) in &color_groups {
                packet.push(0); // ColorType = 0 (Monochrome)
                packet.push(32); // Param struct size
                packet.extend_from_slice(mask);
                let rgba = u32::from_le_bytes([rgb[0], rgb[1], rgb[2], 0xFF]);
                packet.extend_from_slice(&rgba.to_le_bytes());
                packet.extend_from_slice(&360u16.to_le_bytes()); // 360 / 1
                packet.extend_from_slice(&0u16.to_le_bytes());
            }

            packet[0..4].copy_from_slice(&data1_offset.to_le_bytes());
            packet[4..8].copy_from_slice(&data1_count.to_le_bytes());
            packet[8..12].copy_from_slice(&data2_offset.to_le_bytes());
            packet[12..16].copy_from_slice(&data2_count.to_le_bytes());
            for i in 1..32 {
                let base = i * 16;
                for j in 0..4 {
                    packet[base + j * 4..base + j * 4 + 4].copy_from_slice(&(-1i32).to_le_bytes());
                }
            }

            self.gk6x_write_stream(0x27, target_layer, 0, &packet, true)?;
        }
        self.gk6x_write_stream(0x0b, layer, 0, &[], false)
    }

    pub fn gk6x_write_dynamic_lighting(&self, layer: u8, light: &Lighting) -> Result<()> {
        let scale = (light.brightness as u16) * 255 / 4;
        let r = (light.rgb[0] as u16 * scale / 255) as u8;
        let g = (light.rgb[1] as u16 * scale / 255) as u8;
        let b = (light.rgb[2] as u16 * scale / 255) as u8;
        let rainbow = (light.option & 15) == 8;

        // Modes 0 (off) or 1 (solid) or brightness 0 -> use crisp static lighting
        if light.mode == 0 || light.brightness == 0 {
            let off = vec![0u8; 384];
            return self.gk6x_write_static_lighting(layer, &off);
        }
        if light.mode == 1 {
            let mut buf = vec![0u8; 384];
            for i in 0..61 {
                let (kr, kg, kb) = if rainbow {
                    let phase = (((i / 5) * 30) % 360) as u16;
                    let rr = if phase < 120 { 255 - phase * 2 } else if phase > 240 { (phase - 240) * 2 } else { 0 };
                    let gg = if phase < 120 { phase * 2 } else if phase < 240 { 255 - (phase - 120) * 2 } else { 0 };
                    let bb = if (120..240).contains(&phase) { (phase - 120) * 2 } else if phase >= 240 { 255 - (phase - 240) * 2 } else { 0 };
                    ((rr * scale / 255) as u8, (gg * scale / 255) as u8, (bb * scale / 255) as u8)
                } else {
                    (r, g, b)
                };
                buf[i * 3..i * 3 + 3].copy_from_slice(&[kr, kg, kb]);
            }
            return self.gk6x_write_static_lighting(layer, &buf);
        }

        let mut all_bits = [0u8; 22];
        for loc in 0..132usize {
            all_bits[loc / 8] |= 1 << (loc % 8);
        }

        let mut packet = vec![0u8; 512];
        let data1_offset: i32 = 512;

        // Build frames based on effect mode
        let frame_repeat = (5u8.saturating_sub(light.speed).max(1)) as usize;
        let is_wave = matches!(light.mode, 3 | 4 | 5 | 10 | 11 | 12);
        let mut total_frames: i32 = 0;

        if is_wave {
            // 14 column wave frames across the 60% board
            let cols: [&[usize]; 14] = [
                &[0, 22, 44, 66, 88],
                &[2, 24, 46, 89],
                &[3, 25, 47, 68, 90],
                &[4, 26, 48, 69],
                &[5, 27, 49, 70],
                &[6, 28, 50, 71, 92, 94],
                &[7, 29, 51, 72, 95],
                &[8, 30, 52, 73, 97],
                &[9, 31, 53, 74],
                &[10, 32, 54, 75, 98],
                &[11, 33, 55, 76, 99],
                &[12, 34, 56, 77, 101],
                &[13, 35, 58, 80, 102],
                &[14, 36],
            ];
            for col in cols {
                let mut bits = [0u8; 22];
                for &loc in col {
                    bits[loc / 8] |= 1 << (loc % 8);
                }
                for _ in 0..frame_repeat {
                    packet.extend_from_slice(&3u16.to_le_bytes());
                    packet.extend_from_slice(&22u16.to_le_bytes());
                    packet.extend_from_slice(&bits);
                    total_frames += 1;
                }
            }
        } else {
            // Full-board frame for Breathing / Spectrum Cycle
            packet.extend_from_slice(&3u16.to_le_bytes());
            packet.extend_from_slice(&22u16.to_le_bytes());
            packet.extend_from_slice(&all_bits);
            total_frames = 1;
        }

        let data2_offset = packet.len() as i32;
        let data2_count: i32 = 1;

        // Param struct (32 bytes): ColorType (1=RGB, 2=Breathing, 0=Monochrome)
        let color_type: u8 = if rainbow && !matches!(light.mode, 2 | 6 | 16) {
            1 // RGB spectrum cycle
        } else {
            2 // Breathing
        };
        packet.push(color_type);
        packet.push(32);
        packet.extend_from_slice(&all_bits);
        let rgba = u32::from_le_bytes([r.max(1), g.max(1), b.max(1), 0xFF]);
        packet.extend_from_slice(&rgba.to_le_bytes());

        let step_val: u16 = match light.speed {
            0 => 28,
            1 => 20,
            2 => 14,
            3 => 9,
            _ => 5,
        };
        let stay_val: u16 = if color_type == 2 { 10 } else { 0 };
        packet.extend_from_slice(&step_val.to_le_bytes());
        packet.extend_from_slice(&stay_val.to_le_bytes());

        packet[0..4].copy_from_slice(&data1_offset.to_le_bytes());
        packet[4..8].copy_from_slice(&total_frames.to_le_bytes());
        packet[8..12].copy_from_slice(&data2_offset.to_le_bytes());
        packet[12..16].copy_from_slice(&data2_count.to_le_bytes());
        for i in 1..32 {
            let base = i * 16;
            for j in 0..4 {
                packet[base + j * 4..base + j * 4 + 4].copy_from_slice(&(-1i32).to_le_bytes());
            }
        }

        for &target_layer in &[1u8, 2u8] {
            let mut reset_report = [0u8; 65];
            reset_report[1] = 0x21;
            reset_report[2] = target_layer;
            reset_report[4] = 6; // KeyboardLayerDataType::Lighting = 6 at report[4]
            let crc = gk6x_crc16(&reset_report[1..65]);
            reset_report[7] = crc as u8;
            reset_report[8] = (crc >> 8) as u8;
            self.device.write(&reset_report).map_err(super::hid_error)?;
            let mut resp = [0u8; 65];
            let _ = self.device.read_timeout(&mut resp, 300);
            self.gk6x_write_stream(0x27, target_layer, 0, &packet, true)?;
        }
        self.gk6x_write_stream(0x0b, layer, 0, &[], false)
    }

    pub fn read_matrix(&self,profile:u8,fn_layer:bool)->Result<Vec<u8>>{
        if profile>2{return Err("Perfil inválido".into());}
        match self.spec.protocol {
            Protocol::Yc3121 => {
                let mut data=Vec::new();for page in 0..8{data.extend(self.query(if fn_layer{0x90}else{0x89},&[profile,page])?);}Ok(data)
            }
            Protocol::SemitekGk6x => {
                let st = gk6x_state().lock().map_err(|e| e.to_string())?;
                Ok(if fn_layer { st.fn_keys[profile as usize].clone() } else { st.keys[profile as usize].clone() })
            }
        }
    }

    pub fn write_matrix(&self,profile:u8,fn_layer:bool,data:&[u8])->Result<Vec<u8>> {
        match self.spec.protocol {
            Protocol::Yc3121 => {
                let packets=matrix_packets(profile,fn_layer,data)?;self.check_id()?;
                for p in packets {self.device.send_feature_report(&p).map_err(super::hid_error)?;thread::sleep(Duration::from_millis(20));}
                thread::sleep(Duration::from_secs(3));let actual=self.read_matrix(profile,fn_layer)?;
                if actual!=data{return Err("El mapa leído no coincide con el escrito; la copia previa está guardada".into());}Ok(actual)
            }
            Protocol::SemitekGk6x => {
                if profile>2||data.len()!=512{return Err("Mapa inválido".into());}
                self.check_id()?;
                let mut st = gk6x_state().lock().map_err(|e| e.to_string())?;
                if fn_layer {
                    st.fn_keys[profile as usize] = data.to_vec();
                } else {
                    st.keys[profile as usize] = data.to_vec();
                }
                Ok(data.to_vec())
            }
        }
    }

    pub fn set_profile(&self,profile:u8)->Result<super::Settings>{
        if profile>2{return Err("Perfil inválido".into());}self.check_id()?;
        match self.spec.protocol {
            Protocol::Yc3121 => {
                self.send_advanced(&[5,profile],&[])?;thread::sleep(Duration::from_secs(3));
                let settings=self.settings()?;if settings.profile!=profile{return Err("El teclado no confirmó el perfil".into());}Ok(settings)
            }
            Protocol::SemitekGk6x => {
                // GK6X layers: Profile 0 = Base (1), Profile 1 = Layer1 (2), Profile 2 = Layer2 (3)
                self.gk6x_write_stream(0x0b, profile + 1, 0, &[], false)?;
                gk6x_state().lock().map_err(|e| e.to_string())?.profile = profile;
                self.settings()
            }
        }
    }

    pub fn read_colors(&self)->Result<Vec<u8>>{
        match self.spec.protocol {
            Protocol::Yc3121 => {
                let mut data=Vec::new();for page in 0..6{data.extend(self.query(0x8c,&[0,page])?);}Ok(data)
            }
            Protocol::SemitekGk6x => {
                Ok(gk6x_state().lock().map_err(|e| e.to_string())?.colors.clone())
            }
        }
    }

    pub fn write_colors(&self,colors:&[u8])->Result<Vec<u8>>{
        if colors.len()!=384{return Err("Se requieren 128 colores RGB".into());}
        self.check_id()?;
        match self.spec.protocol {
            Protocol::Yc3121 => {
                let original=self.lighting()?;
                self.set_lighting(&Lighting{mode:13,option:0,rgb:[0,200,200],..original})?;
                for page in 0..7 {
                    let start=page*56;let end=(start+56).min(colors.len());
                    self.send_advanced(&[0x0c,0,0x80,1,page as u8],&colors[start..end])?;
                    thread::sleep(Duration::from_millis(20));
                }
                thread::sleep(Duration::from_secs(3));let actual=self.read_colors()?;
                if actual!=colors{return Err("Los colores leídos no coinciden. La copia previa está guardada".into());}Ok(actual)
            }
            Protocol::SemitekGk6x => {
                let layer = gk6x_state().lock().map_err(|e| e.to_string())?.profile + 1;
                self.gk6x_write_static_lighting(layer, colors)?;
                let mut st = gk6x_state().lock().map_err(|e| e.to_string())?;
                st.colors = colors.to_vec();
                st.lighting.mode = 13;
                Ok(colors.to_vec())
            }
        }
    }

    pub fn read_macro(&self,index:u8)->Result<MacroData>{
        if index>=50{return Err("Ranura de macro inválida".into());}
        match self.spec.protocol {
            Protocol::Yc3121 => {
                let mut data=Vec::new();for page in 0..4{data.extend(self.query(0x8b,&[index,page])?);}Ok(macro_decode(data))
            }
            Protocol::SemitekGk6x => {
                let st = gk6x_state().lock().map_err(|e| e.to_string())?;
                Ok(macro_decode(st.macros[index as usize].clone()))
            }
        }
    }

    pub fn write_macro(&self,index:u8,repeat:u16,events:&[MacroEvent])->Result<MacroData>{
        if index>=50{return Err("Ranura de macro inválida".into());}
        let data=macro_encode(repeat,events)?;self.write_macro_bytes(index,&data)
    }

    pub fn write_macro_bytes(&self,index:u8,data:&[u8])->Result<MacroData>{
        if index>=50||data.len()!=256{return Err("Datos de macro inválidos".into());}self.check_id()?;
        match self.spec.protocol {
            Protocol::Yc3121 => {
                for page in 0..5 {
                    let start=page*56;let end=(start+56).min(data.len());
                    self.send_advanced(&[0x16,index,page as u8,56,u8::from(page==4)],&data[start..end])?;
                    thread::sleep(Duration::from_millis(20));
                }
                thread::sleep(Duration::from_secs(3));let actual=self.read_macro(index)?;
                if actual.raw!=data{return Err("La macro leída no coincide con la escrita; se guardó la copia anterior".into());}Ok(actual)
            }
            Protocol::SemitekGk6x => {
                let mut st = gk6x_state().lock().map_err(|e| e.to_string())?;
                st.macros[index as usize] = data.to_vec();
                Ok(macro_decode(data.to_vec()))
            }
        }
    }

    pub fn sync_clock(&self,date:[u16;6])->Result<()> {
        let [year,month,day,hour,minute,second]=date;
        if !(2020..=2100).contains(&year)||chrono::NaiveDate::from_ymd_opt(year as i32,month as u32,day as u32).is_none()||hour>23||minute>59||second>59{return Err("Fecha u hora inválida".into());}
        self.check_id()?;
        self.send_advanced(&[0x28],&[(year>>8) as u8,year as u8,month as u8,day as u8,hour as u8,minute as u8,second as u8])
    }
    pub fn screen_language(&self,alternative:bool)->Result<()> {
        self.check_id()?;self.send_advanced(&[0x27,u8::from(alternative)],&[])
    }
    pub fn upload_screen(&self,bytes:&[u8],slot:u8,frame_delay:u8,mut progress:impl FnMut(u32))->Result<usize>{
        if slot>4||bytes.len()>5*1024*1024||frame_delay==0{return Err("Imagen o ranura de pantalla fuera de rango".into());}
        let mut limits=image::Limits::default();limits.max_image_width=Some(2048);limits.max_image_height=Some(2048);limits.max_alloc=Some(64*1024*1024);
        let frames:Vec<DynamicImage>=if bytes.starts_with(b"GIF8"){
            let mut decoder=image::codecs::gif::GifDecoder::new(Cursor::new(bytes)).map_err(|e|e.to_string())?;
            decoder.set_limits(limits).map_err(|e|e.to_string())?;
            let frames=decoder.into_frames().take(21).collect::<std::result::Result<Vec<_>,_>>().map_err(|e|e.to_string())?;
            if frames.len()>20{return Err("El GIF supera 20 fotogramas. Recórtalo antes de enviarlo".into());}
            frames.into_iter().map(|f|DynamicImage::ImageRgba8(f.into_buffer())).collect()
        }else{
            let mut reader=image::ImageReader::new(Cursor::new(bytes)).with_guessed_format().map_err(|e|e.to_string())?;
            reader.limits(limits);vec![reader.decode().map_err(|e|e.to_string())?]
        };
        if frames.is_empty(){return Err("La imagen no contiene fotogramas".into());}
        self.check_id()?;let count=frames.len() as u8;
        for (frame_index,img) in frames.iter().enumerate(){
            let data=rgb565(img);let len=data.len();
            let mut header=[0u8;7];header[0]=0xa5;header[1]=frame_index as u8;header[2]=count;header[3]=frame_delay;header[4]=len as u8;header[5]=(len>>8) as u8;
            let mut tail=[0u8;11];tail[2]=128;tail[3]=128;tail[8]=(len>>16) as u8;tail[9]=(len>>24) as u8;tail[10]=slot;
            let mut ready=frame_index>0;
            for _ in 0..if frame_index==0{10}else{0}{
                self.send_advanced(&header,&tail)?;thread::sleep(Duration::from_millis(100));
                let mut response=[0u8;65];let n=self.device.get_feature_report(&mut response).map_err(super::hid_error)?;
                if n>=64&&response[1]==0xa5&&response[2]==1{ready=true;break;}
                thread::sleep(Duration::from_millis(100));
            }
            if !ready{return Err("La pantalla no aceptó la transferencia. No se continuó el envío".into());}
            for (page,chunk) in data.chunks(56).enumerate(){
                self.send_advanced(&[0x25,frame_index as u8,count,frame_delay,page as u8,(page>>8) as u8,chunk.len() as u8],chunk)?;
                thread::sleep(Duration::from_millis(5));
                if page%12==0{progress((((frame_index*586+page)*100)/(frames.len()*586)) as u32);}
            }
        }
        thread::sleep(Duration::from_secs(3));progress(100);Ok(frames.len())
    }
}

pub fn rgb565(image:&DynamicImage)->Vec<u8>{
    let rgba=image.resize(128,128,image::imageops::FilterType::Triangle).to_rgba8();
    let resized=image::RgbImage::from_fn(rgba.width(),rgba.height(),|x,y|{
        let p=rgba.get_pixel(x,y);let a=p[3] as u16;
        image::Rgb(std::array::from_fn(|i|((p[i] as u16*a+127)/255) as u8))
    });
    let mut canvas=image::RgbImage::new(128,128);
    image::imageops::replace(&mut canvas,&resized,((128-resized.width())/2) as i64,((128-resized.height())/2) as i64);
    let mut result=Vec::with_capacity(32768);
    for x in 0..128{for y in 0..128{let p=canvas.get_pixel(x,y);let n=((p[0] as u16>>3)<<11)|((p[1] as u16>>2)<<5)|(p[2] as u16>>3);result.extend(n.to_be_bytes());}}
    result
}

pub fn validate_action(action:[u8;4])->Result<()> {
    match action {
        [0,a,b,c] if [a,b,c].iter().all(|v|*v==0||(4..=0xe7).contains(v))=>Ok(()),
        [1,0,b,c] if (240..=244).contains(&b)&&c==0=>Ok(()),
        [3,0,lo,hi] if [0xe2,0xe9,0xea,0xcd,0xb5,0xb6,0xb7,0x183].contains(&u16::from_le_bytes([lo,hi]))=>Ok(()),
        [9,mode,index,0] if mode<=2&&index<50=>Ok(()),
        _=>Err("Acción de tecla no admitida".into()),
    }
}

#[cfg(test)] mod tests {
    use super::*;
    #[test] fn macro_round_trip_and_limits(){
        let events=vec![MacroEvent{code:4,down:true,delay:0},MacroEvent{code:4,down:false,delay:500}];
        let data=macro_encode(2,&events).unwrap();assert_eq!(&data[..10],&[2,0,4,128,0,0,4,0,244,1]);
        assert_eq!(macro_decode(data).events,events);
        assert!(macro_encode(1,&events[..1]).is_err());
        assert!(macro_encode(1,&events.repeat(40)).is_err());
    }
    #[test] fn matrix_packets_preserve_non_target_bytes(){
        let mut data=vec![0;512];data[400]=0xab;let pages=matrix_packets(2,false,&data).unwrap();
        assert_eq!(pages.len(),9);assert_eq!(pages[7][17],0xab);
        assert!(matrix_packets(3,false,&data).is_err());data[511]=1;assert!(matrix_packets(0,false,&data).is_err());
        assert!(validate_action([0,224,0,6]).is_ok());assert!(validate_action([9,2,49,0]).is_ok());assert!(validate_action([9,0,50,0]).is_err());
    }
    #[test] fn screen_rgb565_big_endian_column_major(){
        let mut img=image::RgbImage::new(128,128);img.put_pixel(0,1,image::Rgb([255,0,0]));
        let data=rgb565(&DynamicImage::ImageRgb8(img));assert_eq!(data.len(),32768);assert_eq!(&data[2..4],&[0xf8,0]);assert_eq!(&data[256..258],&[0,0]);
        let transparent=image::RgbaImage::from_pixel(128,128,image::Rgba([255,255,255,0]));
        assert!(rgb565(&DynamicImage::ImageRgba8(transparent)).iter().all(|v|*v==0));
    }
}
