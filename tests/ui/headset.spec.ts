import {test,expect,installDevices} from './fixture';
import {demoHeadset,demoHeadsetSnapshot,demoHeadsetAudio,demoDspState} from '../../src/headset';
async function installHeadset(page:import('@playwright/test').Page,permission=false,delay=0){
 await installDevices(page);
 await page.addInitScript(({device,snapshot,audio,dsp,permission,delay})=>{
  const native=(window as any).__TAURI_INTERNALS__;
  const original=native.invoke;
  const mock={snapshot,audio,dsp,applyError:null as null|{code:string;detail:string},permission,calls:[] as {cmd:string;args:any}[],previousSurround:null as boolean|null,next:0};
  if(permission){mock.snapshot.connection='error';mock.snapshot.error={code:'permission',detail:'Synthetic permission failure'};}
  (window as any).headsetTest=mock;
  native.invoke=async(cmd:string,args:any={})=>{
   mock.calls.push({cmd,args});
   if(cmd==='list_headsets')return [device];
   if(cmd==='start_headset_monitor'){if(delay)await new Promise(r=>setTimeout(r,delay));return ++mock.next;}
   if(cmd==='headset_status')return mock.snapshot;
   if(cmd==='apply_headset_control'){
    if(mock.applyError)throw mock.applyError;
    if(args.change.kind==='surround'){mock.previousSurround=mock.snapshot.status.surround?.value??false;mock.snapshot.status.surround={value:args.change.enabled,observed_at:Date.now()};mock.snapshot.can_undo_surround=true;}
    else{mock.snapshot.status.surround={value:mock.previousSurround??false,observed_at:Date.now()};mock.previousSurround=null;mock.snapshot.can_undo_surround=false;}
    return mock.snapshot;
   }
   if(cmd==='headset_dsp')return mock.dsp;
   if(cmd==='apply_headset_dsp'){
    if(mock.applyError)throw mock.applyError;
    const change=args.change;
    if(change.kind==='config'){mock.dsp.config=change.config;mock.dsp.selected_profile=null;}
    if(change.kind==='enable')mock.dsp.enabled=change.enabled;
    if(change.kind==='load_profile'){mock.dsp.config=mock.dsp.profiles.find(p=>p.id===change.profile)!.config;mock.dsp.selected_profile=change.profile;}
    if(change.kind==='save_profile'){const p={id:'custom-test',name:change.name,config:JSON.parse(JSON.stringify(mock.dsp.config)),builtin:false};mock.dsp.profiles.push(p);mock.dsp.selected_profile=p.id;}
    if(change.kind==='delete_profile'){mock.dsp.profiles=mock.dsp.profiles.filter(p=>p.id!==change.profile);mock.dsp.selected_profile=null;}
    return mock.dsp;
   }
   if(cmd==='headset_audio')return mock.audio;
   if(cmd==='apply_headset_audio'){
    if(mock.applyError)throw mock.applyError;
    const target=[...mock.audio.outputs,...mock.audio.inputs].find(e=>e.id===args.change.endpoint);
    if(!target)throw {code:'selection',detail:'Endpoint changed'};
    const action=args.change.action;
    if(action.kind==='volume')target.volume=action.percent;else target.muted=action.muted;
    return mock.audio;
   }
   if(cmd==='stop_headset_monitor')return;
   if(cmd==='grant_usb_access'){mock.permission=false;mock.snapshot.connection='connected';mock.snapshot.error=null;return;}
   return original(cmd,args);
  };
 },{device:demoHeadset,snapshot:demoHeadsetSnapshot(),audio:demoHeadsetAudio(),dsp:demoDspState(),permission,delay});
}
test('headset receives partial events, disconnects, reconnects and closes its session',async({healthyPage:page})=>{
 await installHeadset(page);await page.goto('/');await page.locator('[data-model="hyperx-cloud-flight-s"]').click();
 await expect(page.locator('.headset-battery strong')).toHaveText('75%');
 await page.evaluate(()=>{(window as any).headsetTest.snapshot.status.muted={value:true,observed_at:Date.now()};});
 await expect(page.locator('.headset-readings dd').first()).toHaveText('Muted');
 await page.evaluate(()=>{const s=(window as any).headsetTest.snapshot;s.connection='disconnected';s.last_response_at=null;});
 await expect(page.locator('.headset-overview [role=status]')).toHaveText('Receiver disconnected');
 await expect(page.locator('.headset-battery strong')).toHaveText('—');
 await expect(page.locator('.headset-readings dd').first()).toHaveText('No data');
 await page.evaluate(()=>{const s=(window as any).headsetTest.snapshot;s.connection='connected';s.status.battery={value:30,observed_at:Date.now()};});
 await expect(page.locator('.headset-battery strong')).toHaveText('30%');
 await page.getByTitle('Switch device').click();
 await expect.poll(()=>page.evaluate(()=>(window as any).headsetTest.calls.some((c:any)=>c.cmd==='stop_headset_monitor'&&c.args.token===1))).toBe(true);
});
test('permission recovery uses structured errors and language selection persists on return',async({healthyPage:page})=>{
 await installHeadset(page,true);await page.goto('/');await page.locator('[data-model="hyperx-cloud-flight-s"]').click();
 await expect(page.getByRole('button',{name:'Enable USB access'})).toBeVisible();
 await page.getByRole('button',{name:'Enable USB access'}).click();
 await expect(page.getByRole('button',{name:'Enable USB access'})).toHaveCount(0);
 await page.getByRole('button',{name:'App settings'}).click();await page.getByRole('combobox',{name:'App language'}).click();await page.getByRole('option',{name:'Español',exact:true}).click();await page.getByRole('button',{name:'Cerrar configuración'}).click();await expect(page.locator('header h1')).toHaveText('Dispositivo');
 await page.getByTitle('Cambiar de dispositivo').click();await page.getByRole('button',{name:'Configuración de la aplicación'}).click();await expect(page.getByRole('combobox',{name:'Idioma de la aplicación'})).toHaveText('Español');
});
test('leaving while the monitor starts still releases the returned session',async({healthyPage:page})=>{
 await installHeadset(page,false,1000);await page.goto('/');await page.locator('[data-model="hyperx-cloud-flight-s"]').click();
 await page.getByTitle('Switch device').click();
 await expect.poll(()=>page.evaluate(()=>(window as any).headsetTest.calls.some((c:any)=>c.cmd==='stop_headset_monitor'&&c.args.token===1))).toBe(true);
});

test('audio controls target only the selected endpoint and reflect external changes',async({healthyPage:page})=>{
 await installHeadset(page);await page.goto('/');await page.locator('[data-model="hyperx-cloud-flight-s"]').click();
 await expect(page.getByLabel(/Output volume/)).toHaveValue('65');
 await page.getByRole('switch',{name:'Headset output',exact:true}).click();
 await expect(page.getByRole('switch',{name:'Headset output',exact:true})).toHaveAttribute('aria-checked','false');
 await page.getByLabel(/Microphone level/).focus();await page.getByLabel(/Microphone level/).press('Home');
 await expect(page.getByLabel(/Microphone level/)).toHaveValue('0');
 await page.evaluate(()=>{(window as any).headsetTest.audio.inputs[0].volume=55;});
 await expect(page.getByLabel(/Microphone level/)).toHaveValue('55',{timeout:6000});
 const calls=await page.evaluate(()=>(window as any).headsetTest.calls.filter((c:any)=>c.cmd==='apply_headset_audio'));
 expect(calls.map((c:any)=>c.args.change.endpoint)).toEqual(['preview-output','preview-input']);
 expect(calls[0].args.change.action).toEqual({kind:'mute',muted:true});
 expect(calls[1].args.change.action).toEqual({kind:'volume',percent:0});
});
test('missing audio service provides an error without fake or writable controls',async({healthyPage:page})=>{
 await installHeadset(page);await page.goto('/');await page.locator('[data-model="hyperx-cloud-flight-s"]').click();
 await page.evaluate(()=>{(window as any).headsetTest.audio={outputs:[],inputs:[],error:{code:'missing_pactl',detail:'pactl unavailable'}};});
 await expect(page.getByRole('alertdialog')).toContainText('Audio control component is missing');
 await expect(page.getByRole('slider')).toHaveCount(0);
});

test('an unconfirmed write remains visible after a successful status refresh',async({healthyPage:page})=>{
 await installHeadset(page);await page.goto('/');await page.locator('[data-model="hyperx-cloud-flight-s"]').click();
 await expect(page.getByRole('switch',{name:'Headset output',exact:true})).toBeVisible();
 await page.evaluate(()=>{(window as any).headsetTest.applyError={code:'unconfirmed',detail:'Synthetic readback mismatch'};});
 await page.getByRole('switch',{name:'Headset output',exact:true}).click();
 await expect(page.getByRole('alertdialog')).toContainText('The system did not confirm the audio change');
 await expect.poll(()=>page.evaluate(()=>(window as any).headsetTest.calls.filter((c:any)=>c.cmd==='headset_audio').length)).toBeGreaterThan(1);
 await expect(page.getByRole('alertdialog')).toContainText('The system did not confirm the audio change');
});

test('7.1 switch confirms, undoes and exposes failures without optimistic state',async({healthyPage:page})=>{
 await installHeadset(page);await page.goto('/');await page.locator('[data-model="hyperx-cloud-flight-s"]').click();
 const toggle=page.getByRole('switch',{name:'7.1 surround sound'});
 await expect(toggle).toBeEnabled();await expect(toggle).toHaveAttribute('aria-checked','false');
 await expect(page.getByLabel(/Output volume/)).toBeVisible();
 await toggle.click();await expect(toggle).toHaveAttribute('aria-checked','true');
 await page.getByRole('button',{name:'Undo 7.1 change'}).click();await expect(toggle).toHaveAttribute('aria-checked','false');
 await expect(page.getByRole('button',{name:'Undo 7.1 change'})).toHaveCount(0);
 await page.evaluate(()=>{(window as any).headsetTest.applyError={code:'restored',detail:'Synthetic failure, previous state restored'};});
 await toggle.click();await expect(page.getByRole('alertdialog')).toContainText('7.1 change failed. The previous state was restored.');
 await expect(toggle).toHaveAttribute('aria-checked','false');
});

test('sound adjustments live in a separate section and save, restore and apply a profile',async({healthyPage:page})=>{
 await installHeadset(page);await page.goto('/');await page.locator('[data-model="hyperx-cloud-flight-s"]').click();
 await expect(page.locator('.dsp-panel')).toHaveCount(0);await page.locator('aside nav').getByRole('button',{name:'Sound adjustments',exact:true}).click();
 await expect(page.locator('header h1')).toHaveText('Sound adjustments');
 await expect(page.getByRole('combobox',{name:'Profile',exact:true})).toHaveValue('flat');
 const balance=page.getByLabel(/Left \/ right balance/);await balance.focus();await balance.press('Home');await expect(balance).toHaveValue('-100');
 await page.getByLabel('Profile name',{exact:true}).fill('My sound');await page.getByRole('button',{name:'Save profile',exact:true}).click();
 await expect(page.getByRole('combobox',{name:'Profile',exact:true})).toHaveValue('custom-test');
 await page.getByRole('button',{name:'Reset',exact:true}).click();await expect(balance).toHaveValue('0');
 await page.getByRole('combobox',{name:'Profile',exact:true}).selectOption('custom-test');await expect(balance).toHaveValue('-100');
 const toggle=page.getByRole('switch',{name:'Audio processing',exact:true});await toggle.click();await expect(toggle).toHaveAttribute('aria-checked','true');await toggle.click();await expect(toggle).toHaveAttribute('aria-checked','false');
 const enable=await page.evaluate(()=>(window as any).headsetTest.calls.find((c:any)=>c.cmd==='apply_headset_dsp'&&c.args.change.kind==='enable'&&c.args.change.enabled));expect(enable.args.change.endpoint).toBe('preview-output');
 await page.getByRole('button',{name:'Delete profile',exact:true}).click();await expect(page.getByRole('combobox',{name:'Profile',exact:true}).locator('option[value="custom-test"]')).toHaveCount(0);
});

for(const viewport of [{width:1060,height:600},{width:1180,height:820}]){
 test(`headset sections keep the header visible at ${viewport.width}px`,async({healthyPage:page},testInfo)=>{
  await page.setViewportSize(viewport);await installHeadset(page);await page.goto('/');await page.locator('[data-model="hyperx-cloud-flight-s"]').click();
  await page.getByRole('button',{name:'App settings'}).click();await page.getByRole('combobox',{name:'App language'}).click();await page.getByRole('option',{name:'Español',exact:true}).click();await page.getByRole('button',{name:'Cerrar configuración'}).click();
  await page.locator('aside nav').getByRole('button',{name:'Ajustes de sonido',exact:true}).click();
  await expect(page.getByLabel('Balance izquierda / derecha')).toBeVisible();await expect(page.locator('.headset-overview')).toHaveCount(0);
  const balance=page.getByLabel('Balance izquierda / derecha');await balance.focus();await balance.press('Home');
  await expect(balance).toHaveValue('-100');
  await page.locator('aside nav').getByRole('button',{name:'Detalles del estado',exact:true}).click();
  await expect(page.locator('header h1')).toHaveText('Detalles del estado');await expect(page.getByRole('slider')).toHaveCount(0);await expect(page.locator('.headset-details')).toContainText('0951:16ea');
  await page.locator('aside nav').getByRole('button',{name:'Ajustes de sonido',exact:true}).click();await expect(balance).toHaveValue('-100');
  await page.screenshot({path:testInfo.outputPath('ajustes-sonido.png')});
  const before=await page.locator('main > header').boundingBox();
  await page.locator('.headset-content').evaluate(e=>e.scrollTop=e.scrollHeight);
  const after=await page.locator('main > header').boundingBox();expect(after).toEqual(before);
  expect(await page.evaluate(()=>({y:window.scrollY,overflow:document.documentElement.scrollWidth>innerWidth}))).toEqual({y:0,overflow:false});
  expect(await page.locator('.headset-content').evaluate(e=>e.getBoundingClientRect().top)).toBeCloseTo(before!.y+before!.height,0);
  await page.locator('aside nav').getByRole('button',{name:'Dispositivo',exact:true}).click();
  await expect(page.locator('header h1')).toHaveText('Dispositivo');await expect(page.locator('.dsp-panel,.headset-details')).toHaveCount(0);await expect(page.getByRole('button',{name:'Actualizar',exact:true})).toHaveCount(0);
 });
}
