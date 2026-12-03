<script lang="ts">
import {onMount} from 'svelte';
import HeadsetToggle from './HeadsetToggle.svelte';
import {invoke} from '@tauri-apps/api/core';
import {translate,type Locale} from './i18n';
import {type HeadsetAudioState,type AudioError,type AudioEndpoint,type HeadsetAudioChange,demoHeadsetAudio,audioErrorLabel} from './headset';
let {id,locale,preview=false,compact=false}:{id:string;locale:Locale;preview?:boolean;compact?:boolean}=$props();
let audio=$state<HeadsetAudioState|null>(null),busy=$state(false),loading=$state(true),error=$state<AudioError|null>(null),actionError=$state<AudioError|null>(null),drafts=$state<Record<string,number>>({});
let disposed=false,revision=0;
let reading=$state(false);
const shownError=$derived(actionError??error);
function t(s:string){return translate(locale,s);}
function asError(e:unknown):AudioError {return typeof e==='object'&&e!==null&&'code' in e&&'detail' in e?e as AudioError:{code:'service',detail:String(e)};}
async function read(){
 if(disposed||reading||busy)return;reading=true;const expected=revision;
 try{const next=preview?(audio??demoHeadsetAudio()):await invoke<HeadsetAudioState>('headset_audio',{id});if(!disposed&&revision===expected){audio=next;error=next.error;}}
 catch(e){if(!disposed&&revision===expected){audio=null;error=asError(e);}}
 finally{reading=false;if(!disposed)loading=false;}
}
async function apply(endpoint:AudioEndpoint,action:HeadsetAudioChange['action']){
 if(busy||!endpoint.writable)return;busy=true;revision++;actionError=null;error=null;
 try{
  let next:HeadsetAudioState;
  if(preview){next=structuredClone($state.snapshot(audio??demoHeadsetAudio()));const target=[...next.outputs,...next.inputs].find(e=>e.id===endpoint.id)!;if(action.kind==='volume')target.volume=action.percent;else target.muted=action.muted;}
  else next=await invoke<HeadsetAudioState>('apply_headset_audio',{id,change:{endpoint:endpoint.id,action}});
  if(!disposed){audio=next;error=next.error;}
 }catch(e){if(!disposed)actionError=asError(e);}
 finally{if(!disposed){busy=false;drafts={};void read();}}
}
onMount(()=>{void read();const timer=setInterval(()=>void read(),3000);const focus=()=>void read();window.addEventListener('focus',focus);return()=>{disposed=true;clearInterval(timer);window.removeEventListener('focus',focus);};});
</script>
<section class="headset-audio" aria-label={t('Audio del sistema')} aria-busy={busy||loading}>

 {#if shownError}<div class="panel audio-error" role="alert"><strong>{t(audioErrorLabel(shownError.code))}</strong><details><summary>{t('Detalles técnicos')}</summary><p>{shownError.detail}</p></details></div>{/if}
 {#if loading}<section class="panel"><p>{t('Leyendo dispositivos de audio…')}</p></section>
 {:else if audio&&!audio.error}
  <div class="audio-grid">
   {#each [{direction:'output',label:'Salida del audífono',endpoints:audio.outputs},{direction:'input',label:'Micrófono del sistema',endpoints:audio.inputs}] as group}
    <section class="panel audio-panel"><h2>{t(group.label)}</h2>
     {#if !group.endpoints.length}<p>{t('No hay un dispositivo de audio disponible para esta función.')}</p>{/if}
     {#each group.endpoints as endpoint,i (endpoint.id)}
      <fieldset aria-label={t(group.label)} disabled={busy||!endpoint.writable}>
       {#if group.endpoints.length>1}<legend>{t('Dispositivo')} {i+1}</legend>{/if}
       <label for={'headset-volume-'+group.direction+'-'+i}>{t(group.direction==='output'?'Volumen de salida':'Nivel del micrófono')}<output>{drafts[endpoint.id]??endpoint.volume}%</output></label>
       <input id={'headset-volume-'+group.direction+'-'+i} type="range" min="0" max="100" step="1" value={Math.min(drafts[endpoint.id]??endpoint.volume,100)} oninput={event=>drafts[endpoint.id]=Number(event.currentTarget.value)} onchange={event=>apply(endpoint,{kind:'volume',percent:Number(event.currentTarget.value)})}/>
       <div class="audio-enable"><span>{t(endpoint.muted?'Desactivado':'Activado')}</span><HeadsetToggle label={t(group.label)} checked={!endpoint.muted} disabled={!endpoint.writable} {busy} onchange={enabled=>apply(endpoint,{kind:'mute',muted:!enabled})}/></div>
      </fieldset>
      {#if !endpoint.writable}<p>{t('Este servicio no permite identificar la conexión de audio de forma segura. Los controles son de solo lectura.')}</p>{/if}
     {/each}
    </section>
   {/each}
  </div>
 {/if}
 {#if !compact}<details class="panel audio-help"><summary>{t('Ayuda')}</summary><p>{t('El silencio configurado aquí pertenece al sistema operativo. El botón físico del audífono puede silenciar el micrófono aunque el sistema lo muestre habilitado.')}</p></details>{/if}
</section>
<style>
.headset-audio{display:grid;gap:20px}.audio-panel h2{font-size:16px}.audio-panel p,.audio-help p{font-size:13px;line-height:1.7;color:var(--muted);margin-top:10px}.audio-grid{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:20px}fieldset{border:0;padding:0;margin:20px 0 0;min-width:0}legend{font-size:12px;color:var(--muted);margin-bottom:20px}label{display:flex;justify-content:space-between;gap:12px;font-size:13px}output{color:var(--cyan);font-variant-numeric:tabular-nums}input[type=range]{width:100%;margin:18px 0 24px;accent-color:var(--cyan)}.audio-enable{display:flex;align-items:center;justify-content:space-between;gap:12px;font-size:13px;color:var(--muted)}.audio-help{max-width:960px}.audio-help summary{cursor:pointer;font-size:13px;color:var(--muted)}.audio-error{border-color:var(--danger);color:#ffd8df}.audio-error details{margin-top:12px;font-size:12px}.audio-error p{overflow-wrap:anywhere}.audio-error summary{cursor:pointer}@media(max-width:950px){.audio-grid{grid-template-columns:minmax(0,1fr)}}
</style>
