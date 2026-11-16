import {test} from 'node:test';
import assert from 'node:assert/strict';
import {shortcutMapping,mappingLabel,mouseKeyName} from '../src/mouse.ts';
test('mouse shortcuts balance key presses and releases, including repeated modifiers',()=>{
 const mapping=shortcutMapping(33,[29,42,29]);
 assert.equal(mapping.action_type,4);
 assert.deepEqual(mapping.events,[[1,29],[1,42],[1,33],[3,50],[2,33],[2,42],[2,29]]);
 assert.deepEqual(shortcutMapping(29,[29]).events,[[1,29],[3,50],[2,29]]);
});
test('native mouse assignments remain identifiable without interpreting macros as ordinary clicks',()=>{
 assert.equal(mappingLabel({action_type:4,value:0,events:[[1,42]]}),'Macro');
 assert.equal(mappingLabel({action_type:3,value:164,events:[]}),'Play / pause');
 assert.equal(mappingLabel({action_type:999,value:0,events:[]}),'Native assignment');
 assert.equal(mouseKeyName(42),'Shift');
});
