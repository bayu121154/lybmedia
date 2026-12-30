<script lang="ts">
  import { onMount } from 'svelte'
  import { invoke, isTauri } from '@tauri-apps/api/core'
  import { ArrowUp, ArrowDown, X } from '@lucide/svelte'
  type Item = { path: string; title: string; artist: string | null }
  type Playlist = { id: number; name: string; paths: string[] }
  const desktop = isTauri()
  let lists = $state<Playlist[]>([])
  let items = $state<Item[]>([])
  let open = $state<number | null>(null)
  let name = $state('')
  let confirm = $state(false)
  let error = $state('')
  let byPath = $derived(new Map(items.map((i) => [i.path, i])))
  let selected = $derived(lists.find((l) => l.id === open))
  async function load() {
    items = await invoke<Item[]>('library_items')
    lists = await invoke<Playlist[]>('playlists')
  }
  async function run(command: string, args?: Record<string, unknown>) {
    try {
      error = ''
      await invoke(command, args)
      await load()
    } catch (e) {
      error = String(e)
    }
  }
  async function create(e: SubmitEvent) {
    e.preventDefault()
    await run('playlist_create', { name })
    if (!error) name = ''
  }
  async function play(list: Playlist, at: number) {
    const paths = list.paths.filter((p) => byPath.has(p))
    if (paths.length === 0) return
    const start = list.paths.slice(0, at).filter((p) => byPath.has(p)).length
    await run('player_play_list', { paths, start })
    if (!error) await run('player_volume', { volume: Number(localStorage.getItem('lybmedia.volume') ?? 80) })
  }
  function move(list: Playlist, at: number, to: number) {
    const paths = [...list.paths]
    const [path] = paths.splice(at, 1)
    paths.splice(to, 0, path)
    run('playlist_set', { id: list.id, paths })
  }
  function remove(list: Playlist, at: number) {
    run('playlist_set', { id: list.id, paths: list.paths.filter((_, i) => i !== at) })
  }
  function destroy(list: Playlist) {
    if (!confirm) {
      confirm = true
      return
    }
    confirm = false
    open = null
    run('playlist_delete', { id: list.id })
  }
  onMount(() => {
    if (desktop) load().catch((e) => (error = String(e)))
  })
</script>
{#if !desktop}
  <p class="sub">Playlist hanya tersedia di aplikasi desktop.</p>
{:else}
  {#if error}<p class="error">{error}</p>{/if}
  {#if selected}
    <div class="bar">
      <button class="btn" onclick={() => { open = null; confirm = false }}>← Kembali</button>
      <strong>{selected.name}</strong>
      <button class="btn" onclick={() => play(selected!, 0)}>Putar semua</button>
      <button class="btn" disabled={selected.paths.length === 0} onclick={() => run('playlist_export', { id: selected!.id })}>Ekspor M3U8</button>
      <button class="btn" onclick={() => destroy(selected!)}>{confirm ? 'Yakin hapus?' : 'Hapus playlist'}</button>
    </div>
    {#if selected.paths.length === 0}
      <p class="sub">Kosong. Tambahkan lewat tombol + di All Music atau Videos.</p>
    {/if}
    <ul>
      {#each selected.paths as path, at}
        <li>
          <button class="name" disabled={!byPath.has(path)} onclick={() => play(selected!, at)}>
            {byPath.get(path)?.title ?? `${path} (tidak ada di library)`}
          </button>
          <button aria-label="Naik" disabled={at === 0} onclick={() => move(selected!, at, at - 1)}><ArrowUp size={14} /></button>
          <button aria-label="Turun" disabled={at === selected.paths.length - 1} onclick={() => move(selected!, at, at + 1)}><ArrowDown size={14} /></button>
          <button aria-label="Keluarkan" onclick={() => remove(selected!, at)}><X size={14} /></button>
        </li>
      {/each}
    </ul>
  {:else}
    <form class="bar" onsubmit={create}>
      <input aria-label="Nama playlist" placeholder="Nama playlist baru" bind:value={name} />
      <button class="btn" disabled={!name.trim()}>Buat</button>
      <button type="button" class="btn" onclick={() => run('playlist_import')}>Impor M3U/PLS</button>
    </form>
    <ul>
      {#each lists as list (list.id)}
        <li><button class="name" onclick={() => (open = list.id)}>{list.name} <small>{list.paths.length} item</small></button></li>
      {:else}
        <li class="sub">Belum ada playlist.</li>
      {/each}
    </ul>
  {/if}
{/if}
<style>
  ul { list-style: none; margin: 0; padding: 0; }
  li { display: flex; align-items: center; gap: 12px; padding: 0 8px; border-radius: 8px; }
  li:hover { background: var(--bg-hover); }
  .name { flex: 1; min-width: 0; padding: 8px 0; text-align: left; overflow: hidden; white-space: nowrap; text-overflow: ellipsis; }
  button:disabled { opacity: 0.4; }
  small, .sub { color: var(--text-secondary); }
  .bar { display: flex; flex-wrap: wrap; align-items: center; gap: 12px; margin-bottom: 12px; }
  .btn { padding: 8px 14px; border: 1px solid var(--border-color); border-radius: 10px; }
  input { flex: 1; padding: 10px 12px; border-radius: 10px; border: 1px solid var(--border-color); background: var(--bg-surface); color: inherit; }
  .error { color: var(--error); font-size: 12px; }
</style>
