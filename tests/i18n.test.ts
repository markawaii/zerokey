import {test} from 'node:test';
import assert from 'node:assert/strict';
import {translate, readLocale, LOCALE_STORAGE_KEY} from '../src/i18n.ts';

test('English is the default and a saved Spanish preference is respected',()=>{
  assert.equal(readLocale({getItem:()=>null}),'en');
  assert.equal(readLocale({getItem:key=>key===LOCALE_STORAGE_KEY?'es':null}),'es');
  assert.equal(readLocale({getItem:()=> 'unknown'}),'en');
  assert.equal(readLocale({getItem:()=>{throw new Error('Storage blocked');}}),'en');
});
test('labels and dynamic upload messages switch in both directions',()=>{
  assert.equal(translate('en','Iluminación'),'Lighting');
  assert.equal(translate('es','Lighting'),'Iluminación');
  const es='Transferencia completada: 2 fotograma(s). Comprueba la pantalla del teclado';
  const en='Upload complete: 2 frame(s). Check the keyboard screen';
  assert.equal(translate('en',es),en);
  assert.equal(translate('es',en),es);
  assert.equal(translate('en','Enviando 35%…'),'Sending 35%…');
  assert.equal(translate('en','Copia guardada: /tmp/$&.json'),'Backup saved: /tmp/$&.json');
  assert.equal(translate('en','X85 Pro'),'X85 Pro');
});

test('mouse readback errors preserve the recovery path in both languages',()=>{
  const path='/private/mouse-history/before-$&.json';
  const en='ratbagd did not confirm the requested mouse setting. Reload before continuing. Recovery copy: '+path;
  const es='ratbagd no confirmó el ajuste solicitado del ratón. Vuelve a leer los ajustes antes de continuar. Copia de recuperación: '+path;
  assert.equal(translate('es',en),es);
  assert.equal(translate('en',es),en);
});
