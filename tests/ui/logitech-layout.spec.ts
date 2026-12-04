import {test,expect} from './fixture';

for(const viewport of [{width:1060,height:600},{width:1440,height:940}]) {
 test(`Logitech PNGs and controls fit at ${viewport.width}x${viewport.height}`,async({healthyPage:page},info)=>{
  await page.setViewportSize(viewport);
  await page.goto('/?preview=1');
  for(const model of ['logitech-g513','logitech-g903']) {
   const photo=page.locator(`[data-model="${model}"] svg image`);
   await expect(photo).toHaveAttribute('href',new RegExp(model==='logitech-g513'?'g513-carbon.*\\.png':'g903-black.*\\.png'));
  }
  await page.screenshot({path:info.outputPath('logitech-catalog.png'),animations:'disabled'});
  await page.locator('[data-model="logitech-g513"]').click();
  await expect(page.locator('.keyboard-photo')).toHaveJSProperty('complete',true);
  await expect(page.locator('.keyboard-photo')).toHaveJSProperty('naturalWidth',1384);
  await expect(page.locator('.board')).toHaveClass(/photo-board/);
  await page.getByRole('button',{name:'Per key',exact:true}).click();
  const geometry=await page.locator('.board').evaluate(board=>{
   const b=board.getBoundingClientRect();
   return Array.from(board.querySelectorAll('.physical-key')).every(key=>{
    const r=key.getBoundingClientRect();return r.width>0&&r.height>0&&r.left>=b.left&&r.top>=b.top&&r.right<=b.right+1&&r.bottom<=b.bottom+1;
   });
  });
  expect(geometry).toBe(true);
  await page.locator('[data-code="Fn"]').click();
  await expect(page.locator('[data-code="Fn"]')).toHaveClass(/selected/);
  await expect(page.getByRole('button',{name:'Save to keyboard',exact:true})).toBeInViewport();
  await page.mouse.move(500,60);
  await page.screenshot({path:info.outputPath('g513-photo.png'),animations:'disabled'});
  await page.getByRole('button',{name:'Diagram',exact:true}).click();
  await expect(page.locator('.board')).not.toHaveClass(/photo-board/);
  await page.getByTitle('Switch keyboard').click();
  await page.locator('[data-model="logitech-g903"]').click();
  await expect(page.locator('.mouse-overview svg[aria-label="Logitech G903"]')).toBeInViewport();
  await expect(page.locator('.mouse-overview .mouse-colors')).toHaveCount(0);
  await expect(page.locator('#mouse-dpi-x')).toBeInViewport();
  await expect(page.locator('#mouse-rate')).toBeInViewport();
  await page.mouse.move(500,60);
  await page.screenshot({path:info.outputPath('g903-performance.png'),animations:'disabled'});
  await page.locator('aside nav').getByRole('button',{name:'Buttons',exact:true}).click();
  await page.locator('.mouse-button-list button').last().click();
  await expect(page.locator('.mouse-buttons-grid > .panel').last().getByRole('heading')).toHaveText('Button 11');
  await expect(page.locator('#mouse-action')).toBeInViewport();
  await page.mouse.move(500,60);
  await page.screenshot({path:info.outputPath('g903-buttons.png'),animations:'disabled'});
  expect(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth)).toBe(true);
 });
}
