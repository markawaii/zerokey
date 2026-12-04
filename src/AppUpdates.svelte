<script lang="ts">
import ErrorAlert from './ErrorAlert.svelte';
import {onMount} from 'svelte';
import {invoke} from '@tauri-apps/api/core';
import {version} from '../package.json';
import {translate,type Locale} from './i18n';
import {appUpdates,checkAppUpdate} from './updates.svelte';
let {locale,settings=false,onopen=()=>{}}:{locale:Locale;settings?:boolean;onopen?:()=>void}=$props();
const desktop='__TAURI_INTERNALS__' in window;
let openError=$state('');
function t(message:string){return translate(locale,message);}
async function download(){
 if(!appUpdates.availableVersion)return;
 openError='';
 try{await invoke('open_update_release',{version:appUpdates.availableVersion});}
 catch{openError='No se pudo abrir el navegador del sistema.';}
}
onMount(()=>{
 if(settings||!desktop)return;
 void checkAppUpdate();
 const timer=window.setInterval(()=>{void checkAppUpdate();},6*60*60*1000);
 return ()=>window.clearInterval(timer);
});
</script>

<ErrorAlert message={openError} title="Actualizaciones" action={download} actionLabel="Descargar nueva versión"/>
{#if !settings}<ErrorAlert message={appUpdates.error} title="Actualizaciones" action={checkAppUpdate} actionDisabled={appUpdates.checking}/>{/if}
{#if settings}
 <section class="app-updates" aria-labelledby="updates-title">
  <div class="update-heading"><strong id="updates-title">{t('Actualizaciones')}</strong><span>v{version}</span></div>
  <p role="status" aria-live="polite">{#if appUpdates.checking}{t('Buscando actualizaciones…')}{:else if appUpdates.availableVersion}{t('Nueva versión disponible:')} <strong>v{appUpdates.availableVersion}</strong>{:else if appUpdates.error}{t('La última búsqueda no se pudo completar.')}{:else if appUpdates.checked}{t('Tienes la última versión disponible.')}{:else}{t('Busca nuevas versiones de ZeroKey en GitHub.')}{/if}</p>
  <p class="update-detail">{t(desktop?'Se comprueba al abrir y cada seis horas. La descarga se abre en tu navegador.':'Vista previa: la búsqueda está disponible en la aplicación instalada.')}</p>
  <div class="update-actions">
   <button class="button secondary" type="button" disabled={!desktop||appUpdates.checking} onclick={()=>{void checkAppUpdate();}}>{t('Buscar actualizaciones')}</button>
   {#if appUpdates.availableVersion}<button class="button secondary" type="button" onclick={download}>{t('Descargar nueva versión')}</button>{/if}
  </div>
 </section>
{:else if appUpdates.availableVersion}
 <button class="update-notice" type="button" onclick={onopen} title={t('Nueva versión disponible:')+' v'+appUpdates.availableVersion}>{t('Nueva versión')} <span>v{appUpdates.availableVersion}</span></button>
{/if}

<style>
.app-updates{margin-top:16px;padding:16px;border:1px solid var(--border);background:var(--surface-input)}
.update-heading{display:flex;align-items:center;justify-content:space-between;gap:16px}.update-heading strong{font-size:14px;font-weight:500}.update-heading span{font:12px var(--mono);color:var(--muted)}
p{font-size:13px;line-height:1.6;color:var(--text-secondary);overflow-wrap:anywhere;margin:12px 0}.update-detail{font-size:12px;color:var(--muted)}
.update-actions{display:flex;flex-wrap:wrap;gap:8px}.update-actions .button{font-size:12px;min-height:34px;padding:8px 12px;border-radius:0}
.update-notice{display:flex;align-items:center;gap:6px;min-height:28px;padding:4px 8px;border:1px solid var(--amber);background:var(--surface-input);color:var(--amber);font-size:12px}.update-notice span{font-family:var(--mono)}
</style>
