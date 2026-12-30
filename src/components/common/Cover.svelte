<script lang="ts">
  import { onMount } from 'svelte'
  import { invoke } from '@tauri-apps/api/core'
  import { Music } from '@lucide/svelte'

  let { path }: { path: string } = $props()
  let src = $state<string | null>(null)
  let box: HTMLDivElement

  onMount(() => {
    const watcher = new IntersectionObserver(([entry]) => {
      if (!entry.isIntersecting) return
      watcher.disconnect()
      invoke<string | null>('library_cover', { path }).then((v) => (src = v)).catch(() => {})
    })
    watcher.observe(box)
    return () => watcher.disconnect()
  })
</script>
<div bind:this={box}>
  {#if src}<img {src} alt="" />{:else}<Music size={32} />{/if}
</div>
<style>
  div { display: grid; place-items: center; width: 100%; aspect-ratio: 1; overflow: hidden; border-radius: 12px; background: var(--bg-surface); color: var(--accent-primary); }
  img { width: 100%; height: 100%; object-fit: cover; }
</style>
