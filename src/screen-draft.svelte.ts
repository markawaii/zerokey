import {imageSource,type SavedScreenImage,type ScreenImageSummary,type ScreenUploadResult} from './keyboard';

type Call=<T>(name:string,args?:Record<string,unknown>)=>Promise<T>;

/** Image/GIF draft and local gallery for keyboards with a TFT screen. */
export class ScreenDraft{
  images=$state<ScreenImageSummary[]>([]);
  savedUrl=$state('');
  savedName=$state('');
  savedPlacement=$state('');
  bytes=$state<number[]>([]);
  url=$state('');
  name=$state('');
  slot=$state(0);
  frameDelay=$state(50);
  progress=$state(0);
  uploading=$state(false);
  scale=$state(100);
  offsetX=$state(0);
  offsetY=$state(0);
  readonly placement=$derived(`translate(${this.offsetX}%, ${this.offsetY}%) scale(${this.scale/100})`);
  readonly previewUrl=$derived(this.url||this.savedUrl);
  readonly previewPlacement=$derived(this.url?this.placement:this.savedPlacement);

  constructor(private call:Call){}

  resetPlacement(){this.scale=100;this.offsetX=0;this.offsetY=0;}
  clearDraft(){
    if(this.url)URL.revokeObjectURL(this.url);
    this.url='';this.name='';this.bytes=[];
    this.resetPlacement();
  }
  clearSaved(){
    if(this.savedUrl)URL.revokeObjectURL(this.savedUrl);
    this.savedUrl='';this.savedName='';this.savedPlacement='';
  }
  /** Forget everything tied to the current keyboard. */
  reset(){this.clearDraft();this.clearSaved();this.images=[];this.slot=0;}
  async refreshImages(){this.images=await this.call<ScreenImageSummary[]>('list_screen_images');}
  async showSaved(slot:number){
    this.clearSaved();
    const saved=await this.call<SavedScreenImage|null>('read_screen_image',{slot});
    if(!saved)return;
    this.savedUrl=imageSource(saved.bytes);
    this.savedName=saved.name;
    this.savedPlacement=`translate(${saved.transform.offset_x}%, ${saved.transform.offset_y}%) scale(${saved.transform.scale})`;
  }
  async selectSlot(slot:number){this.clearDraft();this.slot=slot;await this.showSaved(slot);}
  /** Validate and load a local file as the new draft. Messages are untranslated. */
  async loadFile(file:File,t:(message:string)=>string){
    if(file.size>5*1024*1024)throw new Error(t("El archivo supera 5 MB."));
    const bytes=Array.from(new Uint8Array(await file.arrayBuffer()));
    const url=URL.createObjectURL(file);
    try{
      await new Promise<void>((resolve,reject)=>{
        const image=new Image();
        image.onload=()=>image.naturalWidth>2048||image.naturalHeight>2048
          ?reject(new Error(t("La imagen supera 2048 × 2048 píxeles."))):resolve();
        image.onerror=()=>reject(new Error(t("No se pudo abrir la imagen. Selecciona un PNG, JPG o GIF válido.")));
        image.src=url;
      });
    }catch(e){URL.revokeObjectURL(url);throw e;}
    if(this.url)URL.revokeObjectURL(this.url);
    this.url=url;
    this.name=file.name;
    this.bytes=bytes;
    this.slot=bytes[0]===71?1:0;
    this.resetPlacement();
  }
  /** Send the draft; it is cleared only after a successful transfer. */
  async upload(){
    this.uploading=true;
    this.progress=0;
    try{
      const result=await this.call<ScreenUploadResult>('upload_screen',{bytes:$state.snapshot(this.bytes),name:this.name,slot:this.slot,frameDelay:this.frameDelay,transform:{scale:this.scale/100,offset_x:this.offsetX,offset_y:this.offsetY}});
      this.clearDraft();
      this.clearSaved();
      this.slot=result.slot;
      return result;
    }finally{this.uploading=false;this.progress=0;}
  }
}
