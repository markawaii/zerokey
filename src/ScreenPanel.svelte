<script lang="ts">
import ConsoleIcon from './ConsoleIcon.svelte';
import {translate,type Locale} from './i18n';
import {thumbnailSource,type Settings} from './keyboard';
import type {ScreenDraft} from './screen-draft.svelte';

let {locale,screen,settings,busy,currentTime,localTime,onselectslot,onfile,onupload,onclock}:{
  locale:Locale;
  screen:ScreenDraft;
  settings:Settings|null;
  busy:boolean;
  currentTime:Date;
  localTime:string;
  onselectslot:(slot:number)=>void;
  onfile:(event:Event)=>void;
  onupload:()=>void;
  onclock:()=>void;
}=$props();
function t(message:string){return translate(locale,message);}
function slotName(slot:number){return slot===0?t('Imagen'):t('GIF animado');}
</script>

<div class="screen-workspace"><div class="screen-stage">
  <section class="panel screen-preview">
    <div class="screen-housing">
      <div class="screen-display" class:has-image={!!screen.previewUrl}>
        {#if screen.previewUrl}
          <img class="screen-art" src={screen.previewUrl} style:transform={screen.previewPlacement} alt={t("Vista previa de imagen seleccionada")}/>
        {:else}
          <span>{settings?.vendor?.toUpperCase()??'ATTACK SHARK'}</span>
          <strong><time datetime={currentTime.toISOString()} title={t("Hora local del PC")}>{localTime}</time></strong>
          <small>{settings?.model_name??'X85 PRO'}</small>
        {/if}
      </div>
    </div>
    <p>TFT 128 × 128 px · {screen.bytes.length?t('Imagen por enviar'):screen.savedUrl?t('Última imagen enviada'):t('Reloj del PC')}</p>
    {#if screen.name||screen.savedName}<small class="screen-filename">{screen.name||screen.savedName}</small>{/if}
    {#if screen.previewUrl}
      <button class="button secondary compact" disabled={busy} onclick={()=>{screen.clearDraft();screen.clearSaved();}}>{t('Cerrar vista previa')}</button>
    {/if}
    <button class="button secondary compact" disabled={!settings||busy} onclick={onclock}>{t("Sincronizar reloj")}</button>
  </section>

  <section class="panel screen-library" aria-label={t('Imágenes por ranura')}>
    <h2>{t('Imagen y GIF del teclado')}</h2>
    <p>{t('Copias locales de los envíos completados desde ZeroKey. No es una lectura de la memoria del teclado.')}</p>
    <div class="screen-slots">
      {#each [0,1] as slot}
        {@const image=screen.images.find(image=>image.slot===slot)}
        <button class="screen-slot" class:chosen={screen.slot===slot} disabled={busy} aria-pressed={screen.slot===slot} aria-label={t('Ver ')+slotName(slot)} onclick={()=>onselectslot(slot)}>
          <span class="slot-thumbnail">
            {#if image?.thumbnail_png.length}<img src={thumbnailSource(image.thumbnail_png)} alt=""/>{:else}<ConsoleIcon name="image" size={24}/>{/if}
          </span>
          <strong>{slotName(slot)}</strong>
          <small>{image?.name||t('Sin registro local')}</small>
        </button>
      {/each}
    </div>
    <label class="file-drop" class:disabled={busy} for="screen-file">
      <span class="file-drop-icon" aria-hidden="true"><ConsoleIcon name="upload" size={24}/></span>
      <strong>{screen.name||t("Seleccionar PNG, JPG o GIF (máx. 5 MB)")}</strong>
      <input id="screen-file" class="file-input" type="file" accept="image/png,image/jpeg,image/gif" disabled={busy} onchange={onfile}/>
    </label>
  </section>
</div>
  <section class="panel screen-inspector"><h2 class="console-caption">{t('Encuadre y transmisión')}</h2>
    <div class="screen-inspector-fields">
    {#if !screen.url}<p class="inspector-hint">{t('Selecciona una imagen para ajustar el encuadre.')}</p>{/if}
    {#if screen.url}
      <fieldset class="screen-adjustments" disabled={busy}>
        <legend>{t("Encuadre de la imagen")}</legend>
        <div class="screen-adjustment">
          <label for="screen-scale">{t("Tamaño")} <output for="screen-scale">{screen.scale}%</output></label>
          <input id="screen-scale" type="range" min="25" max="400" step="5" bind:value={screen.scale}/>
        </div>
        <div class="screen-adjustment">
          <label for="screen-x">{t("Posición horizontal")} <output for="screen-x">{screen.offsetX}%</output></label>
          <input id="screen-x" type="range" min="-100" max="100" step="1" bind:value={screen.offsetX}/>
          <div class="range-directions" aria-hidden="true"><span>{t("Izquierda")}</span><span>{t("Derecha")}</span></div>
        </div>
        <div class="screen-adjustment">
          <label for="screen-y">{t("Posición vertical")} <output for="screen-y">{screen.offsetY}%</output></label>
          <input id="screen-y" type="range" min="-100" max="100" step="1" bind:value={screen.offsetY}/>
          <div class="range-directions" aria-hidden="true"><span>{t("Arriba")}</span><span>{t("Abajo")}</span></div>
        </div>
        <button type="button" class="button secondary compact" onclick={()=>screen.resetPlacement()}>{t("Restablecer encuadre")}</button>
        <p>{t("El área visible es lo que se enviará. El ajuste se aplica a todos los fotogramas del GIF; las zonas vacías quedan negras.")}</p>
      </fieldset>
    {/if}
    <div class="field-row">
      <div>
        <label for="screen-destination">{t('Destino')}</label>
        <input id="screen-destination" class="screen-destination" readonly value={slotName(screen.slot)}/>
        <small class="screen-destination-hint">{t('El destino se elige automáticamente según el archivo.')}</small>
      </div>
      <div>
        <label for="frame-delay">{t("Intervalo GIF (1–255)")}</label>
        <input id="frame-delay" type="number" min="1" max="255" bind:value={screen.frameDelay} disabled={busy||screen.slot===0}/>
      </div>
    </div>
    </div>
    {#if screen.uploading}
      <progress value={screen.progress} max="100" aria-label={t("Progreso del envío a pantalla")}></progress>
    {/if}
    <div class="panel-actions">
      <button class="button primary" disabled={!settings||busy||!screen.bytes.length} onclick={onupload}>
        {screen.uploading?t(`Enviando ${screen.progress}%…`):t("Enviar a la pantalla")}
      </button>
    </div>
  </section>
</div>
