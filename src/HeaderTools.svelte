<script lang="ts">
import DesktopPreferences from './DesktopPreferences.svelte';
import {translate,type Locale} from './i18n';
let {locale=$bindable('en')}:{locale:Locale}=$props();
function t(message:string){return translate(locale,message);}
</script>
<div class="header-tools" role="group" aria-label={t('App controls')}>
  <DesktopPreferences bind:locale/>
</div>
