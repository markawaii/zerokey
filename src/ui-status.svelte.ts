/** Shared busy flag, toast message and error text for the main window. */
export class UiStatus{
  busy=$state(false);
  message=$state('');
  error=$state('');
  private toastTimer:number|undefined;

  constructor(private t:(message:string)=>string){}

  /** Run one action at a time; an error becomes the visible alert. */
  async run(work:()=>Promise<void>){
    if(this.busy)return;
    this.busy=true;this.message='';this.error='';
    try{await work();}catch(e){this.error=this.t(String(e));}finally{this.busy=false;}
  }
  info(text:string){
    this.message=this.t(text);
    window.clearTimeout(this.toastTimer);
    this.toastTimer=window.setTimeout(()=>{this.message='';},2400);
  }
  clear(){this.message='';this.error='';}
}
