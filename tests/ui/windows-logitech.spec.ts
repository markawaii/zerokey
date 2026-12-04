import {test,expect} from './fixture';
import {demoMouseState,demoG903} from '../../src/mouse';

async function nativeFixture(page:import('@playwright/test').Page,kind:'mouse'|'keyboard'|'error'='mouse',transport:'usb'|'wireless'='usb') {
 const mouse={...demoMouseState(demoG903),onboard_mode:false};
 mouse.device={...mouse.device,transport,identity:{...mouse.device.identity,model:transport==='usb'?'usb:046d:c086:0':'usb:046d:4067:0',service_owner:'hidpp-native-fixture'}};
 await page.addInitScript(({initial,kind})=>{
  let mouse=initial;
  const keyboard={id:'windows-g513',model_id:'logitech-g513',name:'G513',vendor:'Logitech',usb_id:'046d:c33c',device_id:0,fn_slot:255,max_slot:103,has_screen:false,has_knob:false,access_ok:false,can_grant_usb_access:false,capabilities:{key_remapping:false,macros:false,lighting_readback:false}};
  const state={calls:[] as {cmd:string;args:any}[],readError:'',statusError:''};
  Object.assign(window,{windowsLogitech:state,__TAURI_INTERNALS__:{transformCallback:()=>1,unregisterCallback:()=>{},invoke:async(cmd:string,args:any={})=>{
   state.calls.push({cmd,args});
   if(cmd.startsWith('plugin:'))return 1;
   if(cmd==='check_app_update')return {current_version:'0.2.2',available_version:null};
   if(cmd==='read_desktop_preferences')return {onboarding_completed:true,close_to_tray:false,autostart:false,warning:null};
   if(cmd==='list_headsets')return [];
   if(cmd==='list_devices')return kind==='keyboard'?[keyboard]:[];
   if(cmd==='list_mice')return {available:true,present:true,devices:kind==='mouse'?[mouse.device]:[],error:kind==='error'?'HID++ Windows: access denied':null};
   if(cmd==='select_device')throw new Error('Windows HID collection could not be opened');
   if(cmd==='mouse_status'&&state.statusError)throw new Error(state.statusError);
   if(cmd==='mouse_status')return {device:mouse.device,battery:mouse.battery};
   if(cmd==='read_mouse'&&state.readError)throw new Error(state.readError);
   if(cmd==='read_mouse')return {...mouse,can_undo:false};
   if(cmd==='apply_mouse_change'){
    const change=args.change;
    if(change.kind==='onboard_mode')mouse={...mouse,onboard_mode:change.enabled};
    if(change.kind==='rate')mouse.profiles[change.profile].report_rate=change.rate;
    return {state:mouse,backup:'private-history'};
   }
   if(cmd==='undo_mouse_change'){mouse.profiles[0].report_rate=1000;return {state:mouse,backup:'private-history'};}
   throw new Error('Unexpected native call '+cmd);
  }}});
 },{initial:mouse,kind});
}

for(const viewport of [{width:1060,height:600},{width:1440,height:940}]) {
 test(`Windows onboard mode is explicit and DPI/rate controls recover at ${viewport.width}`,async({healthyPage:page},info)=>{
  await page.setViewportSize(viewport);await nativeFixture(page);await page.goto('/');
  await page.locator('[data-device-section="connected"] [data-model="logitech-g903"]').click();
  await expect(page.locator('#mouse-dpi-x')).toBeDisabled();
  await expect(page.getByRole('button',{name:'Enable onboard memory',exact:true})).toBeEnabled();
  await page.getByRole('button',{name:'Enable onboard memory',exact:true}).click();
  await expect(page.locator('#mouse-dpi-x')).toBeEnabled();
  await page.locator('#mouse-rate').selectOption('500');
  await page.getByRole('button',{name:'Save polling rate',exact:true}).click();
  await expect(page.locator('#mouse-rate')).toHaveValue('500');
  await expect(page.getByText('Mouse settings confirmed through native HID++.',{exact:true})).toBeVisible();
  await page.getByRole('button',{name:'Undo last change',exact:true}).click();
  await expect(page.locator('#mouse-rate')).toHaveValue('1000');
  await page.screenshot({path:info.outputPath('windows-native-mouse.png'),animations:'disabled'});
  const changes=await page.evaluate(()=>(window as any).windowsLogitech.calls.filter((c:any)=>c.cmd==='apply_mouse_change').map((c:any)=>c.args.change));
  expect(changes).toEqual([{kind:'onboard_mode',profile:0,enabled:true},{kind:'rate',profile:0,rate:500}]);
 });
}

test('Windows G513 access errors stay visible and never enter Linux USB authorization',async({healthyPage:page})=>{
 await nativeFixture(page,'keyboard');await page.goto('/');
 await page.locator('[data-device-section="connected"] [data-model="logitech-g513"]').click();
 await expect(page.getByRole('alertdialog')).toContainText('Windows HID collection could not be opened');
 await expect(page.locator('.keyboard-photo')).toHaveCount(0);
 const calls=await page.evaluate(()=>(window as any).windowsLogitech.calls.map((c:any)=>c.cmd));
 expect(calls).not.toContain('grant_usb_access');
});

test('Windows discovery errors are visible even when HID enumeration was available',async({healthyPage:page})=>{
 await nativeFixture(page,'error');await page.goto('/');
 await expect(page.getByText('HID++ Windows: access denied',{exact:true})).toBeVisible();
 await expect(page.getByText('Fedora: sudo dnf install libratbag-ratbagd',{exact:true})).toHaveCount(0);
});

for(const transport of ['usb','wireless'] as const){
 test(`production G903 ${transport} opens its view when profile reading fails and can retry`,async({healthyPage:page},info)=>{
  await nativeFixture(page,'mouse',transport);await page.goto('http://127.0.0.1:4174/');
  await page.evaluate(()=>(window as any).windowsLogitech.readError='Unsupported onboard memory layout; no configuration was changed.');
  await page.locator('[data-model="logitech-g903"]').click();
  await expect(page.locator('.mouse-workspace')).toBeVisible();
  await expect(page.getByRole('alertdialog')).toContainText('Unsupported onboard memory layout');
  await expect(page.getByRole('button',{name:'Retry',exact:true})).toBeVisible();
  await page.screenshot({path:info.outputPath(`g903-${transport}-read-error.png`),animations:'disabled'});
  await page.evaluate(()=>(window as any).windowsLogitech.readError='');
  await page.getByRole('button',{name:'Retry',exact:true}).click();
  await expect(page.getByRole('button',{name:'Enable onboard memory',exact:true})).toBeEnabled();
  await expect(page.getByRole('alertdialog')).toHaveCount(0);
  const mutations=await page.evaluate(()=>(window as any).windowsLogitech.calls.filter((c:any)=>c.cmd==='apply_mouse_change'));
  expect(mutations).toEqual([]);
 });
}

for(const transport of ['usb','wireless'] as const){
 test(`production G903 ${transport} preserves the view and disables edits after a status error`,async({healthyPage:page})=>{
  await nativeFixture(page,'mouse',transport);await page.goto('http://127.0.0.1:4174/');
  await page.locator('[data-model="logitech-g903"]').click();
  await page.getByRole('button',{name:'Enable onboard memory',exact:true}).click();
  await expect(page.locator('#mouse-rate')).toBeEnabled();
  await page.evaluate(()=>{(window as any).windowsLogitech.statusError='HID++ response timed out';window.dispatchEvent(new Event('focus'));});
  await expect(page.getByRole('alertdialog')).toContainText('HID++ response timed out');
  await expect(page.locator('.mouse-workspace')).toBeVisible();await expect(page.locator('#mouse-rate')).toBeDisabled();
  await page.evaluate(()=>(window as any).windowsLogitech.statusError='');
  await page.getByRole('button',{name:'Retry',exact:true}).click();await expect(page.locator('#mouse-rate')).toBeEnabled();
 });
}
