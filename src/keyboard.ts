import {capabilitiesForModel, type DeviceCapabilities} from './capabilities';
import {getModelSpec, type ConnectedDevice} from './devices';
import x85Lavender from './assets/x85-pro-lavender-cutout.png';
import gk61BluePink from './assets/gk61-blue-pink-cutout.png';
import lk67Blue from './assets/lk67-blue-cutout.png';
import g513Carbon from './assets/g513-carbon.png';

export const keyboardCovers:Record<string,string>={'x85-pro':x85Lavender,'gk61x':gk61BluePink,'gamakay-lk67':lk67Blue,'logitech-g513':g513Carbon};
export {x85Lavender,g513Carbon};

export type Lighting={mode:number;speed:number;brightness:number;option:number;rgb:number[]};
export type Settings={
  device_uid:string;
  model_id:string;
  model_name:string;
  vendor:string;
  device_id:number;
  usb_id:string;
  firmware:string;
  profile:number;
  debounce:number;
  fn_slot:number;
  has_screen:boolean;
  has_knob:boolean;
  lighting:Lighting;
  capabilities:DeviceCapabilities;
};
export type MacroEvent={code:number;down:boolean;delay:number};
export type MacroData={repeat:number;events:MacroEvent[];editable:boolean;raw:number[]};
export type Section='lighting'|'keys'|'macros'|'screen'|'device';
export type ScreenImageSummary={slot:number;name:string;uploaded_at:number;thumbnail_png:number[]};
export type SavedScreenImage=ScreenImageSummary&{bytes:number[];frame_delay:number;transform:{scale:number;offset_x:number;offset_y:number}};
export type ScreenUploadResult={message:string;archive_warning:string|null;slot:number};
export type KeyOption={id:number;label:string;code:string};

export const allTabs:{id:Section;label:string}[]=[
  {id:'keys',label:"Teclas"},
  {id:'lighting',label:"Iluminación"},
  {id:'macros',label:'Macros'},
  {id:'screen',label:"Pantalla"},
  {id:'device',label:"Dispositivo"}
];

export const palettes=[
  {name:'G-Cyan',colors:['#00b8fc','#0066ff','#00f0ff']},
  {name:'Cyberpunk',colors:['#00f0ff','#7000ff','#ff007a']},
  {name:"Menta",colors:['#a3e5c9','#45b8c7','#315b72']},
  {name:"Atardecer",colors:['#ffbb66','#f0787e','#995bbd']},
  {name:"Océano",colors:['#80cfff','#5889e8','#9272d6']},
  {name:"Monocromo",colors:['#ffffff','#a2a9b3','#3d4654']}
];
export const swatches=['#00b8fc','#00f0ff','#00ff66','#a3e5c9','#f3df72','#ff9900','#ff3366','#9c66ff','#ffffff','#000000'];
export const effects=["Apagado","Estático","Respiración","Neón","Onda","Ondulación","Gotas","Serpiente","Al pulsar","Convergencia","Onda sinusoidal","Caleidoscopio","Onda lineal","Personalizado","Láser","Onda circular","Destellos","Lluvia","Meteorito","Apagado al pulsar"];
export const mediaKeys=[{id:0xcd,label:"Reproducir / pausar"},{id:0xb5,label:"Pista siguiente"},{id:0xb6,label:"Pista anterior"},{id:0xe9,label:"Subir volumen"},{id:0xea,label:"Bajar volumen"},{id:0xe2,label:"Silenciar"},{id:0xb7,label:"Detener"},{id:0x183,label:"Abrir reproductor"}];

export function hex(rgb:number[]){return '#'+rgb.map(v=>v.toString(16).padStart(2,'0')).join('');}
export function rgb(color:string){return color.slice(1).match(/../g)!.map(v=>parseInt(v,16));}

export function imageSource(bytes:number[]){
  const type=bytes[0]===71?'image/gif':bytes[0]===255?'image/jpeg':'image/png';
  return URL.createObjectURL(new Blob([new Uint8Array(bytes).buffer],{type}));
}
export function thumbnailSource(bytes:number[]){
  // Small 128px thumbnails only; source files remain in the native archive.
  let binary='';for(const byte of bytes)binary+=String.fromCharCode(byte);
  return 'data:image/png;base64,'+btoa(binary);
}

export const demoDevices:ConnectedDevice[]=[
  {id:'usb-lk67-1',model_id:'gamakay-lk67',name:'GamaKay LK67',vendor:'GamaKay / ROYUAN',usb_id:'0461:4002',device_id:149,fn_slot:71,max_slot:89,has_screen:false,has_knob:true,access_ok:true},
  {id:'usb-gk61x-1',model_id:'gk61x',name:'GK61X Wired',vendor:'Skyloong / Semitek',usb_id:'1ea7:0907',device_id:1,fn_slot:58,max_slot:60,has_screen:false,has_knob:false,access_ok:true},
  {id:'usb-g513-1',model_id:'logitech-g513',name:'G513',vendor:'Logitech',usb_id:'046d:c33c',device_id:0,fn_slot:255,max_slot:104,has_screen:false,has_knob:false,access_ok:true},
  {id:'usb-x85-2',model_id:'x85-pro',name:'X85 Pro',vendor:'Attack Shark',usb_id:'3151:4015',device_id:1724,fn_slot:65,max_slot:91,has_screen:true,has_knob:true,access_ok:true}
].map(dev=>({...dev,capabilities:capabilitiesForModel(dev.model_id)}));

export function makeDemoSettings(idOrModel:string):Settings{
  const dev=demoDevices.find(d=>d.id===idOrModel||d.model_id===idOrModel)??demoDevices[0];
  return {
    device_uid:dev.id,
    model_id:dev.model_id,
    model_name:dev.name,
    vendor:dev.vendor,
    device_id:dev.device_id,
    usb_id:dev.usb_id,
    firmware:'1.04',
    profile:0,
    debounce:1,
    fn_slot:dev.fn_slot,
    has_screen:dev.has_screen,
    has_knob:dev.has_knob,
    capabilities:dev.capabilities,
    lighting:{mode:dev.model_id==='logitech-g513'?1:15,speed:2,brightness:3,option:dev.model_id==='logitech-g513'?7:8,rgb:[0,184,252]}
  };
}

/** In-memory keyboard backend used by the browser preview and disconnected devices. */
export class DemoKeyboard{
  activeId='usb-gk61x-1';
  colors:number[]=Array.from({length:384},(_,i)=>i%3===0?0:i%3===1?184:252);
  matrix:number[]=Array(512).fill(0);
  screenImages:Record<string,Record<number,SavedScreenImage>>={};
  constructor(){this.resetMatrix('gk61x');}
  resetMatrix(modelId:string){
    this.matrix=Array(512).fill(0);
    for(const k of getModelSpec(modelId).layout)this.matrix.splice(k.slot*4,4,...(k.code==='Fn'?[10,1,0,0]:[0,0,k.hid,0]));
  }
  /** Activate a device or model and reset its key matrix. */
  activate(id:string,modelId:string){this.activeId=id;this.resetMatrix(modelId);}
  settings(){return makeDemoSettings(this.activeId);}
  async call(name:string,args:Record<string,unknown>,previewMessage:string):Promise<unknown>{
    await new Promise(r=>setTimeout(r,80));
    if(name==='list_devices')return structuredClone(demoDevices);
    if(name==='select_device'){
      this.activeId=String(args.deviceId);
      const s=this.settings();
      this.resetMatrix(s.model_id);
      return s;
    }
    if(name==='read_settings')return this.settings();
    if(name==='read_colors')return this.colors.slice();
    if(name==='apply_colors'){this.colors=args.colors as number[];return this.colors;}
    if(name==='read_matrix')return this.matrix.slice();
    if(name==='set_key'){this.matrix.splice(Number(args.slot)*4,4,...args.action as number[]);return this.matrix.slice();}
    if(name==='apply_lighting')return args.lighting;
    if(name==='restore_lighting')return this.settings().lighting;
    if(name==='select_profile')return {...this.settings(),profile:args.profile};
    if(name==='read_macro')return {repeat:1,events:[],editable:true,raw:Array(256).fill(0)};
    if(name==='save_macro')return {repeat:args.repeat,events:args.events,editable:true,raw:Array(256).fill(0)};
    if(name==='list_screen_images')return Object.values(this.screenImages[this.activeId]??{}).map(({slot,name,uploaded_at,thumbnail_png})=>({slot,name,uploaded_at,thumbnail_png}));
    if(name==='read_screen_image')return this.screenImages[this.activeId]?.[Number(args.slot)]??null;
    if(name==='upload_screen'){
      const slot=Number(args.slot);
      (this.screenImages[this.activeId]??={})[slot]={slot,name:String(args.name),uploaded_at:Date.now()/1000,thumbnail_png:[],bytes:args.bytes as number[],frame_delay:Number(args.frameDelay),transform:args.transform as SavedScreenImage['transform']};
      return {message:previewMessage,archive_warning:null,slot};
    }
    return previewMessage;
  }
}

/** Append key-up events for every key still held at the end of a recording. */
export function releaseHeldKeys(events:MacroEvent[]):MacroEvent[]{
  const held=new Set<number>();
  for(const e of events){if(e.down)held.add(e.code);else held.delete(e.code);}
  return [...events,...[...held].map(code=>({code,down:false,delay:50}))];
}
