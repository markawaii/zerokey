<script lang="ts">
import type {MouseIdentity} from './mouse';
import {onDestroy,untrack,tick} from 'svelte';
import {notificationSource,publishAlert,resolveAlert,removeAlertSource} from './notifications.svelte';
let {mouse,message,title='Error',details='',severity='error',action,actionLabel='Reintentar',actionDisabled=false}:{mouse?:MouseIdentity;message:string|null|undefined;title?:string;details?:string;severity?:'error'|'warning';action?:()=>void|Promise<void>;actionLabel?:string;actionDisabled?:boolean}=$props();
const source=notificationSource();
let performing=$state(false),disposed=false;
function publish(){
 if(disposed||performing)return;
 if(!message){resolveAlert(source);return;}
 publishAlert(source,{mouse,message,title,details,severity,action:action?performAction:undefined,actionLabel,actionDisabled});
}
async function performAction(){
 if(performing)return;
 performing=true;resolveAlert(source);
 try{await action?.();}
 finally{await tick();performing=false;publish();}
}
$effect(()=>{
 // Read only the originating error and its action state, never notification state.
 void [mouse,message,title,details,severity,action,actionLabel,actionDisabled,performing];
 untrack(publish);
});
onDestroy(()=>{disposed=true;removeAlertSource(source);});
</script>
