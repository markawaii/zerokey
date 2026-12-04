<script lang="ts">
import DiagnosticButton from './DiagnosticButton.svelte';
import ToastNotice from './ToastNotice.svelte';
import ErrorAlert from './ErrorAlert.svelte';
import ConsoleIcon from './ConsoleIcon.svelte';
import {onMount} from 'svelte';
import {invoke} from '@tauri-apps/api/core';
import MouseImage from './MouseImage.svelte';
import {translate,type Locale} from './i18n';
import {type MouseDevice,type MouseColor,type MouseState,type MouseStatus,type MouseDiscovery,type MouseProfile,type MouseChange,type MouseMapping,demoMouseState,mouseModelName,mouseButtonNames,mouseSpecialActions,mouseMediaKeys,mouseKeyOptions,mouseKeyName,mappingLabel,shortcutMapping,findReconnectedMouse,batteryLabel} from './mouse';
let {device,locale=$bindable('en'),color=$bindable('black'),onback,preview=false,readOnly=false}:{device:MouseDevice;locale:Locale;color:MouseColor;onback:()=>void;preview?:boolean;readOnly?:boolean}=$props();
function t(message:string){return translate(locale,message);}
let selectedDevice=$state<MouseDevice|null>(null),telemetry=$state<MouseStatus|null>(null);
let connectionState=$state<'checking'|'connected'|'unreadable'|'disconnected'>('checking');
const currentDevice=$derived(selectedDevice??device);
const nativeBackend=$derived(currentDevice.identity.service_owner.startsWith('hidpp-native-'));
const connected=$derived(!readOnly&&(preview||connectionState==='connected'));
let refreshing=false,disposed=false;
let data=$state<MouseState|null>(null),busy=$state(false),error=$state(''),message=$state(''),canUndo=$state(false),lastBackup=$state('');
const battery=$derived(connected?(telemetry?telemetry.battery:data?.battery??null):null);
let section=$state<'performance'|'buttons'|'device'>('performance'),profileIndex=$state(0),resolutionIndex=$state(0),dpiX=$state(800),dpiY=$state(800),rate=$state(1000),buttonIndex=$state(3),action=$state('keep'),shortcutKey=$state(33),modifiers=$state<number[]>([]);
const profile=$derived(data?.profiles.find(p=>p.index===profileIndex));
const resolution=$derived(profile?.resolutions.find(r=>r.index===resolutionIndex));
const button=$derived(profile?.buttons.find(b=>b.index===buttonIndex));
const activeProfile=$derived(data?.profiles.find(p=>p.active));
function populate(p:MouseProfile|undefined){if(!p)return;resolutionIndex=p.resolutions.find(r=>r.active)?.index??p.resolutions[0]?.index??0;const r=p.resolutions.find(r=>r.index===resolutionIndex);dpiX=r?.dpi[0]??800;dpiY=r?.dpi[1]??800;rate=p.report_rate;action='keep';}
async function run(work:()=>Promise<void>){if(busy)return;busy=true;error='';message='';try{await work();}catch(e){error=String(e);}finally{busy=false;}}
function acceptState(next:MouseState&{can_undo?:boolean}){
 data=next;selectedDevice=next.device;telemetry={device:next.device,battery:next.battery??null};
 canUndo=!!next.can_undo;profileIndex=next.profiles.find(p=>p.active)?.index??next.profiles[0]?.index??0;
 populate(next.profiles.find(p=>p.index===profileIndex));modifiers=[];connectionState='connected';
}
function markDisconnected(){
 connectionState='disconnected';canUndo=false;
 const leave=!import.meta.env.DEV&&!preview;
 if(leave)onback();
 return leave;
}
async function load(){await run(async()=>{
 try{const next=preview?demoMouseState(currentDevice):await invoke<MouseState&{can_undo?:boolean}>('read_mouse',{device:currentDevice.identity});if(!disposed)acceptState(next);}
 catch(e){connectionState='unreadable';canUndo=false;throw e;}
});}
async function refreshConnection(){
 if(preview||disposed||busy||refreshing)return;
 refreshing=true;
 try{
   let status:MouseStatus;
   try{status=await invoke<MouseStatus>('mouse_status',{device:currentDevice.identity});}
   catch(statusError){
     if(disposed||busy)return;
     const discovery=await invoke<MouseDiscovery>('list_mice');
     if(disposed||busy)return;
     const exact=discovery.devices.find(candidate=>candidate.identity.path===currentDevice.identity.path&&candidate.identity.connection===currentDevice.identity.connection&&candidate.identity.service_owner===currentDevice.identity.service_owner);
     const match=exact??findReconnectedMouse(currentDevice,discovery.devices);
     if(!match){
       if(discovery.available&&!discovery.error&&(!discovery.present||discovery.devices.length>0)){markDisconnected();return;}
       connectionState='unreadable';canUndo=false;error=String(discovery.error??statusError);return;
     }
     if(exact){
       // Enumeration still sees this device: a failed status request is not a disconnect.
       connectionState='unreadable';canUndo=false;error=String(statusError);return;
     }
     // Reopen a reconnected instance only after matching the unique model and serial.
     status={device:match,battery:null};connectionState='disconnected';
   }
   if(disposed||busy)return;
   if(connectionState==='unreadable')return;
   if(connectionState!=='connected'){
     const next=await invoke<MouseState&{can_undo?:boolean}>('read_mouse',{device:status.device.identity});
     if(disposed||busy)return;
     acceptState(next);error='';lastBackup='';message=t('Mouse reconnected. Settings were reloaded; unsaved edits were discarded.');
   }else{telemetry=status;selectedDevice=status.device;}
 }catch(e){if(!disposed&&!busy){connectionState='unreadable';canUndo=false;error=String(e);}}
 finally{refreshing=false;}
}
function chooseProfile(event:Event){profileIndex=Number((event.target as HTMLSelectElement).value);populate(profile);}
function chooseResolution(index:number){resolutionIndex=index;const r=profile?.resolutions.find(r=>r.index===index);dpiX=r?.dpi[0]??800;dpiY=r?.dpi[1]??800;}
function demoChange(change:MouseChange){
 const p=data?.profiles.find(p=>p.index===change.profile);if(!p)return;
 if(change.kind==='rate')p.report_rate=change.rate!;
 if(change.kind==='dpi'){const r=p.resolutions.find(r=>r.index===change.resolution);if(r)r.dpi=change.dpi!;}
 if(change.kind==='button'){const b=p.buttons.find(b=>b.index===change.button);if(b)b.mapping=change.mapping!;}
 if(change.kind==='enabled')p.disabled=!change.enabled;
 if(change.kind==='onboard_mode')data!.onboard_mode=change.enabled;
 if(change.kind==='active_profile')for(const other of data!.profiles)other.active=other.index===p.index;
 if(change.kind==='active_resolution')for(const r of p.resolutions)r.active=r.index===change.resolution;
}
async function apply(change:MouseChange){if(readOnly||!connected)return;await run(async()=>{
 if(preview){demoChange(change);message=t('Preview: no changes to the mouse.');return;}
 const result=await invoke<{state:MouseState;backup:string}>('apply_mouse_change',{device:currentDevice.identity,change});
 data=result.state;telemetry={device:result.state.device,battery:result.state.battery??null};canUndo=true;lastBackup=result.backup;populate(profile);if(change.kind==='dpi'&&change.resolution!==undefined)chooseResolution(change.resolution);message=t(nativeBackend?'Mouse settings confirmed through native HID++.':'Settings sent through ratbagd. Check the mouse.');
});}
async function undo(){if(readOnly||!connected)return;await run(async()=>{const result=await invoke<{state:MouseState;backup:string}>('undo_mouse_change',{device:currentDevice.identity});data=result.state;canUndo=false;lastBackup=result.backup;populate(profile);message=t(nativeBackend?'Previous mouse setting confirmed through native HID++.':'Previous mouse setting sent through ratbagd.');});}
function saveButton(){
 let mapping:MouseMapping;
 if(action==='shortcut')mapping=shortcutMapping(shortcutKey,modifiers);
 else {const [kind,value]=action.split(':');mapping={action_type:Number(kind),value:Number(value),events:[]};}
 if(profile&&button)apply({kind:'button',profile:profile.index,button:button.index,mapping});
}
onMount(()=>{
 void load();const timer=window.setInterval(()=>{void refreshConnection();},5000);
 const focused=()=>{void refreshConnection();};window.addEventListener('focus',focused);
 return()=>{disposed=true;window.clearInterval(timer);window.removeEventListener('focus',focused);};
});
</script>
<div class="shell mouse-workspace">
  <aside>
    <button class="device-switch-btn" disabled={busy} onclick={onback} aria-label={t('Switch device')} title={t('Switch device')}><span class="back-arrow"><ConsoleIcon name="arrow-left"/></span><i class="online-dot" class:offline-dot={!connected}></i><strong>{mouseModelName(currentDevice)}</strong></button>
    <nav aria-label={t('Customization')}>
      {#each [{id:'performance',label:'Performance'},{id:'buttons',label:'Buttons'},{id:'device',label:'Device'}] as tab}
        <button aria-label={t(tab.label)} class:active={section===tab.id} disabled={busy} onclick={()=>{section=tab.id as typeof section;}}><span class="nav-icon" aria-hidden="true"><ConsoleIcon name={tab.id==='performance'?'performance':tab.id==='buttons'?'buttons':'device'}/></span><span class="rail-label">{t(tab.label)}</span>{#if section===tab.id}<b></b>{/if}</button>
      {/each}
    </nav>
  </aside>
  <main>
    <header>
      <div class="header-left"><h1>{t(section==='performance'?'Performance':section==='buttons'?'Buttons':'Device')}</h1></div>
      <div class="header-actions"><DiagnosticButton {locale} mouse={currentDevice.identity} context={error}/>

      </div>
    </header>
    <ErrorAlert mouse={currentDevice.identity} message={error} title="Ajustes del ratón" action={load} actionLabel="Reintentar" actionDisabled={busy}/>
    <ToastNotice message={message}/>
    {#if !data}
      <section class="panel"><p>{busy?t('Reading mouse settings…'):t('Mouse settings are unavailable.')}</p></section>
    {:else}
      {#if data.onboard_mode!==undefined&&data.onboard_mode!==null}
      <div class="notice capability-note native-mouse-mode" role="note">
        <span>{t(data.onboard_mode?'Native HID++ controls the settings in the mouse onboard memory.':'Enable onboard memory to configure this mouse. This changes its configuration mode; existing profiles are kept.')}</span>
        <button class="button secondary compact" disabled={readOnly||busy||!connected} onclick={()=>apply({kind:'onboard_mode',profile:0,enabled:!data!.onboard_mode})}>{t(data.onboard_mode?'Use host mode':'Enable onboard memory')}</button>
      </div>
      {/if}
      <fieldset class="mouse-settings" disabled={readOnly||busy||!connected||data.onboard_mode===false} aria-label={t('Mouse settings')}>
      <section class="panel mouse-profile-bar">
        <div><label for="mouse-profile">{t('Profile to edit')}</label><select id="mouse-profile" value={profileIndex} disabled={busy} onchange={chooseProfile}>{#each data.profiles as p}<option value={p.index}>{t('Profile')} {p.index+1}{p.active?' · '+t('Active'):''}{p.disabled?' · '+t('Deshabilitado'):''}</option>{/each}</select></div>
        <div class="mouse-profile-actions">
          <button class="button secondary compact" disabled={busy||!profile||profile.disabled||profile.active} onclick={()=>profile&&apply({kind:'active_profile',profile:profile.index})}>{t('Activate profile')}</button>
          {#if profile?.capabilities.includes(102)}<button class="button secondary compact" disabled={busy||(!profile.disabled&&(profile.active||data.profiles.filter(p=>!p.disabled).length<=1))} onclick={()=>profile&&apply({kind:'enabled',profile:profile.index,enabled:profile.disabled})}>{t(profile.disabled?'Enable profile':'Disable profile')}</button>{/if}
          <button class="button secondary compact" disabled={busy||!canUndo||preview} onclick={undo}>{t('Undo last change')}</button>
        </div>
      </section>
      {#if profile?.disabled}<div class="notice capability-note mouse-profile-warning" role="note">{t('This profile is reported as disabled. Enable it explicitly before editing. ZeroKey has not changed its state.')}</div>{/if}
      {#if profile}
        {#if section==='performance'}
          <div class="mouse-performance-grid">
            <section class="panel mouse-overview"><div class="device-pedestal mouse-pedestal"><MouseImage {color} model={currentDevice.model_id}/></div><h2>{mouseModelName(currentDevice)}</h2><p>{currentDevice.name}</p><div class="mouse-telemetry" aria-live="polite"><div class="mouse-battery" class:low={battery?.percentage!==null&&battery?.percentage!==undefined&&battery.percentage<=20}><svg viewBox="0 0 28 16" width="28" height="16" fill="none" aria-hidden="true"><rect x="1" y="1" width="23" height="14" rx="3" stroke="currentColor"/><path d="M26 5v6" stroke="currentColor" stroke-width="2"/>{#if battery?.percentage!==null&&battery?.percentage!==undefined}<rect x="3" y="3" width={19*battery.percentage/100} height="10" rx="1" fill="currentColor"/>{/if}</svg><strong>{battery?.percentage!==null&&battery?.percentage!==undefined?battery.percentage+'%':'—'}</strong><span>{battery?t(batteryLabel(battery.status)):t('Battery unavailable')}</span></div></div>{#if currentDevice.model_id==='logitech-superlight'}<div class="mouse-colors" role="group" aria-label={t('Mouse appearance')}><button class:chosen={color==='black'} aria-pressed={color==='black'} onclick={()=>color='black'}><i class="black"></i>{t('Black')}</button><button class:chosen={color==='white'} aria-pressed={color==='white'} onclick={()=>color='white'}><i class="white"></i>{t('White')}</button></div>{/if}<div class="mouse-stats"><div><small>{t('Current profile')}</small><strong>{(activeProfile?.index??0)+1}</strong></div><div><small>{t('Polling rate')}</small><strong>{profile.report_rate} <span>Hz</span></strong></div><div><small>{t('Buttons')}</small><strong>{profile.buttons.length}</strong></div></div></section>
            <div class="mouse-controls-stack">
              <section class="panel"><div class="mouse-section-heading"><h2>{t('Sensitivity')}</h2><span>DPI</span></div><p class="mouse-help">{t('Choose a DPI level to edit. Changes are sent only when you save.')}</p>
                <div class="mouse-dpi-levels" aria-label={t('DPI levels')}>{#each profile.resolutions as r}<button class:chosen={resolutionIndex===r.index} disabled={busy} aria-pressed={resolutionIndex===r.index} onclick={()=>chooseResolution(r.index)}><small>{t('Level')} {r.index+1}{r.active?' · '+t('Active'):''}</small><strong>{r.dpi[0]}</strong></button>{/each}</div>
                {#if resolution}
                  <div class="field-row"><div><label for="mouse-dpi-x">{resolution.separate_axes?t('Horizontal DPI'):t('DPI value')}</label><select id="mouse-dpi-x" bind:value={dpiX} disabled={busy||profile.disabled||!resolution.allowed.length}>{#each resolution.allowed as value}<option value={value}>{value}</option>{/each}</select></div>{#if resolution.separate_axes}<div><label for="mouse-dpi-y">{t('Vertical DPI')}</label><select id="mouse-dpi-y" bind:value={dpiY} disabled={busy||profile.disabled}>{#each resolution.allowed as value}<option value={value}>{value}</option>{/each}</select></div>{/if}</div>
                  <div class="panel-actions"><button class="button secondary" disabled={busy||profile.disabled||resolution.active||resolution.disabled} onclick={()=>apply({kind:'active_resolution',profile:profile!.index,resolution:resolution!.index})}>{t('Use this DPI level')}</button><button class="button primary" disabled={busy||profile.disabled||!resolution.allowed.length||(dpiX===resolution.dpi[0]&&(!resolution.separate_axes||dpiY===resolution.dpi[1]))} onclick={()=>apply({kind:'dpi',profile:profile!.index,resolution:resolution!.index,dpi:[dpiX,resolution!.separate_axes?dpiY:dpiX]})}>{t('Save DPI')}</button></div>
                {/if}
              </section>
              <section class="panel"><h2>{t('Polling rate')}</h2><p class="mouse-help">{t('Only rates reported by this mouse are available.')}</p><label for="mouse-rate">Hz</label><select id="mouse-rate" bind:value={rate} disabled={busy||profile.disabled||!profile.report_rates.length}>{#each profile.report_rates as value}<option value={value}>{value} Hz</option>{/each}</select><div class="panel-actions"><button class="button primary" disabled={busy||profile.disabled||rate===profile.report_rate||!profile.report_rates.length} onclick={()=>apply({kind:'rate',profile:profile!.index,rate})}>{t('Save polling rate')}</button></div></section>
            </div>
          </div>
        {:else if section==='buttons'}
          <div class="mouse-buttons-grid">
            <section class="panel"><h2>{t('Button assignments')}</h2><div class="mouse-button-list">{#each profile.buttons as b}<button class:chosen={buttonIndex===b.index} disabled={busy} onclick={()=>{buttonIndex=b.index;action='keep';}}><span class="mouse-button-number">{b.index+1}</span><span><strong>{t(mouseButtonNames[b.index]??'Button')}{b.index>=mouseButtonNames.length?' '+(b.index+1):''}</strong><small>{t(mappingLabel(b.mapping))}</small></span></button>{/each}</div></section>
            <section class="panel"><h2>{t(mouseButtonNames[buttonIndex]??'Button')}{buttonIndex>=mouseButtonNames.length?' '+(buttonIndex+1):''}</h2>{#if button}<p class="mouse-help">{t('Current assignment')}: <strong>{t(mappingLabel(button.mapping))}</strong></p>
              {#if button.mapping.action_type===4}<div class="mouse-macro-preview" aria-label={t('Existing macro')}>{#each button.mapping.events as event}<span>{event[0]===3?event[1]+' ms':(event[0]===1?'↓ ':'↑ ')+mouseKeyName(event[1])}</span>{/each}</div>{/if}
              {#if button.index===0}<p class="mouse-help">{t('The primary mouse button is protected.')}</p>{:else}
                <label for="mouse-action">{t('New assignment')}</label><select id="mouse-action" bind:value={action} disabled={busy||profile.disabled}>
                  <option value="keep">{t('Keep current assignment')}</option>
                  {#if button.action_types.includes(0)}<option value="0:0">{t('Disabled')}</option>{/if}
                  {#if button.action_types.includes(1)}{#each mouseButtonNames as name,index}<option value={'1:'+(index+1)}>{t(name)}</option>{/each}{/if}
                  {#if button.action_types.includes(2)}{#each mouseSpecialActions as special}<option value={'2:'+special.value}>{t(special.label)}</option>{/each}{/if}
                  {#if button.action_types.includes(3)}{#each mouseMediaKeys as key}<option value={'3:'+key.value}>{t(key.label)}</option>{/each}{/if}
                  {#if button.action_types.includes(4)}<option value="shortcut">{t('Keyboard shortcut')}</option>{/if}
                </select>
                {#if action==='shortcut'}<div class="mouse-shortcut"><label for="mouse-shortcut-key">{t('Target key')}</label><select id="mouse-shortcut-key" bind:value={shortcutKey} disabled={busy||profile.disabled}>{#each mouseKeyOptions as key}<option value={key.value}>{t(key.label)}</option>{/each}</select><div class="modifiers">{#each [{code:29,label:'Ctrl'},{code:42,label:'Shift'},{code:56,label:'Alt'},{code:125,label:'Super'}] as mod}<label class="mod-chip"><input type="checkbox" value={mod.code} bind:group={modifiers} disabled={busy||profile.disabled}/>{mod.label}</label>{/each}</div></div>{/if}
                <p class="mouse-help">{t('Saving replaces only the selected button assignment. Other buttons and macros are preserved.')}</p>
                <div class="panel-actions"><button class="button primary" disabled={busy||profile.disabled||action==='keep'} onclick={saveButton}>{t('Save assignment')}</button></div>
              {/if}
            {/if}</section>
          </div>
        {:else}
          <section class="panel"><h2>{t('Mouse information')}</h2><dl><div><dt>{t('Model')}</dt><dd>{currentDevice.name}</dd></div><div><dt>USB</dt><dd class="mono">{currentDevice.identity.model}</dd></div><div><dt>{t('Configuration service')}</dt><dd>{nativeBackend?'HID++ 2.0 · Windows':'ratbagd · HID++ 2.0'}</dd></div><div><dt>{t('Profiles')}</dt><dd>{data.profiles.length}</dd></div><div><dt>{t('Buttons')}</dt><dd>{profile.buttons.length}</dd></div></dl>{#if lastBackup}<p class="mouse-help">{t('A private recovery copy was saved before the last change.')}</p>{/if}</section>
        {/if}
      {/if}
      </fieldset>
    {/if}
  </main>
</div>
