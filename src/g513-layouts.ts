import ansi from './g513-layout.json' with {type:'json'};
import type {KeyDef} from './devices';
export type G513Layout='us-ansi'|'es-iso'|'latam-iso';
export const G513_LAYOUTS:{id:G513Layout;label:string}[]=[
 {id:'us-ansi',label:'English (US) · ANSI'},
 {id:'es-iso',label:'Español (España) · ISO'},
 {id:'latam-iso',label:'Español (Latinoamérica) · ISO'},
];
const storageKey=(deviceId:string)=>'zerokey.g513-layout.'+deviceId;
export function readG513Layout(deviceId:string,storage?:Pick<Storage,'getItem'>):G513Layout|null{
 try{const value=(storage??localStorage).getItem(storageKey(deviceId));return G513_LAYOUTS.find(option=>option.id===value)?.id??null;}catch{return null;}
}
export function saveG513Layout(deviceId:string,layout:G513Layout,storage?:Pick<Storage,'getItem'|'setItem'>):boolean{
 try{const target=storage??localStorage,key=storageKey(deviceId);target.setItem(key,layout);return target.getItem(key)===layout;}catch{return false;}
}
export function g513Layout(variant:G513Layout):KeyDef[]{
 const keys:KeyDef[]=ansi.map(key=>({...key}));
 if(variant==='us-ansi')return keys;
 // Symbols describe physical legends, not an OS remapping of USB key usages.
 const legends:Record<string,string>={Backquote:variant==='es-iso'?'º':'|',Minus:"'",Equal:variant==='es-iso'?'¡':'¿',BracketLeft:variant==='es-iso'?'`':'´',BracketRight:'+',Backslash:variant==='es-iso'?'Ç':'}',Semicolon:'Ñ',Quote:variant==='es-iso'?'´':'{',Slash:'-',AltRight:'AltGr'};
 for(const key of keys){
  if(legends[key.code])key.label=legends[key.code];
  if(key.code==='Backslash')Object.assign(key,{x:632,y:176,width:46,hid:50});
  if(key.code==='Enter')Object.assign(key,{x:668,y:124,width:70,height:100});
  if(key.code==='ShiftLeft')key.width=58;
 }
 keys.push({code:'IntlBackslash',label:'< >',hid:100,slot:104,x:80,y:228,width:46,height:48});
 return keys;
}
