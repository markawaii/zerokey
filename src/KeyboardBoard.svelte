<script lang="ts">
import {translate,type Locale} from './i18n';
import type {KeyDef} from './devices';
import {G513_LAYOUTS,type G513Layout} from './g513-layouts';
import g513PhotoLayout from './g513-photo-layout.json';
import x85PhotoLayout from './x85-photo-layout.json';
import {effects,g513Carbon,x85Lavender,type Section,type Settings} from './keyboard';

let {locale,photoView=$bindable(),stealthCaps=$bindable(),paintOnClick=$bindable(),
  section,lightTab,mode,brightness,brush,layout,selected,keySlot,hasMatrix,settings,busy,
  isG513,hasPhoto,g513Variant,g513LayoutConfirmed,g513LayoutSaved,hasKnob,hasScreen,screenPreviewUrl,screenPreviewPlacement,currentTime,localTime,
  ledFor,actionLabel,isRemapped,onchooseg513layout,ongroup,onclearselection,onkeydown,onkeyhover,onkeyclick,onopenscreen}:{
  locale:Locale;
  photoView:boolean;
  stealthCaps:boolean;
  paintOnClick:boolean;
  section:Section;
  lightTab:string;
  mode:number;
  brightness:number;
  brush:string;
  layout:KeyDef[];
  selected:number[];
  keySlot:number;
  hasMatrix:boolean;
  settings:Settings|null;
  busy:boolean;
  isG513:boolean;
  hasPhoto:boolean;
  g513Variant:G513Layout;
  g513LayoutConfirmed:boolean;
  g513LayoutSaved:boolean;
  hasKnob:boolean;
  hasScreen:boolean;
  screenPreviewUrl:string;
  screenPreviewPlacement:string;
  currentTime:Date;
  localTime:string;
  ledFor:(key:KeyDef)=>string;
  actionLabel:(slot:number)=>string;
  isRemapped:(key:KeyDef)=>boolean;
  onchooseg513layout:(event:Event)=>void;
  ongroup:(kind:string)=>void;
  onclearselection:()=>void;
  onkeydown:(slot:number)=>void;
  onkeyhover:(slot:number)=>void;
  onkeyclick:(slot:number,shift:boolean)=>void;
  onopenscreen:()=>void;
}=$props();
function t(message:string){return translate(locale,message);}

const activePhoto=$derived(isG513?g513Carbon:x85Lavender);
const showPhoto=$derived(hasPhoto&&photoView);
// Frame the keyboard body, excluding the transparent margins of the source PNG.
// Apply the same coordinates to the photo, key hotspots and TFT preview.
const photoFrame=$derived(isG513?{x:25,y:245,width:1334,height:410}:{x:35,y:105,width:1705,height:745});
function photoBounds(rect:{x:number;y:number;width:number;height:number}){
  return {left:(rect.x-photoFrame.x)/photoFrame.width*100,top:(rect.y-photoFrame.y)/photoFrame.height*100,width:rect.width/photoFrame.width*100,height:rect.height/photoFrame.height*100};
}
const photoImageBounds=$derived(photoBounds(isG513?{x:0,y:0,width:1384,height:1038}:{x:0,y:0,width:1774,height:887}));
const photoScreenBounds=$derived(photoBounds({x:1586,y:593,width:82,height:75}));
// Diagram frame: 800 units wide. The height follows the layout so 60–65 % boards
// have no empty band; the X85 keeps its frame because its TFT is placed in it.
const diagramHeight=$derived(hasScreen?330:Math.min(330,Math.max(...layout.map(key=>key.y+key.height))+20));
// Photo coordinates are visual only; USB slots and HID codes stay in the device layout.
function keyBounds(key:KeyDef){
  if(showPhoto){const positions=isG513?g513PhotoLayout:x85PhotoLayout;return photoBounds(positions[key.code as keyof typeof positions]);}
  if(isG513)return {left:key.x/11.52,top:key.y/3.58,width:key.width/11.52,height:key.height/3.58};
  return {left:(key.x+15)/8,top:(key.y+10)/diagramHeight*100,width:key.width/8,height:key.height/diagramHeight*100};
}
</script>

<section
  class="keyboard-card"
  class:stealth-board={stealthCaps}
  class:assignments={section==='keys'}
  class:effect-wave={section==='lighting'&&lightTab==='effects'&&[3,4,5,10,11,12,15].includes(mode)}
  class:effect-breathe={section==='lighting'&&lightTab==='effects'&&[2,6,16,17,18].includes(mode)}
  style:--board-brightness={section==='lighting'&&lightTab==='effects'?0.25+(brightness/4)*0.75:1}
  aria-label={t("Distribución real de ")+(settings?.model_name??'X85 Pro')}
>
  {#if isG513}
  <div class="keyboard-layout-choice">
    <label for="g513-physical-layout">{t('Distribución física')}<select id="g513-physical-layout" aria-label={t('Distribución física')} value={g513LayoutConfirmed?g513Variant:''} onchange={onchooseg513layout} disabled={busy}><option value="" disabled>{t('Selecciona la distribución')}</option>{#each G513_LAYOUTS as option}<option value={option.id}>{option.label}</option>{/each}</select></label>
    <small>{t(g513LayoutSaved?'Distribución elegida y guardada para este teclado.':g513LayoutConfirmed?'Distribución aplicada solo en esta sesión.':'Distribución sin confirmar. Elige la que coincide con las teclas de tu teclado.')}</small>
  </div>
  {/if}
  <div class="stage-bar">
    {#if section==='lighting'&&lightTab==='perkey'}
      <div class="group-buttons">
        <button disabled={busy||!settings} onclick={()=>ongroup('all')}>{t("Todas (")}{layout.length})</button>
        <button disabled={busy||!settings} onclick={()=>ongroup('wasd')}>WASD</button>
        {#if layout.some(k=>k.code.startsWith('Arrow'))}
          <button disabled={busy||!settings} onclick={()=>ongroup('arrows')}>{t("Flechas")}</button>
        {/if}
        {#if layout.some(k=>/^F\d+$/.test(k.code))}
          <button disabled={busy||!settings} onclick={()=>ongroup('function')}>{t("Fila F")}</button>
        {/if}
        <button disabled={busy||!settings} onclick={()=>ongroup('numbers')}>1–0</button>
        <button disabled={busy} onclick={onclearselection}>{t("Ninguna")}</button>
      </div>
    {:else if section==='lighting'}
      <span class="stage-hint">{t("Efecto:")} <strong>{t(effects[mode]??'')??t("Personalizado")}</strong></span>
    {:else}
      <span class="stage-hint">{t("Haz clic en cualquier tecla para asignarle una función")}</span>
    {/if}

    <div class="stage-right">
      {#if section==='lighting'&&lightTab==='perkey'}
        <button
          class="chip-toggle"
          class:active={paintOnClick}
          disabled={busy||!settings}
          onclick={()=>paintOnClick=!paintOnClick}
          title={t("Pinta automáticamente al hacer clic o arrastrar")}
        >
          <i class="swatch-dot" style:background={brush}></i>
          {t("Pintar al tocar")}
        </button>
      {/if}
      {#if hasPhoto}
        <div class="keyboard-view-switch" role="group" aria-label={t("Vista del teclado")}>
          <button class:active={photoView} aria-pressed={photoView} onclick={()=>photoView=true}>{t("Foto")}</button>
          <button class:active={!photoView} aria-pressed={!photoView} onclick={()=>photoView=false}>{t("Esquema")}</button>
        </div>
      {/if}
      {#if !showPhoto}
      <button
        class="chip-toggle"
        class:active={stealthCaps}
        onclick={()=>stealthCaps=!stealthCaps}
      >
        {stealthCaps?'Keycaps: Stealth':t("Keycaps: Original")}
      </button>
      {/if}
    </div>
  </div>

  <div class="board-viewport" class:photo-viewport={showPhoto}>
    <div class="board" class:photo-board={showPhoto} class:g513-board={isG513} style:aspect-ratio={showPhoto?`${photoFrame.width} / ${photoFrame.height}`:isG513?'1152 / 358':`800 / ${diagramHeight}`} style:--board-ratio={showPhoto?photoFrame.width/photoFrame.height:isG513?1152/358:800/diagramHeight}>
      {#if showPhoto}<img class="keyboard-photo" src={activePhoto} alt="" draggable="false"
        style:left={photoImageBounds.left+'%'} style:top={photoImageBounds.top+'%'}
        style:width={photoImageBounds.width+'%'} style:height={photoImageBounds.height+'%'}/>{/if}
      {#each layout as key}
        {@const isSelected = section==='lighting'&&lightTab==='perkey'?selected.includes(key.slot):section==='keys'&&keySlot===key.slot}
        {@const led = ledFor(key)}
        {@const bounds = keyBounds(key)}
        <button
          class="physical-key"
          class:iso-enter={isG513&&g513Variant!=='us-ansi'&&key.code==='Enter'}
          data-code={key.code}
          data-slot={key.slot}
          class:selected={isSelected}
          class:remapped={section==='keys'&&isRemapped(key)}
          class:accent={['Escape','Enter','Space','ArrowLeft','ArrowRight','ArrowUp','ArrowDown'].includes(key.code)}
          class:dark={['F5','F6','F7','F8','Tab','CapsLock','ShiftLeft','ShiftRight','ControlLeft','ControlRight','MetaLeft','AltLeft','AltRight','Fn','Delete'].includes(key.code)}
          style:left={bounds.left+'%'}
          style:top={bounds.top+'%'}
          style:width={bounds.width+'%'}
          style:height={bounds.height+'%'}
          style:--led={led}
          disabled={!settings||busy||(section==='lighting'&&lightTab==='effects')}
          onpointerdown={()=>onkeydown(key.slot)}
          onpointerenter={()=>onkeyhover(key.slot)}
          onclick={e=>onkeyclick(key.slot,e.shiftKey)}
          aria-label={t("Tecla ")+(key.label||t("Espacio"))}
          aria-pressed={isSelected}
          title={(key.label||t("Espacio"))+(section==='keys'?' → '+actionLabel(key.slot):'')}
        >
          <span class="key-top">
            <span class="key-legend">{key.label}</span>
            {#if section==='keys'&&hasMatrix&&(!showPhoto||isRemapped(key))}
              <small>{actionLabel(key.slot)!==key.label?actionLabel(key.slot):''}</small>
            {/if}
          </span>
          <i></i>
        </button>
      {/each}

      {#if hasKnob&&!showPhoto}
        <div class="knob" class:knob-65={!hasScreen} style:top={!hasScreen?(330*0.098/diagramHeight*100)+'%':null} title={t("Perilla de volumen")}><i></i></div>
      {/if}

      {#if hasScreen}
        <button
          class="mini-screen"
          style:left={showPhoto?photoScreenBounds.left+'%':null}
          style:top={showPhoto?photoScreenBounds.top+'%':null}
          style:width={showPhoto?photoScreenBounds.width+'%':null}
          style:height={showPhoto?photoScreenBounds.height+'%':null}
          class:has-image={!!screenPreviewUrl}
          title={t("Configurar pantalla TFT")}
          aria-label={t("Abrir configuración de pantalla")}
          onclick={onopenscreen}
          disabled={busy}
        >
          {#if screenPreviewUrl}
            <img class="screen-art" src={screenPreviewUrl} style:transform={screenPreviewPlacement} alt={t("Vista previa de pantalla")}/>
          {:else}
            <span>{settings?.model_name??'X85'}</span>
            <strong><time datetime={currentTime.toISOString()} title={t("Hora local del PC")}>{localTime}</time></strong>
            <small>P0{(settings?.profile??0)+1}</small>
          {/if}
        </button>
      {/if}
    </div>
  </div>
</section>
