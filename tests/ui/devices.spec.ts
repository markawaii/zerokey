import {test,expect,installDevices} from './fixture';

const production='http://127.0.0.1:4174';

test('development catalog searches by model and brand; production hides offline devices', async({healthyPage:page})=>{
  await installDevices(page);
  await page.goto('/');
  await expect(page.locator('[data-device-section="disconnected"] .hub-card')).toHaveCount(6);
  await expect(page.locator('[data-device-section="connected"] .hub-card')).toHaveCount(0);
  const search=page.getByRole('searchbox');
  await search.fill('attack');
  await expect(page.locator('.hub-card')).toHaveCount(1);
  await expect(page.locator('.hub-card')).toHaveAttribute('data-model','x85-pro');
  await search.fill('superlight');
  await expect(page.locator('.hub-card')).toHaveCount(1);
  await search.fill('unknown-model');
  await expect(page.locator('.hub-card')).toHaveCount(0);
  await page.goto(production);
  await expect(page.locator('.hub-shell')).toBeVisible();
  await expect(page.locator('.hub-card')).toHaveCount(0);
  await expect(page.locator('[data-device-section="disconnected"]')).toHaveCount(0);
});

test('offline keyboard and mouse workspaces never issue device commands',async({healthyPage:page})=>{
  await installDevices(page);
  await page.goto('/');
  for(const model of ['x85-pro','gamakay-lk67','gk61x','logitech-g513']) {
    await page.locator(`[data-model="${model}"]`).click();
    await expect(page.locator('.physical-key').first()).toBeDisabled();
    await expect(page.getByRole('button',{name:'Apply effect',exact:true})).toBeDisabled();
    if(!['gk61x','logitech-g513'].includes(model)) {
      await page.locator('aside nav').getByRole('button',{name:'Keys',exact:true}).click();
      await expect(page.getByRole('button',{name:'Save assignment',exact:true})).toBeDisabled();
      await page.locator('aside nav').getByRole('button',{name:'Macros',exact:true}).click();
      await expect(page.getByRole('button',{name:/Save macro/})).toBeDisabled();
    }
    if(model==='x85-pro') {
      await page.locator('aside nav').getByRole('button',{name:'Screen',exact:true}).click();
      await expect(page.locator('input[type=file]')).toBeDisabled();
    }
    await page.getByTitle('Switch keyboard').click();
  }
  await page.locator('[data-model="logitech-superlight"]').click();
  await expect(page.locator('#mouse-dpi-x')).toBeDisabled();
  await page.locator('aside nav').getByRole('button',{name:'Buttons',exact:true}).click();
  await expect(page.locator('.mouse-button-list button').first()).toBeDisabled();
  const calls=await page.evaluate(()=>(window as any).zerokeyTest.calls.map((c:any)=>c.cmd));
  expect(calls.every((cmd:string)=>['list_devices','list_mice','list_headsets','read_desktop_preferences','check_app_update'].includes(cmd)||cmd.startsWith('plugin:'))).toBe(true);
});

for(const environment of ['production','development']) {
  test(`${environment}: keyboard unplug ${environment==='production'?'returns to devices':'keeps a read-only workspace'}`,async({healthyPage:page})=>{
    await installDevices(page,true);
    await page.goto(environment==='production'?production:'/');
    await page.locator('[data-model="x85-pro"]').click();
    await expect(page.locator('.keyboard-card')).toBeVisible();
    await page.evaluate(()=>(window as any).zerokeyTest.keyboardOnline=false);
    if(environment==='production') {
      await expect(page.locator('.hub-shell')).toBeVisible({timeout:8000});
      await expect(page.locator('[data-model="x85-pro"]')).toHaveCount(0);
    } else {
      await expect(page.locator('.device-settings')).toHaveAttribute('disabled','',{timeout:8000});
      await expect(page.getByRole('button',{name:'Apply effect',exact:true})).toBeDisabled();
      await expect(page.locator('.hub-shell')).toHaveCount(0);
    }
  });
  test(`${environment}: mouse unplug ${environment==='production'?'returns to devices':'keeps a read-only workspace'}`,async({healthyPage:page})=>{
    await installDevices(page,true);
    await page.goto(environment==='production'?production:'/');
    await page.locator('[data-model="logitech-superlight"]').click();
    await expect(page.locator('#mouse-dpi-x')).toBeEnabled();
    await page.evaluate(()=>(window as any).zerokeyTest.mouseOnline=false);
    if(environment==='production') {
      await expect(page.locator('.hub-shell')).toBeVisible({timeout:10000});
      await expect(page.locator('[data-model="logitech-superlight"]')).toHaveCount(0);
    } else {
      await expect(page.locator('.mouse-settings')).toHaveAttribute('disabled','',{timeout:10000});
      await expect(page.locator('#mouse-dpi-x')).toBeDisabled();
      await expect(page.locator('.hub-shell')).toHaveCount(0);
    }
  });
}

test('slow discovery calls are shared instead of accumulating each polling interval',async({healthyPage:page})=>{
 await installDevices(page);await page.clock.install();
 await page.addInitScript(()=>{
  const native=(window as any).__TAURI_INTERNALS__,original=native.invoke;
  const pending:{cmd:string;resolve:(value:any)=>void}[]=[];(window as any).slowDiscovery={pending,started:0};
  native.invoke=(cmd:string,args:any)=>{
   if(['list_devices','list_mice','list_headsets'].includes(cmd)){
    (window as any).slowDiscovery.started++;
    return new Promise(resolve=>pending.push({cmd,resolve}));
   }
   return original(cmd,args);
  };
 });
 await page.goto('/');await expect.poll(()=>page.evaluate(()=>(window as any).slowDiscovery.started)).toBe(3);
 await page.clock.fastForward(12_000);expect(await page.evaluate(()=>(window as any).slowDiscovery.started)).toBe(3);
 await page.evaluate(()=>{for(const item of (window as any).slowDiscovery.pending.splice(0))item.resolve(item.cmd==='list_mice'?{available:true,present:false,devices:[],error:null}:[]);});
 await page.clock.fastForward(3000);await expect.poll(()=>page.evaluate(()=>(window as any).slowDiscovery.started)).toBe(6);
});
