<script lang="ts">
import DiagnosticButton from './DiagnosticButton.svelte';
import {tick} from 'svelte';
import {translate,type Locale} from './i18n';
import {notifications,dismissAlert,reopenAlerts,publishActionError,type AlertItem} from './notifications.svelte';
let {locale}:{locale:Locale}=$props();
let dialog=$state<HTMLDialogElement>(),acceptButton=$state<HTMLButtonElement>();
let shown=0;
const active=$derived(notifications.alerts[0]);
function t(value:string){return translate(locale,value);}
$effect(()=>{
 if(!dialog)return;
 if(active){
  if(!dialog.open)dialog.showModal();
  if(shown!==active.id){shown=active.id;acceptButton?.focus();}
 }else if(dialog.open){dialog.close();shown=0;}
});
$effect(()=>{
 const toast=notifications.toast;if(!toast)return;
 const timer=window.setTimeout(()=>{if(notifications.toast?.id===toast.id)notifications.toast=null;},5000);
 return ()=>window.clearTimeout(timer);
});
function trapFocus(event:KeyboardEvent){
 if(event.key!=='Tab'||!dialog?.open)return;
 const controls=Array.from(dialog.querySelectorAll<HTMLElement>('button:not(:disabled), summary, [tabindex="0"]')).filter(element=>element.getClientRects().length>0);
 const first=controls[0],last=controls[controls.length-1];
 if(!first)return;
 if(event.shiftKey&&document.activeElement===first){event.preventDefault();last.focus();}
 else if(!event.shiftKey&&document.activeElement===last){event.preventDefault();first.focus();}
}
const unexpected=new Map<string,number>();
const unexpectedCooldown=30_000;
function reportUnexpected(value:unknown){
 const message=value instanceof Error?value.message:String(value);
 const now=Date.now(),previous=unexpected.get(message);
 if(previous!==undefined&&now-previous<unexpectedCooldown)return;
 for(const [key,time]of unexpected)if(now-time>=unexpectedCooldown)unexpected.delete(key);
 if(unexpected.size>=128)unexpected.delete(unexpected.keys().next().value!);
 unexpected.set(message,now);
 publishActionError(message,value instanceof Error?value.stack??'':'');
}
async function act(item:AlertItem){
 dismissAlert(item.id);await tick();
 try{await item.action?.();}
 catch(error){reportUnexpected(error);}
}
</script>

<svelte:window onkeydown={trapFocus} onerror={event=>{if(event instanceof ErrorEvent)reportUnexpected(event.error??event.message);}} onunhandledrejection={event=>reportUnexpected(event.reason)}/>
<dialog class="app-alert" class:warning={active?.severity==='warning'} bind:this={dialog} role="alertdialog" aria-modal="true" aria-labelledby="app-alert-title" aria-describedby="app-alert-message" oncancel={event=>{event.preventDefault();if(active)dismissAlert(active.id);}}>
 {#if active}
  <div class="alert-heading"><span class="alert-symbol" aria-hidden="true">!</span><div><small>{t(active.severity==='warning'?'Advertencia':'Error')}</small><h2 id="app-alert-title">{t(active.title)}</h2></div></div>
  <p id="app-alert-message">{t(active.message)}</p>
  {#if active.details}<details><summary>{t('Detalles técnicos')}</summary><pre>{t(active.details)}</pre></details>{/if}
  <div class="alert-actions">
   <DiagnosticButton {locale} mouse={active.mouse} context={active.title+': '+active.message+(active.details?'\n'+active.details:'')}/>
   {#if active.action}<button class="button secondary" type="button" disabled={active.actionDisabled} onclick={()=>{void act(active);}}>{t(active.actionLabel)}</button>{/if}
   <button class="button primary" type="button" bind:this={acceptButton} onclick={()=>dismissAlert(active.id)}>{t('Aceptar')}</button>
  </div>
 {/if}
</dialog>
{#if !active&&notifications.issues.length}<button type="button" class="reopen-alerts" onclick={reopenAlerts}>{t('Ver alertas')} ({notifications.issues.length})</button>{/if}
{#if notifications.toast}
 <div class="app-toast" class:has-issues={notifications.issues.length>0} role="status" aria-live="polite"><span aria-hidden="true">{notifications.toast.severity==='success'?'✓':'i'}</span><p>{t(notifications.toast.message)}</p><button type="button" aria-label={t('Cerrar aviso')} onclick={()=>notifications.toast=null}>×</button></div>
{/if}

<style>
.app-alert{box-sizing:border-box;width:500px;max-width:calc(100vw - 32px);max-height:calc(100dvh - 32px);margin:auto;padding:24px;background:var(--surface);color:var(--text);border:1px solid var(--border-bright);border-top:3px solid var(--danger);box-shadow:0 24px 80px #0009;text-align:left}
.app-alert.warning{border-top-color:var(--amber)}.app-alert::backdrop{background:#000a}
.alert-heading{display:flex;align-items:center;gap:14px}.alert-symbol{display:grid;place-items:center;flex:none;width:36px;height:36px;border:1px solid var(--danger);border-radius:50%;font:22px var(--mono);color:var(--danger)}.warning .alert-symbol{border-color:var(--amber);color:var(--amber)}
.alert-heading small{font:11px var(--mono);color:var(--muted);text-transform:uppercase;letter-spacing:.06em}.alert-heading h2{font-size:18px;line-height:1.4;margin:4px 0 0}
.app-alert p{font-size:14px;line-height:1.7;color:var(--text-secondary);white-space:pre-wrap;overflow-wrap:anywhere;margin:20px 0}
.app-alert details{padding:12px;border:1px solid var(--border);background:var(--surface-input)}.app-alert summary{cursor:pointer;font-size:12px;color:var(--muted)}.app-alert pre{white-space:pre-wrap;overflow-wrap:anywhere;font:12px/1.7 var(--mono);color:var(--text-secondary);margin:12px 0 0;max-height:220px;overflow:auto}
.alert-actions{display:flex;justify-content:flex-end;flex-wrap:wrap;gap:10px;margin-top:24px;padding-top:18px;border-top:1px solid var(--border)}.alert-actions .button{border-radius:0;min-height:36px}.alert-actions .primary{background:var(--amber);color:var(--bg);box-shadow:none}
.app-toast{position:fixed;bottom:24px;right:24px;z-index:200;display:flex;align-items:flex-start;gap:12px;box-sizing:border-box;width:max-content;max-width:min(480px,calc(100vw - 32px));padding:16px;background:var(--surface);color:var(--text);border:1px solid var(--border-bright);border-left:3px solid var(--amber);box-shadow:0 10px 36px #0008}.app-toast>span{color:var(--amber);font-size:17px}.app-toast p{font-size:13px;line-height:1.6;margin:0;white-space:pre-wrap;overflow-wrap:anywhere}.app-toast button{flex:none;border:0;background:transparent;color:var(--muted);font-size:20px;line-height:1;padding:2px 4px;margin-left:auto}
.reopen-alerts{position:fixed;bottom:24px;right:24px;z-index:190;min-height:36px;padding:8px 14px;border:1px solid var(--danger);background:var(--surface);color:var(--text);font-size:12px}.app-toast.has-issues{bottom:76px}
@media(max-width:600px){.app-alert{padding:18px}.app-toast{right:16px;bottom:16px}}
</style>
