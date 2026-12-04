import {test,expect,installDevices} from './fixture';

async function installPreferences(page:import('@playwright/test').Page,completed=false){
 await installDevices(page);
 await page.addInitScript(({completed})=>{
  const native=(window as any).__TAURI_INTERNALS__;
  const original=native.invoke;
  const stored=JSON.parse(localStorage.getItem('test.desktop-preferences')||'null');
  const mock={preferences:stored??{onboarding_completed:completed,close_to_tray:false,autostart:false,warning:null},writes:[] as any[],fail:false,failRead:false};
  (window as any).desktopTest=mock;
  native.invoke=async(cmd:string,args:any)=>{
   if(cmd==='read_desktop_preferences'){if(mock.failRead)throw new Error('Read failed');return {...mock.preferences};}
   if(cmd==='save_desktop_preferences'){
    mock.writes.push(args);
    if(mock.fail)throw new Error('Autostart denied');
    mock.preferences={onboarding_completed:true,close_to_tray:args.closeToTray,autostart:args.autostart,warning:null};
    localStorage.setItem('test.desktop-preferences',JSON.stringify(mock.preferences));return {...mock.preferences};
   }
   return original(cmd,args);
  };
 },{completed});
}

test('first launch asks once, defaults off, and declining explicitly persists the decision',async({healthyPage:page},info)=>{
 await installPreferences(page);await page.goto('/');
 const dialog=page.getByRole('dialog');
 await expect(dialog).toBeVisible();
 await expect(page.getByRole('switch',{name:'Keep in tray when closing'})).not.toBeChecked();
 await expect(page.getByRole('switch',{name:'Launch at login'})).not.toBeChecked();
 expect(await page.evaluate(()=>(window as any).desktopTest.writes)).toEqual([]);
 await page.screenshot({path:info.outputPath('first-launch-desktop.png')});
 await page.getByRole('button',{name:'Continue without enabling'}).click();
 await expect(dialog).not.toBeVisible();
 expect(await page.evaluate(()=>(window as any).desktopTest.writes)).toEqual([{closeToTray:false,autostart:false}]);
 await page.reload();await expect(page.getByRole('button',{name:'App settings'})).toBeVisible();await expect(dialog).not.toBeVisible();
});

test('preferences are independent, accessible across workspaces, and can be disabled later',async({healthyPage:page},info)=>{
 await installPreferences(page);await page.goto('/');
 await page.getByRole('switch',{name:'Keep in tray when closing'}).check();
 await page.getByRole('button',{name:'Save and continue'}).click();
 expect(await page.evaluate(()=>(window as any).desktopTest.preferences.autostart)).toBe(false);
 await page.locator('[data-model="x85-pro"]').click();
 await page.getByRole('button',{name:'App settings'}).click();
 await expect(page.getByRole('switch',{name:'Keep in tray when closing'})).toBeChecked();
 await page.getByRole('switch',{name:'Launch at login'}).check();
 await page.getByRole('button',{name:'Save changes'}).click();
 await page.getByRole('button',{name:'App settings'}).click();
 await page.screenshot({path:info.outputPath('settings-desktop.png')});
 await page.getByRole('switch',{name:'Keep in tray when closing'}).uncheck();
 await page.getByRole('switch',{name:'Launch at login'}).uncheck();
 await page.getByRole('button',{name:'Save changes'}).click();
 await page.reload();await page.getByRole('button',{name:'App settings'}).click();
 await expect(page.getByRole('switch',{name:'Keep in tray when closing'})).not.toBeChecked();
 await expect(page.getByRole('switch',{name:'Launch at login'})).not.toBeChecked();
});

test('saving errors keep onboarding open and never mark it complete; retry succeeds',async({healthyPage:page})=>{
 await installPreferences(page);await page.goto('/');await expect(page.getByRole('dialog')).toBeVisible();
 await page.evaluate(()=>(window as any).desktopTest.fail=true);
 await page.getByRole('switch',{name:'Launch at login'}).check();
 await page.getByRole('button',{name:'Save and continue'}).click();
 await expect(page.getByRole('alertdialog')).toContainText('Autostart denied');
 await expect(page.getByRole('dialog')).toBeVisible();
 expect(await page.evaluate(()=>(window as any).desktopTest.preferences.onboarding_completed)).toBe(false);
 await page.evaluate(()=>(window as any).desktopTest.fail=false);
 await page.getByRole('alertdialog').getByRole('button',{name:'Save changes',exact:true}).click();await expect(page.getByRole('dialog')).not.toBeVisible();
});

test('cancelling settings discards unsaved edits and preview never invokes the OS',async({healthyPage:page})=>{
 await page.goto('/?preview=1');await page.getByRole('button',{name:'App settings'}).click();
 await expect(page.getByRole('note')).toContainText('do not change system startup');
 await page.getByRole('switch',{name:'Launch at login'}).check();await page.getByRole('button',{name:'Cancel',exact:true}).click();
 await page.getByRole('button',{name:'App settings'}).click();await expect(page.getByRole('switch',{name:'Launch at login'})).not.toBeChecked();
});

test('settings read failure is recoverable and cannot overwrite preferences',async({healthyPage:page})=>{
 await installPreferences(page,true);await page.goto('/');await page.getByRole('button',{name:'App settings'}).waitFor();
 await page.evaluate(()=>(window as any).desktopTest.failRead=true);await page.getByRole('button',{name:'App settings'}).click();
 await expect(page.getByRole('alertdialog')).toContainText('Read failed');await expect(page.getByRole('button',{name:'Save changes'})).toBeDisabled();
 await page.evaluate(()=>(window as any).desktopTest.failRead=false);await page.getByRole('button',{name:'Retry',exact:true}).click();
 await expect(page.getByRole('button',{name:'Save changes'})).toBeEnabled();
});

test('retrying a failed decline preserves both startup options off',async({healthyPage:page})=>{
 await installPreferences(page);await page.goto('/');
 await page.getByRole('switch',{name:'Launch at login'}).check();
 await page.evaluate(()=>(window as any).desktopTest.fail=true);
 await page.getByRole('button',{name:'Continue without enabling',exact:true}).click();
 const alert=page.getByRole('alertdialog');await expect(alert).toContainText('Autostart denied');
 await page.evaluate(()=>(window as any).desktopTest.fail=false);
 await alert.getByRole('button',{name:'Continue without enabling',exact:true}).click();await expect(alert).not.toBeVisible();
 expect(await page.evaluate(()=>(window as any).desktopTest.writes)).toEqual([{closeToTray:false,autostart:false},{closeToTray:false,autostart:false}]);
});
