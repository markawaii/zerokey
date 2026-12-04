import {test,expect} from './fixture';

test('language lives in settings and supports keyboard selection',async({healthyPage:page})=>{
 await page.goto('/?preview=1');
 await expect(page.getByRole('combobox',{name:'App language'})).not.toBeVisible();
 await page.getByRole('button',{name:'App settings'}).click();
 const picker=page.getByRole('combobox',{name:'App language'});
 await picker.focus();await picker.press('Enter');
 await expect(picker).toHaveAttribute('aria-expanded','true');
 await picker.press('ArrowDown');await expect(page.locator('html')).toHaveAttribute('lang','en');
 await picker.press('Enter');await expect(page.locator('html')).toHaveAttribute('lang','es');
 await expect(page.getByRole('combobox',{name:'Idioma de la aplicación'})).toBeFocused();
});

test('Escape, outside clicks and Tab dismiss only the language menu',async({healthyPage:page})=>{
 await page.goto('/?preview=1');await page.getByRole('button',{name:'App settings'}).click();
 const picker=page.getByRole('combobox',{name:'App language'});
 await picker.click();await picker.press('End');await picker.press('Escape');
 await expect(page.getByRole('listbox')).toHaveCount(0);await expect(page.getByRole('dialog')).toBeVisible();
 await picker.click();await page.getByRole('heading',{name:'App settings'}).click();await expect(page.getByRole('listbox')).toHaveCount(0);
 await picker.click();await picker.press('Tab');await expect(page.getByRole('listbox')).toHaveCount(0);
 await expect(page.locator('html')).toHaveAttribute('lang','en');
});

for(const width of [390,1060,1440]){
 test(`settings language menu fits at ${width}px`,async({healthyPage:page},info)=>{
  await page.setViewportSize({width,height:820});await page.goto('/?preview=1');
  // On narrow windows the app's device workspace keeps its desktop minimum width.
  await page.getByRole('button',{name:'App settings'}).evaluate((button:HTMLButtonElement)=>button.click());
  await page.getByRole('combobox',{name:'App language'}).click();
  const menu=page.getByRole('listbox');await expect(menu).toBeVisible();
  const bounds=await menu.boundingBox();expect(bounds!.x).toBeGreaterThanOrEqual(0);expect(bounds!.x+bounds!.width).toBeLessThanOrEqual(width);
  await page.screenshot({path:info.outputPath('settings-language.png'),animations:'disabled'});
  await page.getByRole('option',{name:'Español',exact:true}).click();await page.reload();
  await page.getByRole('button',{name:'Configuración de la aplicación'}).evaluate((button:HTMLButtonElement)=>button.click());
  await expect(page.getByRole('combobox',{name:'Idioma de la aplicación'})).toHaveText('Español');
 });
}
