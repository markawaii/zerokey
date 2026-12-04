<script lang="ts">
import {untrack} from 'svelte';
import {publishToast} from './notifications.svelte';
let {message,severity='success'}:{message:string;severity?:'success'|'info'}=$props();
let previous='';
$effect(()=>{const next=message;if(next&&next!==previous)untrack(()=>publishToast(next,severity));previous=next;});
</script>
