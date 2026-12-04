import {test,expect,installDevices} from './fixture';
async function failures(page:import('@playwright/test').Page,keyboard=false,message='HID++ Windows: device access denied'){
 await installDevices(page);
 await page.addInitScript(({keyboard,message})=>{
  const native=(window as any).__TAURI_INTERNALS__,original=native.invoke;
  const mock={keyboard,mouse:true,message};(window as any).alertTest=mock;
  native.invoke=async(cmd:string,args:any)=>{
   if(cmd==='list_devices'&&mock.keyboard)throw new Error('Keyboard discovery failed');
   if(cmd==='list_mice'&&mock.mouse)return {available:true,present:true,devices:[],error:mock.message};
   return original(cmd,args);
  };
 },{keyboard,message});
}
test('modal alerts support keyboard dismissal, deduplicate polling errors, reopen and retry',async({healthyPage:page})=>{
 await page.clock.install();await failures(page);await page.goto('/');
 const alert=page.getByRole('alertdialog');await expect(alert).toContainText('HID++ Windows: device access denied');
 await expect(alert.getByRole('button',{name:'OK',exact:true})).toBeFocused();
 await alert.getByRole('button',{name:'OK',exact:true}).press('Tab');await expect(alert.getByRole('button',{name:'Copy diagnostics',exact:true})).toBeFocused();
 await page.keyboard.press('Escape');await expect(alert).not.toBeVisible();
 await page.clock.fastForward(8000);await expect(alert).not.toBeVisible();
 await page.getByRole('button',{name:'View alerts (1)',exact:true}).click();await expect(alert).toBeVisible();
 await page.evaluate(()=>(window as any).alertTest.mouse=false);
 await alert.getByRole('button',{name:'Retry',exact:true}).click();
 await expect(alert).not.toBeVisible();await expect(page.getByRole('button',{name:/View alerts/})).toHaveCount(0);
});
test('simultaneous failures are queued and resolved errors clear the pending list',async({healthyPage:page})=>{
 await page.clock.install();await failures(page,true);await page.goto('/');
 const alert=page.getByRole('alertdialog');await expect(alert).toBeVisible();
 const first=await alert.locator('#app-alert-message').textContent();await alert.getByRole('button',{name:'OK',exact:true}).click();
 await expect(alert.locator('#app-alert-message')).not.toHaveText(first!);
 await alert.getByRole('button',{name:'OK',exact:true}).click();await expect(alert).not.toBeVisible();
 await expect(page.getByRole('button',{name:'View alerts (2)',exact:true})).toBeVisible();
 await page.evaluate(()=>{(window as any).alertTest.keyboard=false;(window as any).alertTest.mouse=false;});
 await page.clock.fastForward(3000);await expect(page.getByRole('button',{name:/View alerts/})).toHaveCount(0);
});
for(const width of [390,1440]){
 test(`long errors fit the alert at ${width}px`,async({healthyPage:page},info)=>{
  await page.setViewportSize({width,height:820});await failures(page,false,'HID++ could not read the selected mouse. '+('path/').repeat(60));await page.goto('/');
  const alert=page.getByRole('alertdialog');await expect(alert).toBeVisible();
  const bounds=await alert.boundingBox();expect(bounds!.x).toBeGreaterThanOrEqual(0);expect(bounds!.x+bounds!.width).toBeLessThanOrEqual(width);
  expect(await alert.evaluate(d=>d.scrollWidth<=d.clientWidth)).toBe(true);
  await page.screenshot({path:info.outputPath('alert.png'),animations:'disabled'});
  await alert.getByRole('button',{name:'OK',exact:true}).click();await expect(alert).not.toBeVisible();
 });
}

test('successful actions show a dismissible toast that expires without opening a dialog',async({healthyPage:page})=>{
 await page.clock.install();await page.goto('/?preview=1');await page.locator('[data-model="logitech-g513"]').click();
 await page.getByRole('button',{name:'Apply effect',exact:true}).click();
 const toast=page.locator('.app-toast');await expect(toast).toContainText('Lighting sent without hardware readback.');
 await expect(page.getByRole('alertdialog')).not.toBeVisible();
 await page.clock.fastForward(5100);await expect(toast).toHaveCount(0);
 await page.getByRole('button',{name:'Apply effect',exact:true}).click();await expect(toast).toBeVisible();
 await page.getByRole('button',{name:'Dismiss notification',exact:true}).click();await expect(toast).toHaveCount(0);
});

test('unexpected JavaScript errors and rejected promises use the common alert once per error',async({healthyPage:page})=>{
 await page.goto('/?preview=1');
 await page.evaluate(()=>{
  for(let i=0;i<2;i++)window.dispatchEvent(new ErrorEvent('error',{message:'Unexpected synthetic error',error:new Error('Unexpected synthetic error')}));
 });
 const alert=page.getByRole('alertdialog');await expect(alert).toContainText('Unexpected synthetic error');
 await alert.getByRole('button',{name:'OK',exact:true}).click();await expect(alert).not.toBeVisible();
 await page.evaluate(()=>window.dispatchEvent(new PromiseRejectionEvent('unhandledrejection',{promise:Promise.resolve(),reason:new Error('Synthetic rejected operation')})));
 await expect(alert).toContainText('Synthetic rejected operation');
});

test('an unexpected error can notify again after the cooldown',async({healthyPage:page})=>{
 await page.clock.install();await page.goto('/?preview=1');
 const raise=()=>page.evaluate(()=>window.dispatchEvent(new ErrorEvent('error',{error:new Error('Recurring operation failure')})));
 await raise();const alert=page.getByRole('alertdialog');await expect(alert).toContainText('Recurring operation failure');
 await alert.getByRole('button',{name:'OK',exact:true}).click();await raise();await expect(alert).not.toBeVisible();
 await page.clock.fastForward(30_001);await raise();await expect(alert).toBeVisible();
});
