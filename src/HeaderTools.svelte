<script lang="ts">
import DesktopPreferences from './DesktopPreferences.svelte';
import {invoke} from '@tauri-apps/api/core';
import githubLogo from './assets/github.svg';
import {translate,type Locale} from './i18n';
let {locale=$bindable('en'),onerror}:{locale:Locale;onerror:(message:string)=>void}=$props();
function t(message:string){return translate(locale,message);}
async function openRepository(event:MouseEvent){
  if(!('__TAURI_INTERNALS__' in window))return;
  event.preventDefault();
  try{await invoke('open_repository');}catch(error){onerror(String(error));}
}
</script>
<div class="header-tools" role="group" aria-label={t('App controls')}>
  <label class="language-picker" title={t('Idioma de la aplicación')}>
    <svg viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="1.6" aria-hidden="true"><circle cx="12" cy="12" r="9"/><ellipse cx="12" cy="12" rx="4" ry="9"/><path d="M3 12h18"/></svg>
    <select aria-label={t('Idioma de la aplicación')} bind:value={locale}><option value="en">English</option><option value="es">Español</option></select>
    <svg class="language-chevron" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" aria-hidden="true"><path d="m4 6 4 4 4-4" stroke-linecap="round" stroke-linejoin="round"/></svg>
  </label>
  <DesktopPreferences {locale}/>
  <a class="repo-link" href="https://github.com/markawaii/zerokey" target="_blank" rel="noopener noreferrer" onclick={openRepository} title={t('Abrir el repositorio en GitHub')} aria-label={t('Abrir el repositorio en GitHub')}>
    <img src={githubLogo} alt="" width="16" height="16"/><span>GitHub</span>
    <svg class="external-arrow" viewBox="0 0 16 16" width="12" height="12" fill="none" stroke="currentColor" stroke-width="1.5" aria-hidden="true"><path d="M4 12 12 4M5 4h7v7" stroke-linecap="round" stroke-linejoin="round"/></svg>
  </a>
</div>
