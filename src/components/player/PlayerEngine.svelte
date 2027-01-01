<script lang="ts">
  import { onMount } from 'svelte'
  import { startPlayer, playerKey } from './player.svelte'
  onMount(startPlayer)
</script>

<svelte:window onkeydown={playerKey} />
