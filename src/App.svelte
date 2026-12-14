<script lang="ts">
import ToastNotice from './ToastNotice.svelte';
import ErrorAlert from './ErrorAlert.svelte';
import AlertHost from './AlertHost.svelte';
import DiagnosticHost from './DiagnosticHost.svelte';
import ConsoleIcon from './ConsoleIcon.svelte';
import ConsoleBar from './ConsoleBar.svelte';
import AppFooter from './AppFooter.svelte';
import DeviceHub from './DeviceHub.svelte';
import KeyboardBoard from './KeyboardBoard.svelte';
import LightingPanel from './LightingPanel.svelte';
import KeyAssignPanel from './KeyAssignPanel.svelte';
import MacroEditor from './MacroEditor.svelte';
import ScreenPanel from './ScreenPanel.svelte';
import DeviceInfoPanel from './DeviceInfoPanel.svelte';
import HeadsetWorkspace from './HeadsetWorkspace.svelte';
import MouseWorkspace from './MouseWorkspace.svelte';
import {onMount} from 'svelte';
import {invoke} from '@tauri-apps/api/core';
import {listen} from '@tauri-apps/api/event';
import {type Headset,demoHeadset} from './headset';
import {type MouseDevice,type MouseDiscovery,demoMice,readMouseColor,MOUSE_COLOR_KEY} from './mouse';
import {translate, readLocale, LOCALE_STORAGE_KEY, type Locale} from './i18n';
import type {ConnectedDevice} from './devices';
import {canUseSection} from './capabilities';
import {demoDevices} from './keyboard';
import {UiStatus} from './ui-status.svelte';
import {KeyboardSession} from './keyboard-session.svelte';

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
let devices=$state<ConnectedDevice[]>([]),deviceDiscoveryError=$state('');
let headsets=$state<Headset[]>([]),selectedHeadset=$state<Headset|null>(null),headsetError=$state('');
let mice=$state<MouseDevice[]>([]),mouseServiceError=$state(''),selectedMouse=$state<MouseDevice|null>(null),mouseReadOnly=$state(false);
let mouseColor=$state(readMouseColor());
$effect(()=>{try{localStorage.setItem(MOUSE_COLOR_KEY,mouseColor);}catch{}});
let deviceSearch=$state('');

const status=new UiStatus(t);
const kb=new KeyboardSession({
  t,status,desktop,urlPreview,developmentMode,
  scanDevices:silent=>scanDevices(silent),
  connectedKeyboards:()=>devices,
  setConnectedKeyboards:found=>{devices=found;},
  isOpen:()=>view==='workspace',
  show:()=>{view='workspace';},
  leave:()=>backToHub()
});
const screen=kb.screen;
const readback=$derived(kb.capabilities.lighting_readback);
const locked=$derived(status.busy||kb.recording);

let scanInFlight:Promise<void>|null=null;
function scanDevices(silent=false):Promise<void>{
  if(scanInFlight)return scanInFlight;
  if(status.busy&&!silent)return Promise.resolve();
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

function openMouse(device:MouseDevice,readOnly=false){if(status.busy)return;mouseReadOnly=readOnly;selectedMouse=device;view='mouse';}
function openHeadset(headset:Headset){selectedHeadset=headset;view='headset';}
function backToHub(){
  if(locked)return;
  kb.close();
  status.clear();
  view='hub';
  scanDevices(true);
}

onMount(()=>{
  const updateClock=()=>{currentTime=new Date();};
  updateClock();
  const clockTimer=window.setInterval(updateClock,1000);
  window.addEventListener('focus',updateClock);
  document.addEventListener('visibilitychange',updateClock);
  scanDevices(true);
  const poll=window.setInterval(()=>{if(view==='hub'&&!status.busy)void scanDevices(true);else if(view==='workspace')void kb.checkConnection();},2500);
  const stopDrag=()=>{kb.isDragging=false;};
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
});
</script>

<svelte:head><title>ZeroKey · {view==='hub'?t("Dispositivos"):view==='headset'?(selectedHeadset?.name??'HyperX'):view==='mouse'?(selectedMouse?.name??'Superlight'):(kb.settings?.model_name??t("Configurador"))}</title></svelte:head>

<DiagnosticHost {locale}/>
<AlertHost {locale}/>
<ErrorAlert message={status.error} title="ZeroKey" action={kb.canUndo&&readback?kb.undo:view==='hub'?async()=>{status.error='';await scanDevices();}:undefined} actionLabel={kb.canUndo&&readback?'Deshacer':'Reintentar'} actionDisabled={status.busy}/>
<ErrorAlert message={deviceDiscoveryError} title="Detección de teclados" action={async()=>{deviceDiscoveryError='';await scanDevices();}}/>
<ErrorAlert message={headsetError} title="Audífono" action={async()=>{headsetError='';await scanDevices();}}/>
<ErrorAlert message={mouseServiceError} title="Detección de ratones" details={mouseServiceError.toLowerCase().includes('ratbag')?'Fedora: sudo dnf install libratbag-ratbagd\nDebian / Ubuntu: sudo apt install ratbagd':''} action={async()=>{mouseServiceError='';await scanDevices();}}/>
<ErrorAlert message={kb.needsUsbPermission?'Linux bloquea el acceso directo por USB hasta autorizar el dispositivo.':''} title="Acceso USB" severity="warning" action={kb.authorizeUsb} actionLabel="Habilitar acceso USB" actionDisabled={status.busy}/>
<ErrorAlert message={kb.g513SaveError} title="Distribución física" severity="warning" action={kb.persistG513Layout}/>
<ToastNotice message={status.message}/>
<ConsoleBar bind:locale {view} {devices} {mice} {headsets} settings={kb.settings} {selectedMouse} {selectedHeadset} disabled={locked}
  onhub={backToHub} onopenkeyboard={dev=>kb.open(dev)} onopenmouse={dev=>openMouse(dev)} onopenheadset={openHeadset}/>

{#if view === 'hub'}
  <DeviceHub {locale} bind:deviceSearch {devices} {mice} {headsets} {mouseColor} showDisconnected={developmentMode} busy={status.busy}
    onopenkeyboard={kb.open} onopenmouse={openMouse} onopenheadset={openHeadset}/>
{:else if view==='headset'&&selectedHeadset}
  {#key selectedHeadset.id}<HeadsetWorkspace device={selectedHeadset} bind:locale onback={backToHub} preview={urlPreview||!desktop}/>{/key}
{:else if view==='mouse'&&selectedMouse}
  {#key selectedMouse.identity.path}<MouseWorkspace device={selectedMouse} bind:locale bind:color={mouseColor} onback={backToHub} preview={mouseReadOnly||urlPreview||!desktop} readOnly={mouseReadOnly}/>{/key}
{:else}
<div class="shell">
  <aside>
    <button class="device-switch-btn" onclick={backToHub} disabled={locked} aria-label={t("Cambiar de teclado")} title={t("Cambiar de teclado")}>
      <span class="back-arrow"><ConsoleIcon name="arrow-left"/></span>
      <i class="online-dot" class:offline-dot={kb.virtualMode||kb.offlineMode}></i>
      <strong>{kb.settings?.model_name??t("Dispositivos")}</strong>
    </button>

    <nav aria-label={t("Personalización")}>
      {#each kb.tabs as tab}
        <button aria-label={t(tab.label)} aria-current={kb.section===tab.id?'page':undefined} class:active={kb.section===tab.id} disabled={locked||!canUseSection(kb.capabilities,tab.id)} title={!canUseSection(kb.capabilities,tab.id)?t("Esta función todavía no está implementada para este teclado"):undefined} onclick={()=>kb.navigate(tab.id)}>
          <span class="nav-icon" aria-hidden="true"><ConsoleIcon name={tab.id==='keys'?'keyboard':tab.id==='lighting'?'lighting':tab.id==='macros'?'macros':tab.id==='screen'?'screen':'device'}/></span>
          <span class="rail-label">{t(tab.label??'')}</span>
          {#if kb.section===tab.id}<b></b>{/if}
        </button>
      {/each}
    </nav>
  </aside>

  <main>
    <header>
      <div class="header-left">
        <h1>{t(kb.tabs.find(tab=>tab.id===kb.section)?.label??'')}</h1>

        {#if kb.section==='lighting'}
          <div class="segmented" role="group" aria-label={t("Vista")}>
            <button class:chosen={kb.lightTab==='effects'} aria-pressed={kb.lightTab==='effects'} disabled={locked} onclick={()=>kb.lightTab='effects'}>{t("Efectos")}</button>
            <button class:chosen={kb.lightTab==='perkey'} aria-pressed={kb.lightTab==='perkey'} disabled={locked} onclick={()=>kb.lightTab='perkey'}>{t("Por tecla")}</button>
          </div>
        {:else if kb.section==='keys'}
          <div class="segmented" role="group" aria-label={t("Vista")}>
            <button class:chosen={!kb.fnLayer} aria-pressed={!kb.fnLayer} disabled={locked} onclick={()=>kb.setFnLayer(false)}>{t("Principal")}</button>
            <button class:chosen={kb.fnLayer} aria-pressed={kb.fnLayer} disabled={locked} onclick={()=>kb.setFnLayer(true)}>{t("Capa Fn")}</button>
          </div>
        {/if}
      </div>

      <div class="header-actions">
        {#if !kb.isG513}<div class="profiles" aria-label={t("Perfil del teclado")}>
          <span>{t("PERFIL")}</span>
          {#each [0,1,2] as p}
            <button
              class:chosen={kb.settings?.profile===p}
              disabled={!kb.settings||locked||kb.offlineMode}
              onclick={()=>kb.changeProfile(p)}
              aria-label={t("Activar perfil ")+(p+1)}
              aria-pressed={kb.settings?.profile===p}
            >
              {String(p+1).padStart(2,'0')}
            </button>
          {/each}
        </div>{/if}
      </div>
    </header>

    <fieldset class="device-settings" class:console-editor={kb.section==='lighting'||kb.section==='keys'} class:console-macros={kb.section==='macros'} class:console-screen={kb.section==='screen'} disabled={kb.offlineMode} aria-label={t('Device settings')}>

    {#if kb.section==='lighting'||kb.section==='keys'}
      <KeyboardBoard {locale} bind:photoView={kb.photoView} bind:stealthCaps={kb.stealthCaps} bind:paintOnClick={kb.paintOnClick}
        section={kb.section} lightTab={kb.lightTab} mode={kb.mode} brightness={kb.brightness} brush={kb.brush} layout={kb.layout} selected={kb.selected} keySlot={kb.keySlot}
        hasMatrix={kb.matrix.length===512} settings={kb.settings} busy={status.busy}
        isG513={kb.isG513} hasPhoto={kb.hasPhoto} g513Variant={kb.g513Variant} g513LayoutConfirmed={kb.g513LayoutConfirmed} g513LayoutSaved={kb.g513LayoutSaved}
        hasKnob={kb.hasKnob} hasScreen={kb.hasScreen}
        screenPreviewUrl={screen.previewUrl} screenPreviewPlacement={screen.previewPlacement} {currentTime} {localTime}
        ledFor={kb.ledFor} actionLabel={kb.actionLabel} isRemapped={kb.isRemapped}
        onchooseg513layout={kb.chooseG513Layout} ongroup={kb.group} onclearselection={()=>kb.selected=[]}
        onkeydown={kb.startKeyDrag} onkeyhover={kb.hoverKey} onkeyclick={kb.chooseKey} onopenscreen={()=>kb.navigate('screen')}/>
    {/if}

    {#if kb.section==='lighting'}
      <LightingPanel {locale} lightTab={kb.lightTab} bind:brush={kb.brush} bind:mode={kb.mode} bind:rainbow={kb.rainbow} bind:effectColor={kb.effectColor} bind:brightness={kb.brightness} bind:speed={kb.speed}
        isG513={kb.isG513} selectedCount={kb.selected.length} hasSettings={!!kb.settings} busy={status.busy} {readback} dirtyColors={kb.dirtyColors} lightChanged={kb.lightChanged}
        onpaint={kb.paint} onpalette={kb.palette} onsavecolors={kb.saveColors} onsaveglobal={kb.saveGlobal} onrestore={kb.restoreGlobal} onundo={kb.undo}/>

    {:else if kb.section==='keys'}
      <KeyAssignPanel {locale} bind:actionType={kb.actionType} bind:target={kb.target} bind:modifiers={kb.modifiers} bind:media={kb.media} bind:mouse={kb.mouse} bind:assignMacro={kb.assignMacro} bind:playback={kb.playback}
        selectedKey={kb.layout.find(k=>k.slot===kb.keySlot)} fnLayer={kb.fnLayer} actionLabel={kb.actionLabel(kb.keySlot)} keyOptions={kb.keyOptions} hasSettings={!!kb.settings} busy={status.busy}
        {readback} canSave={kb.matrix.length===512&&!(kb.keySlot===kb.fnSlot&&!kb.fnLayer)} onsave={kb.saveKey} onundo={kb.undo}/>

    {:else if kb.section==='macros'}
      <MacroEditor {locale} bind:events={kb.events} bind:repeat={kb.repeat} bind:macroIndex={kb.macroIndex} bind:macroEditable={kb.macroEditable} bind:recording={kb.recording}
        keyOptions={kb.keyOptions} hasSettings={!!kb.settings} busy={status.busy} {readback}
        onslotchange={()=>status.run(kb.loadSection)} onsave={kb.saveMacro} onundo={kb.undo}/>

    {:else if kb.section==='screen'&&kb.hasScreen}
      <ScreenPanel {locale} {screen} settings={kb.settings} busy={status.busy} {currentTime} {localTime}
        onselectslot={kb.selectScreenSlot} onfile={kb.chooseFile} onupload={kb.upload} onclock={kb.syncClock}/>

    {:else}
      <DeviceInfoPanel {locale} settings={kb.settings} spec={kb.spec} capabilities={kb.capabilities} hasScreen={kb.hasScreen} busy={status.busy} onexport={kb.exportCopy} onundo={kb.undo}/>
    {/if}
    </fieldset>
  </main>
</div>
{/if}

<AppFooter {locale} onerror={text=>{status.error=text;}}/>
