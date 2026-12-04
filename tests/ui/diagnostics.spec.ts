import {test,expect,installDevices} from './fixture';
import {demoG903,demoMouseState} from '../../src/mouse';
async function diagnosticFixture(page:import('@playwright/test').Page,transport:'usb'|'wireless'='wireless'){
 await installDevices(page);
 const mouse=demoMouseState(demoG903).device;mouse.transport=transport;mouse.identity.service_owner='hidpp-native-fixture';
 await page.addInitScript(({mouse})=>{
  const native=(window as any).__TAURI_INTERNALS__,original=native.invoke;
  const state={calls:[] as any[],copied:'',failCopy:false};(window as any).diagnosticTest=state;
  native.invoke=async(cmd:string,args:any)=>{
   state.calls.push({cmd,args});
   if(cmd==='list_mice')return {available:true,present:true,devices:[mouse],error:null};
   if(cmd==='mouse_status')return {device:mouse,battery:null};
   if(cmd==='read_mouse')throw new Error('Mouse profile CRC does not match');
   if(cmd==='collect_diagnostics')return JSON.stringify({application:'ZeroKey',version:'0.2.3',system:'windows',read_only:true,selected_mouse:{model:'logitech-g903',transport:mouse.transport},context:args.context});
   if(cmd==='copy_diagnostics'){if(state.failCopy)throw new Error('Clipboard unavailable');state.copied=args.text;return;}
   return original(cmd,args);
  };
 },{mouse});
}
for(const transport of ['usb','wireless'] as const){
 test(`G903 ${transport} diagnostics copy the failing device context without applying settings`,async({healthyPage:page})=>{
  await diagnosticFixture(page,transport);await page.goto('/');await page.locator('[data-model="logitech-g903"]').click();
  const alert=page.getByRole('alertdialog');await expect(alert).toContainText('CRC');await alert.getByRole('button',{name:'Copy diagnostics',exact:true}).click();
  await expect(alert.getByRole('button',{name:'Copy diagnostics',exact:true})).toHaveText('Diagnostics copied.');
  const state=await page.evaluate(()=>(window as any).diagnosticTest);
  const report=JSON.parse(state.copied);expect(report.read_only).toBe(true);expect(report.selected_mouse.transport).toBe(transport);
  const request=state.calls.find((call:any)=>call.cmd==='collect_diagnostics');expect(request.args.mouse.service_owner).toBe('hidpp-native-fixture');expect(request.args.context).toContain('CRC');
  expect(state.calls.some((call:any)=>call.cmd.startsWith('apply_'))).toBe(false);
 });
}
test('clipboard failure offers a selectable report instead of losing the diagnosis',async({healthyPage:page},info)=>{
 await diagnosticFixture(page);await page.goto('/');await page.evaluate(()=>(window as any).diagnosticTest.failCopy=true);
 await page.locator('[data-model="logitech-g903"]').click();const alert=page.getByRole('alertdialog');
 await alert.getByRole('button',{name:'Copy diagnostics',exact:true}).click();await alert.getByRole('button',{name:'OK',exact:true}).click();
 await expect(alert).toContainText('Could not copy automatically');await alert.getByRole('button',{name:'View diagnostics',exact:true}).click();
 const report=page.getByRole('dialog',{name:'Diagnostics',exact:true});await expect(report).toBeVisible();await expect(report.getByRole('textbox',{name:'Diagnostic report',exact:true})).toHaveValue(/read_only/);
 await page.screenshot({path:info.outputPath('diagnostic-report.png'),animations:'disabled'});
});
