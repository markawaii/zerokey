import type {MouseIdentity} from './mouse';
export type AlertItem={mouse?:MouseIdentity;id:number;source:string;message:string;title:string;details:string;severity:'error'|'warning';action?:()=>void|Promise<void>;actionLabel:string;actionDisabled:boolean};
export const notifications=$state({alerts:[] as AlertItem[],issues:[] as AlertItem[],toast:null as {id:number;message:string;severity:'success'|'info'}|null});
const seen=new Map<string,string>();
let sequence=0;
export const notificationSource=()=>`notice-${++sequence}`;
export function publishAlert(source:string,item:Omit<AlertItem,'id'|'source'>){
 const issueIndex=notifications.issues.findIndex(alert=>alert.source===source);
 const issue={...item,source,id:0};
 if(issueIndex>=0)notifications.issues[issueIndex]=issue;else notifications.issues.push(issue);
 const fingerprint=JSON.stringify([item.message,item.details,item.severity]);
 if(seen.get(source)===fingerprint){
  const active=notifications.alerts.findIndex(alert=>alert.source===source);
  if(active>=0)notifications.alerts[active]={...item,source,id:notifications.alerts[active].id};
  return;
 }
 seen.set(source,fingerprint);
 const index=notifications.alerts.findIndex(alert=>alert.source===source);
 if(index>=0)notifications.alerts[index]={...item,source,id:notifications.alerts[index].id};
 else notifications.alerts.push({...item,source,id:++sequence});
}
export function resolveAlert(source:string){
 seen.delete(source);notifications.issues=notifications.issues.filter(alert=>alert.source!==source);
 // A visible alert stays until acknowledged; resolved queued errors are removed.
 notifications.alerts=notifications.alerts.filter((alert,index)=>index===0||alert.source!==source);
}
export function removeAlertSource(source:string){seen.delete(source);notifications.issues=notifications.issues.filter(alert=>alert.source!==source);notifications.alerts=notifications.alerts.filter(alert=>alert.source!==source);}
export function dismissAlert(id:number){notifications.alerts=notifications.alerts.filter(alert=>alert.id!==id);}
export function publishToast(message:string,severity:'success'|'info'='success'){notifications.toast={id:++sequence,message,severity};}

export function reopenAlerts(){notifications.alerts=notifications.issues.map(item=>({...item,id:++sequence}));}

export function publishActionError(message:string,details=''){notifications.alerts.push({id:++sequence,source:'',title:'Error',message,details,severity:'error',actionLabel:'',actionDisabled:false});}
