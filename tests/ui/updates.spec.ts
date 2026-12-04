import {test,expect,installDevices} from './fixture';
async function mockUpdates(page:import('@playwright/test').Page,available:string|null,fail=false){
 await installDevices(page);
 await page.addInitScript(({available,fail})=>{
  const native=(window as any).__TAURI_INTERNALS__,original=native.invoke;
  const state={available,fail,checks:0,opened:[] as string[]};(window as any).updateTest=state;
  native.invoke=async(cmd:string,args:any)=>{
   if(cmd==='check_app_update'){state.checks++;if(state.fail)throw new Error('Offline');return {current_version:'0.2.2',available_version:state.available};}
   if(cmd==='open_update_release'){state.opened.push(args.version);return;}
   return original(cmd,args);
  };
 },{available,fail});
}
test('announces a stable update globally, opens its release only on request, and retries manually',async({healthyPage:page},info)=>{
 await mockUpdates(page,'0.3.0');await page.goto('/');
 const notice=page.getByRole('button',{name:'New version v0.3.0',exact:true});await expect(notice).toBeVisible();
 expect(await page.evaluate(()=>(window as any).updateTest.opened)).toEqual([]);
 await notice.click();await expect(page.getByRole('dialog')).toContainText('New version available: v0.3.0');
 await page.getByRole('button',{name:'Download new version'}).click();expect(await page.evaluate(()=>(window as any).updateTest.opened)).toEqual(['0.3.0']);
 await page.screenshot({path:info.outputPath('update-settings.png')});
 await page.evaluate(()=>(window as any).updateTest.available=null);await page.getByRole('button',{name:'Check for updates'}).click();
 await expect(page.getByRole('dialog')).toContainText('You have the latest available version.');
 expect(await page.evaluate(()=>(window as any).updateTest.checks)).toBe(2);
});
test('network errors use an alert, can be retried and do not block devices',async({healthyPage:page})=>{
 await mockUpdates(page,null,true);await page.goto('/');await expect(page.getByRole('button',{name:'App settings'})).toBeVisible();
 await expect(page.getByRole('alertdialog')).toContainText('Could not check for updates.');
 await page.evaluate(()=>(window as any).updateTest.fail=false);await page.getByRole('alertdialog').getByRole('button',{name:'Retry',exact:true}).click();await page.getByRole('button',{name:'App settings'}).click();
 await expect(page.getByRole('dialog')).toContainText('You have the latest available version.');
 await page.getByRole('button',{name:'Close settings'}).click();await page.locator('[data-model="logitech-g903"]').click();await expect(page.locator('.mouse-workspace')).toBeVisible();
});

test('checks again after six hours while the app remains open',async({healthyPage:page})=>{
 await page.clock.install();await mockUpdates(page,null);await page.goto('/');
 await expect.poll(()=>page.evaluate(()=>(window as any).updateTest.checks)).toBe(1);
 await page.evaluate(()=>(window as any).updateTest.available='0.4.0');
 await page.clock.fastForward(6*60*60*1000);
 await expect(page.getByRole('button',{name:'New version v0.4.0',exact:true})).toBeVisible();
 expect(await page.evaluate(()=>(window as any).updateTest.checks)).toBe(2);
});
