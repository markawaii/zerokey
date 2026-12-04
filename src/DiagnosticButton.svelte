<script lang="ts">
import {onDestroy} from 'svelte';
import {diagnostic,copyDiagnostic} from './diagnostics.svelte';
import {translate,type Locale} from './i18n';
import type {MouseIdentity} from './mouse';
let {locale,mouse,context=''}:{locale:Locale;mouse?:MouseIdentity;context?:string}=$props();
let copied=$state(false),disposed=false;
let timer:ReturnType<typeof setTimeout>|undefined;
async function copy(){copied=false;const success=await copyDiagnostic(mouse,context);if(disposed)return;copied=success;clearTimeout(timer);if(success)timer=setTimeout(()=>copied=false,4000);}
onDestroy(()=>{disposed=true;clearTimeout(timer);});
</script>
<button type="button" class="button secondary diagnostic-button" disabled={diagnostic.busy} aria-label={translate(locale,'Copiar diagnóstico')} aria-live="polite" onclick={()=>{void copy();}}>{translate(locale,diagnostic.busy?'Generando diagnóstico…':copied?'Diagnóstico copiado.':'Copiar diagnóstico')}</button>
<style>.diagnostic-button{font-size:12px;min-height:36px;border-radius:0;max-width:100%;white-space:normal}</style>
