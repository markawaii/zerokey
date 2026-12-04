import {test,expect,installDevices} from './fixture';

for(const viewport of [{width:1440,height:940},{width:390,height:844}]) {
 test(`Logitech hardware-free workspaces at ${viewport.width}px`,async({healthyPage:page},info)=>{
  await page.setViewportSize(viewport);
  await page.goto('/?preview=1');
  await page.locator('[data-model="logitech-g513"]').click();
  await expect(page.locator('.physical-key')).toHaveCount(104);
  await expect(page.locator('#effect option')).toHaveCount(2);
  await expect(page.locator('#rainbow')).toBeDisabled();
  await expect(page.locator('#speed')).toBeDisabled();
  await expect(page.locator('.profiles')).toHaveCount(0);
  await expect(page.locator('aside nav').getByRole('button',{name:'Keys',exact:true})).toBeDisabled();
  await expect(page.locator('aside nav').getByRole('button',{name:'Macros',exact:true})).toBeDisabled();
  await page.getByRole('button',{name:'Apply effect',exact:true}).click();
  await expect(page.getByText('Lighting sent without hardware readback.',{exact:true})).toBeVisible();
  await expect(page.getByRole('button',{name:'Restore initial lighting',exact:true})).toBeDisabled();
  await page.getByRole('button',{name:'Per key',exact:true}).click();
  await page.locator('[data-code="NumpadEnter"]').click();
  await expect(page.locator('[data-code="NumpadEnter"]')).toHaveClass(/selected/);
  await page.screenshot({path:info.outputPath(`g513-${viewport.width}.png`),fullPage:true,animations:'disabled'});
  await page.getByTitle('Switch keyboard').click();
  await page.locator('[data-model="logitech-g903"]').click();
  await expect(page.locator('.mouse-overview h2')).toHaveText('G903');
  await expect(page.locator('svg[aria-label="Logitech G903"]')).toBeVisible();
  await page.locator('aside nav').getByRole('button',{name:'Buttons',exact:true}).click();
  await expect(page.locator('.mouse-button-list button')).toHaveCount(11);
  await page.screenshot({path:info.outputPath(`g903-${viewport.width}.png`),fullPage:true,animations:'disabled'});
 });
}

test('offline G903 retains its model identity and never sends native changes',async({healthyPage:page})=>{
 await installDevices(page);
 await page.goto('/');
 await page.getByRole('searchbox').fill('g903');
 await expect(page.locator('.hub-card')).toHaveCount(1);
 await page.locator('[data-model="logitech-g903"]').click();
 await expect(page.locator('.mouse-overview h2')).toHaveText('G903');
 await expect(page.locator('#mouse-dpi-x')).toBeDisabled();
 const calls=await page.evaluate(()=>(window as any).zerokeyTest.calls.map((c:any)=>c.cmd));
 expect(calls.some((cmd:string)=>['read_mouse','apply_mouse_change'].includes(cmd))).toBe(false);
});
