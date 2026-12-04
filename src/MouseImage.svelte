<script lang="ts">
import g903Mouse from './assets/g903-black.png';
import blackMouse from './assets/superlight-black.png';
import whiteMouse from './assets/superlight-white.png';
let {compact=false,color='black',model='logitech-superlight'}:{compact?:boolean;color?:'black'|'white';model?:string}=$props();
</script>
<div class="superlight-photo" class:compact>
  {#if model.startsWith('logitech-g903')}
  <svg viewBox="793 196 913 1769" role="img" aria-label="Logitech G903">
    <image href={g903Mouse} width="2500" height="2160"/>
  </svg>
  {:else}
  <!-- Frame the product bounds, leaving the original PNG and its transparent margins intact. -->
  <svg viewBox="443 69 501 914" role="img" aria-label="Logitech G PRO X SUPERLIGHT">
    <image href={color==='white'?whiteMouse:blackMouse} width="1384" height="1038"/>
  </svg>
  {/if}
</div>
<style>
.superlight-photo{position:relative;display:block;flex:none;width:340px;max-width:100%;height:300px;margin:auto;overflow:hidden}
.superlight-photo svg{display:block;width:100%;height:100%;object-fit:contain;filter:drop-shadow(0 12px 16px #0006)}
.superlight-photo.compact{width:150px;height:105px}
.superlight-photo.compact svg{filter:drop-shadow(0 5px 8px #0005)}
</style>
