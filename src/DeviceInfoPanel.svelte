<script lang="ts">
import LogitechKeyboardImage from './LogitechKeyboardImage.svelte';
import {translate,type Locale} from './i18n';
import type {DeviceCapabilities} from './capabilities';
import type {DeviceModelSpec} from './devices';
import {keyboardCovers,type Settings} from './keyboard';

let {locale,settings,spec,capabilities,hasScreen,busy,onexport,onundo}:{
  locale:Locale;
  settings:Settings|null;
  spec:DeviceModelSpec;
  capabilities:DeviceCapabilities;
  hasScreen:boolean;
  busy:boolean;
  onexport:()=>void;
  onundo:()=>void;
}=$props();
function t(message:string){return translate(locale,message);}
const isG513=$derived(spec.model_id==='logitech-g513');
</script>

<div class="device-grid">
  <section class="panel device-identity">
    <h2>Hardware</h2>
    {#if keyboardCovers[spec.model_id]}<div class="device-pedestal">{#if isG513}<LogitechKeyboardImage/>{:else}<img src={keyboardCovers[spec.model_id]} alt={settings?.model_name??spec.name}/>{/if}</div>{/if}
    <dl>
      <div><dt>{t("Modelo")}</dt><dd>{settings?`${settings.vendor} ${settings.model_name}`:'Attack Shark X85 Pro'}</dd></div>
      <div><dt>Firmware</dt><dd class="mono">{settings?.firmware??'—'}</dd></div>
      <div><dt>{t("Perfil activo")}</dt><dd class="mono">{isG513?'—':settings?(settings.profile+1)+' / 3':'—'}</dd></div>
      <div><dt>Debounce</dt><dd class="mono">{isG513?'—':(settings?.debounce??'—')+' ms'}</dd></div>
      <div><dt>ID / USB</dt><dd class="mono">{settings?`${settings.usb_id} · ID ${settings.device_id}`:'3151:4015 · ID 1724'}</dd></div>
    </dl>
    <div class="device-capabilities"><h3>{t('Funciones del dispositivo')}</h3>
      {#each [{label:'Lectura de configuración',supported:capabilities.lighting_readback},{label:'Teclas',supported:capabilities.key_remapping},{label:'Macros',supported:capabilities.macros},{label:'Pantalla',supported:hasScreen}] as capability}<div><span>{t(capability.label)}</span><span class:available={capability.supported}>{t(capability.supported?'Disponible':'No disponible')}</span></div>{/each}
    </div>
  </section>

  <section class="panel device-actions-card">
    <h2>{t("Copias de seguridad")}</h2>
    <div class="action-row">
      <div>
        <strong>{t("Exportar configuración")}</strong>
        <small>{capabilities.lighting_readback?t("Mapas de teclas, capa Fn, colores y macros"):t("La lectura de configuración de este teclado aún no está implementada")}</small>
      </div>
      <button class="button primary" disabled={!settings||busy||!capabilities.lighting_readback} onclick={onexport}>{t("Guardar copia local")}</button>
    </div>
    <hr/>
    <div class="action-row">
      <div>
        <strong>{t("Restaurar estado previo")}</strong>
        <small>{capabilities.lighting_readback?t("Solo copias identificadas de este teclado. Sin número de serie, se limitan a esta ejecución."):t("No hay estado previo leído de este teclado para restaurar")}</small>
      </div>
      <button class="button secondary" disabled={!settings||busy||!capabilities.lighting_readback} onclick={onundo}>{t("Restaurar último cambio")}</button>
    </div>
  </section>
</div>
