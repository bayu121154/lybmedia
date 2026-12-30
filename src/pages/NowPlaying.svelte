<script lang="ts">
  import { onMount } from 'svelte'
  import { invoke, isTauri } from '@tauri-apps/api/core'
  import { Music, X } from '@lucide/svelte'

  type Item = { name: string; current: boolean; path: string }
  type Track = { title: string | null; artist: string | null; album: string | null; cover: string | null }
  const desktop = isTauri()
  let items = $state<Item[]>([])
  let error = $state('')
  let current = $derived(items.find((i) => i.current))

  let track = $state<Track | null>(null)
  let path = $derived(current?.path)
  $effect(() => {
    const wanted = path
    track = null
    if (!wanted) return
    invoke<Track>('player_track')
      .then((t) => { if (wanted === path) track = t })
      .catch((e) => (error = String(e)))
  })

  async function refresh() {
    items = await invoke<Item[]>('player_queue')
  }
  async function run(command: string, index: number) {
    try {
      error = ''
      await invoke(command, { index })
      await refresh()
    } catch (e) {
      error = String(e)
    }
  }
  onMount(() => {
    if (!desktop) return
    const update = () => refresh().catch((e) => (error = String(e)))
    update()
    const timer = setInterval(update, 500)
    return () => clearInterval(timer)
  })
</script>
{#if error}<p class="error">{error}</p>{/if}
{#if items.length === 0}
  <p class="sub">{desktop ? 'Antrean kosong. Buka atau seret file musik ke jendela.' : 'Hanya di aplikasi desktop.'}</p>
{:else}
  <div class="now">
    <div class="art">
      {#if track?.cover}<img src={track.cover} alt="Cover album" />{:else}<Music size={48} />{/if}
    </div>
    <div class="info">
      <h2>{track?.title ?? current?.name}</h2>
      {#if track?.artist}<p>{track.artist}</p>{/if}
      {#if track?.album}<p class="sub">{track.album}</p>{/if}
    </div>
  </div>
  <h3>Antrean ({items.length})</h3>
  <ul>
    {#each items as item, index}
      <li class:active={item.current}>
        <button class="name" onclick={() => run('player_jump', index)}>{index + 1}. {item.name}</button>
        <button aria-label="Keluarkan dari antrean" title="Keluarkan dari antrean" onclick={() => run('player_remove', index)}><X size={14} /></button>
      </li>
    {/each}
  </ul>
{/if}
<style>
  .now { display: flex; align-items: center; gap: 16px; margin-bottom: 20px; }
  .art { display: grid; place-items: center; flex-shrink: 0; width: 160px; height: 160px; overflow: hidden; border-radius: 16px; background: var(--bg-surface); color: var(--accent-primary); }
  h2 { font-size: 18px; margin: 0; overflow-wrap: anywhere; }
  h3 { font-size: 14px; margin: 0 0 8px; }
  ul { list-style: none; margin: 0; padding: 0; }
  li { display: flex; align-items: center; gap: 8px; padding: 0 8px; border-radius: 8px; }
  li:hover { background: var(--bg-hover); }
  li.active { color: var(--accent-primary); }
  .name { flex: 1; min-width: 0; padding: 8px 0; text-align: left; overflow: hidden; white-space: nowrap; text-overflow: ellipsis; }
  .sub { color: var(--text-secondary); }
  .error { color: var(--error); font-size: 12px; }
  .art img { width: 100%; height: 100%; object-fit: cover; }
  .info { min-width: 0; }
  .info p { margin: 6px 0 0; font-size: 14px; }
</style>
