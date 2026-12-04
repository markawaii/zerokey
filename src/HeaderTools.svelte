<script lang="ts">
import LanguagePicker from './LanguagePicker.svelte';
import ConsoleIcon from './ConsoleIcon.svelte';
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
  <LanguagePicker bind:locale/>
  <DesktopPreferences {locale}/>
  <a class="repo-link" href="https://github.com/markawaii/zerokey" target="_blank" rel="noopener noreferrer" onclick={openRepository} title={t('Abrir el repositorio en GitHub')} aria-label={t('Abrir el repositorio en GitHub')}>
    <img src={githubLogo} alt="" width="16" height="16"/><span>GitHub</span>
    <span class="external-arrow"><ConsoleIcon name="external" size={14}/></span>
  </a>
</div>
