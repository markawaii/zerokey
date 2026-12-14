<script lang="ts">
import ConsoleIcon from './ConsoleIcon.svelte';
import LogitechKeyboardImage from './LogitechKeyboardImage.svelte';
import HeadsetImage from './HeadsetImage.svelte';
import MouseImage from './MouseImage.svelte';
import {translate,type Locale} from './i18n';
import {getModelSpec,type ConnectedDevice} from './devices';
import {type MouseDevice,type MouseColor,demoMice,mouseModelName} from './mouse';
import type {Headset} from './headset';
import {demoDevices,keyboardCovers} from './keyboard';

let {locale,deviceSearch=$bindable(''),devices,mice,headsets,mouseColor,showDisconnected,busy,onopenkeyboard,onopenmouse,onopenheadset}:{
  locale:Locale;
  deviceSearch?:string;
  devices:ConnectedDevice[];
  mice:MouseDevice[];
  headsets:Headset[];
  mouseColor:MouseColor;
  showDisconnected:boolean;
  busy:boolean;
  onopenkeyboard:(device:ConnectedDevice,readOnly:boolean)=>void;
  onopenmouse:(device:MouseDevice,readOnly:boolean)=>void;
  onopenheadset:(headset:Headset)=>void;
}=$props();
function t(message:string){return translate(locale,message);}

function matchesDevice(name:string,vendor:string,model:string,usb=''){
  const normalize=(value:string)=>value.normalize('NFD').replace(/[̀-ͯ]/g,'').toLowerCase();
  return normalize(`${name} ${vendor} ${model} ${usb}`).includes(normalize(deviceSearch.trim()));
}
const deviceSections=$derived([
  {id:'connected',title:'Conectados ahora',keyboards:devices.filter(dev=>matchesDevice(dev.name,dev.vendor,dev.model_id,dev.usb_id)),headsets:headsets.filter(h=>matchesDevice(h.name,'HyperX','cloud-flight-s')),mice:mice.filter(mouse=>matchesDevice(mouseModelName(mouse)+' '+mouse.name,'Logitech',mouse.model_id))},
  ...(showDisconnected?[{id:'disconnected',title:'Disconnected devices',headsets:[] as Headset[],keyboards:demoDevices.filter(example=>!devices.some(dev=>dev.model_id===example.model_id)&&matchesDevice(example.name,example.vendor,example.model_id,example.usb_id)),mice:demoMice.filter(example=>!mice.some(mouse=>mouse.model_id===example.model_id)&&matchesDevice(mouseModelName(example),'Logitech',example.model_id))}]:[])
]);
</script>

<div class="hub-shell">
  <div class="hub-stage-head">
    <h1>{t('Mis dispositivos')}</h1>
    <span class="console-caption">{devices.length+mice.length+headsets.length} {t('conectados')}</span>
    <label class="hub-search"><ConsoleIcon name="search" size={16}/><input type="search" bind:value={deviceSearch} aria-label={t('Search devices')} placeholder={t('Search devices')} autocomplete="off"/></label>
  </div>

  <div class="hub-content">
    {#each deviceSections as deviceSection}
    {@const offline=deviceSection.id==='disconnected'}
    <section class="hub-device-section" data-device-section={deviceSection.id} aria-labelledby={'devices-'+deviceSection.id}>
      {#if offline}<h2 id={'devices-'+deviceSection.id}>{t(deviceSection.title)}<span>{deviceSection.keyboards.length+deviceSection.mice.length+deviceSection.headsets.length}</span></h2>
      {:else}<h1 id={'devices-'+deviceSection.id}>{t(deviceSection.title)}<span>{deviceSection.keyboards.length+deviceSection.mice.length+deviceSection.headsets.length}</span></h1>{/if}
    {#if deviceSection.keyboards.length > 0||deviceSection.mice.length > 0||deviceSection.headsets.length > 0}
      <div class="hub-grid">
        {#each deviceSection.keyboards as dev}
          {@const spec = getModelSpec(dev.model_id)}
          {@const miniWidth = dev.model_id==='logitech-g513'?1152:800}
          {@const miniHeight = dev.model_id==='logitech-g513'?358:330}
          <button class="hub-card" class:offline-card={offline} data-model={dev.model_id} data-connected={!offline} onclick={()=>onopenkeyboard(dev,offline)} disabled={busy}>
            <div class="hub-card-top"><span><i class="online-dot" class:offline-dot={offline}></i>{offline?t('Disconnected'):'USB'}</span><span>{dev.usb_id}</span></div>
            {#if keyboardCovers[dev.model_id]}
              <div class="mini-board-wrap keyboard-cover">{#if dev.model_id==='logitech-g513'}<LogitechKeyboardImage/>{:else}<img src={keyboardCovers[dev.model_id]} alt={dev.name}/>{/if}</div>
            {:else}
            <div class="mini-board-wrap">
              <div class="mini-board">
                {#each spec.layout as k}
                  <span
                    class="mini-key"
                    style:left={(k.x+15)/miniWidth*100+'%'}
                    style:top={(k.y+10)/miniHeight*100+'%'}
                    style:width={k.width/miniWidth*100+'%'}
                    style:height={k.height/miniHeight*100+'%'}
                    style:--mini-hue={Math.round((k.x*0.42+k.y*0.35)%360)}
                  ></span>
                {/each}
                {#if spec.has_knob}
                  <span class="mini-knob" class:knob-65={!spec.has_screen}></span>
                {/if}
                {#if spec.has_screen}
                  <span class="mini-tft"></span>
                {/if}
              </div>
            </div>
            {/if}

            <div class="hub-card-label">
              <span class="hub-name">
                <i class="online-dot" class:offline-dot={offline}></i>
                {dev.name}
              </span>
              <small>{offline?t('Disconnected'):spec.layout.length+' '+t("teclas")}</small>
            </div>
            <div class="capability-chips"><span>RGB</span>{#if dev.capabilities.key_remapping}<span>{t('Teclas')}</span>{/if}{#if dev.capabilities.macros}<span>{t('Macros')}</span>{/if}{#if dev.has_screen}<span>TFT 128²</span>{/if}{#if !dev.capabilities.lighting_readback}<span class="dim">{t('Sin lectura')}</span>{/if}</div>
          </button>
        {/each}
        {#each deviceSection.headsets as headset}
          <button class="hub-card headset-hub-card" data-model="hyperx-cloud-flight-s" disabled={busy} onclick={()=>onopenheadset(headset)}>
            <div class="hub-card-top"><span><i class="online-dot experimental-dot"></i>USB · EXP</span><span>0951:16ea</span></div>
            <div class="mini-board-wrap"><HeadsetImage compact/></div>
            <div class="hub-card-label"><span class="hub-name"><i class="online-dot"></i>{headset.name}</span><small>{t('Audífono')}</small></div><div class="capability-chips"><span>{t('Batería')}</span><span>{t('Volumen')}</span><span>DSP</span></div>
          </button>
        {/each}
        {#each deviceSection.mice as mouseDevice}
          <button class="hub-card mouse-hub-card" class:offline-card={offline} data-model={mouseDevice.model_id} data-connected={!offline} disabled={busy} onclick={()=>onopenmouse(mouseDevice,offline)}>
            <div class="hub-card-top"><span><i class="online-dot" class:offline-dot={offline}></i>{offline?t('Disconnected'):mouseDevice.identity.service_owner.startsWith('hidpp-native-')?'USB · HID++':'RATBAGD · HID++'}</span><span>LOGITECH</span></div>
            <div class="mini-board-wrap"><MouseImage compact color={mouseColor} model={mouseDevice.model_id}/></div>
            <div class="hub-card-label"><span class="hub-name"><i class="online-dot" class:offline-dot={offline}></i>{mouseModelName(mouseDevice)}</span><small>{offline?t('Disconnected'):t('Mouse')}</small></div><div class="capability-chips"><span>DPI</span><span>{t('Botones')}</span><span>{t('Batería')}</span></div>
          </button>
        {/each}
      </div>
    {:else}
      <div class="hub-empty">
        <p>{deviceSearch.trim()?t('No matching devices'):offline?t('No disconnected devices'):t('No devices connected')}</p>
      </div>
    {/if}
    </section>
    {/each}
  </div>
</div>
