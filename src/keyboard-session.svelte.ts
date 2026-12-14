import {invoke} from '@tauri-apps/api/core';
import {NO_CAPABILITIES,canUseSection,commandSupportError} from './capabilities';
import {getModelSpec,type ConnectedDevice,type KeyDef} from './devices';
import {g513Layout,readG513Layout,saveG513Layout,type G513Layout} from './g513-layouts';
import {allTabs,DemoKeyboard,makeDemoSettings,mediaKeys,palettes,hex,rgb,releaseHeldKeys,type KeyOption,type Lighting,type MacroData,type MacroEvent,type Section,type Settings} from './keyboard';
import {ScreenDraft} from './screen-draft.svelte';
import type {UiStatus} from './ui-status.svelte';

/** What the session needs from the window that hosts it. */
export type KeyboardHost={
  t:(message:string)=>string;
  status:UiStatus;
  desktop:boolean;
  urlPreview:boolean;
  developmentMode:boolean;
  /** Re-scan every device type and refresh the hub lists. */
  scanDevices:(silent?:boolean)=>Promise<void>;
  connectedKeyboards:()=>ConnectedDevice[];
  setConnectedKeyboards:(devices:ConnectedDevice[])=>void;
  isOpen:()=>boolean;
  /** Show the keyboard workspace. */
  show:()=>void;
  /** Return to the hub after the keyboard is gone. */
  leave:()=>void;
};

const OFFLINE_COMMANDS=['select_device','read_settings','read_colors','read_matrix','read_macro','list_screen_images','read_screen_image'];

/** State and hardware actions for the keyboard workspace. */
export class KeyboardSession{
  virtualMode=$state(false);
  offlineMode=$state(false);
  needsUsbPermission=$state(false);
  pendingDeviceId=$state('');
  section=$state<Section>('lighting');
  settings=$state<Settings|null>(null);
  canUndo=$state(false);

  // Lighting
  lightTab=$state('effects');
  mode=$state(15);
  speed=$state(2);
  brightness=$state(3);
  rainbow=$state(true);
  effectColor=$state('#00b8fc');
  lightChanged=$state(false);
  colors=$state<number[]>([]);
  selected=$state<number[]>([0]);
  brush=$state('#00b8fc');
  dirtyColors=$state(false);
  paintOnClick=$state(true);
  isDragging=$state(false);

  // Board view
  photoView=$state(true);
  stealthCaps=$state(true);
  g513Variant=$state<G513Layout>('us-ansi');
  g513LayoutConfirmed=$state(false);
  g513LayoutSaved=$state(false);
  g513SaveError=$state('');

  // Key assignment
  matrix=$state<number[]>([]);
  fnLayer=$state(false);
  keySlot=$state(0);
  actionType=$state('key');
  target=$state(41);
  modifiers=$state<number[]>([]);
  media=$state(0xcd);
  mouse=$state(240);
  assignMacro=$state(0);
  playback=$state(0);

  // Macros
  macroIndex=$state(0);
  repeat=$state(1);
  events=$state<MacroEvent[]>([]);
  macroEditable=$state(true);
  recording=$state(false);

  readonly capabilities=$derived(this.settings?.capabilities??NO_CAPABILITIES);
  readonly spec=$derived(getModelSpec(this.settings?.model_id));
  readonly isG513=$derived(this.spec.model_id==='logitech-g513');
  readonly layout=$derived(this.isG513?g513Layout(this.g513Variant):this.spec.layout);
  readonly hasPhoto=$derived(this.spec.model_id==='x85-pro'||(this.isG513&&this.g513Variant==='us-ansi'));
  readonly hasScreen=$derived(this.settings?this.settings.has_screen:this.spec.has_screen);
  readonly hasKnob=$derived(this.settings?this.settings.has_knob:this.spec.has_knob);
  readonly fnSlot=$derived(this.settings?this.settings.fn_slot:this.spec.fn_slot);
  readonly tabs=$derived(allTabs.filter(tab=>tab.id!=='screen'||this.hasScreen));
  readonly keyOptions:KeyOption[]=$derived(
    [...this.layout.filter(k=>k.hid!==0).map(k=>({id:k.hid,label:k.label||"Espacio",code:k.code})),...Array.from({length:12},(_,i)=>({id:104+i,label:'F'+(13+i),code:'F'+(13+i)}))].sort((a,b)=>a.label.localeCompare(b.label))
  );

  readonly demo=new DemoKeyboard();
  readonly screen:ScreenDraft;
  private checkingConnection=false;

  constructor(private host:KeyboardHost){
    this.virtualMode=host.urlPreview;
    this.screen=new ScreenDraft((name,args)=>this.call(name,args));
  }

  private get t(){return this.host.t;}
  private run(work:()=>Promise<void>){return this.host.status.run(work);}
  private info(text:string){this.host.status.info(text);}

  async call<T>(name:string,args:Record<string,unknown>={}):Promise<T>{
    const t=this.t;
    if(this.offlineMode&&!OFFLINE_COMMANDS.includes(name))throw new Error(t('Disconnected devices are read-only. Connect the device to configure it.'));
    if(this.needsUsbPermission)throw new Error(t("Habilita el acceso USB antes de configurar el teclado."));
    if(this.settings){const unsupported=commandSupportError(this.capabilities,name);if(unsupported)throw new Error(unsupported);}
    if(this.virtualMode)return await this.demo.call(name,args,t("Vista previa: sin cambios en hardware ni archivos")) as T;
    if(!this.host.desktop)throw new Error(t("Abre la aplicación instalada para acceder al teclado."));
    if(this.isG513&&['apply_colors','apply_lighting'].includes(name))args={...args,isoLayout:this.g513Variant!=='us-ansi'};
    return invoke<T>(name,args);
  }

  // ---- Display helpers -------------------------------------------------

  private populate(l:Lighting){this.mode=l.mode;this.speed=l.speed;this.brightness=l.brightness;this.rainbow=(l.option&15)===8;this.effectColor=hex(l.rgb);}
  private keyColor(slot:number){return this.colors.length===384?hex(this.colors.slice(slot*3,slot*3+3)):'#00b8fc';}
  private keyAction(slot:number){return this.matrix.slice(slot*4,slot*4+4);}

  ledFor=(key:{slot:number;x:number;y:number})=>{
    if(this.section==='lighting'&&this.lightTab==='effects'){
      if(this.mode===0||this.brightness===0)return '#151922';
      if(this.mode===13)return this.keyColor(key.slot);
      if(this.rainbow)return `hsl(${Math.round((key.x*0.42+key.y*0.35)%360)}, 92%, 58%)`;
      return this.effectColor;
    }
    if(this.section==='lighting'&&this.lightTab==='perkey')return this.keyColor(key.slot);
    if(this.section==='keys'){
      if(this.keySlot===key.slot)return '#00f0ff';
      const a=this.keyAction(key.slot);
      if(a.length===4&&a[0]===9)return '#a855f7';
      if(a.length===4&&a[0]===3)return '#10b981';
      if(a.length===4&&a.every(v=>v===0))return '#333b4d';
    }
    return '#00b8fc';
  };
  private labelFor(code:number){return this.keyOptions.find(k=>k.id===code)?.label??(this.t("Código ")+code);}
  actionLabel=(slot:number)=>{
    const t=this.t,a=this.keyAction(slot);
    if(a.length!==4)return '';
    if(a.every(v=>v===0))return t("Sin función");
    if(a[0]===9)return 'Macro '+(a[2]+1);
    if(a[0]===3)return t(mediaKeys.find(k=>k.id===(a[2]|a[3]<<8))?.label??'Multimedia');
    if(a[0]===10)return t("Función Fn");
    if(a[0]===0)return a.slice(1).filter(v=>v!==0).map(code=>this.labelFor(code)).join(' + ');
    return t("Función del teclado");
  };
  isRemapped=(key:KeyDef)=>{
    if(this.matrix.length!==512)return false;
    const a=this.keyAction(key.slot);
    if(key.code==='Fn'&&!this.fnLayer)return false;
    return !(a[0]===0&&a[1]===0&&a[2]===key.hid&&a[3]===0);
  };
  private loadAction(){
    const key=this.layout.find(k=>k.slot===this.keySlot)??this.layout[0];
    if(!key)return;
    this.keySlot=key.slot;
    this.target=key.hid||41;
    this.modifiers=[];
    const a=this.keyAction(this.keySlot);
    if(a.length!==4)return;
    if(a[0]===9){this.actionType='macro';this.assignMacro=a[2];this.playback=a[1];}
    else if(a[0]===3){this.actionType='media';this.media=a[2]|a[3]<<8;}
    else if(a[0]===1){this.actionType='mouse';this.mouse=a[2];}
    else if(a.every(v=>v===0))this.actionType='disabled';
    else if(a[0]===0){
      const c=a.slice(1).filter(v=>v!==0);
      this.target=c.find(v=>v<224)??key.hid;
      this.modifiers=c.filter(v=>v>=224);
      this.actionType=this.modifiers.length?'shortcut':'key';
    }else this.actionType='key';
  }

  // ---- Lifecycle ---------------------------------------------------------

  loadSection=async()=>{
    const settings=this.settings;
    if(!settings)return;
    if((!settings.has_screen&&this.section==='screen')||!canUseSection(this.capabilities,this.section))this.section='lighting';
    if(this.section==='lighting'&&!this.dirtyColors){this.colors=await this.call<number[]>('read_colors');this.dirtyColors=false;}
    if(this.section==='keys'){this.matrix=await this.call<number[]>('read_matrix',{profile:settings.profile,fnLayer:this.fnLayer});this.loadAction();}
    if(this.section==='macros'){const m=await this.call<MacroData>('read_macro',{index:this.macroIndex});this.events=m.events;this.repeat=m.repeat||1;this.macroEditable=m.editable;}
    if(this.section==='screen'){await this.screen.refreshImages();if(!this.screen.bytes.length)await this.screen.showSaved(this.screen.slot);}
  };

  open=async(dev:ConnectedDevice,readOnly=false)=>{
    if(this.host.status.busy)return;
    const {desktop,urlPreview}=this.host;
    await this.run(async()=>{
      this.screen.reset();
      this.dirtyColors=false;this.canUndo=false;this.lightChanged=false;
      this.colors=[];this.matrix=[];this.events=[];this.selected=[0];this.keySlot=0;
      this.fnLayer=false;this.macroIndex=0;this.repeat=1;this.macroEditable=true;
      this.needsUsbPermission=false;
      this.offlineMode=readOnly;
      let settings:Settings;
      if(readOnly){
        this.virtualMode=true;this.demo.activate(dev.id,dev.model_id);settings=makeDemoSettings(dev.model_id);
      }else if(desktop&&!urlPreview&&dev.access_ok){
        this.virtualMode=false;
        settings=await invoke<Settings>('select_device',{deviceId:dev.id});
      }else if(desktop&&!urlPreview&&!dev.access_ok){
        try{
          this.virtualMode=false;
          settings=await invoke<Settings>('select_device',{deviceId:dev.id});
        }catch(e){
          if(!dev.can_grant_usb_access)throw e;
          this.virtualMode=true;
          this.needsUsbPermission=true;
          this.pendingDeviceId=dev.id;
          this.demo.activate(dev.model_id,dev.model_id);
          settings=makeDemoSettings(dev.model_id);
        }
      }else{
        this.virtualMode=true;
        this.demo.activate(dev.id,dev.model_id);
        settings=await this.call<Settings>('select_device',{deviceId:dev.id});
      }
      this.settings=settings;
      const savedLayout=readG513Layout(settings.device_uid);
      this.g513Variant=savedLayout??'us-ansi';this.g513LayoutConfirmed=savedLayout!==null;this.g513LayoutSaved=savedLayout!==null;this.g513SaveError='';
      this.populate(settings.lighting);
      if(!this.needsUsbPermission)await this.loadSection();
      this.host.show();
    });
  };

  /** Clear transient state when the user goes back to the hub. */
  close(){this.needsUsbPermission=false;this.g513SaveError='';}

  authorizeUsb=async()=>{
    if(this.host.status.busy)return;
    await this.run(async()=>{
      await invoke<string>('grant_usb_access');
      await this.host.scanDevices(true);
      const targetId=this.pendingDeviceId||this.settings?.device_uid;
      if(!targetId||!this.host.connectedKeyboards().some(device=>device.id===targetId)){
        throw new Error(this.t("El teclado seleccionado ya no está conectado. Vuelve a Mis dispositivos y selecciónalo de nuevo."));
      }
      const next=await invoke<Settings>('select_device',{deviceId:targetId});
      this.settings=next;
      this.virtualMode=false;
      this.needsUsbPermission=false;
      this.populate(next.lighting);
      await this.loadSection();
      this.info(this.t("Teclado conectado por USB."));
    });
  };

  /** Poll the USB list and react when the open keyboard disappears. */
  async checkConnection(){
    const {desktop,urlPreview,status}=this.host;
    if(!desktop||urlPreview||!this.host.isOpen()||!this.settings||this.offlineMode||status.busy||this.checkingConnection)return;
    const currentId=()=>this.needsUsbPermission?this.pendingDeviceId:this.settings?.device_uid;
    const uid=currentId();
    this.checkingConnection=true;
    try{
      const found=await invoke<ConnectedDevice[]>('list_devices');
      if(status.busy||!this.host.isOpen()||currentId()!==uid)return;
      this.host.setConnectedKeyboards(found);
      if(found.some(device=>device.id===uid))return;
      this.handleDisconnect();
    }catch{
      if(!status.busy&&this.host.isOpen()&&currentId()===uid)this.handleDisconnect();
    }finally{this.checkingConnection=false;}
  }
  private handleDisconnect(){
    if(this.recording){this.events=releaseHeldKeys(this.events);this.recording=false;}
    this.canUndo=false;this.lightChanged=false;this.dirtyColors=false;this.host.status.clear();
    this.screen.clearDraft();this.screen.clearSaved();this.screen.images=[];
    if(this.host.developmentMode){
      this.offlineMode=true;this.virtualMode=true;this.needsUsbPermission=false;
      const model=this.settings?.model_id??'x85-pro';this.demo.activate(model,model);
    }else this.host.leave();
  }

  navigate=async(next:Section)=>{
    if(this.host.status.busy||this.recording||!canUseSection(this.capabilities,next))return;
    this.section=next;
    await this.run(this.loadSection);
  };
  setFnLayer(value:boolean){this.fnLayer=value;void this.run(this.loadSection);}

  // ---- G513 layout -------------------------------------------------------

  chooseG513Layout=(event:Event)=>{
    this.g513Variant=(event.currentTarget as HTMLSelectElement).value as G513Layout;this.g513LayoutConfirmed=true;this.selected=[0];
    this.persistG513Layout();
  };
  persistG513Layout=()=>{
    this.g513SaveError='';
    this.g513LayoutSaved=!!this.settings&&saveG513Layout(this.settings.device_uid,this.g513Variant);
    if(!this.g513LayoutSaved)this.g513SaveError='La distribución se aplicó en esta sesión, pero no se pudo guardar. Inténtalo de nuevo.';
  };

  // ---- Per-key painting --------------------------------------------------

  private paintSlot(slot:number,color=this.brush){this.colors.splice(slot*3,3,...rgb(color));this.dirtyColors=true;}
  private get painting(){return this.section==='lighting'&&this.lightTab==='perkey';}
  chooseKey=(slot:number,shift=false)=>{
    if(this.host.status.busy)return;
    if(this.painting){
      this.selected=shift?(this.selected.includes(slot)?this.selected.filter(s=>s!==slot):[...this.selected,slot]):[slot];
      if(this.paintOnClick&&this.colors.length===384)this.paintSlot(slot);
    }else{
      this.keySlot=slot;
      this.loadAction();
    }
  };
  startKeyDrag=(slot:number)=>{
    this.isDragging=true;
    // Include the starting key when a drag ends over a different key.
    if(!this.host.status.busy&&this.settings&&this.painting&&this.paintOnClick&&this.colors.length===384)this.paintSlot(slot);
  };
  hoverKey=(slot:number)=>{
    if(!this.isDragging||this.host.status.busy||!this.settings||!this.painting)return;
    if(!this.selected.includes(slot))this.selected=[...this.selected,slot];
    if(this.paintOnClick&&this.colors.length===384)this.paintSlot(slot);
  };
  paint=(value=this.brush)=>{if(this.colors.length!==384)return;for(const slot of this.selected)this.paintSlot(slot,value);};
  group=(kind:string)=>{
    this.selected=this.layout.filter(k=>
      kind==='all'||
      (kind==='wasd'&&['KeyW','KeyA','KeyS','KeyD'].includes(k.code))||
      (kind==='arrows'&&['ArrowUp','ArrowDown','ArrowLeft','ArrowRight'].includes(k.code))||
      (kind==='numbers'&&/^Digit\d$/.test(k.code))||
      (kind==='function'&&/^F\d+$/.test(k.code))
    ).map(k=>k.slot);
  };
  palette=(index:number)=>{
    const p=palettes[index].colors;
    for(const [i,key] of this.layout.entries())this.colors.splice(key.slot*3,3,...rgb(p[Math.floor(i*p.length/this.layout.length)]));
    this.dirtyColors=true;
  };

  // ---- Hardware writes ---------------------------------------------------

  saveColors=()=>this.run(async()=>{
    const t=this.t,readback=this.capabilities.lighting_readback;
    this.canUndo=readback;
    this.colors=await this.call<number[]>('apply_colors',{colors:$state.snapshot(this.colors)});
    this.dirtyColors=false;
    const settings=this.virtualMode?{...this.demo.settings(),lighting:{...this.demo.settings().lighting,mode:13}}:await this.call<Settings>('read_settings');
    this.settings=settings;
    this.populate(settings.lighting);
    this.info(readback?t("Colores guardados y confirmados."):t("Colores enviados sin lectura de confirmación del hardware."));
  });
  saveGlobal=()=>this.run(async()=>{
    const settings=this.settings;
    if(!settings)return;
    this.lightChanged=true;
    const option=this.mode===13?0:(settings.lighting.option&0xf0)|(this.rainbow?8:7);
    const light=await this.call<Lighting>('apply_lighting',{lighting:{mode:this.mode,speed:this.speed,brightness:this.brightness,option,rgb:this.mode===13?[0,200,200]:rgb(this.effectColor)}});
    this.settings={...settings,lighting:light};
    this.populate(light);
    this.info(this.capabilities.lighting_readback?this.t("Efecto aplicado y confirmado."):this.t('Lighting sent without hardware readback.'));
  });
  restoreGlobal=()=>this.run(async()=>{
    const light=await this.call<Lighting>('restore_lighting');
    if(this.settings)this.settings={...this.settings,lighting:light};
    this.populate(light);
    this.lightChanged=false;
    this.info(this.t("Iluminación restaurada."));
  });
  changeProfile=(profile:number)=>this.run(async()=>{
    const readback=this.capabilities.lighting_readback;
    this.canUndo=readback;
    const settings=await this.call<Settings>('select_profile',{profile});
    this.settings=settings;
    this.populate(settings.lighting);
    await this.loadSection();
    this.info(readback?`Perfil ${profile+1} activo.`:`Selección de perfil ${profile+1} enviada sin lectura de confirmación.`);
  });
  saveKey=()=>this.run(async()=>{
    if(!this.settings)return;
    let action:number[];
    if(this.actionType==='macro')action=[9,this.playback,this.assignMacro,0];
    else if(this.actionType==='media')action=[3,0,this.media&255,this.media>>8];
    else if(this.actionType==='mouse')action=[1,0,this.mouse,0];
    else if(this.actionType==='disabled')action=[0,0,0,0];
    else if(this.actionType==='shortcut'){
      if(this.modifiers.length>2)throw new Error(this.t("Máximo 2 modificadores."));
      action=[0,...this.modifiers,this.target];
      while(action.length<4)action.push(0);
    }else action=[0,0,this.target,0];
    this.canUndo=this.capabilities.lighting_readback;
    this.matrix=await this.call<number[]>('set_key',{profile:this.settings.profile,fnLayer:this.fnLayer,slot:this.keySlot,action});
    this.loadAction();
    this.info(this.t("Tecla guardada."));
  });
  saveMacro=()=>this.run(async()=>{
    this.canUndo=this.capabilities.lighting_readback;
    const data=await this.call<MacroData>('save_macro',{index:this.macroIndex,repeat:this.repeat,events:$state.snapshot(this.events)});
    this.events=data.events;
    this.macroEditable=data.editable;
    this.info('Macro '+(this.macroIndex+1)+this.t(" guardada."));
  });
  undo=()=>this.run(async()=>{
    const text=await this.call<string>('undo_last');
    this.canUndo=false;
    const settings=await this.call<Settings>('read_settings');
    this.settings=settings;
    this.populate(settings.lighting);
    await this.loadSection();
    this.info(text);
  });
  exportCopy=()=>this.run(async()=>this.info(this.t("Copia guardada: ")+await this.call<string>('export_snapshot')));

  // ---- TFT screen --------------------------------------------------------

  selectScreenSlot=(slot:number)=>this.run(()=>this.screen.selectSlot(slot));
  chooseFile=async(e:Event)=>{
    const input=e.currentTarget as HTMLInputElement;
    const file=input.files?.[0];
    if(!file)return;
    await this.run(()=>this.screen.loadFile(file,this.t));
    input.value='';
  };
  upload=()=>this.run(async()=>{
    const t=this.t,status=this.host.status;
    const result=await this.screen.upload();
    this.info(result.message);
    if(result.archive_warning){
      this.screen.clearSaved();
      status.error=t('La imagen se envió, pero no se pudo guardar la copia local: ')+result.archive_warning;
    }else{
      try{await this.screen.refreshImages();await this.screen.showSaved(this.screen.slot);}
      catch(e){status.error=t('La imagen se envió, pero no se pudo actualizar la galería local: ')+String(e);}
    }
  });
  syncClock=()=>this.run(async()=>{
    const d=new Date();
    this.info(await this.call<string>('sync_screen_clock',{date:[d.getFullYear(),d.getMonth()+1,d.getDate(),d.getHours(),d.getMinutes(),d.getSeconds()]}));
  });
}
