<script lang="ts">
import ToastNotice from './ToastNotice.svelte';
import ErrorAlert from './ErrorAlert.svelte';
import AlertHost from './AlertHost.svelte';
import DiagnosticHost from './DiagnosticHost.svelte';
import appIcon from '../app-icon.svg';
import ConsoleIcon from './ConsoleIcon.svelte';
import LogitechKeyboardImage from './LogitechKeyboardImage.svelte';
import {onMount, tick} from 'svelte';
import {version as appVersion} from '../package.json';
import HeadsetWorkspace from './HeadsetWorkspace.svelte';
import HeadsetImage from './HeadsetImage.svelte';
import {type Headset,demoHeadset} from './headset';
import MouseWorkspace from './MouseWorkspace.svelte';
import MouseImage from './MouseImage.svelte';
import {type MouseDevice,type MouseDiscovery,demoMice,mouseModelName,readMouseColor,MOUSE_COLOR_KEY} from './mouse';
import HeaderTools from './HeaderTools.svelte';
import {g513Layout,readG513Layout,saveG513Layout,G513_LAYOUTS,type G513Layout} from './g513-layouts';
import x85Lavender from './assets/x85-pro-lavender-cutout.png';
import gk61BluePink from './assets/gk61-blue-pink-cutout.png';
import lk67Blue from './assets/lk67-blue-cutout.png';
import g513Carbon from './assets/g513-carbon.png';
import g513PhotoLayout from './g513-photo-layout.json';
import x85PhotoLayout from './x85-photo-layout.json';
import {translate, readLocale, LOCALE_STORAGE_KEY, type Locale} from './i18n';
import {invoke} from '@tauri-apps/api/core';
import {listen} from '@tauri-apps/api/event';
import {getModelSpec, type ConnectedDevice} from './devices';
import {NO_CAPABILITIES, capabilitiesForModel, canUseSection, commandSupportError, type DeviceCapabilities} from './capabilities';

const keyboardCovers:Record<string,string>={'x85-pro':x85Lavender,'gk61x':gk61BluePink,'gamakay-lk67':lk67Blue,'logitech-g513':g513Carbon};

type Lighting={mode:number;speed:number;brightness:number;option:number;rgb:number[]};
type Settings={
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
type MacroEvent={code:number;down:boolean;delay:number};
type MacroData={repeat:number;events:MacroEvent[];editable:boolean;raw:number[]};
type Section='lighting'|'keys'|'macros'|'screen'|'device';
type ScreenImageSummary={slot:number;name:string;uploaded_at:number;thumbnail_png:number[]};
type SavedScreenImage=ScreenImageSummary&{bytes:number[];frame_delay:number;transform:{scale:number;offset_x:number;offset_y:number}};
type ScreenUploadResult={message:string;archive_warning:string|null;slot:number};
let screenImages=$state<ScreenImageSummary[]>([]),savedScreenUrl=$state(''),savedScreenName=$state(''),savedScreenPlacement=$state('');


let locale=$state<Locale>(readLocale());
function t(message:string):string{return translate(locale,message);}
$effect(()=>{
  document.documentElement.lang=locale;
  try{localStorage.setItem(LOCALE_STORAGE_KEY,locale);}catch{/* Storage may be unavailable. */}
});

const developmentMode=import.meta.env.DEV;
const urlPreview=new URLSearchParams(location.search).get('preview')==='1';
const desktop='__TAURI_INTERNALS__' in window;
const allTabs:{id:Section;label:string}[]=[
  {id:'keys',label:"Teclas"},
  {id:'lighting',label:"Iluminación"},
  {id:'macros',label:'Macros'},
  {id:'screen',label:"Pantalla"},
  {id:'device',label:"Dispositivo"}
];

let screenScale=$state(100),screenOffsetX=$state(0),screenOffsetY=$state(0);
const screenPlacement=$derived(`translate(${screenOffsetX}%, ${screenOffsetY}%) scale(${screenScale/100})`);
function screenSlotName(slot:number){return slot===0?t('Imagen'):t('GIF animado');}

let currentTime=$state(new Date());
const localTime=$derived([currentTime.getHours(),currentTime.getMinutes()].map(value=>String(value).padStart(2,'0')).join(':'));

let view=$state<'hub'|'workspace'|'mouse'|'headset'>('hub');
let headsets=$state<Headset[]>([]),selectedHeadset=$state<Headset|null>(null),headsetError=$state('');
let deviceDiscoveryError=$state('');
let mice=$state<MouseDevice[]>([]),mouseServiceError=$state(''),selectedMouse=$state<MouseDevice|null>(null);
let mouseColor=$state(readMouseColor());
$effect(()=>{try{localStorage.setItem(MOUSE_COLOR_KEY,mouseColor);}catch{}});
let virtualMode=$state(urlPreview),offlineMode=$state(false),mouseReadOnly=$state(false);
let devices=$state<ConnectedDevice[]>([]);
let section=$state<Section>('lighting'),settings=$state<Settings|null>(null),busy=$state(false),message=$state(''),error=$state('');
let lightTab=$state('effects'),mode=$state(15),speed=$state(2),brightness=$state(3),rainbow=$state(true),effectColor=$state('#00b8fc');
let colors=$state<number[]>([]),selected=$state<number[]>([0]),brush=$state('#00b8fc'),dirtyColors=$state(false);
let photoView=$state(true);
let stealthCaps=$state(true),paintOnClick=$state(true),isDragging=$state(false);
let matrix=$state<number[]>([]),fnLayer=$state(false),keySlot=$state(0),actionType=$state('key'),target=$state(41),modifiers=$state<number[]>([]),media=$state(0xcd),mouse=$state(240),assignMacro=$state(0),playback=$state(0);
let macroIndex=$state(0),repeat=$state(1),events=$state<MacroEvent[]>([]),macroEditable=$state(true),newKey=$state(4),recording=$state(false),recordTime=0;
let screenBytes=$state<number[]>([]),screenUrl=$state(''),screenName=$state(''),screenSlot=$state(0),frameDelay=$state(50),progress=$state(0),uploading=$state(false),canUndo=$state(false),lightChanged=$state(false);
const screenPreviewUrl=$derived(screenUrl||savedScreenUrl);
const screenPreviewPlacement=$derived(screenUrl?screenPlacement:savedScreenPlacement);


const capabilities=$derived(settings?.capabilities??NO_CAPABILITIES);
const activeSpec=$derived(getModelSpec(settings?.model_id));
let g513Variant=$state<G513Layout>('us-ansi'),g513LayoutConfirmed=$state(false),g513LayoutSaved=$state(false),g513SaveError=$state('');
const layout=$derived(activeSpec.model_id==='logitech-g513'?g513Layout(g513Variant):activeSpec.layout);
function chooseG513Layout(event:Event){
  g513Variant=(event.currentTarget as HTMLSelectElement).value as G513Layout;g513LayoutConfirmed=true;selected=[0];
  persistG513Layout();
}
function persistG513Layout(){
  g513SaveError='';
  g513LayoutSaved=!!settings&&saveG513Layout(settings.device_uid,g513Variant);
  if(!g513LayoutSaved)g513SaveError='La distribución se aplicó en esta sesión, pero no se pudo guardar. Inténtalo de nuevo.';
}
const isG513=$derived(activeSpec.model_id==='logitech-g513');
const hasPhoto=$derived(activeSpec.model_id==='x85-pro'||(isG513&&g513Variant==='us-ansi'));
const activePhoto=$derived(isG513?g513Carbon:x85Lavender);
const showPhoto=$derived(hasPhoto&&photoView);
// Frame the keyboard body, excluding the transparent margins of the source PNG.
// Apply the same coordinates to the photo, key hotspots and TFT preview.
const photoFrame=$derived(isG513?{x:25,y:245,width:1334,height:410}:{x:35,y:105,width:1705,height:745});
function photoBounds(rect:{x:number;y:number;width:number;height:number}){
  return {left:(rect.x-photoFrame.x)/photoFrame.width*100,top:(rect.y-photoFrame.y)/photoFrame.height*100,width:rect.width/photoFrame.width*100,height:rect.height/photoFrame.height*100};
}
const photoImageBounds=$derived(photoBounds(isG513?{x:0,y:0,width:1384,height:1038}:{x:0,y:0,width:1774,height:887}));
const photoScreenBounds=$derived(photoBounds({x:1586,y:593,width:82,height:75}));
// Photo coordinates are visual only; USB slots and HID codes stay in the device layout.
function keyBounds(key:typeof layout[number]){
  if(showPhoto){const positions=isG513?g513PhotoLayout:x85PhotoLayout;return photoBounds(positions[key.code as keyof typeof positions]);}
  if(isG513)return {left:key.x/11.52,top:key.y/3.58,width:key.width/11.52,height:key.height/3.58};
  return {left:(key.x+15)/8,top:(key.y+10)/3.3,width:key.width/8,height:key.height/3.3};
}
const hasScreen=$derived(settings?settings.has_screen:activeSpec.has_screen);
const hasKnob=$derived(settings?settings.has_knob:activeSpec.has_knob);
const fnSlot=$derived(settings?settings.fn_slot:activeSpec.fn_slot);
const tabs=$derived(allTabs.filter(t=>t.id!=='screen'||hasScreen));

const palettes=[
  {name:'G-Cyan',colors:['#00b8fc','#0066ff','#00f0ff']},
  {name:'Cyberpunk',colors:['#00f0ff','#7000ff','#ff007a']},
  {name:"Menta",colors:['#a3e5c9','#45b8c7','#315b72']},
  {name:"Atardecer",colors:['#ffbb66','#f0787e','#995bbd']},
  {name:"Océano",colors:['#80cfff','#5889e8','#9272d6']},
  {name:"Monocromo",colors:['#ffffff','#a2a9b3','#3d4654']}
];
const swatches=['#00b8fc','#00f0ff','#00ff66','#a3e5c9','#f3df72','#ff9900','#ff3366','#9c66ff','#ffffff','#000000'];
const effects=["Apagado","Estático","Respiración","Neón","Onda","Ondulación","Gotas","Serpiente","Al pulsar","Convergencia","Onda sinusoidal","Caleidoscopio","Onda lineal","Personalizado","Láser","Onda circular","Destellos","Lluvia","Meteorito","Apagado al pulsar"];
const mediaKeys=[{id:0xcd,label:"Reproducir / pausar"},{id:0xb5,label:"Pista siguiente"},{id:0xb6,label:"Pista anterior"},{id:0xe9,label:"Subir volumen"},{id:0xea,label:"Bajar volumen"},{id:0xe2,label:"Silenciar"},{id:0xb7,label:"Detener"},{id:0x183,label:"Abrir reproductor"}];
const keyOptions=$derived(
  [...layout.filter(k=>k.hid!==0).map(k=>({id:k.hid,label:k.label||"Espacio",code:k.code})),...Array.from({length:12},(_,i)=>({id:104+i,label:'F'+(13+i),code:'F'+(13+i)}))].sort((a,b)=>a.label.localeCompare(b.label))
);

const demoDevices:ConnectedDevice[]=[
  {id:'usb-lk67-1',model_id:'gamakay-lk67',name:'GamaKay LK67',vendor:'GamaKay / ROYUAN',usb_id:'0461:4002',device_id:149,fn_slot:71,max_slot:89,has_screen:false,has_knob:true,access_ok:true},
  {id:'usb-gk61x-1',model_id:'gk61x',name:'GK61X Wired',vendor:'Skyloong / Semitek',usb_id:'1ea7:0907',device_id:1,fn_slot:58,max_slot:60,has_screen:false,has_knob:false,access_ok:true},
  {id:'usb-g513-1',model_id:'logitech-g513',name:'G513',vendor:'Logitech',usb_id:'046d:c33c',device_id:0,fn_slot:255,max_slot:104,has_screen:false,has_knob:false,access_ok:true},
  {id:'usb-x85-2',model_id:'x85-pro',name:'X85 Pro',vendor:'Attack Shark',usb_id:'3151:4015',device_id:1724,fn_slot:65,max_slot:91,has_screen:true,has_knob:true,access_ok:true}
].map(dev=>({...dev,capabilities:capabilitiesForModel(dev.model_id)}));
let deviceSearch=$state('');
let deviceTabs:HTMLElement;
// Keep the selected device visible in the horizontally scrolling device tabs when resizing the desktop window.
$effect(()=>{
  const activeDevice=[view,settings?.device_uid,selectedMouse?.identity.path,selectedHeadset?.id];
  void activeDevice;
  void tick().then(()=>{
    const active=deviceTabs?.querySelector<HTMLElement>('.current, .console-current');
    if(!active)return;
    const tab=active.getBoundingClientRect(), rail=deviceTabs.getBoundingClientRect();
    if(tab.left<rail.left)deviceTabs.scrollLeft-=rail.left-tab.left;
    else if(tab.right>rail.right)deviceTabs.scrollLeft+=tab.right-rail.right;
  });
});
function matchesDevice(name:string,vendor:string,model:string,usb=''){
 const normalize=(value:string)=>value.normalize('NFD').replace(/[\u0300-\u036f]/g,'').toLowerCase();
 return normalize(`${name} ${vendor} ${model} ${usb}`).includes(normalize(deviceSearch.trim()));
}
const deviceSections=$derived([
 {id:'connected',title:'Conectados ahora',keyboards:devices.filter(dev=>matchesDevice(dev.name,dev.vendor,dev.model_id,dev.usb_id)),headsets:headsets.filter(h=>matchesDevice(h.name,'HyperX','cloud-flight-s')),mice:mice.filter(mouse=>matchesDevice(mouseModelName(mouse)+' '+mouse.name,'Logitech',mouse.model_id))},
 ...(developmentMode?[{id:'disconnected',title:'Disconnected devices',headsets:[] as Headset[],keyboards:demoDevices.filter(example=>!devices.some(dev=>dev.model_id===example.model_id)&&matchesDevice(example.name,example.vendor,example.model_id,example.usb_id)),mice:demoMice.filter(example=>!mice.some(mouse=>mouse.model_id===example.model_id)&&matchesDevice(mouseModelName(example),'Logitech',example.model_id))}]:[])
]);
let demoActiveId='usb-gk61x-1';
const demoScreenImages:Record<string,Record<number,SavedScreenImage>>={};
function makeDemoSettings(idOrModel:string):Settings{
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
let demoColors:number[]=Array.from({length:384},(_,i)=>i%3===0?0:i%3===1?184:252),demoMatrix=Array(512).fill(0);
function resetDemoMatrix(modelId:string){
  demoMatrix=Array(512).fill(0);
  for(const k of getModelSpec(modelId).layout)demoMatrix.splice(k.slot*4,4,...(k.code==='Fn'?[10,1,0,0]:[0,0,k.hid,0]));
}
resetDemoMatrix('gk61x');

async function call<T>(name:string,args:Record<string,unknown>={}):Promise<T>{
  if(offlineMode&&!['select_device','read_settings','read_colors','read_matrix','read_macro','list_screen_images','read_screen_image'].includes(name))throw new Error(t('Disconnected devices are read-only. Connect the device to configure it.'));
  if(needsUsbPermission)throw new Error(t("Habilita el acceso USB antes de configurar el teclado."));
  if(settings){const unsupported=commandSupportError(capabilities,name);if(unsupported)throw new Error(unsupported);}

  if(virtualMode){
    await new Promise(r=>setTimeout(r,80));
    let value:unknown;
    if(name==='list_devices')value=structuredClone(demoDevices);
    else if(name==='select_device'){
      demoActiveId=String(args.deviceId);
      const s=makeDemoSettings(demoActiveId);
      resetDemoMatrix(s.model_id);
      value=s;
    }
    else if(name==='read_settings')value=makeDemoSettings(demoActiveId);
    else if(name==='read_colors')value=demoColors.slice();
    else if(name==='apply_colors'){demoColors=args.colors as number[];value=demoColors;}
    else if(name==='read_matrix')value=demoMatrix.slice();
    else if(name==='set_key'){demoMatrix.splice(Number(args.slot)*4,4,...args.action as number[]);value=demoMatrix.slice();}
    else if(name==='apply_lighting')value=args.lighting;
    else if(name==='restore_lighting')value=makeDemoSettings(demoActiveId).lighting;
    else if(name==='select_profile')value={...makeDemoSettings(demoActiveId),profile:args.profile};
    else if(name==='read_macro')value={repeat:1,events:[],editable:true,raw:Array(256).fill(0)};
    else if(name==='save_macro')value={repeat:args.repeat,events:args.events,editable:true,raw:Array(256).fill(0)};
    else if(name==='list_screen_images')value=Object.values(demoScreenImages[demoActiveId]??{}).map(({slot,name,uploaded_at,thumbnail_png})=>({slot,name,uploaded_at,thumbnail_png}));
    else if(name==='read_screen_image')value=demoScreenImages[demoActiveId]?.[Number(args.slot)]??null;
    else if(name==='upload_screen'){
      const slot=Number(args.slot);
      (demoScreenImages[demoActiveId]??={})[slot]={slot,name:String(args.name),uploaded_at:Date.now()/1000,thumbnail_png:[],bytes:args.bytes as number[],frame_delay:Number(args.frameDelay),transform:args.transform as SavedScreenImage['transform']};
      value={message:t("Vista previa: sin cambios en hardware ni archivos"),archive_warning:null,slot};
    }
    else value=t("Vista previa: sin cambios en hardware ni archivos");
    return value as T;
  }
  if(!desktop)throw new Error(t("Abre la aplicación instalada para acceder al teclado."));
  if(isG513&&['apply_colors','apply_lighting'].includes(name))args={...args,isoLayout:g513Variant!=='us-ansi'};
  return invoke<T>(name,args);
}

let toastTimer:number|undefined;
async function run(work:()=>Promise<void>){if(busy)return;busy=true;message='';error='';try{await work();}catch(e){error=t(String(e));}finally{busy=false;}}
function info(text:string){
  message=t(text);
  window.clearTimeout(toastTimer);
  toastTimer=window.setTimeout(()=>{message='';},2400);
}
function hex(rgb:number[]){return '#'+rgb.map(v=>v.toString(16).padStart(2,'0')).join('');}
function rgb(color:string){return color.slice(1).match(/../g)!.map(v=>parseInt(v,16));}
function populate(l:Lighting){mode=l.mode;speed=l.speed;brightness=l.brightness;rainbow=(l.option&15)===8;effectColor=hex(l.rgb);}
function keyColor(slot:number){return colors.length===384?hex(colors.slice(slot*3,slot*3+3)):'#00b8fc';}

function displayLedForKey(key:{slot:number;x:number;y:number}){
  if(section==='lighting'&&lightTab==='effects'){
    if(mode===0||brightness===0)return '#151922';
    if(mode===13)return keyColor(key.slot);
    if(rainbow){
      const hue=Math.round((key.x*0.42+key.y*0.35)%360);
      return `hsl(${hue}, 92%, 58%)`;
    }
    return effectColor;
  }
  if(section==='lighting'&&lightTab==='perkey')return keyColor(key.slot);
  if(section==='keys'){
    if(keySlot===key.slot)return '#00f0ff';
    const a=matrix.slice(key.slot*4,key.slot*4+4);
    if(a.length===4&&a[0]===9)return '#a855f7';
    if(a.length===4&&a[0]===3)return '#10b981';
    if(a.length===4&&a.every(v=>v===0))return '#333b4d';
  }
  return '#00b8fc';
}

function labelFor(code:number){return keyOptions.find(k=>k.id===code)?.label??(t("Código ")+code);}
function actionLabel(slot:number){
  const a=matrix.slice(slot*4,slot*4+4);
  if(a.length!==4)return '';
  if(a.every(v=>v===0))return t("Sin función");
  if(a[0]===9)return 'Macro '+(a[2]+1);
  if(a[0]===3)return t(mediaKeys.find(k=>k.id===(a[2]|a[3]<<8))?.label??'Multimedia');
  if(a[0]===10)return t("Función Fn");
  if(a[0]===0)return a.slice(1).filter(v=>v!==0).map(labelFor).join(' + ');
  return t("Función del teclado");
}
function isRemapped(key:{slot:number;hid:number;code:string}){
  if(matrix.length!==512)return false;
  const a=matrix.slice(key.slot*4,key.slot*4+4);
  if(key.code==='Fn'&&!fnLayer)return false;
  return !(a[0]===0&&a[1]===0&&a[2]===key.hid&&a[3]===0);
}
function loadAction(){
  const key=layout.find(k=>k.slot===keySlot)??layout[0];
  if(!key)return;
  keySlot=key.slot;
  target=key.hid||41;
  modifiers=[];
  const a=matrix.slice(keySlot*4,keySlot*4+4);
  if(a.length!==4)return;
  if(a[0]===9){actionType='macro';assignMacro=a[2];playback=a[1];}
  else if(a[0]===3){actionType='media';media=a[2]|a[3]<<8;}
  else if(a[0]===1){actionType='mouse';mouse=a[2];}
  else if(a.every(v=>v===0))actionType='disabled';
  else if(a[0]===0){
    const c=a.slice(1).filter(v=>v!==0);
    target=c.find(v=>v<224)??key.hid;
    modifiers=c.filter(v=>v>=224);
    actionType=modifiers.length?'shortcut':'key';
  }else actionType='key';
}
async function loadSection(){
  if(!settings)return;
  if((!settings.has_screen&&section==='screen')||!canUseSection(capabilities,section))section='lighting';
  if(section==='lighting'&&!dirtyColors){colors=await call<number[]>('read_colors');dirtyColors=false;}
  if(section==='keys'){matrix=await call<number[]>('read_matrix',{profile:settings.profile,fnLayer});loadAction();}
  if(section==='macros'){const m=await call<MacroData>('read_macro',{index:macroIndex});events=m.events;repeat=m.repeat||1;macroEditable=m.editable;}
  if(section==='screen'){await refreshScreenImages();if(!screenBytes.length)await showSavedScreen(screenSlot);}
}

let scanInFlight:Promise<void>|null=null;
function scanDevices(silent=false):Promise<void>{
  if(scanInFlight)return scanInFlight;
  if(busy&&!silent)return Promise.resolve();
  scanInFlight=performScan().finally(()=>{scanInFlight=null;});
  return scanInFlight;
}
async function performScan(){
  try{
    if(desktop&&!urlPreview){
      const results=await Promise.allSettled([invoke<ConnectedDevice[]>('list_devices'),invoke<MouseDiscovery>('list_mice'),invoke<Headset[]>('list_headsets')]);
      if(results[2].status==='fulfilled'){headsets=results[2].value;headsetError='';}else{headsets=[];headsetError=String(results[2].reason);}
      if(results[0].status==='fulfilled'){devices=results[0].value;deviceDiscoveryError='';}
      else deviceDiscoveryError=String(results[0].reason);
      if(results[1].status==='fulfilled'){
        mice=results[1].value.devices;
        mouseServiceError=results[1].value.error??'';
      }else{mice=[];mouseServiceError=String(results[1].reason);}

    }else{
      devices=urlPreview?structuredClone(demoDevices):[];
      mice=urlPreview?structuredClone(demoMice):[];
      headsets=urlPreview?[structuredClone(demoHeadset)]:[];
      mouseServiceError='';deviceDiscoveryError='';
    }
  }catch(e){
    deviceDiscoveryError=String(e);
  }
}

let needsUsbPermission=$state(false),pendingDeviceId=$state('');

async function authorizeUsb(){
  if(busy)return;
  await run(async()=>{
    await invoke<string>('grant_usb_access');
    await scanDevices(true);
    const targetId=pendingDeviceId||settings?.device_uid;
    if(!targetId||!devices.some(device=>device.id===targetId)){
      throw new Error(t("El teclado seleccionado ya no está conectado. Vuelve a Mis dispositivos y selecciónalo de nuevo."));
    }
    const next=await invoke<Settings>('select_device',{deviceId:targetId});
    settings=next;
    virtualMode=false;
    needsUsbPermission=false;
    populate(next.lighting);
    await loadSection();
    info(t("Teclado conectado por USB."));
  });
}

async function openDevice(dev:ConnectedDevice,readOnly=false){
  if(busy)return;
  await run(async()=>{
    clearScreenDraft();
    clearSavedScreenPreview();
    screenImages=[];
    screenSlot=0;
    dirtyColors=false;
    canUndo=false;
    lightChanged=false;
    colors=[];
    matrix=[];
    events=[];
    selected=[0];
    keySlot=0;
    needsUsbPermission=false;
    offlineMode=readOnly;
    if(readOnly){
      virtualMode=true;demoActiveId=dev.id;resetDemoMatrix(dev.model_id);settings=makeDemoSettings(dev.model_id);
    }else if(desktop&&!urlPreview&&dev.access_ok){
      virtualMode=false;
      settings=await invoke<Settings>('select_device',{deviceId:dev.id});
    }else if(desktop&&!urlPreview&&!dev.access_ok){
      try{
        virtualMode=false;
        settings=await invoke<Settings>('select_device',{deviceId:dev.id});
      }catch(e){
        if(!dev.can_grant_usb_access)throw e;
        virtualMode=true;
        needsUsbPermission=true;
        pendingDeviceId=dev.id;
        demoActiveId=dev.model_id;
        resetDemoMatrix(dev.model_id);
        settings=makeDemoSettings(dev.model_id);
      }
    }else{
      virtualMode=true;
      demoActiveId=dev.id;
      resetDemoMatrix(dev.model_id);
      settings=await call<Settings>('select_device',{deviceId:dev.id});
    }
    const savedLayout=readG513Layout(settings.device_uid);g513Variant=savedLayout??'us-ansi';g513LayoutConfirmed=savedLayout!==null;g513LayoutSaved=savedLayout!==null;g513SaveError='';
    populate(settings.lighting);
    if(!needsUsbPermission)await loadSection();
    view='workspace';
  });
}

function openMouse(device:MouseDevice,readOnly=false){if(busy)return;mouseReadOnly=readOnly;selectedMouse=device;view='mouse';}

function backToHub(){
  if(busy||recording)return;
  needsUsbPermission=false;g513SaveError='';
  message='';
  error='';
  view='hub';
  scanDevices(true);
}

let checkingKeyboardConnection=false;
async function checkKeyboardConnection(){
  if(!desktop||urlPreview||view!=='workspace'||!settings||offlineMode||busy||checkingKeyboardConnection)return;
  const uid=needsUsbPermission?pendingDeviceId:settings.device_uid;
  checkingKeyboardConnection=true;
  try{
    const found=await invoke<ConnectedDevice[]>('list_devices');
    if(busy||view!=='workspace'||(needsUsbPermission?pendingDeviceId:settings?.device_uid)!==uid)return;
    devices=found;
    if(found.some(device=>device.id===uid))return;
    handleKeyboardDisconnect();
  }catch{
    if(!busy&&view==='workspace'&&(needsUsbPermission?pendingDeviceId:settings?.device_uid)===uid)handleKeyboardDisconnect();
  }finally{checkingKeyboardConnection=false;}
}
function handleKeyboardDisconnect(){
  if(recording)stopRecording();
  canUndo=false;lightChanged=false;dirtyColors=false;error='';message='';
  clearScreenDraft();clearSavedScreenPreview();screenImages=[];
  if(developmentMode){
    offlineMode=true;virtualMode=true;needsUsbPermission=false;
    demoActiveId=settings?.model_id??'x85-pro';resetDemoMatrix(demoActiveId);
  }else{backToHub();}
}

async function navigate(next:Section){if(busy||recording||!canUseSection(capabilities,next))return;section=next;await run(loadSection);}
function chooseKey(slot:number,shift=false){
  if(busy)return;
  if(section==='lighting'&&lightTab==='perkey'){
    selected=shift?(selected.includes(slot)?selected.filter(s=>s!==slot):[...selected,slot]):[slot];
    if(paintOnClick&&colors.length===384){
      colors.splice(slot*3,3,...rgb(brush));
      dirtyColors=true;
    }
  }else{
    keySlot=slot;
    loadAction();
  }
}
function startKeyDrag(slot:number){
  isDragging=true;
  // Include the starting key when a drag ends over a different key.
  if(!busy&&settings&&section==='lighting'&&lightTab==='perkey'&&paintOnClick&&colors.length===384){
    colors.splice(slot*3,3,...rgb(brush));
    dirtyColors=true;
  }
}
function handleKeyHover(slot:number){
  if(!isDragging||busy||!settings||section!=='lighting'||lightTab!=='perkey')return;
  if(!selected.includes(slot))selected=[...selected,slot];
  if(paintOnClick&&colors.length===384){
    colors.splice(slot*3,3,...rgb(brush));
    dirtyColors=true;
  }
}
function paint(value=brush){if(colors.length!==384)return;for(const slot of selected)colors.splice(slot*3,3,...rgb(value));dirtyColors=true;}
function group(kind:string){
  selected=layout.filter(k=>
    kind==='all'||
    (kind==='wasd'&&['KeyW','KeyA','KeyS','KeyD'].includes(k.code))||
    (kind==='arrows'&&['ArrowUp','ArrowDown','ArrowLeft','ArrowRight'].includes(k.code))||
    (kind==='numbers'&&/^Digit\d$/.test(k.code))||
    (kind==='function'&&/^F\d+$/.test(k.code))
  ).map(k=>k.slot);
}
function palette(index:number){
  const p=palettes[index].colors;
  for(const [i,key]of layout.entries())colors.splice(key.slot*3,3,...rgb(p[Math.floor(i*p.length/layout.length)]));
  dirtyColors=true;
}
async function saveColors(){
  await run(async()=>{
    canUndo=capabilities.lighting_readback;
    colors=await call<number[]>('apply_colors',{colors:$state.snapshot(colors)});
    dirtyColors=false;
    settings=virtualMode?{...makeDemoSettings(demoActiveId),lighting:{...makeDemoSettings(demoActiveId).lighting,mode:13}}:await call<Settings>('read_settings');
    populate(settings.lighting);
    info(capabilities.lighting_readback?t("Colores guardados y confirmados."):t("Colores enviados sin lectura de confirmación del hardware."));
  });
}
async function saveGlobal(){
  await run(async()=>{
    if(!settings)return;
    lightChanged=true;
    const option=mode===13?0:(settings.lighting.option&0xf0)|(rainbow?8:7);
    const light=await call<Lighting>('apply_lighting',{lighting:{mode,speed,brightness,option,rgb:mode===13?[0,200,200]:rgb(effectColor)}});
    settings={...settings,lighting:light};
    populate(light);
    info(capabilities.lighting_readback?t("Efecto aplicado y confirmado."):t('Lighting sent without hardware readback.'));
  });
}
async function restoreGlobal(){
  await run(async()=>{
    const light=await call<Lighting>('restore_lighting');
    if(settings)settings={...settings,lighting:light};
    populate(light);
    lightChanged=false;
    info(t("Iluminación restaurada."));
  });
}
async function changeProfile(profile:number){
  await run(async()=>{
    canUndo=capabilities.lighting_readback;
    settings=await call<Settings>('select_profile',{profile});
    populate(settings.lighting);
    await loadSection();
    info(capabilities.lighting_readback?t("Perfil ")+(profile+1)+t(" activo."):t("Selección de perfil ")+(profile+1)+t(" enviada sin lectura de confirmación."));
  });
}
async function saveKey(){
  await run(async()=>{
    if(!settings)return;
    let action:number[];
    if(actionType==='macro')action=[9,playback,assignMacro,0];
    else if(actionType==='media')action=[3,0,media&255,media>>8];
    else if(actionType==='mouse')action=[1,0,mouse,0];
    else if(actionType==='disabled')action=[0,0,0,0];
    else if(actionType==='shortcut'){
      if(modifiers.length>2)throw new Error(t("Máximo 2 modificadores."));
      action=[0,...modifiers,target];
      while(action.length<4)action.push(0);
    }else action=[0,0,target,0];
    canUndo=capabilities.lighting_readback;
    matrix=await call<number[]>('set_key',{profile:settings.profile,fnLayer,slot:keySlot,action});
    loadAction();
    info(t("Tecla guardada."));
  });
}
function addKeystroke(){events=[...events,{code:newKey,down:true,delay:50},{code:newKey,down:false,delay:50}];}
function recordKey(e:KeyboardEvent,down:boolean){
  if(!recording)return;
  e.preventDefault();
  e.stopPropagation();
  if(e.repeat)return;
  const key=keyOptions.find(k=>k.code===e.code);
  if(!key)return;
  const now=performance.now();
  if(events.length)events[events.length-1].delay=Math.min(65535,Math.round(now-recordTime));
  events=[...events,{code:key.id,down,delay:50}];
  recordTime=now;
}
function stopRecording(){
  const held=new Set<number>();
  for(const e of events){if(e.down)held.add(e.code);else held.delete(e.code);}
  events=[...events,...[...held].map(code=>({code,down:false,delay:50}))];
  recording=false;
}
const macroBytes=$derived(6+events.reduce((n,e)=>n+(e.delay>0&&e.delay<=127?2:4),0));
async function saveMacro(){
  await run(async()=>{
    canUndo=capabilities.lighting_readback;
    const data=await call<MacroData>('save_macro',{index:macroIndex,repeat,events:$state.snapshot(events)});
    events=data.events;
    macroEditable=data.editable;
    info('Macro '+(macroIndex+1)+t(" guardada."));
  });
}
async function undo(){
  await run(async()=>{
    const text=await call<string>('undo_last');
    canUndo=false;
    settings=await call<Settings>('read_settings');
    populate(settings.lighting);
    await loadSection();
    info(text);
  });
}
async function exportCopy(){await run(async()=>info(t("Copia guardada: ")+await call<string>('export_snapshot')));}
function resetScreenPlacement(){screenScale=100;screenOffsetX=0;screenOffsetY=0;}
function clearScreenDraft(){
  if(screenUrl)URL.revokeObjectURL(screenUrl);
  screenUrl='';screenName='';screenBytes=[];
  resetScreenPlacement();
}
function clearSavedScreenPreview(){
  if(savedScreenUrl)URL.revokeObjectURL(savedScreenUrl);
  savedScreenUrl='';savedScreenName='';savedScreenPlacement='';
}
function imageSource(bytes:number[]){
  const type=bytes[0]===71?'image/gif':bytes[0]===255?'image/jpeg':'image/png';
  return URL.createObjectURL(new Blob([new Uint8Array(bytes).buffer],{type}));
}
function thumbnailSource(bytes:number[]){
  // Small 128px thumbnails only; source files remain in the native archive.
  let binary='';for(const byte of bytes)binary+=String.fromCharCode(byte);
  return 'data:image/png;base64,'+btoa(binary);
}
async function refreshScreenImages(){screenImages=await call<ScreenImageSummary[]>('list_screen_images');}
async function showSavedScreen(slot:number){
  clearSavedScreenPreview();
  const saved=await call<SavedScreenImage|null>('read_screen_image',{slot});
  if(!saved)return;
  savedScreenUrl=imageSource(saved.bytes);
  savedScreenName=saved.name;
  savedScreenPlacement=`translate(${saved.transform.offset_x}%, ${saved.transform.offset_y}%) scale(${saved.transform.scale})`;
}
async function selectScreenSlot(slot:number){
  await run(async()=>{clearScreenDraft();screenSlot=slot;await showSavedScreen(slot);});
}
function closeScreenPreview(){clearScreenDraft();clearSavedScreenPreview();}

async function chooseFile(e:Event){
  const input=e.currentTarget as HTMLInputElement;
  const f=input.files?.[0];
  if(!f)return;
  await run(async()=>{
    if(f.size>5*1024*1024)throw new Error(t("El archivo supera 5 MB."));
    const bytes=Array.from(new Uint8Array(await f.arrayBuffer()));
    const url=URL.createObjectURL(f);
    try{
      await new Promise<void>((resolve,reject)=>{
        const image=new Image();
        image.onload=()=>image.naturalWidth>2048||image.naturalHeight>2048
          ?reject(new Error(t("La imagen supera 2048 × 2048 píxeles."))):resolve();
        image.onerror=()=>reject(new Error(t("No se pudo abrir la imagen. Selecciona un PNG, JPG o GIF válido.")));
        image.src=url;
      });
    }catch(e){URL.revokeObjectURL(url);throw e;}
    if(screenUrl)URL.revokeObjectURL(screenUrl);
    screenUrl=url;
    screenName=f.name;
    screenBytes=bytes;
    screenSlot=bytes[0]===71?1:0;
    resetScreenPlacement();
  });
  input.value='';
}
async function upload(){
  await run(async()=>{
    uploading=true;
    progress=0;
    try{
      const result=await call<ScreenUploadResult>('upload_screen',{bytes:$state.snapshot(screenBytes),name:screenName,slot:screenSlot,frameDelay,transform:{scale:screenScale/100,offset_x:screenOffsetX,offset_y:screenOffsetY}});
      // Clear the draft only after a successful transfer; keep it on failure.
      clearScreenDraft();
      clearSavedScreenPreview();
      screenSlot=result.slot;
      info(result.message);
      if(result.archive_warning){
        clearSavedScreenPreview();
        error=t('La imagen se envió, pero no se pudo guardar la copia local: ')+result.archive_warning;
      }else{
        try{await refreshScreenImages();await showSavedScreen(screenSlot);}
        catch(e){error=t('La imagen se envió, pero no se pudo actualizar la galería local: ')+String(e);}
      }
    }
    finally{uploading=false;progress=0;}
  });
}
async function clock(){
  await run(async()=>{
    const d=new Date();
    info(await call<string>('sync_screen_clock',{date:[d.getFullYear(),d.getMonth()+1,d.getDate(),d.getHours(),d.getMinutes(),d.getSeconds()]}));
  });
}
onMount(()=>{
  const updateClock=()=>{currentTime=new Date();};
  updateClock();
  const clockTimer=window.setInterval(updateClock,1000);
  window.addEventListener('focus',updateClock);
  document.addEventListener('visibilitychange',updateClock);
  scanDevices(true);
  const poll=window.setInterval(()=>{if(view==='hub'&&!busy)void scanDevices(true);else if(view==='workspace')void checkKeyboardConnection();},2500);
  const stopDrag=()=>{isDragging=false;};
  window.addEventListener('pointerup',stopDrag);
  let off:(()=>void)|undefined;
  if(desktop)listen<number>('screen-progress',e=>progress=e.payload).then(f=>off=f);
  return()=>{
    window.clearInterval(poll);
    window.clearInterval(clockTimer);
    window.removeEventListener('focus',updateClock);
    document.removeEventListener('visibilitychange',updateClock);
    window.removeEventListener('pointerup',stopDrag);
    off?.();
    if(screenUrl)URL.revokeObjectURL(screenUrl);
    clearSavedScreenPreview();
  };
});
</script>

<svelte:head><title>ZeroKey · {view==='hub'?t("Dispositivos"):view==='headset'?(selectedHeadset?.name??'HyperX'):view==='mouse'?(selectedMouse?.name??'Superlight'):(settings?.model_name??t("Configurador"))}</title></svelte:head>

<DiagnosticHost {locale}/>
<AlertHost {locale}/>
<ErrorAlert message={error} title="ZeroKey" action={canUndo&&capabilities.lighting_readback?undo:view==='hub'?async()=>{error='';await scanDevices();}:undefined} actionLabel={canUndo&&capabilities.lighting_readback?'Deshacer':'Reintentar'} actionDisabled={busy}/>
<ErrorAlert message={deviceDiscoveryError} title="Detección de teclados" action={async()=>{deviceDiscoveryError='';await scanDevices();}}/>
<ErrorAlert message={headsetError} title="Audífono" action={async()=>{headsetError='';await scanDevices();}}/>
<ErrorAlert message={mouseServiceError} title="Detección de ratones" details={mouseServiceError.toLowerCase().includes('ratbag')?'Fedora: sudo dnf install libratbag-ratbagd\nDebian / Ubuntu: sudo apt install ratbagd':''} action={async()=>{mouseServiceError='';await scanDevices();}}/>
<ErrorAlert message={needsUsbPermission?'Linux bloquea el acceso directo por USB hasta autorizar el dispositivo.':''} title="Acceso USB" severity="warning" action={authorizeUsb} actionLabel="Habilitar acceso USB" actionDisabled={busy}/>
<ErrorAlert message={g513SaveError} title="Distribución física" severity="warning" action={persistG513Layout}/>
<ToastNotice {message}/>
<header class="console-bar">
  <button class="console-logo" onclick={backToHub} disabled={busy||recording} aria-label={t('Mis dispositivos')} title={'ZeroKey v'+appVersion}><img src={appIcon} alt="" width="26" height="26"/><small class="console-version">v{appVersion}</small></button>
  <nav bind:this={deviceTabs} class="console-tabs" aria-label={t('Dispositivos')}>
    <button class:current={view==='hub'} aria-current={view==='hub'?'page':undefined} onclick={backToHub} disabled={busy||recording}><ConsoleIcon name="hub" size={15}/> HUB <small>{devices.length+mice.length+headsets.length}</small></button>
    {#each devices as dev}
      <button class:current={view==='workspace'&&settings?.device_uid===dev.id} disabled={busy||recording} onclick={()=>openDevice(dev)}><i class="online-dot"></i>{dev.name}<small>{dev.usb_id}</small></button>
    {/each}
    {#each mice as mouseDevice}
      <button class:current={view==='mouse'&&selectedMouse?.identity.path===mouseDevice.identity.path} disabled={busy||recording} onclick={()=>openMouse(mouseDevice)}><i class="online-dot"></i>{mouseDevice.model_id==='logitech-superlight'?'PRO X Superlight':mouseModelName(mouseDevice)}</button>
    {/each}
    {#each headsets as headset}
      <button class:current={view==='headset'&&selectedHeadset?.id===headset.id} disabled={busy||recording} onclick={()=>{selectedHeadset=headset;view='headset';}}><i class="online-dot experimental-dot"></i>{headset.name}</button>
    {/each}
    {#if view==='workspace'&&settings&&!devices.some(d=>d.id===settings?.device_uid)}<span class="console-current"><i class="online-dot offline-dot"></i>{settings.model_name}<small>{t('Disconnected')}</small></span>{/if}
    {#if view==='mouse'&&selectedMouse&&!mice.length}<span class="console-current">{mouseModelName(selectedMouse)} <small>{t('Disconnected')}</small></span>{/if}
  </nav>
  <div class="console-tools"><HeaderTools bind:locale onerror={message=>{error=message;}}/></div>
</header>

{#if view === 'hub'}
  <div class="hub-shell">
    <div class="hub-stage-head">
      <h1>{t('Mis dispositivos')}</h1>
      <span class="console-caption">{devices.length+mice.length+headsets.length} {t('conectados')}</span>
      <label class="hub-search"><ConsoleIcon name="search" size={16}/><input type="search" bind:value={deviceSearch} aria-label={t('Search devices')} placeholder={t('Search devices')} autocomplete="off"/></label>
    </div>

    <div class="hub-content">


      {#each deviceSections as deviceSection}
      {@const offline=deviceSection.id==='disconnected'}
      <section class="hub-device-section" data-device-section={deviceSection.id} aria-labelledby={'devices-'+deviceSection.id}>
        {#if offline}<h2 id={'devices-'+deviceSection.id}>{t(deviceSection.title)}<span>{deviceSection.keyboards.length+deviceSection.mice.length+deviceSection.headsets.length}</span></h2>
        {:else}<h1 id={'devices-'+deviceSection.id}>{t(deviceSection.title)}<span>{deviceSection.keyboards.length+deviceSection.mice.length+deviceSection.headsets.length}</span></h1>{/if}
      {#if deviceSection.keyboards.length > 0||deviceSection.mice.length > 0||deviceSection.headsets.length > 0}
        <div class="hub-grid">
          {#each deviceSection.keyboards as dev}
            {@const spec = getModelSpec(dev.model_id)}
            {@const miniWidth = dev.model_id==='logitech-g513'?1152:800}
            {@const miniHeight = dev.model_id==='logitech-g513'?358:330}
            <button class="hub-card" class:offline-card={offline} data-model={dev.model_id} data-connected={!offline} onclick={()=>openDevice(dev,offline)} disabled={busy}>
              <div class="hub-card-top"><span><i class="online-dot" class:offline-dot={offline}></i>{offline?t('Disconnected'):'USB'}</span><span>{dev.usb_id}</span></div>
              {#if keyboardCovers[dev.model_id]}
                <div class="mini-board-wrap keyboard-cover">{#if dev.model_id==='logitech-g513'}<LogitechKeyboardImage/>{:else}<img src={keyboardCovers[dev.model_id]} alt={dev.name}/>{/if}</div>
              {:else}
              <div class="mini-board-wrap">
                <div class="mini-board">
                  {#each spec.layout as k}
                    <span
                      class="mini-key"
                      style:left={(k.x+15)/miniWidth*100+'%'}
                      style:top={(k.y+10)/miniHeight*100+'%'}
                      style:width={k.width/miniWidth*100+'%'}
                      style:height={k.height/miniHeight*100+'%'}
                      style:--mini-hue={Math.round((k.x*0.42+k.y*0.35)%360)}
                    ></span>
                  {/each}
                  {#if spec.has_knob}
                    <span class="mini-knob" class:knob-65={!spec.has_screen}></span>
                  {/if}
                  {#if spec.has_screen}
                    <span class="mini-tft"></span>
                  {/if}
                </div>
              </div>
              {/if}

              <div class="hub-card-label">
                <span class="hub-name">
                  <i class="online-dot" class:offline-dot={offline}></i>
                  {dev.name}
                </span>
                <small>{offline?t('Disconnected'):spec.layout.length+' '+t("teclas")}</small>
              </div>
              <div class="capability-chips"><span>RGB</span>{#if dev.capabilities.key_remapping}<span>{t('Teclas')}</span>{/if}{#if dev.capabilities.macros}<span>{t('Macros')}</span>{/if}{#if dev.has_screen}<span>TFT 128²</span>{/if}{#if !dev.capabilities.lighting_readback}<span class="dim">{t('Sin lectura')}</span>{/if}</div>
            </button>
          {/each}
          {#each deviceSection.headsets as headset}
            <button class="hub-card headset-hub-card" data-model="hyperx-cloud-flight-s" disabled={busy} onclick={()=>{selectedHeadset=headset;view='headset';}}>
              <div class="hub-card-top"><span><i class="online-dot experimental-dot"></i>USB · EXP</span><span>0951:16ea</span></div>
              <div class="mini-board-wrap"><HeadsetImage compact/></div>
              <div class="hub-card-label"><span class="hub-name"><i class="online-dot"></i>{headset.name}</span><small>{t('Audífono')}</small></div><div class="capability-chips"><span>{t('Batería')}</span><span>{t('Volumen')}</span><span>DSP</span></div>
            </button>
          {/each}
          {#each deviceSection.mice as mouseDevice}
            <button class="hub-card mouse-hub-card" class:offline-card={offline} data-model={mouseDevice.model_id} data-connected={!offline} disabled={busy} onclick={()=>openMouse(mouseDevice,offline)}>
              <div class="hub-card-top"><span><i class="online-dot" class:offline-dot={offline}></i>{offline?t('Disconnected'):mouseDevice.identity.service_owner.startsWith('hidpp-native-')?'USB · HID++':'RATBAGD · HID++'}</span><span>LOGITECH</span></div>
              <div class="mini-board-wrap"><MouseImage compact color={mouseColor} model={mouseDevice.model_id}/></div>
              <div class="hub-card-label"><span class="hub-name"><i class="online-dot" class:offline-dot={offline}></i>{mouseModelName(mouseDevice)}</span><small>{offline?t('Disconnected'):t('Mouse')}</small></div><div class="capability-chips"><span>DPI</span><span>{t('Botones')}</span><span>{t('Batería')}</span></div>
            </button>
          {/each}
        </div>
      {:else}
        <div class="hub-empty">
          <p>{deviceSearch.trim()?t('No matching devices'):offline?t('No disconnected devices'):t('No devices connected')}</p>
        </div>
      {/if}
      </section>
      {/each}
    </div>
  </div>
{:else if view==='headset'&&selectedHeadset}
  {#key selectedHeadset.id}<HeadsetWorkspace device={selectedHeadset} bind:locale onback={backToHub} preview={urlPreview||!desktop}/>{/key}
{:else if view==='mouse'&&selectedMouse}
  {#key selectedMouse.identity.path}<MouseWorkspace device={selectedMouse} bind:locale bind:color={mouseColor} onback={backToHub} preview={mouseReadOnly||urlPreview||!desktop} readOnly={mouseReadOnly}/>{/key}
{:else}
<div class="shell">
  <aside>

    <button class="device-switch-btn" onclick={backToHub} disabled={busy||recording} aria-label={t("Cambiar de teclado")} title={t("Cambiar de teclado")}>
      <span class="back-arrow"><ConsoleIcon name="arrow-left"/></span>
      <i class="online-dot" class:offline-dot={virtualMode||offlineMode}></i>
      <strong>{settings?.model_name??t("Dispositivos")}</strong>
    </button>

    <nav aria-label={t("Personalización")}>
      {#each tabs as tab}
        <button aria-label={t(tab.label)} aria-current={section===tab.id?'page':undefined} class:active={section===tab.id} disabled={busy||recording||!canUseSection(capabilities,tab.id)} title={!canUseSection(capabilities,tab.id)?t("Esta función todavía no está implementada para este teclado"):undefined} onclick={()=>navigate(tab.id)}>
          <span class="nav-icon" aria-hidden="true"><ConsoleIcon name={tab.id==='keys'?'keyboard':tab.id==='lighting'?'lighting':tab.id==='macros'?'macros':tab.id==='screen'?'screen':'device'}/></span>
          <span class="rail-label">{t(tab.label??'')}</span>
          {#if section===tab.id}<b></b>{/if}
        </button>
      {/each}
    </nav>


  </aside>

  <main>
    <header>
      <div class="header-left">
        <h1>{t(tabs.find(t=>t.id===section)?.label??'')}</h1>

        {#if section==='lighting'}
          <div class="segmented">
            <button class:chosen={lightTab==='effects'} onclick={()=>lightTab='effects'}>{t("Efectos")}</button>
            <button class:chosen={lightTab==='perkey'} onclick={()=>lightTab='perkey'}>{t("Por tecla")}</button>
          </div>
        {:else if section==='keys'}
          <div class="segmented">
            <button class:chosen={!fnLayer} disabled={busy} onclick={()=>{fnLayer=false;run(loadSection);}}>{t("Principal")}</button>
            <button class:chosen={fnLayer} disabled={busy} onclick={()=>{fnLayer=true;run(loadSection);}}>{t("Capa Fn")}</button>
          </div>
        {/if}
      </div>

      <div class="header-actions">
        {#if !isG513}<div class="profiles" aria-label={t("Perfil del teclado")}>
          <span>{t("PERFIL")}</span>
          {#each [0,1,2] as p}
            <button
              class:chosen={settings?.profile===p}
              disabled={!settings||busy||recording||offlineMode}
              onclick={()=>changeProfile(p)}
              aria-label={t("Activar perfil ")+(p+1)}
              aria-pressed={settings?.profile===p}
            >
              {String(p+1).padStart(2,'0')}
            </button>
          {/each}
        </div>{/if}


      </div>
    </header>



    <fieldset class="device-settings" class:console-editor={section==='lighting'||section==='keys'} class:console-macros={section==='macros'} class:console-screen={section==='screen'} disabled={offlineMode} aria-label={t('Device settings')}>

    {#if section==='lighting'||section==='keys'}
      <section
        class="keyboard-card"
        class:stealth-board={stealthCaps}
        class:assignments={section==='keys'}
        class:effect-wave={section==='lighting'&&lightTab==='effects'&&[3,4,5,10,11,12,15].includes(mode)}
        class:effect-breathe={section==='lighting'&&lightTab==='effects'&&[2,6,16,17,18].includes(mode)}
        style:--board-brightness={section==='lighting'&&lightTab==='effects'?0.25+(brightness/4)*0.75:1}
        aria-label={t("Distribución real de ")+(settings?.model_name??'X85 Pro')}
      >
        {#if isG513}
        <div class="keyboard-layout-choice">
          <label for="g513-physical-layout">{t('Distribución física')}<select id="g513-physical-layout" aria-label={t('Distribución física')} value={g513LayoutConfirmed?g513Variant:''} onchange={chooseG513Layout} disabled={busy}><option value="" disabled>{t('Selecciona la distribución')}</option>{#each G513_LAYOUTS as option}<option value={option.id}>{option.label}</option>{/each}</select></label>
          <small>{t(g513LayoutSaved?'Distribución elegida y guardada para este teclado.':g513LayoutConfirmed?'Distribución aplicada solo en esta sesión.':'Distribución sin confirmar. Elige la que coincide con las teclas de tu teclado.')}</small>
        </div>
        {/if}
        <div class="stage-bar">
          {#if section==='lighting'&&lightTab==='perkey'}
            <div class="group-buttons">
              <button disabled={busy||!settings} onclick={()=>group('all')}>{t("Todas (")}{layout.length})</button>
              <button disabled={busy||!settings} onclick={()=>group('wasd')}>WASD</button>
              {#if layout.some(k=>k.code.startsWith('Arrow'))}
                <button disabled={busy||!settings} onclick={()=>group('arrows')}>{t("Flechas")}</button>
              {/if}
              {#if layout.some(k=>/^F\d+$/.test(k.code))}
                <button disabled={busy||!settings} onclick={()=>group('function')}>{t("Fila F")}</button>
              {/if}
              <button disabled={busy||!settings} onclick={()=>group('numbers')}>1–0</button>
              <button disabled={busy} onclick={()=>selected=[]}>{t("Ninguna")}</button>
            </div>
          {:else if section==='lighting'}
            <span class="stage-hint">{t("Efecto:")} <strong>{t(effects[mode]??'')??t("Personalizado")}</strong></span>
          {:else}
            <span class="stage-hint">{t("Haz clic en cualquier tecla para asignarle una función")}</span>
          {/if}

          <div class="stage-right">
            {#if section==='lighting'&&lightTab==='perkey'}
              <button
                class="chip-toggle"
                class:active={paintOnClick}
                disabled={busy||!settings}
                onclick={()=>paintOnClick=!paintOnClick}
                title={t("Pinta automáticamente al hacer clic o arrastrar")}
              >
                <i class="swatch-dot" style:background={brush}></i>
                {t("Pintar al tocar")}
              </button>
            {/if}
            {#if hasPhoto}
              <div class="keyboard-view-switch" role="group" aria-label={t("Vista del teclado")}>
                <button class:active={photoView} aria-pressed={photoView} onclick={()=>photoView=true}>{t("Foto")}</button>
                <button class:active={!photoView} aria-pressed={!photoView} onclick={()=>photoView=false}>{t("Esquema")}</button>
              </div>
            {/if}
            {#if !showPhoto}
            <button
              class="chip-toggle"
              class:active={stealthCaps}
              onclick={()=>stealthCaps=!stealthCaps}
            >
              {stealthCaps?'Keycaps: Stealth':t("Keycaps: Original")}
            </button>
            {/if}
          </div>
        </div>

        <div class="board-viewport" class:photo-viewport={showPhoto}>
          <div class="board" class:photo-board={showPhoto} class:g513-board={isG513} style:aspect-ratio={showPhoto?`${photoFrame.width} / ${photoFrame.height}`:isG513?'1152 / 358':null}>
            {#if showPhoto}<img class="keyboard-photo" src={activePhoto} alt="" draggable="false"
              style:left={photoImageBounds.left+'%'} style:top={photoImageBounds.top+'%'}
              style:width={photoImageBounds.width+'%'} style:height={photoImageBounds.height+'%'}/>{/if}
            {#each layout as key}
              {@const isSelected = section==='lighting'&&lightTab==='perkey'?selected.includes(key.slot):section==='keys'&&keySlot===key.slot}
              {@const led = displayLedForKey(key)}
              {@const bounds = keyBounds(key)}
              <button
                class="physical-key"
                class:iso-enter={isG513&&g513Variant!=='us-ansi'&&key.code==='Enter'}
                data-code={key.code}
                data-slot={key.slot}
                class:selected={isSelected}
                class:remapped={section==='keys'&&isRemapped(key)}
                class:accent={['Escape','Enter','Space','ArrowLeft','ArrowRight','ArrowUp','ArrowDown'].includes(key.code)}
                class:dark={['F5','F6','F7','F8','Tab','CapsLock','ShiftLeft','ShiftRight','ControlLeft','ControlRight','MetaLeft','AltLeft','AltRight','Fn','Delete'].includes(key.code)}
                style:left={bounds.left+'%'}
                style:top={bounds.top+'%'}
                style:width={bounds.width+'%'}
                style:height={bounds.height+'%'}
                style:--led={led}
                disabled={!settings||busy||(section==='lighting'&&lightTab==='effects')}
                onpointerdown={()=>startKeyDrag(key.slot)}
                onpointerenter={()=>handleKeyHover(key.slot)}
                onclick={e=>chooseKey(key.slot,e.shiftKey)}
                aria-label={t("Tecla ")+(key.label||t("Espacio"))}
                aria-pressed={isSelected}
                title={(key.label||t("Espacio"))+(section==='keys'?' → '+actionLabel(key.slot):'')}
              >
                <span class="key-top">
                  <span class="key-legend">{key.label}</span>
                  {#if section==='keys'&&matrix.length===512&&(!showPhoto||isRemapped(key))}
                    <small>{actionLabel(key.slot)!==key.label?actionLabel(key.slot):''}</small>
                  {/if}
                </span>
                <i></i>
              </button>
            {/each}

            {#if hasKnob&&!showPhoto}
              <div class="knob" class:knob-65={!hasScreen} title={t("Perilla de volumen")}><i></i></div>
            {/if}

            {#if hasScreen}
              <button
                class="mini-screen"
                style:left={showPhoto?photoScreenBounds.left+'%':null}
                style:top={showPhoto?photoScreenBounds.top+'%':null}
                style:width={showPhoto?photoScreenBounds.width+'%':null}
                style:height={showPhoto?photoScreenBounds.height+'%':null}
                class:has-image={!!screenPreviewUrl}
                title={t("Configurar pantalla TFT")}
                aria-label={t("Abrir configuración de pantalla")}
                onclick={()=>navigate('screen')}
                disabled={busy}
              >
                {#if screenPreviewUrl}
                  <img class="screen-art" src={screenPreviewUrl} style:transform={screenPreviewPlacement} alt={t("Vista previa de pantalla")}/>
                {:else}
                  <span>{settings?.model_name??'X85'}</span>
                  <strong><time datetime={currentTime.toISOString()} title={t("Hora local del PC")}>{localTime}</time></strong>
                  <small>P0{(settings?.profile??0)+1}</small>
                {/if}
              </button>
            {/if}
          </div>
        </div>
      </section>
    {/if}

    {#if section==='lighting'}
      {#if lightTab==='perkey'}
        <div class="dock-bar panel">
          <div class="dock-section">
            <span class="dock-label">COLOR</span>
            <div class="color-picker">
              <input type="color" aria-label={t("Color para las teclas seleccionadas")} bind:value={brush} disabled={busy||!settings} onchange={()=>paint(brush)}/>
              <code>{brush.toUpperCase()}</code>
            </div>
            <div class="swatches">
              {#each swatches as c}
                <button
                  class:active-swatch={brush.toLowerCase()===c}
                  style:background={c}
                  style:--swatch-glow={c}
                  title={c}
                  aria-label={t("Pintar selección ")+c}
                  disabled={!settings||busy}
                  onclick={()=>{brush=c;if(selected.length)paint(c);}}
                ></button>
              {/each}
            </div>
            <button class="button secondary compact" disabled={!settings||busy||!selected.length} onclick={()=>paint()}>
              {t("Pintar (")}{selected.length})
            </button>
          </div>

          <div class="dock-divider"></div>

          <div class="dock-section palettes-wrap">
            <span class="dock-label">{t("PALETAS")}</span>
            <div class="palette-grid">
              {#each palettes as p,i}
                <button class="palette" disabled={!settings||busy} onclick={()=>palette(i)} title={t("Aplicar paleta ")+t(p.name??'')}>
                  <span class="palette-colors">
                    {#each p.colors as c}<i style:background={c}></i>{/each}
                  </span>
                  <span>{t(p.name??'')}</span>
                </button>
              {/each}
            </div>
          </div>

          <div class="dock-actions">
            <button class="button secondary" disabled={!settings||busy||!capabilities.lighting_readback} onclick={undo}>{t("Deshacer")}</button>
            <button class="button primary" disabled={!settings||busy||!dirtyColors} onclick={saveColors}>
              {busy?t("Guardando…"):t("Guardar en el teclado")}
            </button>
          </div>
        </div>
      {:else}
        <section class="panel compact-panel">
          {#if isG513}<p class="muted">{t('Experimental G513: static RGB and per-key lighting. Values are local to this session; hardware readback and recovery are unavailable.')}</p>{/if}
          <div class="effects-grid">
            <div>
              <label for="effect">{t("Efecto")}</label>
              <select id="effect" bind:value={mode} disabled={!settings||busy} onchange={saveGlobal}>
                {#each effects as e,i}{#if !isG513||[0,1].includes(i)}<option value={i}>{t(e)}</option>{/if}{/each}
              </select>
              <div class="quick-effects">
                {#each (isG513?[0,1]:[1,2,4,8,13,15]) as preset}
                  <button
                    type="button"
                    class="effect-chip"
                    class:chosen={mode===preset}
                    disabled={!settings||busy}
                    onclick={()=>{mode=preset;saveGlobal();}}
                  >
                    {t(effects[preset]??'')}
                  </button>
                {/each}
              </div>
            </div>

            <div>
              <label for="rainbow">{t("Color del efecto")}</label>
              <div class="effect-color-row">
                <label class="mod-chip" class:checked={rainbow} for="rainbow">
                  <input id="rainbow" type="checkbox" bind:checked={rainbow} disabled={!settings||busy||isG513} onchange={saveGlobal}/>
                  {t("Multicolor")}
                </label>
                <input type="color" aria-label={t("Color del efecto")} bind:value={effectColor} disabled={!settings||busy||rainbow} onchange={saveGlobal}/>
                <div class="swatches compact">
                  {#each swatches.slice(0,6) as c}
                    <button
                      type="button"
                      style:background={c}
                      title={c}
                      disabled={!settings||busy||rainbow}
                      onclick={()=>{effectColor=c;saveGlobal();}}
                    ></button>
                  {/each}
                </div>
              </div>
            </div>

            <div>
              <label for="brightness">{t("Brillo")} <span>{brightness} / 4</span></label>
              <input id="brightness" type="range" min="0" max="4" bind:value={brightness} disabled={!settings||busy} onchange={saveGlobal}/>
              <div class="level-bars" aria-hidden="true">
                {#each [1,2,3,4] as s}<span class:lit={brightness>=s}></span>{/each}
              </div>
            </div>

            <div>
              <label for="speed">{t("Velocidad")} <span>{speed} / 4</span></label>
              <input id="speed" type="range" min="0" max="4" bind:value={speed} disabled={!settings||busy||isG513} onchange={saveGlobal}/>
              <div class="level-bars" aria-hidden="true">
                {#each [1,2,3,4] as s}<span class:lit={speed>=s}></span>{/each}
              </div>
            </div>
          </div>

          <div class="panel-actions">
            <button class="button secondary" disabled={!settings||busy||!lightChanged||!capabilities.lighting_readback} onclick={restoreGlobal}>{t("Restaurar inicial")}</button>
            <button class="button primary" disabled={!settings||busy} onclick={saveGlobal}>{busy?t("Aplicando…"):t("Aplicar efecto")}</button>
          </div>
        </section>
      {/if}

    {:else if section==='keys'}
      <section class="panel key-dock">
        <div class="selected-key-card">
          <div class="selected-cap">{layout.find(k=>k.slot===keySlot)?.label||t("Espacio")}</div>
          <div>
            <span class="dock-label">{layout.find(k=>k.slot===keySlot)?.code} · {fnLayer?t("CAPA FN"):'PRINCIPAL'}</span>
            <strong>{actionLabel(keySlot)||t("Sin leer")}</strong>
          </div>
        </div>

        <div class="key-controls">
          <div>
            <label for="action-type">{t("Función")}</label>
            <select id="action-type" bind:value={actionType} disabled={busy||!settings}>
              <option value="key">{t("Tecla")}</option>
              <option value="shortcut">{t("Atajo de teclado")}</option>
              <option value="media">Multimedia</option>
              <option value="mouse">{t("Botón del ratón")}</option>
              <option value="macro">Macro</option>
              <option value="disabled">{t("Sin función")}</option>
            </select>
          </div>

          <div>
            {#if actionType==='key'||actionType==='shortcut'}
              <label for="target-key">{t("Tecla de destino")}</label>
              <select id="target-key" bind:value={target} disabled={busy||!settings}>
                {#each keyOptions as k}<option value={k.id}>{t(k.label??'')}</option>{/each}
              </select>
            {:else if actionType==='media'}
              <label for="media">{t("Acción multimedia")}</label>
              <select id="media" bind:value={media}>
                {#each mediaKeys as k}<option value={k.id}>{t(k.label??'')}</option>{/each}
              </select>
            {:else if actionType==='mouse'}
              <label for="mouse">{t("Botón")}</label>
              <select id="mouse" bind:value={mouse}>
                <option value={240}>{t("Izquierdo")}</option>
                <option value={241}>{t("Derecho")}</option>
                <option value={242}>{t("Central")}</option>
                <option value={243}>{t("Atrás")}</option>
                <option value={244}>{t("Adelante")}</option>
              </select>
            {:else if actionType==='macro'}
              <label for="assign-macro">{t("Macro guardada")}</label>
              <select id="assign-macro" bind:value={assignMacro}>
                {#each Array.from({length:50},(_,i)=>i) as i}<option value={i}>Macro {i+1}</option>{/each}
              </select>
            {/if}
          </div>

          {#if actionType==='shortcut'}
            <div class="modifier-row">
              {#each [{id:224,label:'Ctrl'},{id:225,label:'Shift'},{id:226,label:'Alt'},{id:227,label:'Win'}] as m}
                <label class="mod-chip" class:checked={modifiers.includes(m.id)}>
                  <input type="checkbox" bind:group={modifiers} value={m.id}/>
                  {m.label}
                </label>
              {/each}
            </div>
          {/if}

          {#if actionType==='macro'}
            <div>
              <label for="playback">{t("Reproducción")}</label>
              <select id="playback" bind:value={playback}>
                <option value={0}>{t("Repeticiones")}</option>
                <option value={1}>{t("Alternar on/off")}</option>
                <option value={2}>{t("Mientras se pulsa")}</option>
              </select>
            </div>
          {/if}
        </div>

        <div class="dock-actions">
          <button class="button secondary" disabled={busy||!settings||!capabilities.lighting_readback} onclick={undo}>{t("Deshacer")}</button>
          <button class="button primary" disabled={busy||!settings||matrix.length!==512||(keySlot===fnSlot&&!fnLayer)} onclick={saveKey}>
            {busy?t("Guardando…"):t("Guardar asignación")}
          </button>
        </div>
      </section>

    {:else if section==='macros'}
      <div class="macro-workspace">
      <section class="panel macro-sequence">
        <div class="console-panel-heading"><h2>{t('Secuencia de eventos')}</h2><span>{events.length} {t('eventos')} · {events.reduce((sum,event)=>sum+event.delay,0)} ms</span></div>
        <div class="macro-record-bar">
          <button
            class="button record-button"
            class:recording
            disabled={busy||!settings||!macroEditable}
            onpointerdown={e=>{if(recording)e.preventDefault();}}
            onclick={()=>{if(recording)stopRecording();else{recording=true;recordTime=performance.now();document.getElementById('record-area')?.focus();}}}
          >
            <ConsoleIcon name={recording?'stop':'record'} size={16}/>{recording?t("Detener"):t("Grabar teclas")}
          </button>
          <input
            id="record-area"
            class="record-input"
            aria-label={t("Zona de grabación de macro")}
            readonly
            placeholder={recording?t("Pulsa las teclas ahora…"):t("Pulsa Grabar o añade teclas manualmente abajo")}
            onkeydown={e=>recordKey(e,true)}
            onkeyup={e=>recordKey(e,false)}
            onblur={()=>{if(recording)stopRecording();}}
            class:recording
          />
          <div class="add-event">
            <select aria-label={t("Tecla para añadir a la macro")} bind:value={newKey} disabled={recording||busy||!macroEditable}>
              {#each keyOptions as k}<option value={k.id}>{t(k.label??'')}</option>{/each}
            </select>
            <button class="button secondary" disabled={recording||busy||!settings||!macroEditable} onclick={addKeystroke}><ConsoleIcon name="plus" size={16}/>{t("Añadir evento")}</button>
          </div>
        </div>

        {#if events.length}
          <div class="event-table">
            <div class="event-head">
              <span>#</span>
              <span>{t("Tecla")}</span>
              <span>{t("Acción")}</span>
              <span>{t("Espera (ms)")}</span>
              <span></span>
            </div>
            {#each events as e,i}
              <div class="event-row">
                <span class="event-index">{String(i+1).padStart(2,'0')}</span>
                <select aria-label={t("Tecla evento ")+(i+1)} bind:value={e.code} disabled={recording||busy||!macroEditable}>
                  {#each keyOptions as k}<option value={k.id}>{t(k.label??'')}</option>{/each}
                  {#each [240,241,242,243,244] as c}<option value={c}>{t("Ratón")} {c-239}</option>{/each}
                </select>
                <select aria-label={t("Acción evento ")+(i+1)} bind:value={e.down} disabled={recording||busy||!macroEditable}>
                  <option value={true}>{t("Pulsar ↓")}</option>
                  <option value={false}>{t("Soltar ↑")}</option>
                </select>
                <input type="number" min="0" max="65535" aria-label={t("Espera evento ")+(i+1)} bind:value={e.delay} disabled={recording||busy||!macroEditable}/>
                <button class="icon-button danger" aria-label={t("Eliminar evento ")+(i+1)} disabled={recording||busy||!macroEditable} onclick={()=>events=events.filter((_,j)=>j!==i)}><ConsoleIcon name="close" size={16}/></button>
              </div>
            {/each}
          </div>
        {:else}
          <div class="empty-sequence">
            <strong>{t("Sin eventos en esta ranura")}</strong>
          </div>
        {/if}

      </section>

      <section class="panel macro-inspector">
        <div class="inspector-fields">
          <h2 class="console-caption">{t('Configuración de macro')}</h2>
          <div><label for="macro-slot">{t('Ranura')}</label><select id="macro-slot" bind:value={macroIndex} disabled={busy||recording} onchange={()=>run(loadSection)}>{#each Array.from({length:50},(_,i)=>i) as i}<option value={i}>Macro {String(i+1).padStart(2,'0')}</option>{/each}</select></div>
          <div><label for="repeat">{t('Repeticiones')}</label><input id="repeat" type="number" min="1" max="65535" bind:value={repeat} disabled={busy||recording}/></div>
          <div class="memory"><label for="macro-memory">{t('Memoria utilizada por la macro')}</label><strong>{macroBytes} <span>/ 256 B</span></strong><progress id="macro-memory" value={macroBytes} max="256" aria-label={t('Memoria utilizada por la macro')}></progress></div>
          {#if !macroEditable}<div class="notice capability-note" role="note">{t('Macro con formato nativo. Usa Limpiar para reemplazarla.')}</div>{/if}
        </div>
        <div class="panel-actions">
          <button class="button secondary" disabled={busy||recording||!settings||!capabilities.lighting_readback} onclick={undo}>{t("Deshacer")}</button>
          <button class="button primary" disabled={!settings||busy||recording||!macroEditable||macroBytes>256} onclick={saveMacro}>
            {busy?t("Guardando…"):t("Guardar macro en el teclado")}
          </button>
        </div>

        <button class="button secondary" disabled={busy||recording} onclick={()=>{events=[];macroEditable=true;}}>{t('Limpiar')}</button>
      </section>
      </div>

    {:else if section==='screen'&&hasScreen}
      <div class="screen-workspace"><div class="screen-stage">
        <section class="panel screen-preview">
          <div class="screen-housing">
            <div class="screen-display" class:has-image={!!screenPreviewUrl}>
              {#if screenPreviewUrl}
                <img class="screen-art" src={screenPreviewUrl} style:transform={screenPreviewPlacement} alt={t("Vista previa de imagen seleccionada")}/>
              {:else}
                <span>{settings?.vendor?.toUpperCase()??'ATTACK SHARK'}</span>
                <strong><time datetime={currentTime.toISOString()} title={t("Hora local del PC")}>{localTime}</time></strong>
                <small>{settings?.model_name??'X85 PRO'}</small>
              {/if}
            </div>
          </div>
          <p>TFT 128 × 128 px · {screenBytes.length?t('Imagen por enviar'):savedScreenUrl?t('Última imagen enviada'):t('Reloj del PC')}</p>
          {#if screenName||savedScreenName}<small class="screen-filename">{screenName||savedScreenName}</small>{/if}
          {#if screenPreviewUrl}
            <button class="button secondary compact" disabled={busy} onclick={closeScreenPreview}>{t('Cerrar vista previa')}</button>
          {/if}
          <button class="button secondary compact" disabled={!settings||busy} onclick={clock}>{t("Sincronizar reloj")}</button>
        </section>

      <section class="panel screen-library" aria-label={t('Imágenes por ranura')}>
        <h2>{t('Imagen y GIF del teclado')}</h2>
        <p>{t('Copias locales de los envíos completados desde ZeroKey. No es una lectura de la memoria del teclado.')}</p>
        <div class="screen-slots">
          {#each [0,1] as slot}
            {@const image=screenImages.find(image=>image.slot===slot)}
            <button class="screen-slot" class:chosen={screenSlot===slot} disabled={busy} aria-pressed={screenSlot===slot} aria-label={t('Ver ')+screenSlotName(slot)} onclick={()=>selectScreenSlot(slot)}>
              <span class="slot-thumbnail">
                {#if image?.thumbnail_png.length}<img src={thumbnailSource(image.thumbnail_png)} alt=""/>{:else}<ConsoleIcon name="image" size={24}/>{/if}
              </span>
              <strong>{screenSlotName(slot)}</strong>
              <small>{image?.name||t('Sin registro local')}</small>
            </button>
          {/each}
        </div>
          <label class="file-drop" for="screen-file">
            <span class="file-drop-icon" aria-hidden="true"><ConsoleIcon name="upload" size={24}/></span>
            <strong>{screenName||t("Seleccionar PNG, JPG o GIF (máx. 5 MB)")}</strong>
          </label>
          <input id="screen-file" class="file-input" type="file" accept="image/png,image/jpeg,image/gif" disabled={busy} onchange={chooseFile}/>
      </section>
      </div>
        <section class="panel screen-inspector"><h2 class="console-caption">{t('Encuadre y transmisión')}</h2>
          <div class="screen-inspector-fields">
          {#if !screenUrl}<p class="inspector-hint">{t('Selecciona una imagen para ajustar el encuadre.')}</p>{/if}
          {#if screenUrl}
            <fieldset class="screen-adjustments" disabled={busy}>
              <legend>{t("Encuadre de la imagen")}</legend>
              <div class="screen-adjustment">
                <label for="screen-scale">{t("Tamaño")} <output for="screen-scale">{screenScale}%</output></label>
                <input id="screen-scale" type="range" min="25" max="400" step="5" bind:value={screenScale}/>
              </div>
              <div class="screen-adjustment">
                <label for="screen-x">{t("Posición horizontal")} <output for="screen-x">{screenOffsetX}%</output></label>
                <input id="screen-x" type="range" min="-100" max="100" step="1" bind:value={screenOffsetX}/>
                <div class="range-directions" aria-hidden="true"><span>{t("Izquierda")}</span><span>{t("Derecha")}</span></div>
              </div>
              <div class="screen-adjustment">
                <label for="screen-y">{t("Posición vertical")} <output for="screen-y">{screenOffsetY}%</output></label>
                <input id="screen-y" type="range" min="-100" max="100" step="1" bind:value={screenOffsetY}/>
                <div class="range-directions" aria-hidden="true"><span>{t("Arriba")}</span><span>{t("Abajo")}</span></div>
              </div>
              <button type="button" class="button secondary compact" onclick={resetScreenPlacement}>{t("Restablecer encuadre")}</button>
              <p>{t("El área visible es lo que se enviará. El ajuste se aplica a todos los fotogramas del GIF; las zonas vacías quedan negras.")}</p>
            </fieldset>
          {/if}
          <div class="field-row">
            <div>
              <label for="screen-destination">{t('Destino')}</label>
              <input id="screen-destination" class="screen-destination" readonly value={screenSlotName(screenSlot)}/>
              <small class="screen-destination-hint">{t('El destino se elige automáticamente según el archivo.')}</small>
            </div>
            <div>
              <label for="frame-delay">{t("Intervalo GIF (1–255)")}</label>
              <input id="frame-delay" type="number" min="1" max="255" bind:value={frameDelay} disabled={busy||screenSlot===0}/>
            </div>
          </div>
          </div>
          {#if uploading}
            <progress value={progress} max="100" aria-label={t("Progreso del envío a pantalla")}></progress>
          {/if}
          <div class="panel-actions">
            <button class="button primary" disabled={!settings||busy||!screenBytes.length} onclick={upload}>
              {uploading?t(`Enviando ${progress}%…`):t("Enviar a la pantalla")}
            </button>
          </div>
        </section>
      </div>

    {:else}
      <div class="device-grid">
        <section class="panel device-identity">
          <h2>Hardware</h2>
          {#if keyboardCovers[activeSpec.model_id]}<div class="device-pedestal">{#if isG513}<LogitechKeyboardImage/>{:else}<img src={keyboardCovers[activeSpec.model_id]} alt={settings?.model_name??activeSpec.name}/>{/if}</div>{/if}
          <dl>
            <div><dt>{t("Modelo")}</dt><dd>{settings?`${settings.vendor} ${settings.model_name}`:'Attack Shark X85 Pro'}</dd></div>
            <div><dt>Firmware</dt><dd class="mono">{settings?.firmware??'—'}</dd></div>
            <div><dt>{t("Perfil activo")}</dt><dd class="mono">{isG513?'—':settings?(settings.profile+1)+' / 3':'—'}</dd></div>
            <div><dt>Debounce</dt><dd class="mono">{isG513?'—':(settings?.debounce??'—')+' ms'}</dd></div>
            <div><dt>ID / USB</dt><dd class="mono">{settings?`${settings.usb_id} · ID ${settings.device_id}`:'3151:4015 · ID 1724'}</dd></div>
          </dl>
          <div class="device-capabilities"><h3>{t('Funciones del dispositivo')}</h3>
            {#each [{label:'Lectura de configuración',supported:capabilities.lighting_readback},{label:'Teclas',supported:capabilities.key_remapping},{label:'Macros',supported:capabilities.macros},{label:'Pantalla',supported:hasScreen}] as capability}<div><span>{t(capability.label)}</span><span class:available={capability.supported}>{t(capability.supported?'Disponible':'No disponible')}</span></div>{/each}
          </div>
        </section>

        <section class="panel device-actions-card">
          <h2>{t("Copias de seguridad")}</h2>
          <div class="action-row">
            <div>
              <strong>{t("Exportar configuración")}</strong>
              <small>{capabilities.lighting_readback?t("Mapas de teclas, capa Fn, colores y macros"):t("La lectura de configuración de este teclado aún no está implementada")}</small>
            </div>
            <button class="button primary" disabled={!settings||busy||!capabilities.lighting_readback} onclick={exportCopy}>{t("Guardar copia local")}</button>
          </div>
          <hr/>
          <div class="action-row">
            <div>
              <strong>{t("Restaurar estado previo")}</strong>
              <small>{capabilities.lighting_readback?t("Solo copias identificadas de este teclado. Sin número de serie, se limitan a esta ejecución."):t("No hay estado previo leído de este teclado para restaurar")}</small>
            </div>
            <button class="button secondary" disabled={!settings||busy||!capabilities.lighting_readback} onclick={undo}>{t("Restaurar último cambio")}</button>
          </div>
        </section>
      </div>
    {/if}
    </fieldset>
  </main>
</div>
{/if}
