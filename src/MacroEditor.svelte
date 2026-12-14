<script lang="ts">
import ConsoleIcon from './ConsoleIcon.svelte';
import {translate,type Locale} from './i18n';
import {releaseHeldKeys,type KeyOption,type MacroEvent} from './keyboard';

let {locale,events=$bindable(),repeat=$bindable(),macroIndex=$bindable(),macroEditable=$bindable(),recording=$bindable(),
  keyOptions,hasSettings,busy,readback,onslotchange,onsave,onundo}:{
  locale:Locale;
  events:MacroEvent[];
  repeat:number;
  macroIndex:number;
  macroEditable:boolean;
  recording:boolean;
  keyOptions:KeyOption[];
  hasSettings:boolean;
  busy:boolean;
  readback:boolean;
  onslotchange:()=>void;
  onsave:()=>void;
  onundo:()=>void;
}=$props();
function t(message:string){return translate(locale,message);}

let newKey=$state(4),recordTime=0;
const macroBytes=$derived(6+events.reduce((n,e)=>n+(e.delay>0&&e.delay<=127?2:4),0));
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
function stopRecording(){events=releaseHeldKeys(events);recording=false;}
</script>

<div class="macro-workspace">
<section class="panel macro-sequence">
  <div class="console-panel-heading"><h2>{t('Secuencia de eventos')}</h2><span>{events.length} {t('eventos')} · {events.reduce((sum,event)=>sum+event.delay,0)} ms</span></div>
  <div class="macro-record-bar">
    <button
      class="button record-button"
      class:recording
      disabled={busy||!hasSettings||!macroEditable}
      onpointerdown={e=>{if(recording)e.preventDefault();}}
      onclick={()=>{if(recording)stopRecording();else{recording=true;recordTime=performance.now();document.getElementById('record-area')?.focus();}}}
    >
      <ConsoleIcon name={recording?'stop':'record'} size={16}/>{recording?t("Detener"):t("Grabar teclas")}
    </button>
    <input
      id="record-area"
      class="record-input"
      aria-label={t("Zona de grabación de macro")}
      readonly
      placeholder={recording?t("Pulsa las teclas ahora…"):t("Pulsa Grabar o añade teclas manualmente abajo")}
      onkeydown={e=>recordKey(e,true)}
      onkeyup={e=>recordKey(e,false)}
      onblur={()=>{if(recording)stopRecording();}}
      class:recording
    />
    <div class="add-event">
      <select aria-label={t("Tecla para añadir a la macro")} bind:value={newKey} disabled={recording||busy||!macroEditable}>
        {#each keyOptions as k}<option value={k.id}>{t(k.label??'')}</option>{/each}
      </select>
      <button class="button secondary" disabled={recording||busy||!hasSettings||!macroEditable} onclick={addKeystroke}><ConsoleIcon name="plus" size={16}/>{t("Añadir evento")}</button>
    </div>
  </div>

  {#if events.length}
    <div class="event-table">
      <div class="event-head">
        <span>#</span>
        <span>{t("Tecla")}</span>
        <span>{t("Acción")}</span>
        <span>{t("Espera (ms)")}</span>
        <span></span>
      </div>
      {#each events as e,i}
        <div class="event-row">
          <span class="event-index">{String(i+1).padStart(2,'0')}</span>
          <select aria-label={t("Tecla evento ")+(i+1)} bind:value={e.code} disabled={recording||busy||!macroEditable}>
            {#each keyOptions as k}<option value={k.id}>{t(k.label??'')}</option>{/each}
            {#each [240,241,242,243,244] as c}<option value={c}>{t("Ratón")} {c-239}</option>{/each}
          </select>
          <select aria-label={t("Acción evento ")+(i+1)} bind:value={e.down} disabled={recording||busy||!macroEditable}>
            <option value={true}>{t("Pulsar ↓")}</option>
            <option value={false}>{t("Soltar ↑")}</option>
          </select>
          <input type="number" min="0" max="65535" aria-label={t("Espera evento ")+(i+1)} bind:value={e.delay} disabled={recording||busy||!macroEditable}/>
          <button class="icon-button danger" aria-label={t("Eliminar evento ")+(i+1)} disabled={recording||busy||!macroEditable} onclick={()=>events=events.filter((_,j)=>j!==i)}><ConsoleIcon name="close" size={16}/></button>
        </div>
      {/each}
    </div>
  {:else}
    <div class="empty-sequence">
      <strong>{t("Sin eventos en esta ranura")}</strong>
    </div>
  {/if}

</section>

<section class="panel macro-inspector">
  <div class="inspector-fields">
    <h2 class="console-caption">{t('Configuración de macro')}</h2>
    <div><label for="macro-slot">{t('Ranura')}</label><select id="macro-slot" bind:value={macroIndex} disabled={busy||recording} onchange={onslotchange}>{#each Array.from({length:50},(_,i)=>i) as i}<option value={i}>Macro {String(i+1).padStart(2,'0')}</option>{/each}</select></div>
    <div><label for="repeat">{t('Repeticiones')}</label><input id="repeat" type="number" min="1" max="65535" bind:value={repeat} disabled={busy||recording}/></div>
    <div class="memory"><label for="macro-memory">{t('Memoria utilizada por la macro')}</label><strong>{macroBytes} <span>/ 256 B</span></strong><progress id="macro-memory" value={macroBytes} max="256" aria-label={t('Memoria utilizada por la macro')}></progress></div>
    {#if !macroEditable}<div class="notice capability-note" role="note">{t('Macro con formato nativo. Usa Limpiar para reemplazarla.')}</div>{/if}
  </div>
  <div class="panel-actions">
    <button class="button secondary" disabled={busy||recording||!hasSettings||!readback} onclick={onundo}>{t("Deshacer")}</button>
    <button class="button primary" disabled={!hasSettings||busy||recording||!macroEditable||macroBytes>256} onclick={onsave}>
      {busy?t("Guardando…"):t("Guardar macro en el teclado")}
    </button>
  </div>

  <button class="button secondary" disabled={busy||recording} onclick={()=>{events=[];macroEditable=true;}}>{t('Limpiar')}</button>
</section>
</div>
