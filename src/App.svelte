<script lang="ts">
import ToastNotice from './ToastNotice.svelte';
import ErrorAlert from './ErrorAlert.svelte';
import AlertHost from './AlertHost.svelte';
import DiagnosticHost from './DiagnosticHost.svelte';
import ConsoleIcon from './ConsoleIcon.svelte';
import ConsoleBar from './ConsoleBar.svelte';
import DeviceHub from './DeviceHub.svelte';
import KeyboardBoard from './KeyboardBoard.svelte';
import LightingPanel from './LightingPanel.svelte';
import KeyAssignPanel from './KeyAssignPanel.svelte';
import MacroEditor from './MacroEditor.svelte';
import ScreenPanel from './ScreenPanel.svelte';
import DeviceInfoPanel from './DeviceInfoPanel.svelte';
import {onMount} from 'svelte';
import HeadsetWorkspace from './HeadsetWorkspace.svelte';
import {type Headset,demoHeadset} from './headset';
import MouseWorkspace from './MouseWorkspace.svelte';
import {type MouseDevice,type MouseDiscovery,demoMice,readMouseColor,MOUSE_COLOR_KEY} from './mouse';
import {g513Layout,readG513Layout,saveG513Layout,type G513Layout} from './g513-layouts';
import {translate, readLocale, LOCALE_STORAGE_KEY, type Locale} from './i18n';
import {invoke} from '@tauri-apps/api/core';
import {listen} from '@tauri-apps/api/event';
import {getModelSpec, type ConnectedDevice} from './devices';
import {NO_CAPABILITIES, canUseSection, commandSupportError} from './capabilities';
import {allTabs,demoDevices,makeDemoSettings,DemoKeyboard,mediaKeys,palettes,hex,rgb,releaseHeldKeys,type Lighting,type Settings,type MacroEvent,type MacroData,type Section,type KeyOption} from './keyboard';
import {ScreenDraft} from './screen-draft.svelte';


let locale=$state<Locale>(readLocale());
function t(message:string):string{return translate(locale,message);}
$effect(()=>{
  document.documentElement.lang=locale;
  try{localStorage.setItem(LOCALE_STORAGE_KEY,locale);}catch{/* Storage may be unavailable. */}
});

const developmentMode=import.meta.env.DEV;
const urlPreview=new URLSearchParams(location.search).get('preview')==='1';
const desktop='__TAURI_INTERNALS__' in window;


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
let macroIndex=$state(0),repeat=$state(1),events=$state<MacroEvent[]>([]),macroEditable=$state(true),recording=$state(false);
let canUndo=$state(false),lightChanged=$state(false);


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
const hasScreen=$derived(settings?settings.has_screen:activeSpec.has_screen);
const hasKnob=$derived(settings?settings.has_knob:activeSpec.has_knob);
const fnSlot=$derived(settings?settings.fn_slot:activeSpec.fn_slot);
const tabs=$derived(allTabs.filter(t=>t.id!=='screen'||hasScreen));

const keyOptions:KeyOption[]=$derived(
  [...layout.filter(k=>k.hid!==0).map(k=>({id:k.hid,label:k.label||"Espacio",code:k.code})),...Array.from({length:12},(_,i)=>({id:104+i,label:'F'+(13+i),code:'F'+(13+i)}))].sort((a,b)=>a.label.localeCompare(b.label))
);

let deviceSearch=$state('');
const demo=new DemoKeyboard();

async function call<T>(name:string,args:Record<string,unknown>={}):Promise<T>{
  if(offlineMode&&!['select_device','read_settings','read_colors','read_matrix','read_macro','list_screen_images','read_screen_image'].includes(name))throw new Error(t('Disconnected devices are read-only. Connect the device to configure it.'));
  if(needsUsbPermission)throw new Error(t("Habilita el acceso USB antes de configurar el teclado."));
  if(settings){const unsupported=commandSupportError(capabilities,name);if(unsupported)throw new Error(unsupported);}

  if(virtualMode)return await demo.call(name,args,t("Vista previa: sin cambios en hardware ni archivos")) as T;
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
  if(section==='screen'){await screen.refreshImages();if(!screen.bytes.length)await screen.showSaved(screen.slot);}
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
    screen.reset();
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
      virtualMode=true;demo.activate(dev.id,dev.model_id);settings=makeDemoSettings(dev.model_id);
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
        demo.activate(dev.model_id,dev.model_id);
        settings=makeDemoSettings(dev.model_id);
      }
    }else{
      virtualMode=true;
      demo.activate(dev.id,dev.model_id);
      settings=await call<Settings>('select_device',{deviceId:dev.id});
    }
    const savedLayout=readG513Layout(settings.device_uid);g513Variant=savedLayout??'us-ansi';g513LayoutConfirmed=savedLayout!==null;g513LayoutSaved=savedLayout!==null;g513SaveError='';
    populate(settings.lighting);
    if(!needsUsbPermission)await loadSection();
    view='workspace';
  });
}

function openMouse(device:MouseDevice,readOnly=false){if(busy)return;mouseReadOnly=readOnly;selectedMouse=device;view='mouse';}
function openHeadset(headset:Headset){selectedHeadset=headset;view='headset';}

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
  if(recording){events=releaseHeldKeys(events);recording=false;}
  canUndo=false;lightChanged=false;dirtyColors=false;error='';message='';
  screen.clearDraft();screen.clearSaved();screen.images=[];
  if(developmentMode){
    offlineMode=true;virtualMode=true;needsUsbPermission=false;
    const model=settings?.model_id??'x85-pro';demo.activate(model,model);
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
    settings=virtualMode?{...demo.settings(),lighting:{...demo.settings().lighting,mode:13}}:await call<Settings>('read_settings');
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
const screen=new ScreenDraft(call);
async function selectScreenSlot(slot:number){await run(()=>screen.selectSlot(slot));}

async function chooseFile(e:Event){
  const input=e.currentTarget as HTMLInputElement;
  const f=input.files?.[0];
  if(!f)return;
  await run(()=>screen.loadFile(f,t));
  input.value='';
}
async function upload(){
  await run(async()=>{
    const result=await screen.upload();
    info(result.message);
    if(result.archive_warning){
      screen.clearSaved();
      error=t('La imagen se envió, pero no se pudo guardar la copia local: ')+result.archive_warning;
    }else{
      try{await screen.refreshImages();await screen.showSaved(screen.slot);}
      catch(e){error=t('La imagen se envió, pero no se pudo actualizar la galería local: ')+String(e);}
    }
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
  if(desktop)listen<number>('screen-progress',e=>screen.progress=e.payload).then(f=>off=f);
  return()=>{
    window.clearInterval(poll);
    window.clearInterval(clockTimer);
    window.removeEventListener('focus',updateClock);
    document.removeEventListener('visibilitychange',updateClock);
    window.removeEventListener('pointerup',stopDrag);
    off?.();
    screen.clearDraft();
    screen.clearSaved();
  };
});</script>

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
<ConsoleBar bind:locale {view} {devices} {mice} {headsets} {settings} {selectedMouse} {selectedHeadset} disabled={busy||recording}
  onhub={backToHub} onopenkeyboard={dev=>openDevice(dev)} onopenmouse={dev=>openMouse(dev)} onopenheadset={openHeadset} onerror={text=>{error=text;}}/>

{#if view === 'hub'}
  <DeviceHub {locale} bind:deviceSearch {devices} {mice} {headsets} {mouseColor} showDisconnected={developmentMode} {busy}
    onopenkeyboard={openDevice} onopenmouse={openMouse} onopenheadset={openHeadset}/>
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
      <KeyboardBoard {locale} bind:photoView bind:stealthCaps bind:paintOnClick
        {section} {lightTab} {mode} {brightness} {brush} {layout} {selected} {keySlot} hasMatrix={matrix.length===512} {settings} {busy}
        {isG513} {hasPhoto} {g513Variant} {g513LayoutConfirmed} {g513LayoutSaved} {hasKnob} {hasScreen}
        screenPreviewUrl={screen.previewUrl} screenPreviewPlacement={screen.previewPlacement} {currentTime} {localTime}
        ledFor={displayLedForKey} {actionLabel} {isRemapped}
        onchooseg513layout={chooseG513Layout} ongroup={group} onclearselection={()=>selected=[]}
        onkeydown={startKeyDrag} onkeyhover={handleKeyHover} onkeyclick={chooseKey} onopenscreen={()=>navigate('screen')}/>
    {/if}

    {#if section==='lighting'}
      <LightingPanel {locale} {lightTab} bind:brush bind:mode bind:rainbow bind:effectColor bind:brightness bind:speed
        {isG513} selectedCount={selected.length} hasSettings={!!settings} {busy} readback={capabilities.lighting_readback} {dirtyColors} {lightChanged}
        onpaint={paint} onpalette={palette} onsavecolors={saveColors} onsaveglobal={saveGlobal} onrestore={restoreGlobal} onundo={undo}/>

    {:else if section==='keys'}
      <KeyAssignPanel {locale} bind:actionType bind:target bind:modifiers bind:media bind:mouse bind:assignMacro bind:playback
        selectedKey={layout.find(k=>k.slot===keySlot)} {fnLayer} actionLabel={actionLabel(keySlot)} {keyOptions} hasSettings={!!settings} {busy}
        readback={capabilities.lighting_readback} canSave={matrix.length===512&&!(keySlot===fnSlot&&!fnLayer)} onsave={saveKey} onundo={undo}/>

    {:else if section==='macros'}
      <MacroEditor {locale} bind:events bind:repeat bind:macroIndex bind:macroEditable bind:recording
        {keyOptions} hasSettings={!!settings} {busy} readback={capabilities.lighting_readback}
        onslotchange={()=>run(loadSection)} onsave={saveMacro} onundo={undo}/>

    {:else if section==='screen'&&hasScreen}
      <ScreenPanel {locale} {screen} {settings} {busy} {currentTime} {localTime}
        onselectslot={selectScreenSlot} onfile={chooseFile} onupload={upload} onclock={clock}/>

    {:else}
      <DeviceInfoPanel {locale} {settings} spec={activeSpec} {capabilities} {hasScreen} {busy} onexport={exportCopy} onundo={undo}/>
    {/if}
    </fieldset>
  </main>
</div>
{/if}
