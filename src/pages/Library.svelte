<script lang="ts">
  import { onMount } from 'svelte'
  import { invoke, isTauri } from '@tauri-apps/api/core'
  import { listen } from '@tauri-apps/api/event'
  import { Heart } from '@lucide/svelte'
  import Cover from '../components/common/Cover.svelte'

  type Item = {
    id: number; path: string; title: string; artist: string | null; album: string | null
    duration: number; is_video: boolean; favorite: boolean; play_count: number
    last_played: number | null; added: number
  }
  type Group = { name: string; sub: string; items: Item[] }
  type Playlist = { id: number; name: string; paths: string[] }
  const LIMIT = 500

  let { page }: { page: string } = $props()
  const desktop = isTauri()
  let items = $state<Item[]>([])
  let folders = $state<string[]>([])
  let playlists = $state<Playlist[]>([])
  let query = $state('')
  let sort = $state('title')
  const sorted = (list: Item[]) =>
    sort === 'title' ? list : [...list].sort((a, b) =>
      sort === 'artist' ? (a.artist ?? '').localeCompare(b.artist ?? '')
      : sort === 'duration' ? b.duration - a.duration
      : b.added - a.added)
  const hour = new Date().getHours()
  const greeting = hour < 11 ? 'Selamat pagi' : hour < 15 ? 'Selamat siang' : hour < 19 ? 'Selamat sore' : 'Selamat malam'
  let open = $state<string | null>(null)
  let confirm = $state('')
  let busy = $state(false)
  let error = $state('')

  const time = (s: number) => (s > 0 ? `${Math.floor(s / 60)}:${String(Math.floor(s % 60)).padStart(2, '0')}` : '')

  // True when two words differ by at most one typo.
  function near(a: string, b: string) {
    if (Math.abs(a.length - b.length) > 1) return false
    let i = 0
    while (i < a.length && a[i] === b[i]) i++
    const x = a.slice(i), y = b.slice(i)
    return x.slice(1) === y.slice(1) || x === y.slice(1) || x.slice(1) === y
      || (x[0] === y[1] && x[1] === y[0] && x.slice(2) === y.slice(2))
  }
  async function load() {
    items = await invoke<Item[]>('library_items')
    folders = await invoke<string[]>('library_folders')
    playlists = await invoke<Playlist[]>('playlists')
  }
  async function run(command: string, args?: Record<string, unknown>) {
    try {
      error = ''
      busy = true
      await invoke(command, args)
      await load()
    } catch (e) {
      error = String(e)
    } finally {
      busy = false
    }
  }
  async function play(list: Item[], start: number) {
    await run('player_play_list', { paths: list.map((i) => i.path), start })
    if (!error) await run('player_volume', { volume: Number(localStorage.getItem('lybmedia.volume') ?? 80) })
  }
  function addTo(select: HTMLSelectElement, path: string) {
    const list = playlists.find((p) => p.id === Number(select.value))
    select.value = ''
    if (list) run('playlist_set', { id: list.id, paths: [...list.paths, path] })
  }
  function removeFolder(path: string) {
    if (confirm !== path) {
      confirm = path
      return
    }
    confirm = ''
    run('library_remove_folder', { path })
  }

  let audio = $derived(items.filter((i) => !i.is_video))
  let groups = $derived.by(() => {
    if (page !== 'Albums' && page !== 'Artists') return [] as Group[]
    const map = new Map<string, Group>()
    for (const i of audio) {
      const name = (page === 'Albums' ? i.album : i.artist) || (page === 'Albums' ? 'Tanpa album' : 'Tanpa artis')
      const sub = page === 'Albums' ? i.artist || '' : ''
      const key = `${name}\n${sub}`
      if (!map.has(key)) map.set(key, { name, sub, items: [] })
      map.get(key)!.items.push(i)
    }
    return [...map.values()].sort((a, b) => a.name.localeCompare(b.name))
  })
  let selected = $derived(groups.find((g) => `${g.name}\n${g.sub}` === open))
  let rows = $derived.by(() => {
    if (selected) return selected.items
    if (page === 'All Music') return sorted(audio)
    if (page === 'Videos') return sorted(items.filter((i) => i.is_video))
    if (page === 'Favorites') return items.filter((i) => i.favorite)
    if (page === 'Most Played') return items.filter((i) => i.play_count > 0).sort((a, b) => b.play_count - a.play_count)
    if (page === 'Recently Played') return items.filter((i) => i.last_played).sort((a, b) => b.last_played! - a.last_played!)
    if (page === 'Search') {
      const words = query.toLowerCase().split(' ').filter(Boolean)
      if (words.length === 0) return []
      return items.filter((i) => {
        const text = `${i.title} ${i.artist ?? ''} ${i.album ?? ''}`.toLowerCase()
        const parts = text.split(/[^\p{L}\p{N}]+/u)
        return words.every((w) => text.includes(w) || (w.length >= 4 && parts.some((p) => near(w, p))))
      })
    }
    return []
  })
  let home = $derived([
    { title: 'Terakhir diputar', list: items.filter((i) => i.last_played).sort((a, b) => b.last_played! - a.last_played!).slice(0, 8) },
    { title: 'Baru ditambahkan', list: [...items].sort((a, b) => b.added - a.added).slice(0, 8) },
    { title: 'Favorit', list: items.filter((i) => i.favorite).slice(0, 8) },
    { title: 'Paling sering diputar', list: items.filter((i) => i.play_count > 0).sort((a, b) => b.play_count - a.play_count).slice(0, 8) },
  ])

  onMount(() => {
    if (!desktop) return
    const reload = () => load().catch((e) => (error = String(e)))
    reload()
    const unlisten = listen('library-changed', reload)
    return () => { unlisten.then((stop) => stop()) }
  })
</script>

{#snippet table(list: Item[])}
  <ul>
    {#each list.slice(0, LIMIT) as item, index (item.id)}
      <li>
        <button class="name" onclick={() => play(list, index)}>
          <span>{item.title}</span>
          <small>{item.artist ?? ''}{item.album ? ` · ${item.album}` : ''}</small>
        </button>
        <small>{time(item.duration)}</small>
        <select aria-label="Tambah ke playlist" title="Tambah ke playlist" onchange={(e) => addTo(e.currentTarget, item.path)}>
          <option value="">+</option>
          {#each playlists as p}<option value={p.id}>{p.name}</option>{:else}<option disabled>Buat dulu di Playlists</option>{/each}
        </select>
        <button class:on={item.favorite} aria-label="Favorit" onclick={() => run('library_favorite', { path: item.path })}>
          <Heart size={14} fill={item.favorite ? 'currentColor' : 'none'} />
        </button>
      </li>
    {/each}
  </ul>
  {#if list.length > LIMIT}<p class="sub">Menampilkan {LIMIT} dari {list.length}. Gunakan Search.</p>{/if}
{/snippet}

{#if !desktop}
  <p class="sub">Library hanya tersedia di aplikasi desktop.</p>
{:else}
  {#if error}<p class="error">{error}</p>{/if}
  {#if busy}<p class="sub">Memproses...</p>{/if}

  {#if page === 'Folders' || items.length === 0}
    <div class="bar">
      <button class="btn" disabled={busy} onclick={() => run('library_add_folder')}>Tambah folder</button>
      {#if folders.length > 0}<button class="btn" disabled={busy} onclick={() => run('library_rescan')}>Scan ulang</button>{/if}
      <button class="btn" disabled={busy} onclick={() => run('library_backup')}>Backup</button>
      <button class="btn" disabled={busy} onclick={() => { if (confirm !== 'restore') { confirm = 'restore' } else { confirm = ''; run('library_restore') } }}>
        {confirm === 'restore' ? 'Yakin? Library sekarang akan diganti' : 'Restore'}
      </button>
    </div>
    {#if items.length === 0}<p class="sub">Library masih kosong. Tambahkan folder musik atau video. File hanya dibaca.</p>{/if}
    {#if page === 'Folders'}
      <ul>
        {#each folders as folder}
          <li>
            <span class="name">{folder}</span>
            <button class="btn" disabled={busy} onclick={() => removeFolder(folder)}>{confirm === folder ? 'Yakin? (file tidak dihapus)' : 'Keluarkan'}</button>
          </li>
        {/each}
      </ul>
    {/if}
  {:else if page === 'Home'}
    <h2>{greeting}</h2>
    {#each home as section}
      {#if section.list.length > 0}
        <h3>{section.title}</h3>
        {@render table(section.list)}
      {/if}
    {/each}
  {:else if (page === 'Albums' || page === 'Artists') && !selected}
    <div class="grid">
      {#each groups.slice(0, LIMIT) as group (`${group.name}\n${group.sub}`)}
        <button class="card" onclick={() => (open = `${group.name}\n${group.sub}`)}>
          <Cover path={group.items[0].path} />
          <span>{group.name}</span>
          <small>{group.sub || `${group.items.length} lagu`}</small>
        </button>
      {/each}
    </div>
  {:else}
    {#if page === 'Search'}
      <!-- svelte-ignore a11y_autofocus -->
      <input type="search" placeholder="Cari judul, artis, album" bind:value={query} autofocus />
    {/if}
    {#if selected}
      <div class="bar">
        <button class="btn" onclick={() => (open = null)}>← Kembali</button>
        <strong>{selected.name}</strong>
      </div>
    {/if}
    {#if page === 'All Music' || page === 'Videos'}
      <div class="bar">
        <small>Urutkan</small>
        <select class="sort" aria-label="Urutkan" bind:value={sort}>
          <option value="title">Judul</option>
          <option value="artist">Artis</option>
          <option value="duration">Durasi</option>
          <option value="added">Terbaru</option>
        </select>
      </div>
    {/if}
    {#if rows.length === 0}
      <p class="sub">{page === 'Search' && !query ? 'Ketik untuk mencari.' : 'Belum ada isi.'}</p>
    {:else}
      {@render table(rows)}
    {/if}
  {/if}
{/if}

<style>
  ul { list-style: none; margin: 0 0 16px; padding: 0; }
  li { display: flex; align-items: center; gap: 12px; padding: 0 8px; border-radius: 8px; }
  li:hover { background: var(--bg-hover); }
  .name { flex: 1; min-width: 0; display: flex; flex-direction: column; padding: 8px 0; text-align: left; }
  .name span, .name small, .card span, .card small { overflow: hidden; white-space: nowrap; text-overflow: ellipsis; max-width: 100%; }
  small, .sub { color: var(--text-secondary); }
  .on { color: var(--accent-primary); }
  select { width: 44px; background: var(--bg-surface); color: var(--text-primary); border: 1px solid var(--border-color); border-radius: 8px; padding: 2px; }
  .grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(140px, 1fr)); gap: 16px; }
  .card { display: flex; flex-direction: column; gap: 4px; min-width: 0; text-align: left; }
  .bar { display: flex; align-items: center; gap: 12px; margin-bottom: 12px; }
  .btn { padding: 8px 14px; border: 1px solid var(--border-color); border-radius: 10px; }
  h3 { font-size: 14px; margin: 0 0 8px; }
  select.sort { width: auto; padding: 6px; }
  input { width: 100%; box-sizing: border-box; margin-bottom: 12px; padding: 10px 12px; border-radius: 10px; border: 1px solid var(--border-color); background: var(--bg-surface); color: inherit; }
  .error { color: var(--error); font-size: 12px; }
</style>
