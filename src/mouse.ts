export type MouseIdentity={path:string;model:string;service_owner:string;connection:string};
export type MouseDevice={identity:MouseIdentity;name:string;model_id:string;serial?:string|null;transport?:string};
export type MouseBattery={percentage:number|null;status:string};
export type MouseStatus={device:MouseDevice;battery:MouseBattery|null};
export type MouseMapping={action_type:number;value:number;events:number[][]};
export type MouseButton={index:number;action_types:number[];mapping:MouseMapping};
export type MouseResolution={index:number;dpi:number[];separate_axes:boolean;allowed:number[];active:boolean;disabled:boolean};
export type MouseProfile={index:number;name:string;active:boolean;disabled:boolean;dirty:boolean;capabilities:number[];report_rate:number;report_rates:number[];resolutions:MouseResolution[];buttons:MouseButton[]};
export type MouseState={device:MouseDevice;profiles:MouseProfile[];battery?:MouseBattery|null;onboard_mode?:boolean|null};
export type MouseDiscovery={available:boolean;present:boolean;devices:MouseDevice[];error:string|null};
export type MouseChange={kind:string;profile:number;resolution?:number;dpi?:number[];rate?:number;button?:number;mapping?:MouseMapping;enabled?:boolean};
export const mouseButtonNames=['Left click','Right click','Middle click','Back button','Forward button'];
export const mouseSpecialActions=[{value:0x40000001,label:'Double click'},{value:0x40000007,label:'Cycle DPI up'},{value:0x40000008,label:'Cycle DPI down'},{value:0x4000000d,label:'Next profile'},{value:0x4000000e,label:'Previous profile'}];
export const mouseKeyOptions=[{value:30,label:'A'},{value:48,label:'B'},{value:46,label:'C'},{value:32,label:'D'},{value:18,label:'E'},{value:33,label:'F'},{value:34,label:'G'},{value:35,label:'H'},{value:23,label:'I'},{value:36,label:'J'},{value:37,label:'K'},{value:38,label:'L'},{value:50,label:'M'},{value:49,label:'N'},{value:24,label:'O'},{value:25,label:'P'},{value:16,label:'Q'},{value:19,label:'R'},{value:31,label:'S'},{value:20,label:'T'},{value:22,label:'U'},{value:47,label:'V'},{value:17,label:'W'},{value:45,label:'X'},{value:21,label:'Y'},{value:44,label:'Z'},...[1,2,3,4,5,6,7,8,9,10,11,12].map(n=>({value:n<=10?58+n:n===11?87:88,label:'F'+n})),{value:57,label:'Space'},{value:28,label:'Enter'},{value:1,label:'Escape'}];
export const mouseMediaKeys=[{value:164,label:'Play / pause'},{value:163,label:'Next track'},{value:165,label:'Previous track'},{value:115,label:'Volume up'},{value:114,label:'Volume down'},{value:113,label:'Mute'}];
export function mouseKeyName(code:number):string{return [{value:29,label:'Ctrl'},{value:42,label:'Shift'},{value:56,label:'Alt'},{value:125,label:'Super'},...mouseKeyOptions,...mouseMediaKeys].find(k=>k.value===code)?.label??`Key ${code}`;}
export function mappingLabel(mapping:MouseMapping):string {
 if(mapping.action_type===0)return 'Disabled';
 if(mapping.action_type===1)return mouseButtonNames[mapping.value-1]??`Button ${mapping.value}`;
 if(mapping.action_type===2)return mouseSpecialActions.find(a=>a.value===mapping.value)?.label??'Special action';
 if(mapping.action_type===3)return mouseKeyName(mapping.value);
 if(mapping.action_type===4)return 'Macro';
 return 'Native assignment';
}
export function shortcutMapping(key:number,modifiers:number[]):MouseMapping {
 const held=[...new Set([...modifiers,key])];
 return {action_type:4,value:0,events:[...held.map(code=>[1,code]),[3,50],...[...held].reverse().map(code=>[2,code])]};
}
export const demoMouse:MouseDevice={identity:{path:'/preview/mouse',model:'usb:046d:c094:0',service_owner:'preview',connection:'preview'},name:'Logitech PRO X Wireless',model_id:'logitech-superlight',serial:'PREVIEW',transport:'usb'};
export const demoG903:MouseDevice={identity:{path:'/preview/g903',model:'usb:046d:c086:0',service_owner:'preview',connection:'preview-g903'},name:'Logitech G903',model_id:'logitech-g903',serial:'PREVIEW-G903',transport:'usb'};
export const demoMice=[demoMouse,demoG903];
export function mouseModelName(device:MouseDevice):string{return device.model_id==='logitech-g903'?'G903':device.model_id==='logitech-g903-hero'?'G903 HERO':'PRO X SUPERLIGHT';}
export function demoMouseState(device:MouseDevice=demoMouse):MouseState{return {device,battery:{percentage:75,status:'charging'},profiles:Array.from({length:5},(_,index)=>({index,name:'',active:index===0,disabled:index!==0,dirty:false,capabilities:[102],report_rate:1000,report_rates:[125,250,500,1000],resolutions:[400,800,1600,3200,25600].map((dpi,i)=>({index:i,dpi:[dpi,dpi],separate_axes:false,allowed:[100,200,400,800,1600,3200,6400,12800,25600],active:i===1,disabled:false})),buttons:Array.from({length:device.model_id.startsWith('logitech-g903')?11:5},(_,i)=>({index:i,action_types:[0,1,2,3,4],mapping:{action_type:1,value:i+1,events:[]}}))}))};}

export type MouseColor='black'|'white';
export const MOUSE_COLOR_KEY='zerokey.superlight.color';
export function readMouseColor():MouseColor {try{return localStorage.getItem(MOUSE_COLOR_KEY)==='white'?'white':'black';}catch{return 'black';}}

// Two Superlights of the same model must never be interchangeable on reconnect.
export function findReconnectedMouse(previous:MouseDevice,devices:MouseDevice[]):MouseDevice|null {
 const serial=previous.serial;
 if(!serial)return null;
 const matches=devices.filter(candidate=>candidate.model_id===previous.model_id&&candidate.serial===serial);
 return matches.length===1?matches[0]:null;
}
export function connectionLabel(device:MouseDevice):string {
 return device.transport==='usb'?'USB cable':device.transport==='wireless'?'Wireless receiver':'Connection unavailable';
}
export function batteryLabel(status:string):string {
 return ({charging:'Charging',discharging:'On battery',full:'Fully charged',not_charging:'Not charging'} as Record<string,string>)[status]??'Battery status unavailable';
}
