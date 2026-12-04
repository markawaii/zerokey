import {test,expect} from './fixture';

test('language menu supports keyboard selection without changing on arrow navigation',async({healthyPage:page})=>{
 await page.goto('/?preview=1');
 const picker=page.getByRole('combobox',{name:'App language'});
 await picker.focus();await picker.press('Enter');
 await expect(picker).toHaveAttribute('aria-expanded','true');
 await expect(page.getByRole('option',{name:'English',exact:true})).toHaveAttribute('aria-selected','true');
 await picker.press('ArrowDown');await expect(picker).toHaveAttribute('aria-activedescendant','app-language-options-es');
 await expect(page.locator('html')).toHaveAttribute('lang','en');
 await picker.press('Enter');await expect(page.locator('html')).toHaveAttribute('lang','es');
 const spanish=page.getByRole('combobox',{name:'Idioma de la aplicación'});
 await expect(spanish).toHaveText('Español');await expect(spanish).toHaveAttribute('aria-expanded','false');await expect(spanish).toBeFocused();
});

test('Escape, outside clicks and Tab dismiss the menu without changing the language',async({healthyPage:page})=>{
 await page.goto('/?preview=1');const picker=page.getByRole('combobox',{name:'App language'});
 await picker.click();await picker.press('End');await picker.press('Escape');await expect(picker).toBeFocused();
 await expect(page.getByRole('listbox')).toHaveCount(0);await expect(page.locator('html')).toHaveAttribute('lang','en');
 await picker.click();await page.locator('.hub-stage-head h1').click();await expect(page.getByRole('listbox')).toHaveCount(0);
 await picker.click();await picker.press('Tab');await expect(page.getByRole('button',{name:'App settings'})).toBeFocused();
 await expect(page.getByRole('listbox')).toHaveCount(0);await expect(page.locator('html')).toHaveAttribute('lang','en');
});

for(const width of [1060,1440]){
 test(`language menu opens above the workspace and fits at ${width}px`,async({healthyPage:page},info)=>{
  await page.setViewportSize({width,height:600});await page.goto('/?preview=1');
  await page.getByRole('combobox',{name:'App language'}).click();
  await page.getByRole('option',{name:'Español',exact:true}).click();await page.reload();
  await expect(page.getByRole('combobox',{name:'Idioma de la aplicación'})).toHaveText('Español');
  await page.locator('[data-model="x85-pro"]').click();await page.getByRole('combobox',{name:'Idioma de la aplicación'}).click();
  const menu=page.getByRole('listbox');await expect(menu).toBeVisible();
  await expect(page.getByRole('option',{name:'Español',exact:true})).toHaveAttribute('aria-selected','true');
  const bounds=await menu.boundingBox();expect(bounds!.x).toBeGreaterThanOrEqual(0);expect(bounds!.x+bounds!.width).toBeLessThanOrEqual(width);expect(bounds!.y).toBeGreaterThanOrEqual(48);
  await page.screenshot({path:info.outputPath('language-menu.png'),animations:'disabled'});
 });
}
