import {invoke} from '@tauri-apps/api/core';
import {version} from '../package.json';
import type {MouseIdentity} from './mouse';
export const diagnostic=$state({busy:false,report:'',error:'',message:'',show:false});
export async function copyDiagnostic(mouse?:MouseIdentity,context=''){
 if(diagnostic.busy)return false;
 diagnostic.busy=true;diagnostic.error='';diagnostic.message='';diagnostic.report='';
 try{
  const desktop='__TAURI_INTERNALS__' in window;
  diagnostic.report=desktop?await invoke<string>('collect_diagnostics',{mouse:mouse??null,context}):JSON.stringify({application:'ZeroKey',version,mode:'browser_preview',read_only:true,context,selected_model:mouse?.model??null},null,2);
  if(desktop)await invoke('copy_diagnostics',{text:diagnostic.report});
  else await navigator.clipboard.writeText(diagnostic.report);
  diagnostic.message='Diagnóstico copiado.';return true;
 }catch{diagnostic.error=diagnostic.report?'No se pudo copiar automáticamente. Abre el diagnóstico para seleccionar y copiar el texto.':'No se pudo generar el diagnóstico. Inténtalo de nuevo.';return false;}
 finally{diagnostic.busy=false;}
}
