<script lang="ts">
import ConsoleIcon from './ConsoleIcon.svelte';
import {translate,type Locale} from './i18n';
let {locale=$bindable('en')}:{locale:Locale}=$props();
const languages:{code:Locale;label:string}[]=[{code:'en',label:'English'},{code:'es',label:'Español'}];
const listId='app-language-options';
let root:HTMLDivElement,trigger:HTMLButtonElement;
let opened=$state(false),activeIndex=$state(0);
let typed='',lastTyped=0;
function t(value:string){return translate(locale,value);}
function open(){activeIndex=Math.max(0,languages.findIndex(language=>language.code===locale));typed='';opened=true;}
function choose(index:number){locale=languages[index].code;opened=false;trigger.focus();}
function keydown(event:KeyboardEvent){
 if(event.key==='ArrowDown'||event.key==='ArrowUp'){
  event.preventDefault();
  if(!opened)open();else activeIndex=(activeIndex+(event.key==='ArrowDown'?1:-1)+languages.length)%languages.length;
 }else if(event.key==='Home'||event.key==='End'){
  event.preventDefault();if(!opened)open();activeIndex=event.key==='Home'?0:languages.length-1;
 }else if(event.key==='Enter'||event.key===' '){
  event.preventDefault();if(opened)choose(activeIndex);else open();
 }else if(event.key==='Escape'&&opened){
  event.preventDefault();event.stopPropagation();opened=false;
 }else if(event.key==='Tab')opened=false;
 else if(event.key.length===1&&!event.ctrlKey&&!event.metaKey&&!event.altKey){
  event.preventDefault();if(!opened)open();
  const now=performance.now();typed=now-lastTyped>700?event.key.toLowerCase():typed+event.key.toLowerCase();lastTyped=now;
  const normalize=(value:string)=>value.normalize('NFD').replace(/[\u0300-\u036f]/g,'').toLowerCase();
  const next=languages.findIndex(language=>normalize(language.label).startsWith(normalize(typed)));
  if(next>=0)activeIndex=next;
 }
}
function outside(event:PointerEvent){if(opened&&root&&!root.contains(event.target as Node))opened=false;}
function blur(event:FocusEvent){if(!event.relatedTarget||!root.contains(event.relatedTarget as Node))opened=false;}
</script>

<svelte:window onpointerdown={outside}/>
<div class="language-control" bind:this={root} onfocusout={blur}>
 <button class="language-trigger" class:expanded={opened} type="button" bind:this={trigger}
  role="combobox" aria-label={t('Idioma de la aplicación')} aria-haspopup="listbox" aria-expanded={opened}
  aria-controls={opened?listId:undefined} aria-activedescendant={opened?listId+'-'+languages[activeIndex].code:undefined}
  onkeydown={keydown} onclick={()=>{if(opened)opened=false;else open();}}>
  <ConsoleIcon name="globe" size={18}/>
  <span class="current-language">{languages.find(language=>language.code===locale)?.label}</span>
  <span class="language-arrow"><ConsoleIcon name="chevron-down" size={14}/></span>
 </button>
 {#if opened}
  <div id={listId} class="language-menu" role="listbox" aria-label={t('Idioma de la aplicación')}>
   {#each languages as language,index}
    <button id={listId+'-'+language.code} class="language-option" class:highlighted={activeIndex===index}
     type="button" role="option" aria-selected={locale===language.code} aria-label={language.label} tabindex="-1"
     onpointermove={()=>activeIndex=index} onpointerdown={event=>event.preventDefault()} onclick={()=>choose(index)}>
     <span class="language-name">{language.label}</span><span class="language-code">{language.code.toUpperCase()}</span>
     <span class="language-check">{#if locale===language.code}<ConsoleIcon name="check" size={16}/>{/if}</span>
    </button>
   {/each}
  </div>
 {/if}
</div>

<style>
.language-control{position:relative;flex:none}
.language-trigger{display:flex;align-items:center;gap:8px;height:30px;min-width:142px;padding:0 9px;border:1px solid var(--border-bright);background:var(--surface-input);color:var(--text-secondary);font:12px 'IBM Plex Sans',sans-serif;cursor:pointer}
.current-language{flex:1;text-align:left}
.language-trigger>:global(.console-icon){color:var(--muted)}
.language-arrow{display:grid;place-items:center;color:var(--muted);transition:transform .12s}
.language-trigger:hover,.language-trigger.expanded{border-color:var(--amber);color:var(--text)}
.language-trigger.expanded .language-arrow{transform:rotate(180deg);color:var(--amber)}
.language-trigger:focus-visible{outline:2px solid var(--amber);outline-offset:2px}
.language-menu{position:absolute;top:calc(100% + 12px);right:0;z-index:90;width:196px;padding:5px;background:var(--surface);border:1px solid var(--border-bright);box-shadow:0 10px 28px #0007}
.language-option{display:flex;align-items:center;gap:10px;width:100%;min-height:38px;padding:8px 10px;border:0;border-left:2px solid transparent;background:transparent;color:var(--text-secondary);font:13px 'IBM Plex Sans',sans-serif;text-align:left;cursor:pointer}
.language-name{flex:1}.language-code{font:10px var(--mono);color:var(--muted)}
.language-check{display:grid;place-items:center;width:16px;min-height:16px;color:var(--amber)}
.language-option.highlighted{background:var(--surface-elevated);color:var(--text)}
.language-option[aria-selected=true]{border-left-color:var(--amber);color:var(--amber)}
.language-option[aria-selected=true].highlighted{background:#ffb54712}
@media(max-width:600px){.language-menu{left:0;right:auto}}
@media(prefers-reduced-motion:reduce){.language-arrow{transition:none}}
</style>
