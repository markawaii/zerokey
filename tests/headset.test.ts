import {test} from 'node:test';
import assert from 'node:assert/strict';
import {freshValue,headsetConnectionLabel,demoHeadsetSnapshot} from '../src/headset.ts';
test('false and zero remain valid readings; missing and expired fields are unknown',()=>{
 assert.equal(freshValue({value:false,observed_at:100},100),false);
 assert.equal(freshValue({value:0,observed_at:100},100),0);
 assert.equal(freshValue({value:75,observed_at:100},90_101),null);
 assert.equal(freshValue(null,100),null);
});
test('receiver presence does not imply headset power and expired power is not connected',()=>{
 const s=demoHeadsetSnapshot();const time=s.sampled_at;
 assert.equal(headsetConnectionLabel(s,time),'Audífono conectado');
 s.status.powered={value:false,observed_at:time};assert.equal(headsetConnectionLabel(s,time),'Audífono apagado');
 assert.equal(headsetConnectionLabel(s,time+90_001),'Receptor conectado');
 s.connection='disconnected';assert.equal(headsetConnectionLabel(s,time),'Receptor desconectado');
 s.connection='no_response';assert.equal(headsetConnectionLabel(s,time),'Audífono sin respuesta');
});
