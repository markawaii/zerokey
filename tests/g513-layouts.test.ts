import {test} from 'node:test';
import assert from 'node:assert/strict';
import {g513Layout,readG513Layout,saveG513Layout} from '../src/g513-layouts.ts';
test('Spanish ISO layouts preserve RGB slots and add the physical ISO key',()=>{
 const ansi=g513Layout('us-ansi');assert.equal(ansi.length,104);
 for(const variant of ['es-iso','latam-iso'] as const){
  const iso=g513Layout(variant);assert.equal(iso.length,105);
  assert.equal(new Set(iso.map(k=>k.slot)).size,105);assert.equal(new Set(iso.map(k=>k.hid)).size,105);
  for(const key of ansi)assert.equal(iso.find(k=>k.code===key.code)?.slot,key.slot);
  assert.equal(iso.find(k=>k.code==='Semicolon')?.label,'Ñ');
  assert.equal(iso.find(k=>k.code==='IntlBackslash')?.hid,100);
  assert.equal(iso.find(k=>k.code==='Backslash')?.hid,50);
  assert.equal(iso.find(k=>k.code==='Enter')?.height,100);
 }
 assert.equal(g513Layout('us-ansi').find(k=>k.code==='Backslash')?.hid,49);
 assert.equal(g513Layout('es-iso').find(k=>k.code==='Equal')?.label,'¡');
 assert.equal(g513Layout('latam-iso').find(k=>k.code==='Equal')?.label,'¿');
});
test('unknown physical layout remains unconfirmed instead of being inferred from UI language',()=>{
 assert.equal(readG513Layout('one',{getItem:()=>null}),null);
 assert.equal(readG513Layout('one',{getItem:()=> 'es-iso'}),'es-iso');
 assert.equal(readG513Layout('one',{getItem:()=> 'bad'}),null);
 assert.equal(readG513Layout('one',{getItem:()=> {throw new Error('blocked');}}),null);
});

test('layout persistence confirms stored values and reports blocked or ignored writes',()=>{
 let value:string|null=null;
 assert.equal(saveG513Layout('one','es-iso',{setItem:(_key,next)=>{value=next;},getItem:()=>value}),true);
 assert.equal(saveG513Layout('one','es-iso',{setItem:()=>{throw new Error('blocked');},getItem:()=>null}),false);
 assert.equal(saveG513Layout('one','es-iso',{setItem:()=>{},getItem:()=>null}),false);
});
