<script>
  import { onMount } from 'svelte'
  import { ListMusic, SlidersVertical, Shuffle, SkipBack, Play, Pause, SkipForward, Repeat, Repeat1, ListPlus, X, ArrowLeft, Trash2, Info, Coffee, ChevronRight } from '@lucide/svelte'
  import logo from './logo.png'
  import { Send, AtSign } from '@lucide/svelte'
  import dev from '../../src/assets/Icon-dev-creator.jpeg'
  import { Heart, ChevronDown, Code, Globe, AudioLines } from '@lucide/svelte'

  const themes = [['kaca', '#8b5cf6'], ['vinyl', '#e08a4e'], ['minimal', '#f7f5f2']]
  const freqs = [60, 170, 310, 600, 1000, 3000, 6000, 12000, 14000, 16000]
  const presets = {
    Normal: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    Bass: [7, 6, 4, 2, 0, 0, 0, 0, 0, 0],
    Pop: [-1, 1, 3, 4, 3, 1, 0, -1, -1, -1],
    Rock: [5, 3, -2, -4, -1, 2, 4, 5, 5, 5],
    Vokal: [-3, -2, 0, 2, 4, 4, 3, 1, 0, -1],
  }

  // window.Native = pemutar Android. Di browser tidak ada, jadi hanya tampilan.
  const call = (name, ...args) => window.Native?.[name](...args)

  let s = $state({ tracks: [], index: -1, title: '', artist: '', playing: false, position: 0, duration: 0, shuffle: false, repeat: 0, cover: '', error: '' })
  let theme = $state(localStorage.getItem('skin') ?? 'kaca')
  let gains = $state(JSON.parse(localStorage.getItem('eq') ?? 'null') ?? [...presets.Normal])
  let saved = $state(JSON.parse(localStorage.getItem('eqSaved') ?? '{}'))
  let presetName = $state('')
  let picked = $state(localStorage.getItem('eqName') ?? Object.keys(presets).find((n) => String(presets[n]) === localStorage.getItem('eq')?.slice(1, -1)) ?? '')
  const VERSION = '0.3.0'
  const REPO = 'https://github.com/bayu121154/lybmedia'
  const SAWERIA = 'https://saweria.co/LybTech121154'
  const TELEGRAM = "https://t.me/+N9FBVX4t1pwwZGE1"
  const THREADS = "https://www.threads.com/@lybtech_121154?hl=id"
  const WEBSITE = ""
  const libs = [
    ['Tauri', 'MIT / Apache-2.0', 'https://tauri.app'],
    ['Svelte', 'MIT', 'https://svelte.dev'],
    ['Lucide Icons', 'ISC', 'https://lucide.dev'],
    ['AndroidX Media3', 'Apache-2.0', 'https://github.com/androidx/media'],
    ['Guava', 'Apache-2.0', 'https://github.com/google/guava'],
  ]
  let hold = 0
  function tap(name, change) {
    Object.assign(s, change)
    hold = Date.now() + 600
    call(name)
  }
  function pick(name, values) {
    picked = name
    localStorage.setItem('eqName', name)
    gains = [...values]
    applyEq()
  }
  function setTheme(name) {
    theme = name
    localStorage.setItem('skin', name)
    call('theme', name)
  }
  let panel = $state('')
  let art = $state('')
  let bars = $state(Array(32).fill(4))

  const time = (t) => `${Math.floor(t / 60)}:${String(Math.floor(t % 60)).padStart(2, '0')}`

  function applyEq() {
    localStorage.setItem('eq', JSON.stringify(gains))
    call('eq', JSON.stringify(gains))
  }

  function open(name) {
    history.pushState({ panel: name }, '')
    panel = name
  }

  function savePreset() {
    const name = presetName.trim()
    if (!name) return
    saved[name] = [...gains]
    localStorage.setItem('eqSaved', JSON.stringify(saved))
    presetName = ''
    picked = name
    localStorage.setItem('eqName', name)
  }

  function deletePreset(name) {
    delete saved[name]
    localStorage.setItem('eqSaved', JSON.stringify(saved))
  }

  function toggle() {
    if (s.index < 0) call('pick')
    else tap('toggle', { playing: !s.playing })
  }

  onMount(() => {
    if (window.__TAURI_INTERNALS__ && !window.Native && !sessionStorage.getItem('reloaded')) {
      sessionStorage.setItem('reloaded', '1')
      location.reload()
    }
    applyEq()
    call('theme', theme)
    let coverKey = ''
    const poll = setInterval(() => {
      const next = JSON.parse(call('state') ?? '{}')
      if (!next.tracks) return
      s = Date.now() < hold ? { ...next, shuffle: s.shuffle, repeat: s.repeat, playing: s.playing } : next
      if (next.cover !== coverKey) {
        coverKey = next.cover
        art = call('cover')
      }
    }, 250)
    // Gelombang ini animasi, belum mengikuti suara
    const wave = setInterval(() => {
      bars = bars.map(() => (s.playing ? 5 + Math.random() * 26 : 4))
    }, 180)
    return () => { clearInterval(poll); clearInterval(wave) }
  })
</script>

<svelte:window onpopstate={() => (panel = history.state?.panel ?? '')} />

<div class={['card', theme]}>
  <div class="head">
    <div class="dots">
      {#each themes as [name, color]}
        <button class:sel={theme === name} style:background={color} aria-label={name}
          onclick={() => setTheme(name)}></button>
      {/each}
    </div>
    <div class="tools">
      <button class="icon" aria-label="Tentang" onclick={() => open('about')}><Info size={22} /></button>
      <button class="icon" aria-label="Equalizer" onclick={() => open('eq')}><SlidersVertical size={22} /></button>
      <button class="icon" aria-label="Playlist" onclick={() => open('list')}><ListMusic size={22} /></button>
    </div>
  </div>

  <div class={['cover', { spin: theme === 'vinyl' }]} style:animation-play-state={s.playing ? 'running' : 'paused'}>
    {#if art}<img src={art} alt="" />{/if}
  </div>

  <div>
    <h2>{s.title || 'Belum ada lagu'}</h2>
    <p>{s.error || s.artist}</p>
  </div>
  <div class="wave">{#each bars as h}<i style:height="{h}px"></i>{/each}</div>

  <div>
    <input type="range" aria-label="Posisi" min="0" max={s.duration || 1} value={s.position} disabled={!s.duration}
      onchange={(e) => call('seek', Number(e.currentTarget.value))} />
    <div class="times"><span>{time(s.position)}</span><span>{time(s.duration)}</span></div>
  </div>

  <div class="controls">
    <button class="icon" class:on={s.shuffle} aria-label="Shuffle" onclick={() => tap('shuffle', { shuffle: !s.shuffle })}><Shuffle size={20} /></button>
    <button class="icon" aria-label="Sebelumnya" onclick={() => call('previous')}><SkipBack size={26} /></button>
    <button class="play" aria-label="Putar atau jeda" onclick={toggle}>
      {#if s.playing}<Pause size={28} />{:else}<Play size={28} />{/if}
    </button>
    <button class="icon" aria-label="Berikutnya" onclick={() => call('next')}><SkipForward size={26} /></button>
    <button class="icon" class:on={s.repeat !== 0} aria-label="Repeat" onclick={() => tap('repeat', { repeat: [2, 0, 1][s.repeat] })}>
      {#if s.repeat === 1}<Repeat1 size={20} />{:else}<Repeat size={20} />{/if}
    </button>
  </div>

  {#if panel}
    <div class="drawer">
      <div class="bar">
        <button class="icon" aria-label="Kembali" onclick={() => history.back()}><ArrowLeft size={24} /></button>
        <b>{{ eq: 'Equalizer', list: 'Playlist', about: 'Tentang LYBMEDIA' }[panel]}</b>
        {#if panel === 'list'}
          <button class="icon plus" aria-label="Pilih lagu" onclick={() => call('pick')}><ListPlus size={24} /></button>
        {/if}
      </div>
      {#if panel === 'about'}
        <div class="about">
          <div class="hero">
            <img class="logo" src={logo} alt="" />
            <h2>LYBMEDIA</h2>
            <p>Your Music, Your Experience.</p>
            <div class="badges"><span>v{VERSION}</span><span class="green">Open Source</span></div>
          </div>
          <div class="box support">
            <b><Coffee size={18} /> Dukung pengembangan LYBMEDIA</b>
            <small>Bantu saya terus mengembangkan aplikasi pemutar musik ini.</small>
            <button class="donate" onclick={() => call('link', SAWERIA)}><Heart size={16} /> Dukung di Saweria</button>
          </div>
          <h3>Tentang Aplikasi</h3>
          <div class="box">
            <b>LYBMEDIA Music Player</b>
            <small>Pemutar musik lokal dengan pengalaman mendengarkan musik yang modern, intuitif, dan personal.</small>
          </div>
          <h3>Informasi Aplikasi</h3>
          <div class="box">
            <div class="line"><span>Versi aplikasi</span><b>{VERSION}</b></div>
            <div class="line"><span>Developer</span><b>Bayu Adji Setiawan</b></div>
            <button class="line" onclick={() => call('link', 'https://www.gnu.org/licenses/gpl-3.0.html')}><span>Lisensi (tanpa garansi)</span><b>GPL-3.0-or-later</b></button>
          </div>
          <h3>Developer</h3>
          <div class="box">
            <div class="person">
              <img src={dev} alt="Foto Bayu Adji Setiawan" />
              <div><b>Bayu Adji Setiawan</b><small>Creator &amp; Developer</small></div>
            </div>
            <small>Built with passion, designed for music lovers.</small>
            <div class="social">
              <button aria-label="GitHub" onclick={() => call('link', REPO)}>
                <svg viewBox="0 0 24 24"><path d="M15 22v-4a4.8 4.8 0 0 0-1-3.5c3 0 6-2 6-5.5.08-1.25-.27-2.48-1-3.5.28-1.15.28-2.35 0-3.5 0 0-1 0-3 1.5-2.64-.5-5.36-.5-8 0C6 2 5 2 5 2c-.3 1.15-.3 2.35 0 3.5A5.4 5.4 0 0 0 4 9c0 3.5 3 5.5 6 5.5-.39.49-.68 1.05-.85 1.65S8.93 17.38 9 18v4" /><path d="M9 18c-4.51 2-5-2-7-2" /></svg>
              </button>
              {#if TELEGRAM}
                <button aria-label="Telegram" onclick={() => call('link', TELEGRAM)}><Send size={20} /></button>
              {/if}
              {#if THREADS}
                <button aria-label="Threads" onclick={() => call('link', THREADS)}><AtSign size={20} /></button>
              {/if}
              {#if WEBSITE}
                <button aria-label="Website" onclick={() => call('link', WEBSITE)}><Globe size={20} /></button>
              {/if}
            </div>
          </div>
          <h3>Open Source &amp; Credits</h3>
          <details class="box">
            <summary><Code size={18} /><b>Technologies &amp; Libraries</b><ChevronDown size={18} /></summary>
            {#each libs as [name, license, url]}
              <button class="line" onclick={() => call('link', url)}><span>{name}</span><small>{license}</small></button>
            {/each}
          </details>
          <div class="foot">
            <AudioLines size={22} />
            <b>LYBMEDIA</b>
            <small>Made with passion by Bayu.</small>
            <small>© {new Date().getFullYear()} Bayu Adji Setiawan · GPL-3.0-or-later</small>
          </div>
        </div>
      {:else if panel === 'eq'}
        <div class="presets">
          {#each Object.entries(presets) as [name, values]}
            <button class="chip" class:sel={picked === name} onclick={() => pick(name, values)}>{name}</button>
          {/each}
          {#each Object.entries(saved) as [name, values]}
            <span class="chip mine" class:sel={picked === name}>
              <button onclick={() => pick(name, values)}>{name}</button>
              <button aria-label="Hapus preset" onclick={() => deletePreset(name)}><Trash2 size={14} /></button>
            </span>
          {/each}
        </div>
        <div class="save">
          <input type="text" maxlength="20" placeholder="Nama preset" bind:value={presetName} />
          <button class="chip" onclick={savePreset}>Simpan</button>
        </div>
        {#each freqs as hz, i}
          <label class="band">
            <span>{hz < 1000 ? hz : `${hz / 1000}K`}</span>
            <input type="range" min="-12" max="12" step="1" value={gains[i]}
              oninput={(e) => { gains[i] = Number(e.currentTarget.value); picked = ''; localStorage.setItem('eqName', ''); applyEq() }} />
            <span>{gains[i] > 0 ? '+' : ''}{gains[i]}</span>
          </label>
        {/each}
      {:else}
        <ul>
          {#each s.tracks as name, i}
            <li class:active={i === s.index}>
              <button class="song" onclick={() => call('jump', i)}>{i + 1}. {name}</button>
              <button class="icon" aria-label="Keluarkan" onclick={() => call('remove', i)}><X size={16} /></button>
            </li>
          {:else}
            <li>Belum ada lagu. Tekan ikon + di kanan atas.</li>
          {/each}
        </ul>
      {/if}
    </div>
  {/if}
</div>

<style>
  .card { position: relative; box-sizing: border-box; max-width: 480px; height: 100dvh; margin: 0 auto; padding: 20px 24px; display: flex; flex-direction: column; justify-content: space-between; gap: 10px; text-align: center; font-family: system-ui, sans-serif; background: var(--bg); color: var(--fg); overflow: hidden; }
  .kaca { --a: #8b5cf6; --fg: #fff; --bg: linear-gradient(150deg, #4c2a85, #1b2a4a 55%, #0f4c5c); --sheet: #1b2147; --art: linear-gradient(135deg, #f0abfc, #6366f1, #22d3ee); }
  .vinyl { --a: #e08a4e; --fg: #f5e9dc; --bg: linear-gradient(170deg, #2b211c, #15110f); --sheet: #211915; }
  .minimal { --a: #111827; --fg: #111827; --bg: #f7f5f2; --sheet: #f7f5f2; --art: linear-gradient(160deg, #fcd9bd, #f4a7a0, #a5b4fc); }
  button { background: none; border: 0; color: inherit; padding: 0; font: inherit; }
  .head { display: flex; justify-content: space-between; align-items: center; }
  .dots, .tools { display: flex; gap: 12px; }
  .dots button { width: 20px; height: 20px; border-radius: 50%; border: 1px solid #8888; }
  .dots button.sel { outline: 2px solid var(--a); outline-offset: 2px; }
  .icon { display: grid; place-items: center; width: 44px; height: 44px; border-radius: 12px; flex-shrink: 0; }
  .icon.on { position: relative; color: var(--a); }
  .icon.on::after { content: ''; position: absolute; bottom: 4px; left: calc(50% - 2.5px); width: 5px; height: 5px; border-radius: 50%; background: currentColor; }
  button { -webkit-tap-highlight-color: transparent; }
  button:active { transform: scale(0.92); }
  .kaca .icon.on { color: #c4b5fd; }
  .cover { position: relative; width: min(76vw, 40dvh); aspect-ratio: 1; margin: 0 auto; flex-shrink: 0; border-radius: 28px; overflow: hidden; background: var(--art); }
  .cover img { width: 100%; height: 100%; object-fit: cover; }
  .vinyl .cover { border-radius: 50%; background: repeating-radial-gradient(circle, #0a0a0a 0 3px, #222 4px 5px); }
  .vinyl .cover::before, .vinyl .cover::after { content: ''; position: absolute; border-radius: 50%; }
  .vinyl .cover::before { inset: 30%; background: var(--a); }
  .vinyl .cover::after { inset: 47%; background: #15110f; z-index: 2; }
  .vinyl .cover img { position: absolute; top: 25%; left: 25%; width: 50%; height: 50%; border-radius: 50%; z-index: 1; }
  .spin { animation: spin 6s linear infinite; }
  @keyframes spin { to { transform: rotate(360deg); } }
  h2 { margin: 0; font-size: 20px; overflow: hidden; white-space: nowrap; text-overflow: ellipsis; }
  p { margin: 4px 0 0; min-height: 18px; font-size: 14px; opacity: 0.6; }
  .wave { display: flex; align-items: center; justify-content: center; gap: 3px; height: 32px; }
  .wave i { width: 4px; border-radius: 4px; background: var(--a); transition: height 0.18s; }
  input { width: 100%; accent-color: var(--a); }
  .times { display: flex; justify-content: space-between; font-size: 12px; opacity: 0.6; }
  .controls { display: flex; justify-content: space-between; align-items: center; padding-bottom: 8px; }
  .play { display: grid; place-items: center; width: 68px; height: 68px; border-radius: 50%; background: var(--a); color: #fff; }
  .drawer { position: absolute; inset: 0; z-index: 3; padding: 20px 24px; background: var(--sheet); display: flex; flex-direction: column; gap: 12px; text-align: left; overflow-y: auto; }
  .bar { display: flex; align-items: center; gap: 8px; }
  .bar b { flex: 1; font-size: 18px; }
  .plus { background: var(--a); color: #fff; }
  .presets { display: flex; flex-wrap: wrap; gap: 8px; }
  .chip { border-radius: 14px; background: #8883; padding: 10px 14px; }
  .mine { display: flex; align-items: center; gap: 10px; }
  .save { display: flex; gap: 8px; }
  .save input { flex: 1; min-width: 0; padding: 10px 14px; border-radius: 14px; border: 1px solid #8886; background: none; color: inherit; font: inherit; }
  .band { display: grid; grid-template-columns: 40px 1fr 32px; align-items: center; gap: 10px; font-size: 13px; min-height: 34px; }
  ul { flex: 1; min-height: 0; overflow-y: auto; list-style: none; margin: 0; padding: 0; }
  li { display: flex; align-items: center; border-radius: 10px; padding-left: 10px; font-size: 14px; }
  li.active { background: #8883; font-weight: 700; }
  .song { flex: 1; min-width: 0; padding: 12px 0; text-align: left; overflow: hidden; white-space: nowrap; text-overflow: ellipsis; }
  .chip.sel { background: var(--a); color: #fff; }
  .about { display: flex; flex-direction: column; flex-shrink: 0; gap: 10px; font-size: 13px; }
  .about small { display: block; font-size: 12px; opacity: 0.7; }
  .about h3 { margin: 6px 0 0; font-size: 14px; }
  .hero, .foot { display: flex; flex-direction: column; align-items: center; gap: 6px; text-align: center; }
  .hero p { margin: 0; min-height: 0; }
  .logo { width: 88px; height: 88px; }
  .badges { display: flex; gap: 8px; }
  .badges span { padding: 3px 10px; border-radius: 20px; background: #8b5cf633; font-size: 11px; }
  .badges .green { background: #22c55e33; }
  .box { display: flex; flex-direction: column; gap: 8px; padding: 14px; border-radius: 14px; background: #8882; }
  details.box { display: block; }
  .support { background: #8b5cf626; }
  .support b, .donate { display: flex; align-items: center; gap: 8px; }
  .donate { justify-content: center; padding: 12px; border-radius: 12px; background: #8b5cf6; color: #fff; font-weight: 700; }
  .line { display: flex; justify-content: space-between; align-items: center; gap: 10px; width: 100%; padding: 8px 0; text-align: left; }
  .line + .line { border-top: 1px solid #8884; }
  .person { display: flex; align-items: center; gap: 12px; }
  .person img { width: 56px; height: 56px; border-radius: 50%; object-fit: cover; }
  .social { display: flex; gap: 18px; }
  .social svg { width: 20px; height: 20px; fill: none; stroke: currentColor; stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; }
  summary { display: flex; align-items: center; gap: 8px; list-style: none; }
  summary b { flex: 1; }
  .foot { padding: 12px 0; }
</style>
