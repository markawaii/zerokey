<script lang="ts">
import image from './assets/cloud-flight-s-cutout.png';
let {compact=false}:{compact?:boolean}=$props();
</script>
<img src={image} alt="HyperX Cloud Flight S" class:compact/>
<style>img{display:block;width:min(100%,340px);height:auto;object-fit:contain;margin:auto;filter:drop-shadow(0 15px 16px #0005)}img.compact{width:160px;max-width:100%;height:106px;filter:drop-shadow(0 5px 8px #0005)}</style>
