import {invoke} from '@tauri-apps/api/core';
export type UpdateStatus={current_version:string;available_version:string|null};
export const appUpdates=$state({checking:false,checked:false,availableVersion:null as string|null,error:''});
export async function checkAppUpdate(){
 if(appUpdates.checking)return;
 appUpdates.checking=true;appUpdates.error='';
 try{
  const result=await invoke<UpdateStatus>('check_app_update');
  appUpdates.availableVersion=result.available_version;appUpdates.checked=true;
 }catch{appUpdates.error='No se pudo buscar una nueva versión. Revisa tu conexión o inténtalo más tarde.';}
 finally{appUpdates.checking=false;}
}
