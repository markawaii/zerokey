<script lang="ts">
import {onMount} from 'svelte';
import {invoke} from '@tauri-apps/api/core';
import HeadsetToggle from './HeadsetToggle.svelte';
import {translate,type Locale} from './i18n';
import {type AudioEndpoint,type AudioError,type HeadsetAudioState,type DspState,type DspChange,EQ_FREQUENCIES,demoDspState,demoHeadsetAudio,dspErrorLabel} from './headset';
let {id,locale,preview=false,previewState=$bindable<DspState|null>(null)}:{id:string;locale:Locale;preview?:boolean;previewState?:DspState|null}=$props();
let outputs=$state<AudioEndpoint[]>([]),outputIssue=$state<AudioError|null>(null);
let data=$state<DspState|null>(null),busy=$state(false),error=$state<AudioError|null>(null),balance=$state(0),bands=$state<number[]>([0,0,0,0,0,0]),name=$state(''),selectedOutput=$state(''),editing=$state(false);
let disposed=false,reading=false,revision=0;
function t(s:string){return translate(locale,s);}
const endpoint=$derived(outputs.find(e=>e.id===selectedOutput)??(outputs.length===1?outputs[0]:null));
const selectedProfile=$derived(data?.profiles.find(p=>p.id===data?.selected_profile));
function accept(next:DspState){data=next;if(preview)previewState=next;if(!editing){balance=next.config.balance;bands=[...next.config.bands];}}
function asError(e:unknown):AudioError{return typeof e==='object'&&e!==null&&'code' in e?e as AudioError:{code:'dsp',detail:String(e)};}
async function read(){
 if(disposed||reading||busy)return;reading=true;const expected=revision;
 try{
  const results=preview?[{status:'fulfilled' as const,value:previewState??data??demoDspState()},{status:'fulfilled' as const,value:demoHeadsetAudio()}] as const:await Promise.allSettled([invoke<DspState>('headset_dsp',{id}),invoke<HeadsetAudioState>('headset_audio',{id})]);
  if(disposed||expected!==revision)return;
  if(results[0].status==='fulfilled')accept(results[0].value);else error=asError(results[0].reason);
  if(results[1].status==='fulfilled'){outputs=results[1].value.outputs;outputIssue=results[1].value.error;}else{outputs=[];outputIssue=asError(results[1].reason);}
 }catch(e){if(!disposed&&expected===revision)error=asError(e);}
 finally{reading=false;}
}
async function change(change:DspChange){
 if(busy||!data)return;busy=true;revision++;error=null;editing=false;
 try{
  let next:DspState;
  if(preview){
   next=structuredClone($state.snapshot(data));
   if(change.kind==='config'){next.config=change.config;next.selected_profile=next.profiles.find(p=>JSON.stringify(p.config)===JSON.stringify(change.config))?.id??null;}
   if(change.kind==='enable')next.enabled=change.enabled;
   if(change.kind==='load_profile'){const p=next.profiles.find(p=>p.id===change.profile)!;next.config=structuredClone(p.config);next.selected_profile=p.id;}
   if(change.kind==='save_profile'){const trimmed=change.name.trim();if(!trimmed||trimmed.length>40||next.profiles.some(p=>p.name.toLowerCase()===trimmed.toLowerCase()))throw {code:'profile_name',detail:'Invalid or duplicate profile name'};const profile={id:'custom-'+Date.now(),name:trimmed,config:structuredClone(next.config),builtin:false};next.profiles.push(profile);next.selected_profile=profile.id;}
   if(change.kind==='delete_profile'){next.profiles=next.profiles.filter(p=>p.id!==change.profile);next.selected_profile=null;}
  }else next=await invoke<DspState>('apply_headset_dsp',{id,change});
  if(!disposed){accept(next);if(change.kind==='save_profile')name='';}
 }catch(e){if(!disposed){error=asError(e);if(data){balance=data.config.balance;bands=[...data.config.bands];}}}
 finally{if(!disposed)busy=false;}
}
function applyConfig(){void change({kind:'config',config:{balance,bands:[...bands]}});}
onMount(()=>{void read();const timer=setInterval(()=>void read(),3000);return()=>{disposed=true;clearInterval(timer);};});
</script>
<section class="panel dsp-panel" aria-label={t('Ajustes de sonido')}>
 {#if error||data?.error}{@const issue=error??data!.error!}<div class="dsp-error" role="alert"><p>{t(dspErrorLabel(issue.code))}</p><details><summary>{t('Detalles técnicos')}</summary><p>{issue.detail}</p></details></div>{/if}
 {#if outputIssue&&!error&&!data?.error}<p class="dsp-note">{t(dspErrorLabel(outputIssue.code))}</p>{/if}
 {#if !data}<p>{t('Leyendo ajustes de sonido…')}</p>
 {:else}
  <div class="dsp-enable"><h2>{t('Ecualizador de seis bandas')}</h2><span class="dsp-enable-label">{t('Procesamiento de audio')}</span><HeadsetToggle label={t('Procesamiento de audio')} checked={data.enabled} {busy} disabled={!data.available||(!data.enabled&&(!endpoint||data.error?.code==='profiles'))} onchange={enabled=>change({kind:'enable',enabled,endpoint:endpoint?.id})}/></div>
  <fieldset disabled={busy||!data.available||data.error?.code==='profiles'} class="dsp-workspace">
   <div class="dsp-eq" role="group" aria-label={t('Ecualizador de seis bandas')}>{#each EQ_FREQUENCIES as freq,i}<div class="eq-band"><output class="eq-value" for={'dsp-band-'+i}>{bands[i]>0?'+':''}{bands[i]} dB</output><input id={'dsp-band-'+i} aria-label={t('Ganancia')+' '+(freq<1000?freq+' Hz':freq/1000+' kHz')} type="range" min="-12" max="12" step="1" value={bands[i]} style:--eq-position={(bands[i]+12)/24*100+'%'} oninput={e=>{editing=true;bands[i]=Number(e.currentTarget.value);}} onchange={applyConfig}/><label for={'dsp-band-'+i}>{freq<1000?freq+' Hz':freq/1000+' kHz'}</label></div>{/each}</div>
   <div class="dsp-controls">
  {#if outputs.length>1}<label for="dsp-output">{t('Salida')}<select id="dsp-output" bind:value={selectedOutput} disabled={busy||data.enabled}><option value="">{t('Selecciona una salida')}</option>{#each outputs as out,i}<option value={out.id}>{t('Salida')} {i+1}</option>{/each}</select></label>{/if}
   <div class="dsp-profile"><label for="dsp-profile">{t('Perfil')}<select id="dsp-profile" value={data.selected_profile??''} onchange={e=>{if(e.currentTarget.value)void change({kind:'load_profile',profile:e.currentTarget.value});}}><option value="" disabled>{t('Personalizado')}</option>{#each data.profiles as p}<option value={p.id}>{p.builtin?t(p.name):p.name}</option>{/each}</select></label><button class="button secondary compact" onclick={()=>change({kind:'load_profile',profile:'flat'})}>{t('Restablecer')}</button>{#if selectedProfile&&!selectedProfile.builtin}<button class="button secondary compact" onclick={()=>change({kind:'delete_profile',profile:selectedProfile.id})}>{t('Eliminar perfil')}</button>{/if}</div>
   <div class="dsp-balance"><label for="dsp-balance">{t('Balance izquierda / derecha')}<output>{balance===0?t('Centrado'):(balance<0?t('Izquierda'):t('Derecha'))+' '+Math.abs(balance)+'%'}</output></label><input id="dsp-balance" type="range" min="-100" max="100" step="1" value={balance} oninput={e=>{editing=true;balance=Number(e.currentTarget.value);}} onchange={applyConfig}/><div class="dsp-scale"><span>{t('Izquierda')}</span><span>{t('Derecha')}</span></div></div>
   <div class="dsp-save"><label for="dsp-name">{t('Nombre del perfil')}<input id="dsp-name" type="text" maxlength="40" bind:value={name} autocomplete="off"/></label><button class="button secondary compact" disabled={!name.trim()} onclick={()=>change({kind:'save_profile',name})}>{t('Guardar perfil')}</button></div>
   </div>
  </fieldset>
  <p class="dsp-note">{t(data.enabled?'Se aplica al audio del HyperX mientras ZeroKey está abierto.':'Activa el procesamiento para escuchar estos ajustes.')}</p>
 {/if}
</section>
<style>
.dsp-panel.panel{max-width:none;padding:0}
.dsp-panel .dsp-enable{display:flex;align-items:center;gap:14px;padding:14px 18px;border-bottom:1px solid var(--border);margin:0;font-size:12px}
.dsp-enable h2{font-size:13px;font-weight:500;margin-right:auto}
.dsp-enable-label{color:var(--muted)}
.dsp-workspace{padding:0;margin:0;border:0;min-width:0;display:grid;grid-template-columns:minmax(0,1fr) 300px}
.dsp-controls{border-left:1px solid var(--border);padding:20px 18px;display:flex;flex-direction:column;gap:24px;background:var(--surface)}
.dsp-profile,.dsp-save{display:flex;align-items:end;gap:10px;flex-wrap:wrap}
label{display:flex;flex-direction:column;gap:9px;font-size:12px;color:var(--muted);min-width:0}
.dsp-profile label,.dsp-save label{flex:1;min-width:130px}
select,input[type=text]{width:100%;height:34px;border:1px solid var(--border-bright);border-radius:0;background:var(--surface-input);color:var(--text);padding:0 9px}
.dsp-balance label{flex-direction:row;justify-content:space-between;gap:12px;flex-wrap:wrap}
output{color:var(--amber);font-family:var(--mono);font-variant-numeric:tabular-nums}
.dsp-balance input{width:100%;margin:14px 0 8px;accent-color:var(--amber)}
.dsp-scale{display:flex;justify-content:space-between;font-size:11px;color:var(--muted)}
.dsp-eq{display:grid;grid-template-columns:repeat(6,minmax(0,1fr));gap:12px;padding:24px;align-content:start;min-width:0}
.eq-band{background:var(--surface-input);border:1px solid var(--border);display:flex;flex-direction:column;align-items:center;gap:18px;padding:18px 8px}
.eq-value{font-size:12px;white-space:nowrap}
.dsp-eq .eq-band label{font:10px var(--mono);white-space:nowrap;color:var(--muted);margin:0;display:block}
.dsp-panel .dsp-eq input[type=range]{appearance:none;writing-mode:vertical-lr;direction:rtl;display:block;width:36px;height:180px;margin:0;accent-color:var(--amber);cursor:ns-resize;background:linear-gradient(to top,var(--amber) var(--eq-position),var(--border) var(--eq-position)) center / 6px 100% no-repeat}
.dsp-eq input::-webkit-slider-thumb{appearance:none;width:20px;height:6px;background:var(--text);border:1px solid var(--amber);border-radius:0}
.dsp-eq input::-moz-range-thumb{width:18px;height:4px;background:var(--text);border:1px solid var(--amber);border-radius:0}
.dsp-eq input::-moz-range-track{background:transparent}
.dsp-note,.dsp-error p{font-size:12px;line-height:1.6;color:var(--muted)}
.dsp-note{padding:14px 18px;border-top:1px solid var(--border);margin:0}
.dsp-error{padding:16px 18px;border-bottom:1px solid var(--border)}
.dsp-error p{color:#ffb8b0}.dsp-error details{font-size:12px}.dsp-error summary{cursor:pointer}.dsp-error details p{overflow-wrap:anywhere}
@media(max-width:1100px){.dsp-workspace{grid-template-columns:minmax(0,1fr) 260px}.dsp-eq{padding:18px;gap:8px}.eq-band{padding-inline:4px}.dsp-eq input[type=range]{height:160px}}
</style>
