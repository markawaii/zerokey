<script lang="ts">
import blackMouse from './assets/superlight-black.png';
import whiteMouse from './assets/superlight-white.png';
let {compact=false,color='black'}:{compact?:boolean;color?:'black'|'white'}=$props();
</script>
<div class="superlight-photo" class:compact>
  <img src={color==='white'?whiteMouse:blackMouse} alt="Logitech G PRO X SUPERLIGHT" draggable="false"/>
</div>
<style>
.superlight-photo{position:relative;display:block;flex:none;width:220px;max-width:100%;height:230px;margin:auto;overflow:hidden}
.superlight-photo img{position:absolute;left:50%;top:50%;height:120%;width:auto;max-width:none;transform:translate(-50%,-50%);filter:drop-shadow(0 12px 16px #0006)}
.superlight-photo.compact{width:150px;height:105px}
.superlight-photo.compact img{filter:drop-shadow(0 5px 8px #0005)}
</style>
