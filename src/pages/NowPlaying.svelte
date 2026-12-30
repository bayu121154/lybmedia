<script lang="ts">
  import { onMount } from 'svelte'
  import { invoke, isTauri } from '@tauri-apps/api/core'
  import { Music, X, Heart } from '@lucide/svelte'
  import TrackSelect from '../components/player/TrackSelect.svelte'

  type Item = { name: string; current: boolean; path: string }
  type Track = { title: string | null; artist: string | null; album: string | null; cover: string | null }
  const desktop = isTauri()
  let items = $state<Item[]>([])
  let error = $state('')
  let current = $derived(items.find((i) => i.current))

  let track = $state<Track | null>(null)
  let favorite = $state<boolean | null>(null)
  async function toggleFavorite() {
    try {
      error = ''
      await invoke('library_favorite', { path })
      favorite = !favorite
    } catch (e) {
      error = String(e)
    }
  }
  let path = $derived(current?.path)
  let format = $derived(path?.split('.').pop()?.toUpperCase() ?? '')
  $effect(() => {
    const wanted = path
    track = null
    favorite = null
    if (!wanted) return
    invoke<{ path: string; favorite: boolean }[]>('library_items')
      .then((list) => { if (wanted === path) favorite = list.find((i) => i.path === wanted)?.favorite ?? null })
      .catch((e) => (error = String(e)))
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
  <div class="now" class:covered={track?.cover}>
    {#if track?.cover}<img class="backdrop" src={track.cover} alt="" />{/if}
    <div class="art">
      {#if track?.cover}<img src={track.cover} alt="Cover album" />{:else}<Music size={64} />{/if}
    </div>
    <div class="info">
      <h2>{track?.title ?? current?.name}</h2>
      {#if track?.artist}<p>{track.artist}</p>{/if}
      {#if track?.album}<p class="sub">{track.album}</p>{/if}
      <div class="tags">
        {#if format}<span>{format}</span>{/if}
        {#if favorite !== null}
          <button aria-label="Favorit" title="Favorit" onclick={toggleFavorite}>
            <Heart size={20} fill={favorite ? 'currentColor' : 'none'} />
          </button>
        {/if}
      </div>
    </div>
  </div>
  <TrackSelect />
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
  .now { position: relative; isolation: isolate; overflow: hidden; flex-wrap: wrap; gap: 24px; padding: 24px; border-radius: 16px; border: 1px solid var(--border-color); }
  .backdrop { position: absolute; z-index: -1; top: -60px; left: -60px; width: calc(100% + 120px); height: calc(100% + 120px); object-fit: cover; filter: blur(48px) brightness(0.4); }
  .covered, .covered .sub { color: #fff; }
  .art { width: 240px; height: 240px; }
  .info { flex: 1 1 200px; }
  h2 { font-size: 24px; }
  .tags { display: flex; align-items: center; gap: 12px; margin-top: 16px; }
  .tags span { font-size: 11px; font-weight: 700; padding: 3px 8px; border: 1px solid currentColor; border-radius: 8px; }
</style>
