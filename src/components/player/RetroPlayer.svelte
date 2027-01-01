<script lang="ts">
  import { onMount } from 'svelte'
  import { invoke, isTauri } from '@tauri-apps/api/core'
  import { ListMusic, Shuffle, SkipBack, Play, Pause, SkipForward, Repeat, Repeat1, FolderOpen, ListPlus, X, Volume2 } from '@lucide/svelte'
  import PlayerEngine from './PlayerEngine.svelte'
  import CardEq from './CardEq.svelte'
  import { SlidersVertical } from '@lucide/svelte'
  import { LayoutDashboard } from '@lucide/svelte'
  import { setLook } from '../../app/look.svelte'
  import { player, run, pick, seek, setVolume, time, wheelVolume } from './player.svelte'

  const desktop = isTauri()
  const themes = [['kaca', '#8b5cf6'], ['vinyl', '#e08a4e'], ['minimal', '#f7f5f2']]
  let theme = $state(localStorage.getItem('lybmedia.skin') ?? 'kaca')
  let showList = $state(false)
  let showEq = $state(false)
  let cover = $state('')
  let bars = $state(Array(32).fill(8))
  let status = $derived(player.status)
  let playing = $derived(!desktop || status.state === 'Playing')
  let title = $derived(status.title)

  function choose(name: string) {
    theme = name
    localStorage.setItem('lybmedia.skin', name)
  }

  type Item = { name: string; current: boolean; path: string }
  let items = $state<Item[]>([])
  let artist = $state('')
  let songTitle = $state('')

  $effect(() => {
    const wanted = title
    cover = ''
    artist = ''
    songTitle = ''
    if (!desktop || !wanted) return
    invoke<{ title: string | null; artist: string | null; cover: string | null }>('player_track')
      .then((t) => {
        if (wanted !== title) return
        cover = t.cover ?? ''
        artist = t.artist ?? ''
        songTitle = t.title ?? ''
      })
      .catch((e) => (player.error = String(e)))
  })

  async function loadList() {
    items = await invoke<Item[]>('player_queue')
  }

  async function listAction(command: 'player_jump' | 'player_remove', index: number) {
    await run(command, { index })
    await loadList()
  }

  $effect(() => {
    if (!desktop || !showList) return
    loadList()
    const timer = setInterval(loadList, 500)
    return () => clearInterval(timer)
  })

  onMount(() => {
    let alive = true
    async function tick() {
      if (!alive) return
      let delay = 60
      try {
        if (!desktop) bars = bars.map(() => 5 + Math.random() * 26)
        else if (player.status.state === 'Playing') {
          const levels = await invoke<number[]>('visualizer_levels')
          bars = bars.map((old, i) => Math.max(4 + Math.min(1, levels[Math.floor(i * 1.5)] ?? 0) * 28, old * 0.8))
        } else bars = bars.map((old) => Math.max(4, old * 0.8))
      } catch {
        delay = 2000
      }
      setTimeout(tick, delay)
    }
    tick()
    return () => (alive = false)
  })

  let cardEl: HTMLDivElement

  function drag(e: MouseEvent) {
    if (!desktop || e.button !== 0 || (e.target as HTMLElement).closest('button, input, ul, .drawer, .eq')) return
    invoke('window_drag')
  }

  onMount(() => {
    if (!desktop) return
    const root = document.documentElement
    root.classList.add('card-window')
    const size = (on: boolean) =>
      invoke('window_card', { on, width: cardEl.offsetWidth, height: cardEl.offsetHeight })
        .catch((e) => (player.error = String(e)))
    const observer = new ResizeObserver(() => size(true))
    observer.observe(cardEl)
    return () => {
      observer.disconnect()
      root.classList.remove('card-window')
      invoke('window_card', { on: false, width: 0, height: 0 })
    }
  })
</script>

<PlayerEngine />

<div class={['stage', theme]}>
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div class="card" bind:this={cardEl} onmousedown={drag}>
    <div class="head">
      <div class="dots">
        {#each themes as [name, color]}
          <button class:sel={theme === name} style:background={color} aria-label={name} title={name} onclick={() => choose(name)}></button>
        {/each}
      </div>
      <div class="tools">
        <button class="icon" aria-label="Minimize" title="Minimize" onclick={() => run('window_minimize')}>&#8211;</button>
        <button class="icon" aria-label="Kembali ke Modern" title="Kembali ke Modern" onclick={() => setLook('modern')}><LayoutDashboard size={18} /></button>
        <button class="icon" aria-label="Equalizer" title="Equalizer" onclick={() => (showEq = true)}><SlidersVertical size={18} /></button>
        <button class="icon" class:on={showList} aria-label="Playlist" title="Playlist" onclick={() => (showList = !showList)}><ListMusic size={20} /></button>
        <button class="icon" aria-label="Tutup aplikasi" title="Tutup" onclick={() => run('window_close')}>&#10005;</button>
      </div>
    </div>

    <div class={['cover', { spin: theme === 'vinyl' && playing }]}>
      {#if cover}<img src={cover} alt="" />{/if}
    </div>

    <h2>{songTitle || status.title || 'Belum ada lagu'}</h2>
    <p class="artist">{artist}</p>
    {#if player.error}<p class="artist">{player.error}</p>{/if}
    <div class="wave">{#each bars as h}<i style:height="{h}px"></i>{/each}</div>

    <input type="range" aria-label="Posisi" min="0" max={status.duration || 1}
      value={player.drag ?? status.position} disabled={status.duration <= 0}
      oninput={(e) => (player.drag = Number(e.currentTarget.value))}
      onchange={(e) => seek(Number(e.currentTarget.value))} />
    <div class="times"><span>{time(player.drag ?? status.position)}</span><span>{time(status.duration)}</span></div>

    <div class="controls">
      <button class="icon" class:on={status.shuffle} aria-label="Shuffle" onclick={() => run('player_toggle_shuffle')}><Shuffle size={18} /></button>
      <button class="icon" aria-label="Sebelumnya" onclick={() => run('player_prev')}><SkipBack size={22} /></button>
      <button class="play" aria-label="Putar atau jeda" onclick={() => run('player_toggle')}>
        {#if status.state === 'Playing'}<Pause size={24} />{:else}<Play size={24} />{/if}
      </button>
      <button class="icon" aria-label="Berikutnya" onclick={() => run('player_next')}><SkipForward size={22} /></button>
      <button class="icon" class:on={status.repeat !== 'Off'} aria-label="Repeat" onclick={() => run('player_cycle_repeat')}>
        {#if status.repeat === 'One'}<Repeat1 size={18} />{:else}<Repeat size={18} />{/if}
      </button>
    </div>

    <div class="volume">
      <Volume2 size={16} />
      <input use:wheelVolume type="range" aria-label="Volume" min="0" max="100" value={player.volume}
        oninput={(e) => setVolume(Number(e.currentTarget.value))} />
    </div>

    {#if showEq}<CardEq onclose={() => (showEq = false)} />{/if}
    {#if showList}
      <div class="drawer">
        <div class="head"><b>Playlist</b><button class="icon" aria-label="Tutup" onclick={() => (showList = false)}><X size={18} /></button></div>
        <ul>
          {#each items as item, index}
            <li class:active={item.current}>
              <button class="song" onclick={() => listAction('player_jump', index)}>{index + 1}. {item.name}</button>
              <button aria-label="Keluarkan" onclick={() => listAction('player_remove', index)}><X size={14} /></button>
            </li>
          {:else}
            <li>Belum ada lagu.</li>
          {/each}
        </ul>
        <button class="add" onclick={() => pick('player_open')}><FolderOpen size={18} /> Buka MP3 / video</button>
        <button class="add" onclick={() => pick('player_add')}><ListPlus size={18} /> Tambah ke antrean</button>
      </div>
    {/if}
  </div>
</div>

<style>
  .stage { min-height: 100vh; display: grid; place-items: center; background: #0b0c10; font-family: Inter, 'Segoe UI', sans-serif; }
  .card { position: relative; overflow: hidden; width: 300px; padding: 20px 24px; border-radius: 32px; text-align: center; box-shadow: 0 24px 60px #0008; background: var(--bg); color: var(--fg); }
  .kaca { --a: #8b5cf6; --fg: #fff; --bg: linear-gradient(150deg, #4c2a85, #1b2a4a 55%, #0f4c5c); --sheet: #1b2147f5; --art: linear-gradient(135deg, #f0abfc, #6366f1, #22d3ee); }
  .vinyl { --a: #e08a4e; --fg: #f5e9dc; --bg: linear-gradient(170deg, #2b211c, #15110f); --sheet: #211915f5; }
  .minimal { --a: #111827; --fg: #111827; --bg: #f7f5f2; --sheet: #f7f5f2f8; --art: linear-gradient(160deg, #fcd9bd, #f4a7a0, #a5b4fc); }
  button { background: none; border: 0; color: inherit; cursor: pointer; padding: 0; }
  .head { display: flex; justify-content: space-between; align-items: center; }
  .dots { display: flex; gap: 8px; }
  .dots button { width: 14px; height: 14px; border-radius: 50%; border: 1px solid #8888; }
  .dots button.sel { outline: 2px solid var(--a); outline-offset: 2px; }
  .icon { display: grid; place-items: center; width: 34px; height: 34px; border-radius: 10px; opacity: 0.85; }
  .icon:hover, .icon.on { background: #8883; opacity: 1; }
  .icon.on { color: var(--a); }
  .kaca .icon.on { color: #c4b5fd; }
  .cover { width: 220px; height: 220px; margin: 14px auto; border-radius: 24px; overflow: hidden; background: var(--art); }
  .cover img { width: 100%; height: 100%; object-fit: cover; }
  .vinyl .cover { position: relative; border-radius: 50%; background: repeating-radial-gradient(circle, #0a0a0a 0 3px, #222 4px 5px); }
  .vinyl .cover::before { content: ''; position: absolute; inset: 70px; border-radius: 50%; background: var(--a); }
  .vinyl .cover::after { content: ''; position: absolute; inset: 105px; border-radius: 50%; background: #15110f; }
  .vinyl .cover img { position: absolute; inset: 60px; width: 100px; height: 100px; border-radius: 50%; z-index: 1; }
  .spin { animation: spin 6s linear infinite; }
  @keyframes spin { to { transform: rotate(360deg); } }
  h2 { margin: 0 0 10px; font-size: 18px; overflow: hidden; white-space: nowrap; text-overflow: ellipsis; }
  .wave { display: flex; align-items: center; justify-content: center; gap: 3px; height: 32px; }
  .wave i { width: 4px; border-radius: 4px; background: var(--a); transition: height 0.18s; }
  input { width: 100%; accent-color: var(--a); }
  .times { display: flex; justify-content: space-between; font-size: 11px; opacity: 0.6; }
  .controls { display: flex; justify-content: space-between; align-items: center; margin: 10px 0; }
  .play { display: grid; place-items: center; width: 60px; height: 60px; border-radius: 50%; background: var(--a); color: #fff; }
  .volume { display: flex; align-items: center; gap: 10px; opacity: 0.8; }
  .drawer { position: absolute; inset: 0; z-index: 2; padding: 20px 24px; background: var(--sheet); display: flex; flex-direction: column; gap: 12px; text-align: left; }
  .note { flex: 1; font-size: 13px; opacity: 0.6; }
  .add { display: flex; justify-content: center; align-items: center; gap: 8px; padding: 12px; border-radius: 14px; background: #8883; font-size: 13px; }
  .artist { margin: -6px 0 10px; min-height: 16px; font-size: 13px; opacity: 0.6; }
  ul { flex: 1; min-height: 0; overflow-y: auto; list-style: none; margin: 0; padding: 0; }
  li { display: flex; align-items: center; gap: 8px; padding: 0 8px; border-radius: 10px; font-size: 13px; }
  li:hover, li.active { background: #8883; }
  li.active { font-weight: 700; }
  .song { flex: 1; min-width: 0; padding: 9px 0; text-align: left; overflow: hidden; white-space: nowrap; text-overflow: ellipsis; }
  .tools { display: flex; gap: 2px; }
  :global(html.card-window), :global(html.card-window body), :global(html.card-window #app) { background: transparent !important; overflow: hidden; margin: 0; }
  :global(html.card-window body::before), :global(html.card-window body::after) { display: none; }
  :global(html.card-window) .stage { display: block; min-height: 0; background: transparent; }
  :global(html.card-window) .card { box-shadow: none; user-select: none; }
</style>
