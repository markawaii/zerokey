<script lang="ts">
import ErrorAlert from './ErrorAlert.svelte';
import ToastNotice from './ToastNotice.svelte';
import {diagnostic} from './diagnostics.svelte';
import {translate,type Locale} from './i18n';
let {locale}:{locale:Locale}=$props();
let dialog=$state<HTMLDialogElement>();
function t(value:string){return translate(locale,value);}
$effect(()=>{if(!dialog)return;if(diagnostic.show&&!dialog.open)dialog.showModal();else if(!diagnostic.show&&dialog.open)dialog.close();});
</script>
<ErrorAlert message={diagnostic.error} title="Diagnóstico" severity="warning" action={diagnostic.report?()=>{diagnostic.error='';diagnostic.show=true;}:undefined} actionLabel="Ver diagnóstico"/>
<ToastNotice message={diagnostic.message}/>
<dialog class="diagnostic-dialog" bind:this={dialog} aria-labelledby="diagnostic-title" oncancel={()=>diagnostic.show=false}>
 <h2 id="diagnostic-title">{t('Diagnóstico')}</h2>
 <p>{t('Selecciona el texto y cópialo para compartir el diagnóstico.')}</p>
 <textarea readonly value={diagnostic.report} aria-label={t('Informe de diagnóstico')} onfocus={event=>event.currentTarget.select()}></textarea>
 <div><button class="button primary" type="button" onclick={()=>diagnostic.show=false}>{t('Cerrar')}</button></div>
</dialog>
<style>
.diagnostic-dialog{box-sizing:border-box;width:680px;max-width:calc(100vw - 32px);max-height:calc(100dvh - 32px);padding:24px;margin:auto;background:var(--surface);color:var(--text);border:1px solid var(--border-bright);box-shadow:0 24px 80px #0008}.diagnostic-dialog::backdrop{background:#000a}h2{font-size:18px;margin:0 0 16px}p{font-size:13px;line-height:1.6;color:var(--muted)}textarea{display:block;box-sizing:border-box;width:100%;height:320px;max-height:50dvh;resize:vertical;padding:12px;background:var(--surface-input);color:var(--text-secondary);border:1px solid var(--border);font:12px/1.6 var(--mono);margin:16px 0;white-space:pre;overflow:auto}.diagnostic-dialog>div{display:flex;justify-content:flex-end}.button{border-radius:0}
</style>
