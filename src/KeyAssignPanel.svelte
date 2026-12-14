<script lang="ts">
import {translate,type Locale} from './i18n';
import type {KeyDef} from './devices';
import {mediaKeys,type KeyOption} from './keyboard';

let {locale,actionType=$bindable(),target=$bindable(),modifiers=$bindable(),media=$bindable(),mouse=$bindable(),assignMacro=$bindable(),playback=$bindable(),
  selectedKey,fnLayer,actionLabel,keyOptions,hasSettings,busy,readback,canSave,onsave,onundo}:{
  locale:Locale;
  actionType:string;
  target:number;
  modifiers:number[];
  media:number;
  mouse:number;
  assignMacro:number;
  playback:number;
  selectedKey:KeyDef|undefined;
  fnLayer:boolean;
  actionLabel:string;
  keyOptions:KeyOption[];
  hasSettings:boolean;
  busy:boolean;
  readback:boolean;
  canSave:boolean;
  onsave:()=>void;
  onundo:()=>void;
}=$props();
function t(message:string){return translate(locale,message);}
</script>

<section class="panel key-dock">
  <div class="selected-key-card">
    <div class="selected-cap">{selectedKey?.label||t("Espacio")}</div>
    <div>
      <span class="dock-label">{selectedKey?.code} · {fnLayer?t("CAPA FN"):t("PRINCIPAL")}</span>
      <strong>{actionLabel||t("Sin leer")}</strong>
    </div>
  </div>

  <div class="key-controls">
    <div>
      <label for="action-type">{t("Función")}</label>
      <select id="action-type" bind:value={actionType} disabled={busy||!hasSettings}>
        <option value="key">{t("Tecla")}</option>
        <option value="shortcut">{t("Atajo de teclado")}</option>
        <option value="media">{t("Multimedia")}</option>
        <option value="mouse">{t("Botón del ratón")}</option>
        <option value="macro">Macro</option>
        <option value="disabled">{t("Sin función")}</option>
      </select>
    </div>

    <div>
      {#if actionType==='key'||actionType==='shortcut'}
        <label for="target-key">{t("Tecla de destino")}</label>
        <select id="target-key" bind:value={target} disabled={busy||!hasSettings}>
          {#each keyOptions as k}<option value={k.id}>{t(k.label??'')}</option>{/each}
        </select>
      {:else if actionType==='media'}
        <label for="media">{t("Acción multimedia")}</label>
        <select id="media" bind:value={media} disabled={busy||!hasSettings}>
          {#each mediaKeys as k}<option value={k.id}>{t(k.label??'')}</option>{/each}
        </select>
      {:else if actionType==='mouse'}
        <label for="mouse">{t("Botón")}</label>
        <select id="mouse" bind:value={mouse} disabled={busy||!hasSettings}>
          <option value={240}>{t("Izquierdo")}</option>
          <option value={241}>{t("Derecho")}</option>
          <option value={242}>{t("Central")}</option>
          <option value={243}>{t("Atrás")}</option>
          <option value={244}>{t("Adelante")}</option>
        </select>
      {:else if actionType==='macro'}
        <label for="assign-macro">{t("Macro guardada")}</label>
        <select id="assign-macro" bind:value={assignMacro} disabled={busy||!hasSettings}>
          {#each Array.from({length:50},(_,i)=>i) as i}<option value={i}>Macro {i+1}</option>{/each}
        </select>
      {/if}
    </div>

    {#if actionType==='shortcut'}
      <div class="modifier-row">
        {#each [{id:224,label:'Ctrl'},{id:225,label:'Shift'},{id:226,label:'Alt'},{id:227,label:'Win'}] as m}
          <label class="mod-chip" class:checked={modifiers.includes(m.id)}>
            <input type="checkbox" bind:group={modifiers} value={m.id}/>
            {m.label}
          </label>
        {/each}
      </div>
    {/if}

    {#if actionType==='macro'}
      <div>
        <label for="playback">{t("Reproducción")}</label>
        <select id="playback" bind:value={playback} disabled={busy||!hasSettings}>
          <option value={0}>{t("Repeticiones")}</option>
          <option value={1}>{t("Alternar on/off")}</option>
          <option value={2}>{t("Mientras se pulsa")}</option>
        </select>
      </div>
    {/if}
  </div>

  <div class="dock-actions">
    <button class="button secondary" disabled={busy||!hasSettings||!readback} onclick={onundo}>{t("Deshacer")}</button>
    <button class="button primary" disabled={busy||!hasSettings||!canSave} onclick={onsave}>
      {busy?t("Guardando…"):t("Guardar asignación")}
    </button>
  </div>
</section>
