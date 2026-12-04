<script lang="ts">
import DiagnosticButton from './DiagnosticButton.svelte';
import ErrorAlert from './ErrorAlert.svelte';
import LanguagePicker from './LanguagePicker.svelte';
import AppUpdates from './AppUpdates.svelte';
import ConsoleIcon from './ConsoleIcon.svelte';
import {onMount} from 'svelte';
import {invoke} from '@tauri-apps/api/core';
import {translate, type Locale} from './i18n';
let {locale=$bindable('en')}:{locale:Locale}=$props();
function t(value:string){return translate(locale,value);}
type Preferences={onboarding_completed:boolean;close_to_tray:boolean;autostart:boolean;warning:string|null};
const desktop='__TAURI_INTERNALS__' in window;
const previewKey='zerokey.desktop-preferences.preview';
let dialog:HTMLDialogElement;
let opened=$state(false),firstRun=$state(false),loading=$state(false),saving=$state(false),loaded=$state(false);
let lastSaveSkipped=$state(false);
let closeToTray=$state(false),autostart=$state(false),error=$state(''),warning=$state('');
let last:Preferences={onboarding_completed:false,close_to_tray:false,autostart:false,warning:null};
$effect(()=>{
 if(!dialog)return;
 if(opened&&!dialog.open)dialog.showModal();
 else if(!opened&&dialog.open)dialog.close();
});
async function load(initial=false){
 loading=true;error='';loaded=false;
 try{
  if(desktop)last=await invoke<Preferences>('read_desktop_preferences');
  else{
   try{last=JSON.parse(localStorage.getItem(previewKey)||'null')??{...last,onboarding_completed:new URLSearchParams(location.search).get('onboarding')!=='1'};}catch{last={...last,onboarding_completed:true};}
  }
  closeToTray=last.close_to_tray;autostart=last.autostart;warning=last.warning??'';loaded=true;
  firstRun=!last.onboarding_completed;
  if(initial&&firstRun)opened=true;
 }catch(e){error=t('No se pudo cargar la configuración de escritorio.')+' '+String(e);if(initial)opened=true;}
 finally{loading=false;}
}
async function open(){opened=true;await load();}
async function save(skip=false){
 if(saving||!loaded)return;
 lastSaveSkipped=skip;
 saving=true;error='';
 try{
  const desired={closeToTray:skip?false:closeToTray,autostart:skip?false:autostart};
  if(desktop)last=await invoke<Preferences>('save_desktop_preferences',desired);
  else{
   last={onboarding_completed:true,close_to_tray:desired.closeToTray,autostart:desired.autostart,warning:null};
   localStorage.setItem(previewKey,JSON.stringify(last));
  }
  firstRun=false;opened=false;
 }catch(e){error=t('No se pudieron guardar los cambios. Revisa las opciones e inténtalo de nuevo.')+' '+String(e);}
 finally{saving=false;}
}
function cancel(event:Event){if(saving||firstRun)event.preventDefault();else opened=false;}
onMount(()=>{void load(true);});
</script>

<AppUpdates {locale} onopen={()=>{void open();}}/>
<button class="app-settings-btn" aria-label={t('Configuración de la aplicación')} title={t('Configuración de la aplicación')} onclick={open}>
 <ConsoleIcon name="settings"/>
</button>
<dialog class="desktop-preferences" bind:this={dialog} oncancel={cancel} aria-labelledby="desktop-preferences-title" aria-describedby="desktop-preferences-description">
 <form onsubmit={event=>{event.preventDefault();void save();}}>
  <div class="preferences-heading"><span class="console-caption">ZEROKEY · {t('Escritorio')}</span>{#if !firstRun}<button type="button" class="preferences-close" aria-label={t('Cerrar configuración')} disabled={saving} onclick={()=>opened=false}><ConsoleIcon name="close" size={16}/></button>{/if}</div>
  <h2 id="desktop-preferences-title">{t(firstRun?'¿Cómo quieres usar ZeroKey?':'Configuración de la aplicación')}</h2>
  <p id="desktop-preferences-description">{t(firstRun?'Elige cómo se comporta la aplicación. Ambas opciones están desactivadas por defecto.':'Personaliza el idioma, las actualizaciones y el comportamiento de ZeroKey.')}</p>
  {#if !desktop}<p class="preferences-preview" role="note">{t('Vista previa: estas opciones no modifican el inicio del sistema ni crean un icono real.')}</p>{/if}
  {#if loading}<p role="status">{t('Leyendo configuración…')}</p>{/if}
<ErrorAlert message={warning} title="Configuración de la aplicación" severity="warning"/>
  <ErrorAlert message={error} title="Configuración de la aplicación" action={loaded?()=>save(lastSaveSkipped):()=>load()} actionLabel={loaded?(lastSaveSkipped?'Continuar sin activar':'Guardar cambios'):'Reintentar'} actionDisabled={saving||loading}/>

  <div class="preferences-language"><span><strong>{t('Idioma de la aplicación')}</strong><small>{t('Se guarda automáticamente.')}</small></span><LanguagePicker bind:locale/></div>
  <AppUpdates {locale} settings/>
  <div class="preferences-diagnostic"><DiagnosticButton {locale}/></div>
  <fieldset disabled={saving||loading||!loaded}>
   <label class="preferences-option"><span><strong>{t('Mantener en la bandeja al cerrar')}</strong><small>{t('Al cerrar la ventana, ZeroKey sigue funcionando. Usa el icono para volver a abrirla o elige Salir para cerrar la aplicación.')}</small></span><input type="checkbox" role="switch" bind:checked={closeToTray} aria-label={t('Mantener en la bandeja al cerrar')}/></label>
   <label class="preferences-option"><span><strong>{t('Iniciar con el sistema')}</strong><small>{t('Abre ZeroKey automáticamente al iniciar tu sesión de usuario.')}</small></span><input type="checkbox" role="switch" bind:checked={autostart} aria-label={t('Iniciar con el sistema')}/></label>
  </fieldset>
  <p class="preferences-footnote">{t('Puedes cambiar estas opciones en cualquier momento desde Configuración.')}</p>
  <div class="preferences-actions">
   {#if firstRun}<button type="button" class="button secondary" disabled={saving||loading||!loaded} onclick={()=>save(true)}>{t('Continuar sin activar')}</button>
   {:else}<button type="button" class="button secondary" disabled={saving} onclick={()=>opened=false}>{t('Cancelar')}</button>{/if}
   <button type="submit" class="button primary" disabled={saving||loading||!loaded}>{t(saving?'Guardando…':firstRun?'Guardar y continuar':'Guardar cambios')}</button>
  </div>
 </form>
</dialog>

<style>
.app-settings-btn{width:30px;height:28px;display:grid;place-items:center;flex:none;border:1px solid var(--border-bright);background:var(--surface-input);color:var(--muted)}
.app-settings-btn:hover{color:var(--amber);border-color:var(--amber)}
.desktop-preferences{width:560px;max-width:calc(100vw - 64px);max-height:calc(100vh - 64px);padding:28px;background:var(--surface);color:var(--text);border:1px solid var(--border-bright);box-shadow:0 24px 80px #0008}
.desktop-preferences::backdrop{background:#000a}
.preferences-heading{display:flex;align-items:center;justify-content:space-between;gap:16px;margin-bottom:18px}
.preferences-close{display:grid;place-items:center;width:30px;height:30px;background:var(--surface-input);border:1px solid var(--border-bright);font-size:22px;color:var(--muted)}
h2{font-size:22px;line-height:1.3;margin:0 0 12px}p{font-size:13px;line-height:1.6;color:var(--muted)}
fieldset{border:0;padding:0;margin:24px 0 16px;display:flex;flex-direction:column;gap:12px;min-width:0}
.preferences-option{display:flex;align-items:center;gap:20px;border:1px solid var(--border);padding:16px;background:var(--surface-input);cursor:pointer}
.preferences-option>span{font-family:inherit;float:none;display:flex;flex-direction:column;gap:7px;flex:1}
.preferences-option strong{font-size:14px;font-weight:500;color:var(--text)}
.preferences-option small{font-size:12px;font-weight:400;line-height:1.6;color:var(--muted)}
.desktop-preferences input[type="checkbox"]{appearance:none;flex:none;width:44px;height:26px;border:1px solid var(--border-bright);background:var(--surface-elevated);border-radius:12px;position:relative;cursor:pointer}
input[type="checkbox"]::before{content:'';position:absolute;width:18px;height:18px;left:3px;top:3px;background:var(--muted);border-radius:50%;transition:transform .15s}
input[type="checkbox"]:checked{background:var(--amber);border-color:var(--amber)}input[type="checkbox"]:checked::before{background:var(--bg);transform:translateX(18px)}
.preferences-preview{padding:12px;border:1px solid var(--border-bright);margin-top:16px;font-size:12px}

.preferences-footnote{font-size:12px}.preferences-actions{display:flex;justify-content:flex-end;gap:10px;margin-top:24px;padding-top:20px;border-top:1px solid var(--border)}
.preferences-actions .button{border-radius:0}.preferences-actions .primary{background:var(--amber);color:var(--bg);box-shadow:none}
.preferences-language{display:flex;align-items:center;justify-content:space-between;gap:16px;margin-top:20px;padding:16px;border:1px solid var(--border);background:var(--surface-input)}
.preferences-language>span{display:flex;flex-direction:column;gap:7px;float:none;font-family:inherit}.preferences-language strong{font-size:14px;font-weight:500}.preferences-language small{font-size:12px;color:var(--muted)}
@media(max-width:600px){.desktop-preferences{box-sizing:border-box;max-width:calc(100vw - 24px);max-height:calc(100dvh - 24px);padding:18px}.preferences-language{align-items:flex-start;flex-direction:column}.preferences-actions{flex-wrap:wrap}.preferences-option{gap:12px;padding:12px}}
.preferences-diagnostic{margin-top:16px}
</style>
