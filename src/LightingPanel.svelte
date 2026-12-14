<script lang="ts">
import {translate,type Locale} from './i18n';
import {effects,palettes,swatches} from './keyboard';

let {locale,lightTab,brush=$bindable(),mode=$bindable(),rainbow=$bindable(),effectColor=$bindable(),brightness=$bindable(),speed=$bindable(),
  isG513,selectedCount,hasSettings,busy,readback,dirtyColors,lightChanged,onpaint,onpalette,onsavecolors,onsaveglobal,onrestore,onundo}:{
  locale:Locale;
  lightTab:string;
  brush:string;
  mode:number;
  rainbow:boolean;
  effectColor:string;
  brightness:number;
  speed:number;
  isG513:boolean;
  selectedCount:number;
  hasSettings:boolean;
  busy:boolean;
  readback:boolean;
  dirtyColors:boolean;
  lightChanged:boolean;
  onpaint:(color?:string)=>void;
  onpalette:(index:number)=>void;
  onsavecolors:()=>void;
  onsaveglobal:()=>void;
  onrestore:()=>void;
  onundo:()=>void;
}=$props();
function t(message:string){return translate(locale,message);}
</script>

{#if lightTab==='perkey'}
  <div class="dock-bar panel">
    <div class="dock-section">
      <span class="dock-label">COLOR</span>
      <div class="color-picker">
        <input type="color" aria-label={t("Color para las teclas seleccionadas")} bind:value={brush} disabled={busy||!hasSettings} onchange={()=>onpaint(brush)}/>
        <code>{brush.toUpperCase()}</code>
      </div>
      <div class="swatches">
        {#each swatches as c}
          <button
            class:active-swatch={brush.toLowerCase()===c}
            style:background={c}
            style:--swatch-glow={c}
            title={c}
            aria-label={t("Pintar selección ")+c}
            disabled={!hasSettings||busy}
            onclick={()=>{brush=c;if(selectedCount)onpaint(c);}}
          ></button>
        {/each}
      </div>
      <button class="button secondary compact" disabled={!hasSettings||busy||!selectedCount} onclick={()=>onpaint()}>
        {t("Pintar (")}{selectedCount})
      </button>
    </div>

    <div class="dock-divider"></div>

    <div class="dock-section palettes-wrap">
      <span class="dock-label">{t("PALETAS")}</span>
      <div class="palette-grid">
        {#each palettes as p,i}
          <button class="palette" disabled={!hasSettings||busy} onclick={()=>onpalette(i)} title={t("Aplicar paleta ")+t(p.name??'')}>
            <span class="palette-colors">
              {#each p.colors as c}<i style:background={c}></i>{/each}
            </span>
            <span>{t(p.name??'')}</span>
          </button>
        {/each}
      </div>
    </div>

    <div class="dock-actions">
      <button class="button secondary" disabled={!hasSettings||busy||!readback} onclick={onundo}>{t("Deshacer")}</button>
      <button class="button primary" disabled={!hasSettings||busy||!dirtyColors} onclick={onsavecolors}>
        {busy?t("Guardando…"):t("Guardar en el teclado")}
      </button>
    </div>
  </div>
{:else}
  <section class="panel compact-panel">
    {#if isG513}<p class="muted lighting-note">{t('Experimental G513: static RGB and per-key lighting. Values are local to this session; hardware readback and recovery are unavailable.')}</p>{/if}
    <div class="effects-grid">
      <div>
        <label for="effect">{t("Efecto")}</label>
        <select id="effect" bind:value={mode} disabled={!hasSettings||busy} onchange={onsaveglobal}>
          {#each effects as e,i}{#if !isG513||[0,1].includes(i)}<option value={i}>{t(e)}</option>{/if}{/each}
        </select>
        {#if !isG513}<div class="quick-effects">
          {#each [1,2,4,8,13,15] as preset}
            <button
              type="button"
              class="effect-chip"
              class:chosen={mode===preset}
              disabled={!hasSettings||busy}
              onclick={()=>{mode=preset;onsaveglobal();}}
            >
              {t(effects[preset]??'')}
            </button>
          {/each}
        </div>{/if}
      </div>

      <div>
        <label for="rainbow">{t("Color del efecto")}</label>
        <div class="effect-color-row">
          <label class="mod-chip" class:checked={rainbow} for="rainbow">
            <input id="rainbow" type="checkbox" bind:checked={rainbow} disabled={!hasSettings||busy||isG513} onchange={onsaveglobal}/>
            {t("Multicolor")}
          </label>
          <input type="color" aria-label={t("Color del efecto")} bind:value={effectColor} disabled={!hasSettings||busy||rainbow} onchange={onsaveglobal}/>
          <div class="swatches compact">
            {#each swatches.slice(0,6) as c}
              <button
                type="button"
                style:background={c}
                title={c}
                disabled={!hasSettings||busy||rainbow}
                onclick={()=>{effectColor=c;onsaveglobal();}}
              ></button>
            {/each}
          </div>
        </div>
      </div>

      <div>
        <label for="brightness">{t("Brillo")} <span>{brightness} / 4</span></label>
        <input id="brightness" type="range" min="0" max="4" bind:value={brightness} disabled={!hasSettings||busy} onchange={onsaveglobal}/>
        <div class="level-bars" aria-hidden="true">
          {#each [1,2,3,4] as s}<span class:lit={brightness>=s}></span>{/each}
        </div>
      </div>

      <div>
        <label for="speed">{t("Velocidad")} <span>{speed} / 4</span></label>
        <input id="speed" type="range" min="0" max="4" bind:value={speed} disabled={!hasSettings||busy||isG513} onchange={onsaveglobal}/>
        <div class="level-bars" aria-hidden="true">
          {#each [1,2,3,4] as s}<span class:lit={speed>=s}></span>{/each}
        </div>
      </div>
    </div>

    <div class="panel-actions">
      <button class="button secondary" disabled={!hasSettings||busy||!lightChanged||!readback} onclick={onrestore}>{t("Restaurar inicial")}</button>
      <button class="button primary" disabled={!hasSettings||busy} onclick={onsaveglobal}>{busy?t("Aplicando…"):t("Aplicar efecto")}</button>
    </div>
  </section>
{/if}
