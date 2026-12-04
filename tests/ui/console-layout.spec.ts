import {test,expect} from './fixture';

for(const viewport of [{width:1060,height:600},{width:1440,height:900}]) {
 test(`console editors keep controls accessible at ${viewport.width}×${viewport.height}`,async({healthyPage:page},info)=>{
  await page.setViewportSize(viewport);await page.goto('/?preview=1');
  await page.evaluate(()=>document.fonts.ready);expect(await page.evaluate(()=>document.fonts.check('13px "IBM Plex Sans"'))).toBe(true);
  await page.locator('[data-model="x85-pro"]').click();
  await page.locator('aside nav').getByRole('button',{name:'Keys',exact:true}).click();
  expect((await page.locator('#action-type').boundingBox())!.width).toBeGreaterThan(230);
  await page.locator('#action-type').selectOption('shortcut');
  await expect(page.locator('#target-key')).toBeVisible();
  await page.screenshot({path:info.outputPath('keys.png'),animations:'disabled'});
  await page.locator('aside nav').getByRole('button',{name:'Macros',exact:true}).click();
  await page.getByRole('button',{name:'Add event',exact:true}).click();
  await expect(page.locator('.event-row')).toHaveCount(2);
  await page.getByLabel('Event delay 1').fill('125');
  await page.locator('#repeat').fill('3');
  await expect(page.locator('#repeat')).toHaveValue('3');
  const sequence=await page.locator('.macro-sequence').boundingBox(),inspector=await page.locator('.macro-inspector').boundingBox();
  expect(inspector!.x).toBeGreaterThan(sequence!.x+sequence!.width);
  await expect(page.getByRole('button',{name:'Save macro to keyboard',exact:true})).toBeInViewport();
  await page.screenshot({path:info.outputPath('macros.png'),animations:'disabled'});
  await page.locator('aside nav').getByRole('button',{name:'Screen',exact:true}).click();
  await expect(page.locator('#screen-file')).toBeEnabled();
  await page.locator('#screen-file').setInputFiles({name:'framing.png',mimeType:'image/png',buffer:Buffer.from('iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAwMCAO+jO6kAAAAASUVORK5CYII=','base64')});
  await expect(page.locator('#screen-scale')).toBeVisible();await page.locator('#screen-scale').fill('150');
  await expect(page.locator('.screen-display .screen-art')).toHaveAttribute('style',/scale\(1.5\)/);
  await page.getByRole('button',{name:'Send to screen',exact:true}).scrollIntoViewIfNeeded();
  await expect(page.getByRole('button',{name:'Send to screen',exact:true})).toBeInViewport();
  await page.screenshot({path:info.outputPath('screen.png'),animations:'disabled'});
  expect(await page.evaluate(()=>({x:document.documentElement.scrollWidth>innerWidth,y:document.documentElement.scrollHeight>innerHeight}))).toEqual({x:false,y:false});
 });
}

test('vertical equalizer preserves keyboard input and profile values',async({healthyPage:page},info)=>{
 await page.setViewportSize({width:1060,height:600});await page.goto('/?preview=1');await page.locator('[data-model="hyperx-cloud-flight-s"]').click();
 await page.locator('aside nav').getByRole('button',{name:'Sound adjustments',exact:true}).click();
 const band=page.getByRole('slider',{name:'Gain 1 kHz',exact:true});await band.focus();await band.press('ArrowUp');
 await expect(band).toHaveValue('1');await expect(band).toHaveCSS('writing-mode','vertical-lr');
 await band.dispatchEvent('change');await page.locator('#dsp-profile').selectOption('flat');await expect(band).toHaveValue('0');
 await page.screenshot({path:info.outputPath('equalizer.png'),animations:'disabled'});
 expect(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth)).toBe(true);
});
