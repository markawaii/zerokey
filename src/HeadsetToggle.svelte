<script lang="ts">
import ConsoleIcon from './ConsoleIcon.svelte';
let {label,checked,disabled=false,busy=false,hint='',onchange=()=>{}}:{label:string;checked:boolean;disabled?:boolean;busy?:boolean;hint?:string;onchange?:(enabled:boolean)=>void}=$props();
</script>
<button class="toggle" role="switch" aria-label={label} aria-checked={checked} aria-busy={busy} disabled={disabled||busy} title={hint||label} onclick={()=>onchange(!checked)}>
 <span class="thumb" aria-hidden="true">{#if checked}<ConsoleIcon name="check" size={12}/>{/if}</span>
</button>
<style>
.toggle{display:inline-flex;align-items:center;flex:none;width:44px;height:26px;padding:3px;border:1px solid var(--border-bright);border-radius:16px;background:var(--surface-input);cursor:pointer}.thumb{display:grid;place-items:center;width:18px;height:18px;border-radius:50%;background:var(--muted);color:var(--bg);transition:transform .15s,background .15s}.toggle[aria-checked=true]{background:var(--cyan);border-color:var(--cyan)}.toggle[aria-checked=true] .thumb{background:var(--text);transform:translateX(18px)}.toggle:focus-visible{outline:2px solid var(--cyan);outline-offset:3px}.toggle:disabled{cursor:not-allowed;opacity:.5}@media(prefers-reduced-motion:reduce){.thumb{transition:none}}
</style>
