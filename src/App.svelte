<script lang="ts">
import {onMount} from 'svelte';
import {invoke} from '@tauri-apps/api/core';
import {listen} from '@tauri-apps/api/event';
import {getModelSpec, type ConnectedDevice} from './devices';
import {NO_CAPABILITIES, capabilitiesForModel, canUseSection, commandSupportError, type DeviceCapabilities} from './capabilities';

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

const urlPreview=new URLSearchParams(location.search).get('preview')==='1';
const desktop='__TAURI_INTERNALS__' in window;
const allTabs:{id:Section;label:string}[]=[
  {id:'keys',label:'Teclas'},
  {id:'lighting',label:'Iluminación'},
  {id:'macros',label:'Macros'},
  {id:'screen',label:'Pantalla'},
  {id:'device',label:'Dispositivo'}
];

let view=$state<'hub'|'workspace'>('hub');
let virtualMode=$state(urlPreview);
let devices=$state<ConnectedDevice[]>([]);
let section=$state<Section>('lighting'),settings=$state<Settings|null>(null),busy=$state(false),message=$state(''),error=$state('');
let lightTab=$state('effects'),mode=$state(15),speed=$state(2),brightness=$state(3),rainbow=$state(true),effectColor=$state('#00b8fc');
let colors=$state<number[]>([]),selected=$state<number[]>([0]),brush=$state('#00b8fc'),dirtyColors=$state(false);
let stealthCaps=$state(true),paintOnClick=$state(true),isDragging=$state(false);
let matrix=$state<number[]>([]),fnLayer=$state(false),keySlot=$state(0),actionType=$state('key'),target=$state(41),modifiers=$state<number[]>([]),media=$state(0xcd),mouse=$state(240),assignMacro=$state(0),playback=$state(0);
let macroIndex=$state(0),repeat=$state(1),events=$state<MacroEvent[]>([]),macroEditable=$state(true),newKey=$state(4),recording=$state(false),recordTime=0;
let screenBytes=$state<number[]>([]),screenUrl=$state(''),screenName=$state(''),screenSlot=$state(0),frameDelay=$state(50),progress=$state(0),uploading=$state(false),canUndo=$state(false),lightChanged=$state(false);

const capabilities=$derived(settings?.capabilities??NO_CAPABILITIES);
const activeSpec=$derived(getModelSpec(settings?.model_id));
const layout=$derived(activeSpec.layout);
const hasScreen=$derived(settings?settings.has_screen:activeSpec.has_screen);
const hasKnob=$derived(settings?settings.has_knob:activeSpec.has_knob);
const fnSlot=$derived(settings?settings.fn_slot:activeSpec.fn_slot);
const tabs=$derived(allTabs.filter(t=>t.id!=='screen'||hasScreen));

const palettes=[
  {name:'G-Cyan',colors:['#00b8fc','#0066ff','#00f0ff']},
  {name:'Cyberpunk',colors:['#00f0ff','#7000ff','#ff007a']},
  {name:'Menta',colors:['#a3e5c9','#45b8c7','#315b72']},
  {name:'Atardecer',colors:['#ffbb66','#f0787e','#995bbd']},
  {name:'Océano',colors:['#80cfff','#5889e8','#9272d6']},
  {name:'Monocromo',colors:['#ffffff','#a2a9b3','#3d4654']}
];
const swatches=['#00b8fc','#00f0ff','#00ff66','#a3e5c9','#f3df72','#ff9900','#ff3366','#9c66ff','#ffffff','#000000'];
const effects=['Apagado','Estático','Respiración','Neón','Onda','Ondulación','Gotas','Serpiente','Al pulsar','Convergencia','Onda sinusoidal','Caleidoscopio','Onda lineal','Personalizado','Láser','Onda circular','Destellos','Lluvia','Meteorito','Apagado al pulsar'];
const mediaKeys=[{id:0xcd,label:'Reproducir / pausar'},{id:0xb5,label:'Pista siguiente'},{id:0xb6,label:'Pista anterior'},{id:0xe9,label:'Subir volumen'},{id:0xea,label:'Bajar volumen'},{id:0xe2,label:'Silenciar'},{id:0xb7,label:'Detener'},{id:0x183,label:'Abrir reproductor'}];
const keyOptions=$derived(
  [...layout.filter(k=>k.hid!==0).map(k=>({id:k.hid,label:k.label||'Espacio',code:k.code})),...Array.from({length:12},(_,i)=>({id:104+i,label:'F'+(13+i),code:'F'+(13+i)}))].sort((a,b)=>a.label.localeCompare(b.label))
);

const demoDevices:ConnectedDevice[]=[
  {id:'usb-lk67-1',model_id:'gamakay-lk67',name:'GamaKay LK67',vendor:'GamaKay / ROYUAN',usb_id:'0461:4002',device_id:149,fn_slot:71,max_slot:89,has_screen:false,has_knob:true,access_ok:true},
  {id:'usb-gk61x-1',model_id:'gk61x',name:'GK61X Wired',vendor:'Skyloong / Semitek',usb_id:'1ea7:0907',device_id:1,fn_slot:58,max_slot:60,has_screen:false,has_knob:false,access_ok:true},
  {id:'usb-x85-2',model_id:'x85-pro',name:'X85 Pro',vendor:'Attack Shark',usb_id:'3151:4015',device_id:1724,fn_slot:65,max_slot:91,has_screen:true,has_knob:true,access_ok:true}
].map(dev=>({...dev,capabilities:capabilitiesForModel(dev.model_id)}));
let demoActiveId='usb-gk61x-1';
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
    lighting:{mode:15,speed:2,brightness:3,option:8,rgb:[0,184,252]}
  };
}
let demoColors:number[]=Array.from({length:384},(_,i)=>i%3===0?0:i%3===1?184:252),demoMatrix=Array(512).fill(0);
function resetDemoMatrix(modelId:string){
  demoMatrix=Array(512).fill(0);
  for(const k of getModelSpec(modelId).layout)demoMatrix.splice(k.slot*4,4,...(k.code==='Fn'?[10,1,0,0]:[0,0,k.hid,0]));
}
resetDemoMatrix('gk61x');

async function call<T>(name:string,args:Record<string,unknown>={}):Promise<T>{
  if(needsUsbPermission)throw new Error('Habilita el acceso USB antes de configurar el teclado.');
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
    else value='Vista previa: sin cambios en hardware ni archivos';
    return value as T;
  }
  if(!desktop)throw new Error('Abre la aplicación instalada para acceder al teclado.');
  return invoke<T>(name,args);
}

let toastTimer:number|undefined;
async function run(work:()=>Promise<void>){if(busy)return;busy=true;message='';error='';try{await work();}catch(e){error=String(e);}finally{busy=false;}}
function info(text:string){
  message=text;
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

function labelFor(code:number){return keyOptions.find(k=>k.id===code)?.label??('Código '+code);}
function actionLabel(slot:number){
  const a=matrix.slice(slot*4,slot*4+4);
  if(a.length!==4)return '';
  if(a.every(v=>v===0))return 'Sin función';
  if(a[0]===9)return 'Macro '+(a[2]+1);
  if(a[0]===3)return mediaKeys.find(k=>k.id===(a[2]|a[3]<<8))?.label??'Multimedia';
  if(a[0]===10)return 'Función Fn';
  if(a[0]===0)return a.slice(1).filter(v=>v!==0).map(labelFor).join(' + ');
  return 'Función del teclado';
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
}

async function scanDevices(silent=false){
  if(busy&&!silent)return;
  try{
    if(desktop&&!urlPreview){
      devices=await invoke<ConnectedDevice[]>('list_devices');
    }else{
      devices=structuredClone(demoDevices);
    }
  }catch(e){
    if(!silent)error=String(e);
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
      throw new Error('El teclado seleccionado ya no está conectado. Vuelve a Mis dispositivos y selecciónalo de nuevo.');
    }
    const next=await invoke<Settings>('select_device',{deviceId:targetId});
    settings=next;
    virtualMode=false;
    needsUsbPermission=false;
    populate(next.lighting);
    await loadSection();
    info('Teclado conectado por USB.');
  });
}

async function openDevice(dev:ConnectedDevice){
  if(busy)return;
  await run(async()=>{
    dirtyColors=false;
    canUndo=false;
    lightChanged=false;
    colors=[];
    matrix=[];
    events=[];
    selected=[0];
    keySlot=0;
    needsUsbPermission=false;
    if(desktop&&!urlPreview&&dev.access_ok){
      virtualMode=false;
      settings=await invoke<Settings>('select_device',{deviceId:dev.id});
    }else if(desktop&&!urlPreview&&!dev.access_ok){
      try{
        virtualMode=false;
        settings=await invoke<Settings>('select_device',{deviceId:dev.id});
      }catch{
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
    populate(settings.lighting);
    if(!needsUsbPermission)await loadSection();
    view='workspace';
  });
}

function backToHub(){
  if(busy||recording)return;
  message='';
  error='';
  view='hub';
  scanDevices(true);
}

async function refresh(){
  await run(async()=>{
    await scanDevices(true);
    if(view==='workspace'){
      if(desktop&&!urlPreview&&needsUsbPermission){
        const target=devices.find(d=>d.id===pendingDeviceId&&d.access_ok);
        if(!target)throw new Error('El teclado seleccionado no está disponible. Habilita su acceso USB o vuelve a Mis dispositivos.');
        settings=await invoke<Settings>('select_device',{deviceId:target.id});
        virtualMode=false;
        needsUsbPermission=false;
      }
      settings=await call<Settings>('read_settings');
      populate(settings.lighting);
      await loadSection();
      info(capabilities.lighting_readback?'Ajustes leídos del teclado.':'Mostrando la referencia de iluminación de esta sesión del GK61X.');
    }
  });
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
    info(capabilities.lighting_readback?'Colores guardados y confirmados.':'Colores enviados. El GK61X no ofrece lectura de confirmación.');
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
    info(capabilities.lighting_readback?'Efecto aplicado y confirmado.':'Efecto enviado. El GK61X no ofrece lectura de confirmación.');
  });
}
async function restoreGlobal(){
  await run(async()=>{
    const light=await call<Lighting>('restore_lighting');
    if(settings)settings={...settings,lighting:light};
    populate(light);
    lightChanged=false;
    info('Iluminación restaurada.');
  });
}
async function changeProfile(profile:number){
  await run(async()=>{
    canUndo=capabilities.lighting_readback;
    settings=await call<Settings>('select_profile',{profile});
    populate(settings.lighting);
    await loadSection();
    info(capabilities.lighting_readback?'Perfil '+(profile+1)+' activo.':'Selección de perfil '+(profile+1)+' enviada sin lectura de confirmación.');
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
      if(modifiers.length>2)throw new Error('Máximo 2 modificadores.');
      action=[0,...modifiers,target];
      while(action.length<4)action.push(0);
    }else action=[0,0,target,0];
    canUndo=capabilities.lighting_readback;
    matrix=await call<number[]>('set_key',{profile:settings.profile,fnLayer,slot:keySlot,action});
    loadAction();
    info('Tecla guardada.');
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
    info('Macro '+(macroIndex+1)+' guardada.');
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
async function exportCopy(){await run(async()=>info('Copia guardada: '+await call<string>('export_snapshot')));}
async function chooseFile(e:Event){
  const f=(e.currentTarget as HTMLInputElement).files?.[0];
  if(!f)return;
  error='';
  if(f.size>5*1024*1024){error='El archivo supera 5 MB.';return;}
  if(screenUrl)URL.revokeObjectURL(screenUrl);
  screenUrl=URL.createObjectURL(f);
  screenName=f.name;
  screenBytes=Array.from(new Uint8Array(await f.arrayBuffer()));
}
async function upload(){
  await run(async()=>{
    uploading=true;
    progress=0;
    try{info(await call<string>('upload_screen',{bytes:$state.snapshot(screenBytes),slot:screenSlot,frameDelay}));}
    finally{uploading=false;}
  });
}
async function clock(){
  await run(async()=>{
    const d=new Date();
    info(await call<string>('sync_screen_clock',{date:[d.getFullYear(),d.getMonth()+1,d.getDate(),d.getHours(),d.getMinutes(),d.getSeconds()]}));
  });
}
onMount(()=>{
  scanDevices(true);
  const poll=window.setInterval(()=>{if(view==='hub'&&!busy)scanDevices(true);},2500);
  const stopDrag=()=>{isDragging=false;};
  window.addEventListener('pointerup',stopDrag);
  let off:(()=>void)|undefined;
  if(desktop)listen<number>('screen-progress',e=>progress=e.payload).then(f=>off=f);
  return()=>{
    window.clearInterval(poll);
    window.removeEventListener('pointerup',stopDrag);
    off?.();
    if(screenUrl)URL.revokeObjectURL(screenUrl);
  };
});
</script>

<svelte:head><title>ZeroKey · {view==='hub'?'Dispositivos':(settings?.model_name??'Configurador')}</title></svelte:head>

{#if view === 'hub'}
  <div class="hub-shell">
    <header class="hub-header">
      <div class="brand">
        <span class="brand-mark" aria-hidden="true">
          <svg viewBox="0 0 24 24" width="14" height="14" fill="none" stroke="currentColor" stroke-width="2.4">
            <path d="M4 7h16M4 17h16M7 7l10 10" stroke-linecap="round" stroke-linejoin="round"/>
          </svg>
        </span>
        <strong>ZERO<span>KEY</span></strong>
      </div>

      <button class="icon-btn" onclick={()=>scanDevices(false)} disabled={busy} title="Buscar dispositivos USB">
        ↻
      </button>
    </header>

    <div class="hub-content">
      <h1>Mis dispositivos</h1>

      {#if devices.length > 0}
        <div class="hub-grid">
          {#each devices as dev}
            {@const spec = getModelSpec(dev.model_id)}
            <button class="hub-card" onclick={()=>openDevice(dev)} disabled={busy}>
              <div class="mini-board-wrap">
                <div class="mini-board">
                  {#each spec.layout as k}
                    <span
                      class="mini-key"
                      style:left={(k.x+15)/8+'%'}
                      style:top={(k.y+10)/3.3+'%'}
                      style:width={k.width/8+'%'}
                      style:height={k.height/3.3+'%'}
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

              <div class="hub-card-label">
                <span class="hub-name">
                  <i class="online-dot"></i>
                  {dev.name}
                </span>
                <small>{spec.layout.length} teclas</small>
              </div>
            </button>
          {/each}
        </div>
      {:else}
        <div class="hub-empty">
          <p>Conecta tu teclado por USB</p>
          <button class="button secondary compact" onclick={()=>scanDevices(false)}>Buscar de nuevo</button>
        </div>
      {/if}
    </div>
  </div>
{:else}
<div class="shell">
  <aside>
    <div class="brand">
      <span class="brand-mark" aria-hidden="true">
        <svg viewBox="0 0 24 24" width="14" height="14" fill="none" stroke="currentColor" stroke-width="2.4">
          <path d="M4 7h16M4 17h16M7 7l10 10" stroke-linecap="round" stroke-linejoin="round"/>
        </svg>
      </span>
      <strong>ZERO<span>KEY</span></strong>
      <small class="ver">0.2</small>
    </div>

    <button class="device-switch-btn" onclick={backToHub} disabled={busy||recording} title="Cambiar de teclado">
      <span class="back-arrow">‹</span>
      <i class="online-dot"></i>
      <strong>{settings?.model_name??'Dispositivos'}</strong>
    </button>

    <nav aria-label="Personalización">
      {#each tabs as tab}
        <button class:active={section===tab.id} disabled={busy||recording||!canUseSection(capabilities,tab.id)} title={!canUseSection(capabilities,tab.id)?"Esta función todavía no está implementada para este teclado":tab.label} onclick={()=>navigate(tab.id)}>
          <span class="nav-icon" aria-hidden="true">
            {#if tab.id==='keys'}
              <svg viewBox="0 0 24 24" width="15" height="15" fill="none" stroke="currentColor" stroke-width="1.9"><rect x="3" y="4" width="18" height="16" rx="2.5"/><path d="M7 8h2M11 8h2M15 8h2M7 12h2M11 12h6M7 16h10" stroke-linecap="round"/></svg>
            {:else if tab.id==='lighting'}
              <svg viewBox="0 0 24 24" width="15" height="15" fill="none" stroke="currentColor" stroke-width="1.9"><circle cx="12" cy="12" r="4"/><path d="M12 2v3M12 19v3M4.93 4.93l2.12 2.12M16.95 16.95l2.12 2.12M2 12h3M19 12h3M4.93 19.07l2.12-2.12M16.95 7.05l2.12-2.12" stroke-linecap="round"/></svg>
            {:else if tab.id==='macros'}
              <svg viewBox="0 0 24 24" width="15" height="15" fill="none" stroke="currentColor" stroke-width="1.9"><path d="M3 12h4l3-7 4 14 3-7h4" stroke-linecap="round" stroke-linejoin="round"/></svg>
            {:else if tab.id==='screen'}
              <svg viewBox="0 0 24 24" width="15" height="15" fill="none" stroke="currentColor" stroke-width="1.9"><rect x="4" y="4" width="16" height="16" rx="3"/><path d="M8 15l2.5-3 2 2.5 3.5-4.5" stroke-linecap="round" stroke-linejoin="round"/><circle cx="9" cy="9" r="1"/></svg>
            {:else}
              <svg viewBox="0 0 24 24" width="15" height="15" fill="none" stroke="currentColor" stroke-width="1.9"><circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9c.26.604.852.997 1.51 1H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1Z"/></svg>
            {/if}
          </span>
          <span>{tab.label}</span>
          {#if section===tab.id}<b></b>{/if}
        </button>
      {/each}
    </nav>

    <div class="local-badge" title="Sin cuentas ni telemetría">
      <i class="mint-dot"></i>
      <span>Local · Cero telemetría</span>
    </div>
  </aside>

  <main>
    <header>
      <div class="header-left">
        <h1>{tabs.find(t=>t.id===section)?.label}</h1>

        {#if section==='lighting'}
          <div class="segmented">
            <button class:chosen={lightTab==='effects'} onclick={()=>lightTab='effects'}>Efectos</button>
            <button class:chosen={lightTab==='perkey'} onclick={()=>lightTab='perkey'}>Por tecla</button>
          </div>
        {:else if section==='keys'}
          <div class="segmented">
            <button class:chosen={!fnLayer} disabled={busy} onclick={()=>{fnLayer=false;run(loadSection);}}>Principal</button>
            <button class:chosen={fnLayer} disabled={busy} onclick={()=>{fnLayer=true;run(loadSection);}}>Capa Fn</button>
          </div>
        {/if}
      </div>

      <div class="header-actions">
        <div class="profiles" aria-label="Perfil del teclado">
          <span>PERFIL</span>
          {#each [0,1,2] as p}
            <button
              class:chosen={settings?.profile===p}
              disabled={!settings||busy||recording}
              onclick={()=>changeProfile(p)}
              aria-label={'Activar perfil '+(p+1)}
              aria-pressed={settings?.profile===p}
            >
              {String(p+1).padStart(2,'0')}
            </button>
          {/each}
        </div>

        <span class="status" class:connected={settings!==null&&!virtualMode}>
          <i></i>
          {settings&&!virtualMode?'USB':busy?'…':'Offline'}
        </span>

        <button class="icon-button" aria-label="Volver a leer el teclado" title="Volver a leer el teclado" disabled={busy||recording} onclick={refresh}>
          ↻
        </button>
      </div>
    </header>

    <div aria-live="polite" aria-atomic="true">
      {#if needsUsbPermission}
        <div class="notice perm-bar">
          <span>Linux bloquea el acceso directo por USB hasta autorizar el dispositivo.</span>
          <button class="button primary compact" disabled={busy} onclick={authorizeUsb}>
            Habilitar acceso USB
          </button>
        </div>
      {:else if error}
        <div class="notice error">
          <span><strong>Aviso:</strong> {error}</span>
          {#if canUndo}
            <button disabled={busy||!capabilities.lighting_readback} onclick={undo}>Deshacer</button>
          {/if}
        </div>
      {:else if message}
        <div class="notice">
          <i class="mint-dot"></i>
          <span>{message}</span>
        </div>
      {/if}
    </div>

    {#if settings&&!capabilities.lighting_readback}
        <div class="notice capability-note" role="note">
          GK61X: solo está implementado el envío de iluminación y selección de perfil.
          Los valores de iluminación son una referencia de esta sesión; no se leen del teclado.
          Remapeo, macros, copias y restauración todavía no están disponibles.
        </div>
    {/if}

    {#if section==='lighting'||section==='keys'}
      <section
        class="keyboard-card"
        class:stealth-board={stealthCaps}
        class:effect-wave={section==='lighting'&&lightTab==='effects'&&[3,4,5,10,11,12,15].includes(mode)}
        class:effect-breathe={section==='lighting'&&lightTab==='effects'&&[2,6,16,17,18].includes(mode)}
        style:--board-brightness={section==='lighting'&&lightTab==='effects'?0.25+(brightness/4)*0.75:1}
        aria-label={'Distribución real de '+(settings?.model_name??'X85 Pro')}
      >
        <div class="stage-bar">
          {#if section==='lighting'&&lightTab==='perkey'}
            <div class="group-buttons">
              <button disabled={busy||!settings} onclick={()=>group('all')}>Todas ({layout.length})</button>
              <button disabled={busy||!settings} onclick={()=>group('wasd')}>WASD</button>
              {#if layout.some(k=>k.code.startsWith('Arrow'))}
                <button disabled={busy||!settings} onclick={()=>group('arrows')}>Flechas</button>
              {/if}
              {#if layout.some(k=>/^F\d+$/.test(k.code))}
                <button disabled={busy||!settings} onclick={()=>group('function')}>Fila F</button>
              {/if}
              <button disabled={busy||!settings} onclick={()=>group('numbers')}>1–0</button>
              <button disabled={busy} onclick={()=>selected=[]}>Ninguna</button>
            </div>
          {:else if section==='lighting'}
            <span class="stage-hint">Efecto: <strong>{effects[mode]??'Personalizado'}</strong></span>
          {:else}
            <span class="stage-hint">Haz clic en cualquier tecla para asignarle una función</span>
          {/if}

          <div class="stage-right">
            {#if section==='lighting'&&lightTab==='perkey'}
              <button
                class="chip-toggle"
                class:active={paintOnClick}
                disabled={busy||!settings}
                onclick={()=>paintOnClick=!paintOnClick}
                title="Pinta automáticamente al hacer clic o arrastrar"
              >
                <i class="swatch-dot" style:background={brush}></i>
                Pintar al tocar
              </button>
            {/if}
            <button
              class="chip-toggle"
              class:active={stealthCaps}
              onclick={()=>stealthCaps=!stealthCaps}
            >
              {stealthCaps?'Keycaps: Stealth':'Keycaps: Original'}
            </button>
          </div>
        </div>

        <div class="board-viewport">
          <div class="board">
            {#each layout as key}
              {@const isSelected = section==='lighting'&&lightTab==='perkey'?selected.includes(key.slot):section==='keys'&&keySlot===key.slot}
              {@const led = displayLedForKey(key)}
              <button
                class="physical-key"
                class:selected={isSelected}
                class:remapped={section==='keys'&&isRemapped(key)}
                class:accent={['Escape','Enter','Space','ArrowLeft','ArrowRight','ArrowUp','ArrowDown'].includes(key.code)}
                class:dark={['F5','F6','F7','F8','Tab','CapsLock','ShiftLeft','ShiftRight','ControlLeft','ControlRight','MetaLeft','AltLeft','AltRight','Fn','Delete'].includes(key.code)}
                style:left={(key.x+15)/8+'%'}
                style:top={(key.y+10)/3.3+'%'}
                style:width={key.width/8+'%'}
                style:height={key.height/3.3+'%'}
                style:--led={led}
                disabled={!settings||busy||(section==='lighting'&&lightTab==='effects')}
                onpointerdown={()=>{isDragging=true;}}
                onpointerenter={()=>handleKeyHover(key.slot)}
                onclick={e=>chooseKey(key.slot,e.shiftKey)}
                aria-label={'Tecla '+(key.label||'Espacio')}
                aria-pressed={isSelected}
                title={(key.label||'Espacio')+(section==='keys'?' → '+actionLabel(key.slot):'')}
              >
                <span class="key-top">
                  <span class="key-legend">{key.label}</span>
                  {#if section==='keys'&&matrix.length===512}
                    <small>{actionLabel(key.slot)!==key.label?actionLabel(key.slot):''}</small>
                  {/if}
                </span>
                <i></i>
              </button>
            {/each}

            {#if hasKnob}
              <div class="knob" class:knob-65={!hasScreen} title="Perilla de volumen"><i></i></div>
            {/if}

            {#if hasScreen}
              <button
                class="mini-screen"
                title="Configurar pantalla TFT"
                aria-label="Abrir configuración de pantalla"
                onclick={()=>navigate('screen')}
                disabled={busy}
              >
                {#if screenUrl}
                  <img src={screenUrl} alt="Vista previa de pantalla"/>
                {:else}
                  <span>{settings?.model_name??'X85'}</span>
                  <strong>23:20</strong>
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
              <input type="color" aria-label="Color para las teclas seleccionadas" bind:value={brush} disabled={busy||!settings} onchange={()=>paint(brush)}/>
              <code>{brush.toUpperCase()}</code>
            </div>
            <div class="swatches">
              {#each swatches as c}
                <button
                  class:active-swatch={brush.toLowerCase()===c}
                  style:background={c}
                  style:--swatch-glow={c}
                  title={c}
                  aria-label={'Pintar selección '+c}
                  disabled={!settings||busy}
                  onclick={()=>{brush=c;if(selected.length)paint(c);}}
                ></button>
              {/each}
            </div>
            <button class="button secondary compact" disabled={!settings||busy||!selected.length} onclick={()=>paint()}>
              Pintar ({selected.length})
            </button>
          </div>

          <div class="dock-divider"></div>

          <div class="dock-section palettes-wrap">
            <span class="dock-label">PALETAS</span>
            <div class="palette-grid">
              {#each palettes as p,i}
                <button class="palette" disabled={!settings||busy} onclick={()=>palette(i)} title={'Aplicar paleta '+p.name}>
                  <span class="palette-colors">
                    {#each p.colors as c}<i style:background={c}></i>{/each}
                  </span>
                  <span>{p.name}</span>
                </button>
              {/each}
            </div>
          </div>

          <div class="dock-actions">
            <button class="button secondary" disabled={!settings||busy||!capabilities.lighting_readback} onclick={undo}>Deshacer</button>
            <button class="button primary" disabled={!settings||busy||!dirtyColors} onclick={saveColors}>
              {busy?'Guardando…':'Guardar en el teclado'}
            </button>
          </div>
        </div>
      {:else}
        <section class="panel compact-panel">
          <div class="effects-grid">
            <div>
              <label for="effect">Efecto</label>
              <select id="effect" bind:value={mode} disabled={!settings||busy} onchange={saveGlobal}>
                {#each effects as e,i}<option value={i}>{e}</option>{/each}
              </select>
              <div class="quick-effects">
                {#each [1,2,4,8,13,15] as preset}
                  <button
                    type="button"
                    class="effect-chip"
                    class:chosen={mode===preset}
                    disabled={!settings||busy}
                    onclick={()=>{mode=preset;saveGlobal();}}
                  >
                    {effects[preset]}
                  </button>
                {/each}
              </div>
            </div>

            <div>
              <label for="rainbow">Color del efecto</label>
              <div class="effect-color-row">
                <label class="mod-chip" class:checked={rainbow} for="rainbow">
                  <input id="rainbow" type="checkbox" bind:checked={rainbow} disabled={!settings||busy} onchange={saveGlobal}/>
                  Multicolor
                </label>
                <input type="color" aria-label="Color del efecto" bind:value={effectColor} disabled={!settings||busy||rainbow} onchange={saveGlobal}/>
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
              <label for="brightness">Brillo <span>{brightness} / 4</span></label>
              <input id="brightness" type="range" min="0" max="4" bind:value={brightness} disabled={!settings||busy} onchange={saveGlobal}/>
              <div class="level-bars" aria-hidden="true">
                {#each [1,2,3,4] as s}<span class:lit={brightness>=s}></span>{/each}
              </div>
            </div>

            <div>
              <label for="speed">Velocidad <span>{speed} / 4</span></label>
              <input id="speed" type="range" min="0" max="4" bind:value={speed} disabled={!settings||busy} onchange={saveGlobal}/>
              <div class="level-bars" aria-hidden="true">
                {#each [1,2,3,4] as s}<span class:lit={speed>=s}></span>{/each}
              </div>
            </div>
          </div>

          <div class="panel-actions">
            <button class="button secondary" disabled={!settings||busy||!lightChanged||!capabilities.lighting_readback} onclick={restoreGlobal}>Restaurar inicial</button>
            <button class="button primary" disabled={!settings||busy} onclick={saveGlobal}>{busy?'Aplicando…':'Aplicar efecto'}</button>
          </div>
        </section>
      {/if}

    {:else if section==='keys'}
      <section class="panel key-dock">
        <div class="selected-key-card">
          <div class="selected-cap">{layout.find(k=>k.slot===keySlot)?.label||'Espacio'}</div>
          <div>
            <span class="dock-label">{layout.find(k=>k.slot===keySlot)?.code} · {fnLayer?'CAPA FN':'PRINCIPAL'}</span>
            <strong>{actionLabel(keySlot)||'Sin leer'}</strong>
          </div>
        </div>

        <div class="key-controls">
          <div>
            <label for="action-type">Función</label>
            <select id="action-type" bind:value={actionType} disabled={busy||!settings}>
              <option value="key">Tecla</option>
              <option value="shortcut">Atajo de teclado</option>
              <option value="media">Multimedia</option>
              <option value="mouse">Botón del ratón</option>
              <option value="macro">Macro</option>
              <option value="disabled">Sin función</option>
            </select>
          </div>

          <div>
            {#if actionType==='key'||actionType==='shortcut'}
              <label for="target-key">Tecla de destino</label>
              <select id="target-key" bind:value={target} disabled={busy||!settings}>
                {#each keyOptions as k}<option value={k.id}>{k.label}</option>{/each}
              </select>
            {:else if actionType==='media'}
              <label for="media">Acción multimedia</label>
              <select id="media" bind:value={media}>
                {#each mediaKeys as k}<option value={k.id}>{k.label}</option>{/each}
              </select>
            {:else if actionType==='mouse'}
              <label for="mouse">Botón</label>
              <select id="mouse" bind:value={mouse}>
                <option value={240}>Izquierdo</option>
                <option value={241}>Derecho</option>
                <option value={242}>Central</option>
                <option value={243}>Atrás</option>
                <option value={244}>Adelante</option>
              </select>
            {:else if actionType==='macro'}
              <label for="assign-macro">Macro guardada</label>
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
              <label for="playback">Reproducción</label>
              <select id="playback" bind:value={playback}>
                <option value={0}>Repeticiones</option>
                <option value={1}>Alternar on/off</option>
                <option value={2}>Mientras se pulsa</option>
              </select>
            </div>
          {/if}
        </div>

        <div class="dock-actions">
          <button class="button secondary" disabled={busy||!settings||!capabilities.lighting_readback} onclick={undo}>Deshacer</button>
          <button class="button primary" disabled={busy||!settings||matrix.length!==512||(keySlot===fnSlot&&!fnLayer)} onclick={saveKey}>
            {busy?'Guardando…':'Guardar asignación'}
          </button>
        </div>
      </section>

    {:else if section==='macros'}
      <div class="macro-toolbar panel">
        <div>
          <label for="macro-slot">Ranura</label>
          <select id="macro-slot" bind:value={macroIndex} disabled={busy||recording} onchange={()=>run(loadSection)}>
            {#each Array.from({length:50},(_,i)=>i) as i}
              <option value={i}>Macro {String(i+1).padStart(2,'0')}</option>
            {/each}
          </select>
        </div>
        <div>
          <label for="repeat">Repeticiones</label>
          <input id="repeat" type="number" min="1" max="65535" bind:value={repeat} disabled={busy||recording}/>
        </div>
        <div class="memory">
          <strong>{macroBytes} <span>/ 256 B</span></strong>
          <progress value={macroBytes} max="256" aria-label="Memoria utilizada por la macro"></progress>
        </div>
        <button class="button secondary" disabled={busy||recording} onclick={()=>{events=[];macroEditable=true;}}>Limpiar</button>
      </div>

      {#if !macroEditable}
        <div class="notice error">Macro con formato nativo. Usa Limpiar para reemplazarla.</div>
      {/if}

      <section class="panel">
        <div class="macro-record-bar">
          <button
            class="button"
            class:recording
            disabled={busy||!settings||!macroEditable}
            onpointerdown={e=>{if(recording)e.preventDefault();}}
            onclick={()=>{if(recording)stopRecording();else{recording=true;recordTime=performance.now();document.getElementById('record-area')?.focus();}}}
          >
            {recording?'■ Detener':'● Grabar teclas'}
          </button>
          <input
            id="record-area"
            class="record-input"
            aria-label="Zona de grabación de macro"
            readonly
            placeholder={recording?'Pulsa las teclas ahora…':'Pulsa Grabar o añade teclas manualmente abajo'}
            onkeydown={e=>recordKey(e,true)}
            onkeyup={e=>recordKey(e,false)}
            onblur={()=>{if(recording)stopRecording();}}
            class:recording
          />
          <div class="add-event">
            <select aria-label="Tecla para añadir a la macro" bind:value={newKey} disabled={recording||busy||!macroEditable}>
              {#each keyOptions as k}<option value={k.id}>{k.label}</option>{/each}
            </select>
            <button class="button secondary" disabled={recording||busy||!settings||!macroEditable} onclick={addKeystroke}>+ Añadir</button>
          </div>
        </div>

        {#if events.length}
          <div class="event-table">
            <div class="event-head">
              <span>#</span>
              <span>Tecla</span>
              <span>Acción</span>
              <span>Espera (ms)</span>
              <span></span>
            </div>
            {#each events as e,i}
              <div class="event-row">
                <span class="event-index">{String(i+1).padStart(2,'0')}</span>
                <select aria-label={'Tecla evento '+(i+1)} bind:value={e.code} disabled={recording||busy||!macroEditable}>
                  {#each keyOptions as k}<option value={k.id}>{k.label}</option>{/each}
                  {#each [240,241,242,243,244] as c}<option value={c}>Ratón {c-239}</option>{/each}
                </select>
                <select aria-label={'Acción evento '+(i+1)} bind:value={e.down} disabled={recording||busy||!macroEditable}>
                  <option value={true}>Pulsar ↓</option>
                  <option value={false}>Soltar ↑</option>
                </select>
                <input type="number" min="0" max="65535" aria-label={'Espera evento '+(i+1)} bind:value={e.delay} disabled={recording||busy||!macroEditable}/>
                <button class="icon-button danger" aria-label={'Eliminar evento '+(i+1)} disabled={recording||busy||!macroEditable} onclick={()=>events=events.filter((_,j)=>j!==i)}>×</button>
              </div>
            {/each}
          </div>
        {:else}
          <div class="empty-sequence">
            <strong>Sin eventos en esta ranura</strong>
          </div>
        {/if}

        <div class="panel-actions">
          <button class="button secondary" disabled={busy||recording||!settings||!capabilities.lighting_readback} onclick={undo}>Deshacer</button>
          <button class="button primary" disabled={!settings||busy||recording||!macroEditable||macroBytes>256} onclick={saveMacro}>
            {busy?'Guardando…':'Guardar macro en el teclado'}
          </button>
        </div>
      </section>

    {:else if section==='screen'&&hasScreen}
      <div class="screen-grid">
        <section class="panel screen-preview">
          <div class="screen-housing">
            <div class="screen-display">
              {#if screenUrl}
                <img src={screenUrl} alt="Vista previa de imagen seleccionada"/>
              {:else}
                <span>{settings?.vendor?.toUpperCase()??'ATTACK SHARK'}</span>
                <strong>23:20</strong>
                <small>{settings?.model_name??'X85 PRO'}</small>
              {/if}
            </div>
          </div>
          <p>TFT 128 × 128 px</p>
          <button class="button secondary compact" disabled={!settings||busy} onclick={clock}>Sincronizar reloj</button>
        </section>

        <section class="panel">
          <label class="file-drop" for="screen-file">
            <span>↥</span>
            <strong>{screenName||'Seleccionar PNG, JPG o GIF (máx. 5 MB)'}</strong>
          </label>
          <input id="screen-file" class="file-input" type="file" accept="image/png,image/jpeg,image/gif" disabled={busy} onchange={chooseFile}/>
          <div class="field-row">
            <div>
              <label for="screen-slot">Ranura</label>
              <select id="screen-slot" bind:value={screenSlot} disabled={busy}>
                {#each [0,1,2,3,4] as i}<option value={i}>Imagen {i+1}</option>{/each}
              </select>
            </div>
            <div>
              <label for="frame-delay">Intervalo GIF (1–255)</label>
              <input id="frame-delay" type="number" min="1" max="255" bind:value={frameDelay} disabled={busy}/>
            </div>
          </div>
          {#if uploading}
            <progress value={progress} max="100" aria-label="Progreso del envío a pantalla"></progress>
          {/if}
          <div class="panel-actions">
            <button class="button primary" disabled={!settings||busy||!screenBytes.length} onclick={upload}>
              {uploading?`Enviando ${progress}%…`:'Enviar a la pantalla'}
            </button>
          </div>
        </section>
      </div>

    {:else}
      <div class="device-grid">
        <section class="panel">
          <h2>Hardware</h2>
          <dl>
            <div><dt>Modelo</dt><dd>{settings?`${settings.vendor} ${settings.model_name}`:'Attack Shark X85 Pro'}</dd></div>
            <div><dt>Firmware</dt><dd class="mono">{settings?.firmware??'—'}</dd></div>
            <div><dt>Perfil activo</dt><dd class="mono">{settings?(settings.profile+1)+' / 3':'—'}</dd></div>
            <div><dt>Debounce</dt><dd class="mono">{settings?.debounce??'—'} ms</dd></div>
            <div><dt>ID / USB</dt><dd class="mono">{settings?`${settings.usb_id} · ID ${settings.device_id}`:'3151:4015 · ID 1724'}</dd></div>
          </dl>
        </section>

        <section class="panel device-actions-card">
          <h2>Copias de seguridad</h2>
          <div class="action-row">
            <div>
              <strong>Exportar configuración</strong>
              <small>{capabilities.lighting_readback?"Mapas de teclas, capa Fn, colores y macros":"La lectura de configuración del GK61X aún no está implementada"}</small>
            </div>
            <button class="button primary" disabled={!settings||busy||!capabilities.lighting_readback} onclick={exportCopy}>Guardar copia local</button>
          </div>
          <hr/>
          <div class="action-row">
            <div>
              <strong>Restaurar estado previo</strong>
              <small>{capabilities.lighting_readback?"Solo copias identificadas de este teclado. Sin número de serie, se limitan a esta ejecución.":"No hay estado previo leído del GK61X para restaurar"}</small>
            </div>
            <button class="button secondary" disabled={!settings||busy||!capabilities.lighting_readback} onclick={undo}>Restaurar último cambio</button>
          </div>
        </section>
      </div>
    {/if}
  </main>
</div>
{/if}
