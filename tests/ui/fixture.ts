import {test as base, expect, type Page} from '@playwright/test';
import {demoMouseState} from '../../src/mouse';

// Synthetic data only. Every native command is intercepted before the app loads.
// Unknown commands fail rather than reaching Tauri, D-Bus or HID.
export async function installDevices(page: Page, connected = false) {
  await page.addInitScript(({mouse, connected}) => {
    const keyboard = {id:'test-keyboard', model_id:'x85-pro', name:'X85 Pro', vendor:'Attack Shark', device_id:1724,
      usb_id:'3151:4015', fn_slot:65, max_slot:91, has_screen:true, has_knob:true, access_ok:true,
      capabilities:{key_remapping:true, macros:true, lighting_readback:true}};
    const mock = {keyboardOnline:connected, mouseOnline:connected, calls:[] as {cmd:string;args:unknown}[]};
    Object.assign(window, {zerokeyTest:mock, __TAURI_INTERNALS__:{
      transformCallback:()=>1, unregisterCallback:()=>{},
      invoke:async(cmd:string,args:unknown={})=>{
        mock.calls.push({cmd,args});
        if(cmd.startsWith('plugin:')) return 1;
        if(cmd==='check_app_update') return {current_version:'0.2.2',available_version:null};
        if(cmd==='read_desktop_preferences') return {onboarding_completed:true,close_to_tray:false,autostart:false,warning:null};
        if(cmd==='list_headsets') return [];
        if(cmd==='list_devices') return mock.keyboardOnline ? [keyboard] : [];
        if(cmd==='list_mice') return {available:true,present:mock.mouseOnline,devices:mock.mouseOnline?[mouse.device]:[],error:null};
        if(cmd==='select_device'||cmd==='read_settings') {
          if(!mock.keyboardOnline) throw new Error('Disconnected');
          return {...keyboard,device_uid:keyboard.id,model_name:keyboard.name,firmware:'test',profile:0,debounce:1,
            lighting:{mode:15,speed:2,brightness:3,option:8,rgb:[0,184,252]}};
        }
        if(cmd==='read_colors') return Array(384).fill(0);
        if(cmd==='read_matrix') return Array(512).fill(0);
        if(cmd==='read_mouse'||cmd==='mouse_status') {
          if(!mock.mouseOnline) throw new Error('Disconnected');
          return cmd==='read_mouse'? {...mouse,can_undo:false}:{device:mouse.device,battery:mouse.battery};
        }
        throw new Error('Unexpected native command: '+cmd);
      },
    }});
  }, {mouse:demoMouseState(),connected});
}

export const test = base.extend<{healthyPage:Page}>({
  healthyPage: async({page}, use) => {
    const errors:string[]=[];
    page.on('pageerror', error=>errors.push(String(error)));
    await use(page);
    expect(errors, 'No uncaught browser errors').toEqual([]);
  },
});
export {expect};
