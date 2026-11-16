import {test,expect} from './fixture';

for(const width of [1060,390]) {
  test(`headers stay visible and content fits at ${width}px`,async({healthyPage:page},info)=>{
    await page.setViewportSize({width,height:600});
    await page.goto('/?preview=1');
    for(const model of ['logitech-superlight','x85-pro']) {
      await page.locator(`[data-model="${model}"]`).click();
      const header=page.locator('main > header');
      await expect(header.locator('.repo-link')).toHaveAttribute('href','https://github.com/markawaii/zerokey');
      await expect(header.locator('.status')).toHaveCount(0);
      await page.evaluate(()=>scrollTo(0,400));
      await expect.poll(()=>page.evaluate(()=>scrollY)).toBeGreaterThan(0);
      await expect.poll(()=>header.evaluate(el=>Math.round(el.getBoundingClientRect().top))).toBe(0);
      expect(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth)).toBe(true);
      await page.screenshot({path:info.outputPath(`${model}-${width}.png`),animations:'disabled'});
      await page.getByTitle(model==='x85-pro'?'Switch keyboard':'Switch device').click();
    }
  });
}

test('language selection persists after reloading',async({healthyPage:page})=>{
  await page.goto('/?preview=1');
  await page.getByRole('combobox',{name:'App language'}).selectOption('es');
  await expect(page.locator('html')).toHaveAttribute('lang','es');
  await page.reload();
  await expect(page.getByRole('combobox',{name:'Idioma de la aplicación'})).toHaveValue('es');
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
