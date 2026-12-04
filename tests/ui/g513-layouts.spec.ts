import {test,expect} from './fixture';
for(const variant of ['es-iso','latam-iso']){
 test(`G513 ${variant} has Spanish ISO geometry, preserves selection after reload and fits`,async({healthyPage:page},info)=>{
  await page.goto('/?preview=1');await page.locator('[data-model="logitech-g513"]').click();
  await expect(page.getByText('Layout not confirmed. Choose the one that matches your physical keyboard.',{exact:true})).toBeVisible();
  await page.getByLabel('Physical layout',{exact:true}).selectOption(variant);
  await page.getByRole('button',{name:'Per key',exact:true}).click();
  await expect(page.locator('.physical-key')).toHaveCount(105);
  await expect(page.locator('[data-code="Semicolon"]')).toHaveAttribute('aria-label','Key Ñ');
  await expect(page.locator('[data-code="Enter"]')).toHaveClass(/iso-enter/);
  await expect(page.locator('[data-code="IntlBackslash"]')).toHaveAttribute('data-slot','104');
  await expect(page.locator('.keyboard-photo')).toHaveCount(0);
  await page.locator('[data-code="IntlBackslash"]').click();await expect(page.locator('[data-code="IntlBackslash"]')).toHaveClass(/selected/);
  expect(await page.locator('.board').evaluate(board=>{const b=board.getBoundingClientRect();return Array.from(board.querySelectorAll('.physical-key')).every(key=>{const r=key.getBoundingClientRect();return r.left>=b.left&&r.right<=b.right+1&&r.top>=b.top&&r.bottom<=b.bottom+1;});})).toBe(true);
  await page.screenshot({path:info.outputPath(`${variant}.png`),animations:'disabled'});
  await page.reload();await page.locator('[data-model="logitech-g513"]').click();
  await expect(page.getByLabel('Physical layout',{exact:true})).toHaveValue(variant);
  await page.getByLabel('Physical layout',{exact:true}).selectOption('us-ansi');
  await expect(page.locator('.physical-key')).toHaveCount(104);
 });
}

test('choosing ISO sends no hardware changes and saving RGB explicitly selects ISO addressing',async({healthyPage:page})=>{
 await page.addInitScript(()=>{
  const device={id:'fixture-g513',model_id:'logitech-g513',name:'G513',vendor:'Logitech',usb_id:'046d:c33c',device_id:0,fn_slot:255,max_slot:104,has_screen:false,has_knob:false,access_ok:true,capabilities:{key_remapping:false,macros:false,lighting_readback:false}};
  const calls:{cmd:string;args:any}[]=[];(window as any).layoutTest=calls;
  Object.assign(window,{__TAURI_INTERNALS__:{transformCallback:()=>1,unregisterCallback:()=>{},invoke:async(cmd:string,args:any={})=>{
   calls.push({cmd,args});
   if(cmd.startsWith('plugin:'))return 1;
   if(cmd==='read_desktop_preferences')return {onboarding_completed:true,close_to_tray:false,autostart:false,warning:null};
   if(cmd==='check_app_update')return {current_version:'0.2.2',available_version:null};
   if(cmd==='list_devices')return [device];
   if(cmd==='list_mice')return {available:true,present:false,devices:[],error:null};
   if(cmd==='list_headsets')return [];
   if(cmd==='select_device'||cmd==='read_settings')return {...device,device_uid:device.id,model_name:'G513',firmware:'fixture',profile:0,debounce:0,lighting:{mode:1,speed:0,brightness:4,option:7,rgb:[0,0,0]}};
   if(cmd==='read_colors')return Array(384).fill(0);
   if(cmd==='apply_colors')return args.colors;
   throw new Error('Unexpected native command '+cmd);
  }}});
 });
 await page.goto('/');await page.locator('[data-device-section="connected"] [data-model="logitech-g513"]').click();
 await page.getByLabel('Physical layout',{exact:true}).selectOption('es-iso');
 expect(await page.evaluate(()=>(window as any).layoutTest.filter((c:any)=>c.cmd.startsWith('apply_')))).toEqual([]);
 await page.getByRole('button',{name:'Per key',exact:true}).click();await page.locator('[data-code="IntlBackslash"]').click();
 await page.getByRole('button',{name:'Save to keyboard',exact:true}).click();
 const request=await page.evaluate(()=>(window as any).layoutTest.find((c:any)=>c.cmd==='apply_colors'));
 expect(request.args.isoLayout).toBe(true);expect(request.args.colors.slice(104*3,104*3+3)).toEqual([0,184,252]);
});

test('blocked storage keeps the layout for the session without claiming it was saved',async({healthyPage:page})=>{
 await page.addInitScript(()=>{const original=Storage.prototype.setItem;Storage.prototype.setItem=function(key,value){if(key.startsWith('zerokey.g513-layout.'))throw new Error('Storage blocked');return original.call(this,key,value);};});
 await page.goto('/?preview=1');await page.locator('[data-model="logitech-g513"]').click();await page.getByLabel('Physical layout',{exact:true}).selectOption('es-iso');
 await expect(page.getByRole('alertdialog')).toContainText('could not be saved');await page.getByRole('alertdialog').getByRole('button',{name:'OK',exact:true}).click();
 await expect(page.getByText('Layout applied for this session only.',{exact:true})).toBeVisible();await expect(page.locator('[data-code="Semicolon"]')).toHaveAttribute('aria-label','Key Ñ');
 await page.reload();await page.locator('[data-model="logitech-g513"]').click();await expect(page.getByLabel('Physical layout',{exact:true})).toHaveValue('');
});
