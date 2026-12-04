<script lang="ts">
let {name,size=18}:{name:'performance'|'buttons'|'device'|'sound'|'status'|'keyboard'|'lighting'|'macros'|'screen'|'settings'|'hub'|'search'|'arrow-left'|'chevron-down'|'external'|'upload'|'image'|'close'|'plus'|'record'|'stop'|'check'|'globe';size?:number}=$props();
</script>
<svg class="console-icon" viewBox="0 0 24 24" width={size} height={size} fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
 {#if name==='performance'}<path d="M4 18a8 8 0 1 1 16 0M12 14l4-5"/><circle cx="12" cy="14" r="1.5"/>
 {:else if name==='buttons'}<rect x="6" y="2" width="12" height="20" rx="6"/><path d="M6 10h12M12 2v8"/>
 {:else if name==='sound'}<path d="M4 10v4M8 7v10M12 4v16M16 8v8M20 11v2"/>
 {:else if name==='status'}<circle cx="12" cy="12" r="9"/><path d="M12 11v6M12 7v.1"/>
 {:else if name==='keyboard'}<rect x="3" y="5" width="18" height="14" rx="2"/><path d="M7 9h2M11 9h2M15 9h2M7 13h2M11 13h2M15 13h2M8 16h8"/>
 {:else if name==='lighting'}<circle cx="12" cy="12" r="4"/><path d="M12 2v2M12 20v2M2 12h2M20 12h2M5 5l1.5 1.5M17.5 17.5 19 19M5 19l1.5-1.5M17.5 6.5 19 5"/>
 {:else if name==='macros'}<path d="M3 12h4l3-7 4 14 3-7h4"/>
 {:else if name==='screen'}<rect x="3" y="4" width="18" height="13" rx="2"/><path d="M8 21h8M12 17v4"/>
 {:else if name==='settings'}<path d="m9 3-.7 2.5-2.4 1-2.3-.6-1.5 2.6L4 10.4v3.2l-1.9 1.9 1.5 2.6 2.3-.6 2.4 1L9 21h6l.7-2.5 2.4-1 2.3.6 1.5-2.6-1.9-1.9v-3.2l1.9-1.9-1.5-2.6-2.3.6-2.4-1L15 3Z"/><circle cx="12" cy="12" r="3"/>
 {:else if name==='hub'}<rect x="3" y="3" width="7" height="7" rx="1"/><rect x="14" y="3" width="7" height="7" rx="1"/><rect x="3" y="14" width="7" height="7" rx="1"/><rect x="14" y="14" width="7" height="7" rx="1"/>
 {:else if name==='search'}<circle cx="10.5" cy="10.5" r="6.5"/><path d="m16 16 4 4"/>
 {:else if name==='arrow-left'}<path d="m14 6-6 6 6 6"/>
 {:else if name==='chevron-down'}<path d="m6 9 6 6 6-6"/>
 {:else if name==='external'}<path d="M14 3h7v7M21 3l-10 10M10 3H5a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2v-5"/>
 {:else if name==='upload'}<path d="M12 16V3m-5 5 5-5 5 5M4 16v4h16v-4"/>
 {:else if name==='image'}<rect x="3" y="3" width="18" height="18" rx="2"/><circle cx="8" cy="8" r="1.5"/><path d="m3 17 6-6 4 4 3-3 5 5"/>
 {:else if name==='close'}<path d="m6 6 12 12M6 18 18 6"/>
 {:else if name==='plus'}<path d="M12 5v14M5 12h14"/>
 {:else if name==='record'}<circle cx="12" cy="12" r="5" fill="currentColor" stroke="none"/>
 {:else if name==='stop'}<rect x="6" y="6" width="12" height="12" rx="1" fill="currentColor" stroke="none"/>
 {:else if name==='check'}<path d="m5 12 4 4L19 6"/>
 {:else if name==='globe'}<circle cx="12" cy="12" r="9"/><ellipse cx="12" cy="12" rx="4" ry="9"/><path d="M3 12h18"/>
 {:else}<path d="M4 7h10M18 7h2M4 17h4M12 17h8"/><circle cx="16" cy="7" r="2"/><circle cx="10" cy="17" r="2"/>{/if}
</svg>
<style>.console-icon{display:block;flex:none}</style>
