import {test,expect} from './fixture';

for(const width of [1060,1180,1440]) {
  test(`headers stay visible and content fits at ${width}px`,async({healthyPage:page},info)=>{
    await page.setViewportSize({width,height:600});
    await page.goto('/?preview=1');
    for(const model of ['logitech-superlight','x85-pro']) {
      await page.locator(`[data-model="${model}"]`).click();
      const header=page.locator('main > header');
      if(model==='logitech-superlight') {
        const frame=await page.locator('.superlight-photo').boundingBox();
        const image=await page.locator('.superlight-photo svg').boundingBox();
        expect(image!.y).toBeGreaterThanOrEqual(frame!.y);
        expect(image!.y+image!.height).toBeLessThanOrEqual(frame!.y+frame!.height);
        await expect(page.locator('.superlight-photo svg')).toHaveCSS('object-fit','contain');
      }
      await expect(page.locator('.app-footer .repo-link')).toHaveAttribute('href','https://github.com/markawaii/zerokey');
      await expect(header.locator('.status')).toHaveCount(0);
      await expect(page.locator('.local-badge')).toHaveCount(0);
      await page.evaluate(()=>scrollTo(0,400));
      await expect.poll(()=>header.evaluate(el=>Math.round(el.getBoundingClientRect().top))).toBe(48);
      expect(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth)).toBe(true);
      if(model==='x85-pro') {
        const canvas=await page.locator('.keyboard-card').boundingBox();
        const inspector=await page.locator('.console-editor > .panel').boundingBox();
        expect(inspector!.x).toBeGreaterThanOrEqual(canvas!.x+canvas!.width-1);
        // Every inspector row uses the full column, matching the action buttons.
        const actions=await page.locator('.compact-panel .panel-actions .button.primary').boundingBox();
        for(const selector of ['#effect','.quick-effects .effect-chip >> nth=0']) {
          const box=await page.locator(selector).boundingBox();
          expect(Math.abs(box!.width-actions!.width)).toBeLessThanOrEqual(2);
        }
      }
      await page.screenshot({path:info.outputPath(`${model}-${width}.png`),animations:'disabled'});
      await page.getByTitle(model==='x85-pro'?'Switch keyboard':'Switch device').click();
    }
  });
}

test('language selection persists after reloading',async({healthyPage:page})=>{
  await page.goto('/?preview=1');
  await page.getByRole('button',{name:'App settings'}).click();
  await page.getByRole('combobox',{name:'App language'}).click();
  await page.getByRole('option',{name:'Español',exact:true}).click();
  await expect(page.locator('html')).toHaveAttribute('lang','es');
  await page.reload();
  await page.getByRole('button',{name:'Configuración de la aplicación'}).click();
  await expect(page.getByRole('combobox',{name:'Idioma de la aplicación'})).toHaveText('Español');
  await page.getByRole('button',{name:'Cerrar configuración'}).click();
  await page.locator('[data-model="x85-pro"]').click();
  await expect(page.locator('main > header h1')).toHaveText('Iluminación');
});

test('RGB group selection addresses WASD only, in the 81-key photo layout',async({healthyPage:page})=>{
  await page.goto('/?preview=1');
  await page.locator('[data-model="x85-pro"]').click();
  await page.getByRole('button',{name:'Per key',exact:true}).click();
  await expect(page.locator('.physical-key')).toHaveCount(81);
  await page.getByRole('button',{name:'WASD',exact:true}).click();
  const codes=await page.locator('.physical-key.selected').evaluateAll(keys=>keys.map(k=>k.getAttribute('data-code')).sort());
  expect(codes).toEqual(['KeyA','KeyD','KeyS','KeyW']);
  const color=page.locator('input[type=color]').first();
  await color.fill('#00ff00');
  await color.dispatchEvent('change');
  for(const code of codes) await expect(page.locator(`[data-code="${code}"]`)).toHaveCSS('--led','#00ff00');
});

test('console tabs switch devices and reveal the selected tab in the minimum desktop window',async({healthyPage:page})=>{
  await page.setViewportSize({width:1060,height:600});
  await page.goto('/?preview=1');
  await page.locator('[data-model="x85-pro"]').click();
  await expect(page.locator('.console-tabs .current')).toContainText('X85 Pro');
  await expect.poll(()=>page.locator('.console-tabs .current').evaluate(el=>{
    const tab=el.getBoundingClientRect(),rail=el.parentElement!.getBoundingClientRect();
    return tab.right<=rail.right+1&&tab.left>=rail.left-1;
  })).toBe(true);
  await page.locator('.console-tabs').getByRole('button',{name:'PRO X Superlight',exact:true}).click();
  await expect(page.locator('.mouse-workspace')).toBeVisible();
  await page.locator('.console-tabs').getByRole('button',{name:'HyperX Cloud Flight S',exact:true}).click();
  await expect(page.locator('.headset-workspace')).toBeVisible();
  await page.locator('.console-logo').click();
  await expect(page.locator('.hub-shell')).toBeVisible();
});

for(const [width,height] of [[1176,850],[1920,1080]]) {
  test(`keyboard scales to fill the canvas at ${width}x${height}`,async({healthyPage:page})=>{
    await page.setViewportSize({width,height});
    await page.goto('/?preview=1');
    await page.locator('[data-model="x85-pro"]').click();
    const viewport=await page.locator('.board-viewport').boundingBox();
    const board=await page.locator('.board').boundingBox();
    // The keyboard reaches the limiting edge of the canvas (24px padding), never past it.
    const gapX=viewport!.width-board!.width, gapY=viewport!.height-board!.height;
    expect(Math.min(gapX,gapY)).toBeLessThanOrEqual(50);
    expect(gapX).toBeGreaterThanOrEqual(46);
    expect(gapY).toBeGreaterThanOrEqual(46);
  });
}

for(const [width,height] of [[1060,600],[1176,850],[1440,900],[1920,1080]]) {
  test(`footer stays visible without covering the inspector at ${width}x${height}`,async({healthyPage:page})=>{
    await page.setViewportSize({width,height});
    await page.goto('/?preview=1');
    const footer=page.locator('.app-footer');
    await expect(footer).toContainText('v');
    await expect(footer.locator('.repo-link')).toHaveAttribute('href','https://github.com/markawaii/zerokey');
    await expect(page.locator('.console-bar .repo-link, .console-version')).toHaveCount(0);
    for(const model of ['x85-pro','logitech-superlight']) {
      await page.locator(`[data-model="${model}"]`).click();
      const bar=await footer.boundingBox();
      expect(Math.round(bar!.y+bar!.height)).toBe(height);
      if(model==='x85-pro') {
        const apply=await page.locator('.compact-panel .panel-actions .button.primary').boundingBox();
        expect(apply!.y+apply!.height).toBeLessThanOrEqual(bar!.y);
        await page.getByTitle('Switch keyboard').click();
      }
    }
    expect(await page.evaluate(()=>document.documentElement.scrollHeight<=innerHeight)).toBe(true);
  });
}
