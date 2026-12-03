<script lang="ts">
import {onMount} from 'svelte';
import {invoke} from '@tauri-apps/api/core';
import HeaderTools from './HeaderTools.svelte';
import HeadsetImage from './HeadsetImage.svelte';
import HeadsetAudio from './HeadsetAudio.svelte';
import HeadsetDsp from './HeadsetDsp.svelte';
import HeadsetToggle from './HeadsetToggle.svelte';
import {translate,type Locale} from './i18n';
import {type Headset,type DspState,type HeadsetSnapshot,type Reading,type HardwareChange,hardwareErrorLabel,demoHeadsetSnapshot,freshValue,headsetConnectionLabel,headsetErrorLabel} from './headset';
let {device,locale=$bindable('en'),onback,preview=false}:{device:Headset;locale:Locale;onback:()=>void;preview?:boolean}=$props();
let snapshot=$state<HeadsetSnapshot|null>(null),busy=$state(false),error=$state(''),clock=$state(Date.now()),hardwareBusy=$state(false),hardwareError=$state<{code:string;detail:string}|null>(null);
let demoPrevious:boolean|null=null;
let section=$state<'device'|'sound'|'details'>('device'),previewDsp=$state<DspState|null>(null);
const tabs=[{id:'device',label:'Dispositivo',icon:'⚙'},{id:'sound',label:'Ajustes de sonido',icon:'♫'},{id:'details',label:'Detalles del estado',icon:'◉'}] as const;
const heading=$derived(t(tabs.find(tab=>tab.id===section)!.label));
let content:HTMLDivElement;
function selectSection(next:typeof section){section=next;if(content)content.scrollTop=0;}
let token:number|null=null,disposed=false,polling=false;
function t(s:string){return translate(locale,s);}
const connection=$derived(headsetConnectionLabel(snapshot,clock));
const permissionNeeded=$derived(snapshot?.error?.code==='permission');
const powered=$derived(snapshot?.connection==='connected'?freshValue(snapshot.status.powered,clock):null);
const battery=$derived(snapshot?.connection==='connected'&&powered!==false?freshValue(snapshot.status.battery,clock):null);
const fields=$derived([
 {key:'muted',label:'Micrófono físico',reading:snapshot?.status.muted},
 {key:'monitoring',label:'Escucha del micrófono',reading:snapshot?.status.monitoring},
 {key:'surround',label:'Sonido envolvente 7.1',reading:snapshot?.status.surround}
]);
function controlValue(reading:Reading<boolean>|null|undefined){return snapshot?.connection==='connected'&&powered===true?freshValue(reading,clock):null;}
async function changeHardware(change:HardwareChange){
 if(hardwareBusy||(!preview&&token===null))return;hardwareBusy=true;hardwareError=null;
 try{
  let next:HeadsetSnapshot;
  if(preview){
   next=structuredClone($state.snapshot(snapshot??demoHeadsetSnapshot()));const before=next.status.surround?.value??false;
   if(change.kind==='surround'){demoPrevious=before;next.status.surround={value:change.enabled,observed_at:Date.now()};next.can_undo_surround=true;}
   else if(demoPrevious!==null){next.status.surround={value:demoPrevious,observed_at:Date.now()};demoPrevious=null;next.can_undo_surround=false;}
  }else next=await invoke<HeadsetSnapshot>('apply_headset_control',{token,change});
  if(!disposed){snapshot=next;}
 }catch(e){if(!disposed)hardwareError=typeof e==='object'&&e!==null&&'code' in e?e as {code:string;detail:string}:{code:'transport',detail:String(e)};}
 finally{if(!disposed){hardwareBusy=false;if(!preview)void poll();}}
}
function fieldValue(key:string,reading:Reading<boolean>|null|undefined){const value=controlValue(reading);if(value===null)return t('Sin datos');if(key==='muted')return t(value?'Silenciado':'Activo');return t(key==='monitoring'?(value?'Activada':'Desactivada'):(value?'Activado':'Desactivado'));}
function mixValue(reading:Reading<number>|null|undefined){const value=snapshot?.connection==='connected'&&powered!==false?freshValue(reading,clock):null;return value===null?t('Sin datos'):value===-128?t('Silenciado'):value+' dB';}
function timeLabel(time:number|null|undefined){return time?new Date(time).toLocaleTimeString(locale,{hour:'2-digit',minute:'2-digit',second:'2-digit'}):'—';}

async function poll(refresh=false){
 if(disposed||polling)return;polling=true;if(refresh)busy=true;
 try {
  if(preview){const next=demoHeadsetSnapshot();if(snapshot){next.status.surround={value:snapshot.status.surround?.value??false,observed_at:Date.now()};next.can_undo_surround=snapshot.can_undo_surround;}snapshot=next;return;}
  if(token===null){const next=await invoke<number>('start_headset_monitor',{id:device.id});if(disposed){await invoke('stop_headset_monitor',{token:next});return;}token=next;}
  try{const next=await invoke<HeadsetSnapshot>('headset_status',{token,refresh});if(!disposed){snapshot=next;error='';}}
  catch(e){token=null;throw e;}
 }catch(e){if(!disposed){snapshot=null;error=String(e);}}
 finally{polling=false;if(!disposed)busy=false;}
}
async function authorize(){
 if(busy)return;busy=true;error='';
 try{await invoke('grant_usb_access');await poll(true);}catch(e){if(!disposed)error=String(e);}finally{if(!disposed)busy=false;}
}
onMount(()=>{
 void poll();const timer=setInterval(()=>{clock=Date.now();void poll();},1000);
 const focus=()=>void poll();window.addEventListener('focus',focus);
 return()=>{disposed=true;clearInterval(timer);window.removeEventListener('focus',focus);if(token!==null)void invoke('stop_headset_monitor',{token}).catch(()=>{});};
});
</script>
<div class="shell headset-workspace">
 <aside>
  <div class="brand"><span class="brand-mark" aria-hidden="true">Z</span><strong>ZERO<span>KEY</span></strong></div>
  <button class="device-switch-btn" onclick={onback} title={t('Switch device')}><span class="back-arrow">‹</span><strong>{t('Mis dispositivos')}</strong></button>
  <nav aria-label={t('Audífono')}>
   {#each tabs as tab}<button class:active={section===tab.id} aria-current={section===tab.id?'page':undefined} onclick={()=>selectSection(tab.id)}><span class="nav-icon" aria-hidden="true">{tab.icon}</span><span>{t(tab.label)}</span>{#if section===tab.id}<b></b>{/if}</button>{/each}
  </nav>

 </aside>
 <main>
  <header><div class="header-left"><h1>{heading}</h1></div><div class="header-actions"><HeaderTools bind:locale onerror={message=>error=message}/></div></header>
  <!-- svelte-ignore a11y_no_noninteractive_tabindex (Scrollable region needs keyboard focus for scrolling.) -->
  <div class="headset-content" bind:this={content} role="region" aria-label={t('Contenido del dispositivo')} tabindex="0">
  {#if preview}<div class="notice capability-note headset-notice" role="status">{t('Vista previa: datos de ejemplo.')}</div>{/if}
  {#if error}<div class="notice error headset-notice" role="alert"><span>{t('No se pudo actualizar el estado')}</span><button class="button secondary compact" onclick={()=>poll(true)}>{t('Retry')}</button><details><summary>{t('Detalles técnicos')}</summary><p>{error}</p></details></div>{/if}
  {#if snapshot?.error&&snapshot.error.code!=='disconnected'}
   <div class="notice error headset-notice" role="alert"><div><strong>{t(headsetErrorLabel(snapshot.error.code))}</strong><p>{t(permissionNeeded?'Autoriza el acceso USB en el diálogo del sistema y vuelve a actualizar.':'La conexión se reintentará automáticamente. Puedes volver a seleccionar el receptor en Mis dispositivos.')}</p></div>
    {#if permissionNeeded}<button class="button secondary compact" onclick={authorize} disabled={busy}>{t('Habilitar acceso USB')}</button>{/if}
    <details><summary>{t('Detalles técnicos')}</summary><p>{snapshot.error.detail}</p></details>
   </div>
  {/if}
  {#if hardwareError}<div class="notice error headset-notice" role="alert"><span>{t(hardwareErrorLabel(hardwareError.code))}</span><details><summary>{t('Detalles técnicos')}</summary><p>{hardwareError.detail}</p></details></div>{/if}
  {#if section==='device'}
   <div class="headset-grid">
    <section class="panel headset-overview">
     <div class="headset-product"><HeadsetImage/></div><h2>HyperX Cloud Flight S</h2>
     <p class="headset-connection" role="status"><i class="online-dot" class:offline-dot={powered!==true}></i>{t(connection)}</p>
     <div class="headset-battery" class:low={battery!==null&&battery<=20}><span>{t('Batería')}</span><strong>{battery===null?'—':battery+'%'}</strong>{#if battery!==null}<progress max="100" value={battery} aria-label={t('Batería')}></progress>{/if}{#if snapshot?.connection==='connected'&&freshValue(snapshot.status.charging,clock)===true}<small>{t('Cargando por USB')}</small>{:else if battery===null}<small>{t('Esperando datos del audífono')}</small>{/if}</div>
    </section>
    <div class="headset-stack">
     <HeadsetAudio id={device.id} {locale} {preview} compact/>
     <section class="panel headset-live"><h2>{t('Estado')}</h2>
      <dl class="headset-readings">{#each fields as field}<div><dt>{t(field.label)}</dt><dd><span>{fieldValue(field.key,field.reading)}</span>{#if field.key!=='muted'}<HeadsetToggle label={t(field.label)} checked={controlValue(field.reading)===true} disabled={field.key!=='surround'||!snapshot?.surround_control_available||controlValue(field.reading)===null} busy={hardwareBusy} hint={t(field.key==='monitoring'?'Se controla con el botón del audífono.':!snapshot?.surround_control_available?'El control de 7.1 desde ZeroKey sigue en validación.':'Sonido envolvente 7.1')} onchange={enabled=>changeHardware({kind:'surround',enabled})}/>{/if}</dd></div>{/each}<div><dt>{t('Balance juego / chat')}</dt><dd>{mixValue(snapshot?.status.game_attenuation)} / {mixValue(snapshot?.status.chat_attenuation)}</dd></div></dl>
     </section>

     {#if snapshot?.surround_control_available&&snapshot?.can_undo_surround}<button class="button secondary compact" disabled={hardwareBusy||powered!==true} onclick={()=>changeHardware({kind:'undo_surround'})}>{t('Deshacer cambio de 7.1')}</button>{/if}


    </div>
   </div>
  {:else if section==='sound'}
   <HeadsetDsp id={device.id} {locale} {preview} bind:previewState={previewDsp}/>
  {:else}
     <section class="panel headset-details"><dl><div><dt>USB</dt><dd>0951:16ea</dd></div><div><dt>{t('Compatibilidad')}</dt><dd>{t('Experimental · estado y audio del sistema')}</dd></div><div><dt>{t('Última respuesta')}</dt><dd>{timeLabel(snapshot?.last_response_at)}</dd></div>{#each fields as field}<div><dt>{t(field.label)}</dt><dd>{timeLabel(field.reading?.observed_at)}</dd></div>{/each}</dl><p>{t('Atenuación informada por el audífono. Ajusta la mezcla con sus botones físicos.')}</p>{#if !snapshot?.surround_control_available}<p>{t('Lectura disponible. El cambio desde ZeroKey sigue en validación.')}</p>{/if}</section>
  {/if}

  </div>
 </main>
</div>
<style>
.headset-workspace{color:var(--text);height:100vh;height:100dvh;min-height:0;overflow:hidden}.headset-workspace>aside{height:100%;min-height:0;position:static;overflow-y:auto}.headset-workspace>main{min-height:0;max-width:none;margin:0;padding:0;gap:0;overflow:hidden}.headset-workspace>main>header{position:relative;top:auto;margin:0;padding:14px 24px;flex-shrink:0}.headset-content{flex:1;min-height:0;overflow-y:auto;overscroll-behavior:contain;scrollbar-gutter:stable;padding:12px 24px 20px;scroll-padding-top:12px}.headset-content:focus-visible{outline:2px solid var(--cyan);outline-offset:-2px}.headset-grid{align-items:start;display:grid;grid-template-columns:minmax(260px,.85fr) minmax(0,1.5fr);gap:20px}.headset-overview{position:sticky;top:12px;text-align:center;background:radial-gradient(ellipse at 50% 25%,#222733,var(--surface) 65%)}.headset-product{padding:12px 10px 0}.headset-overview h2{font-size:20px;margin-top:20px}.headset-connection{display:flex;align-items:center;justify-content:center;gap:8px;font-size:13px;margin:16px 0;color:var(--muted)}.headset-battery{border-top:1px solid var(--border);padding-top:20px;display:grid;justify-items:center;gap:10px}.headset-battery span{font-size:12px;color:var(--muted)}.headset-battery strong{font-size:36px;font-weight:600;color:var(--cyan)}.headset-battery.low strong{color:#f3b65b}.headset-battery small{font-size:12px;color:var(--muted)}progress{appearance:none;width:140px;height:5px;border:0;border-radius:4px;background:var(--border);accent-color:var(--cyan)}progress::-webkit-progress-bar{background:var(--border);border-radius:4px}progress::-webkit-progress-value{background:var(--cyan);border-radius:4px}.headset-stack{display:grid;align-content:start;gap:20px}.headset-stack h2{font-size:16px}.headset-readings{margin-top:0}.headset-readings>div{display:grid;grid-template-columns:minmax(0,1fr) auto;gap:8px 16px;padding:18px 0}.headset-readings dt{font-size:13px;line-height:1.5}.headset-readings dd{display:flex;align-items:center;gap:12px;font-size:14px;color:var(--text);line-height:1.5}.headset-readings>div:last-child{border-bottom:0;padding-bottom:0}.headset-details{max-width:960px;color:var(--muted);font-size:12px}.headset-details p{line-height:1.6;margin-top:12px}.headset-details dl>div{font-size:12px}.headset-details dd{font-size:12px}.headset-workspace .notice.headset-notice{position:static;box-shadow:none;margin-bottom:20px;flex-wrap:wrap;line-height:1.6}.headset-notice p{margin-top:6px;font-size:13px}.headset-notice details{width:100%;font-size:12px}.headset-notice details p{overflow-wrap:anywhere}.headset-notice summary{cursor:pointer}
@media(max-width:1100px){.headset-grid{grid-template-columns:minmax(240px,.8fr) minmax(0,1fr);gap:16px}}@media(max-width:900px){.headset-overview{position:static;}.headset-grid{grid-template-columns:minmax(0,1fr)}.headset-product{max-width:260px;margin:auto}}
@media(max-width:760px){.headset-workspace{grid-template-rows:auto minmax(0,1fr)}.headset-workspace>aside{height:auto;max-height:35dvh}.headset-workspace>main>header{padding:12px 14px}.headset-content{padding:12px 14px 16px}}
</style>

