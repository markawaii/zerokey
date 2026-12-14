<script lang="ts">
import {tick} from 'svelte';
import appIcon from '../app-icon.svg';
import {version as appVersion} from '../package.json';
import ConsoleIcon from './ConsoleIcon.svelte';
import HeaderTools from './HeaderTools.svelte';
import {translate,type Locale} from './i18n';
import type {ConnectedDevice} from './devices';
import {type MouseDevice,mouseModelName} from './mouse';
import type {Headset} from './headset';
import type {Settings} from './keyboard';

let {locale=$bindable(),view,devices,mice,headsets,settings,selectedMouse,selectedHeadset,disabled,onhub,onopenkeyboard,onopenmouse,onopenheadset,onerror}:{
  locale:Locale;
  view:'hub'|'workspace'|'mouse'|'headset';
  devices:ConnectedDevice[];
  mice:MouseDevice[];
  headsets:Headset[];
  settings:Settings|null;
  selectedMouse:MouseDevice|null;
  selectedHeadset:Headset|null;
  disabled:boolean;
  onhub:()=>void;
  onopenkeyboard:(device:ConnectedDevice)=>void;
  onopenmouse:(device:MouseDevice)=>void;
  onopenheadset:(headset:Headset)=>void;
  onerror:(message:string)=>void;
}=$props();
function t(message:string){return translate(locale,message);}

let deviceTabs:HTMLElement;
// Keep the selected device visible in the horizontally scrolling device tabs when resizing the desktop window.
$effect(()=>{
  const activeDevice=[view,settings?.device_uid,selectedMouse?.identity.path,selectedHeadset?.id];
  void activeDevice;
  void tick().then(()=>{
    const active=deviceTabs?.querySelector<HTMLElement>('.current, .console-current');
    if(!active)return;
    const tab=active.getBoundingClientRect(), rail=deviceTabs.getBoundingClientRect();
    if(tab.left<rail.left)deviceTabs.scrollLeft-=rail.left-tab.left;
    else if(tab.right>rail.right)deviceTabs.scrollLeft+=tab.right-rail.right;
  });
});
</script>

<header class="console-bar">
  <button class="console-logo" onclick={onhub} {disabled} aria-label={t('Mis dispositivos')} title={'ZeroKey v'+appVersion}><img src={appIcon} alt="" width="26" height="26"/><small class="console-version">v{appVersion}</small></button>
  <nav bind:this={deviceTabs} class="console-tabs" aria-label={t('Dispositivos')}>
    <button class:current={view==='hub'} aria-current={view==='hub'?'page':undefined} onclick={onhub} {disabled}><ConsoleIcon name="hub" size={15}/> HUB <small>{devices.length+mice.length+headsets.length}</small></button>
    {#each devices as dev}
      <button class:current={view==='workspace'&&settings?.device_uid===dev.id} aria-current={view==='workspace'&&settings?.device_uid===dev.id?'page':undefined} {disabled} onclick={()=>onopenkeyboard(dev)}><i class="online-dot" aria-hidden="true"></i>{dev.name}<small>{dev.usb_id}</small></button>
    {/each}
    {#each mice as mouseDevice}
      <button class:current={view==='mouse'&&selectedMouse?.identity.path===mouseDevice.identity.path} aria-current={view==='mouse'&&selectedMouse?.identity.path===mouseDevice.identity.path?'page':undefined} {disabled} onclick={()=>onopenmouse(mouseDevice)}><i class="online-dot" aria-hidden="true"></i>{mouseDevice.model_id==='logitech-superlight'?'PRO X Superlight':mouseModelName(mouseDevice)}</button>
    {/each}
    {#each headsets as headset}
      <button class:current={view==='headset'&&selectedHeadset?.id===headset.id} aria-current={view==='headset'&&selectedHeadset?.id===headset.id?'page':undefined} {disabled} onclick={()=>onopenheadset(headset)}><i class="online-dot experimental-dot" aria-hidden="true"></i>{headset.name}</button>
    {/each}
    {#if view==='workspace'&&settings&&!devices.some(d=>d.id===settings?.device_uid)}<span class="console-current"><i class="online-dot offline-dot"></i>{settings.model_name}<small>{t('Disconnected')}</small></span>{/if}
    {#if view==='mouse'&&selectedMouse&&!mice.length}<span class="console-current">{mouseModelName(selectedMouse)} <small>{t('Disconnected')}</small></span>{/if}
  </nav>
  <div class="console-tools"><HeaderTools bind:locale {onerror}/></div>
</header>
