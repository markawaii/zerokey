<script lang="ts">
import ConsoleIcon from './ConsoleIcon.svelte';
import {invoke} from '@tauri-apps/api/core';
import githubLogo from './assets/github.svg';
import {version as appVersion} from '../package.json';
import {translate,type Locale} from './i18n';
let {locale,onerror}:{locale:Locale;onerror:(message:string)=>void}=$props();
function t(message:string){return translate(locale,message);}
async function openRepository(event:MouseEvent){
  if(!('__TAURI_INTERNALS__' in window))return;
  event.preventDefault();
  try{await invoke('open_repository');}catch(error){onerror(String(error));}
}
</script>

<footer class="app-footer">
  <span class="app-version">ZeroKey <span class="sr-only">{t('Versión')}</span> v{appVersion}</span>
  <a class="repo-link" href="https://github.com/markawaii/zerokey" target="_blank" rel="noopener noreferrer" onclick={openRepository} title={t('Abrir el repositorio en GitHub')} aria-label={t('Abrir el repositorio en GitHub')}>
    <img src={githubLogo} alt="" width="14" height="14"/><span>markawaii/zerokey</span>
    <span class="external-arrow" aria-hidden="true"><ConsoleIcon name="external" size={12}/></span>
  </a>
</footer>
