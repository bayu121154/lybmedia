<script>
  import { onMount } from 'svelte'
  import { ListMusic, SlidersVertical, Shuffle, SkipBack, Play, Pause, SkipForward, Repeat, Repeat1, ListPlus, X, Volume2 } from '@lucide/svelte'
  import { readTags } from './tags.js'

  const themes = [['kaca', '#8b5cf6'], ['vinyl', '#e08a4e'], ['minimal', '#f7f5f2']]
  const freqs = [60, 170, 310, 600, 1000, 3000, 6000, 12000, 14000, 16000]
  const presets = {
    Normal: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    Bass: [7, 6, 4, 2, 0, 0, 0, 0, 0, 0],
    Pop: [-1, 1, 3, 4, 3, 1, 0, -1, -1, -1],
    Rock: [5, 3, -2, -4, -1, 2, 4, 5, 5, 5],
    Vokal: [-3, -2, 0, 2, 4, 4, 3, 1, 0, -1],
  }

  const audio = new Audio()
  let ctx, analyser, preamp, filters, picker
  let theme = $state(localStorage.getItem('skin') ?? 'kaca')
  let volume = $state(Number(localStorage.getItem('volume') ?? 80))
  let gains = $state(JSON.parse(localStorage.getItem('eq') ?? 'null') ?? [...presets.Normal])
  let panel = $state('')
  let tracks = $state([])
  let index = $state(-1)
  let tags = $state({ title: '', artist: '', cover: '' })
  let playing = $state(false)
  let position = $state(0)
  let duration = $state(0)
  let shuffle = $state(false)
  let repeat = $state('Off')
  let bars = $state(Array(32).fill(4))
  let error = $state('')

  const time = (s) => `${Math.floor(s / 60)}:${String(Math.floor(s % 60)).padStart(2, '0')}`

  function applyEq() {
    localStorage.setItem('eq', JSON.stringify(gains))
    if (!filters) return
    filters.forEach((f, i) => (f.gain.value = gains[i]))
    // turunkan sedikit agar suara tidak pecah saat dinaikkan
    preamp.gain.value = 10 ** (-Math.max(0, ...gains) / 40)
  }

  function setup() {
    if (ctx) return ctx.resume()
    ctx = new AudioContext()
    preamp = ctx.createGain()
    analyser = ctx.createAnalyser()
    analyser.fftSize = 256
    filters = freqs.map((hz) => {
      const f = ctx.createBiquadFilter()
      f.type = 'peaking'
      f.frequency.value = hz
      f.Q.value = 1.2
      return f
    })
    const chain = [ctx.createMediaElementSource(audio), preamp, ...filters, analyser, ctx.destination]
    chain.reduce((a, b) => (a.connect(b), b))
    applyEq()
  }

  async function start() {
    try {
      error = ''
      await setup()
      await audio.play()
    } catch (e) {
      error = String(e)
    }
  }

  async function load(i) {
    index = i
    const file = tracks[i]
    URL.revokeObjectURL(audio.src)
    audio.src = URL.createObjectURL(file)
    URL.revokeObjectURL(tags.cover)
    tags = { title: '', artist: '', cover: '' }
    start()
    const found = await readTags(file).catch(() => null)
    if (found && tracks[index] === file) tags = found
  }

  function add(e) {
    const files = [...e.currentTarget.files]
    e.currentTarget.value = ''
    if (!files.length) return
    const first = tracks.length
    tracks.push(...files)
    if (index < 0) load(first)
  }

  function remove(i) {
    tracks.splice(i, 1)
    if (i < index) index--
    else if (i === index) {
      if (tracks.length) load(Math.min(i, tracks.length - 1))
      else {
        audio.pause()
        audio.removeAttribute('src')
        audio.load()
        index = -1
        tags = { title: '', artist: '', cover: '' }
        position = duration = 0
      }
    }
  }

  function next(auto = false) {
    if (!tracks.length) return
    if (shuffle && tracks.length > 1) {
      let i
      do i = Math.floor(Math.random() * tracks.length)
      while (i === index)
      load(i)
    } else if (index < tracks.length - 1) load(index + 1)
    else if (!auto || repeat === 'All') load(0)
  }

  function previous() {
    if (!tracks.length) return
    if (audio.currentTime > 3) audio.currentTime = 0
    else load(index > 0 ? index - 1 : tracks.length - 1)
  }

  function toggle() {
    if (index < 0) picker.click()
    else if (audio.paused) start()
    else audio.pause()
  }

  onMount(() => {
    audio.volume = volume / 100
    audio.onplay = () => (playing = true)
    audio.onpause = () => (playing = false)
    audio.ontimeupdate = () => (position = audio.currentTime)
    audio.ondurationchange = () => (duration = Number.isFinite(audio.duration) ? audio.duration : 0)
    audio.onerror = () => (error = 'Gagal memutar file')
    audio.onended = () => (repeat === 'One' ? start() : next(true))
    const data = new Uint8Array(128)
    const timer = setInterval(() => {
      if (playing && analyser) analyser.getByteFrequencyData(data)
      else data.fill(0)
      bars = bars.map((old, i) => Math.max(4 + (data[i * 3] / 255) * 28, old * 0.8))
    }, 60)
    return () => clearInterval(timer)
  })
</script>

<div class={['card', theme]}>
  <div class="head">
    <div class="dots">
      {#each themes as [name, color]}
        <button class:sel={theme === name} style:background={color} aria-label={name}
          onclick={() => { theme = name; localStorage.setItem('skin', name) }}></button>
      {/each}
    </div>
    <div class="tools">
      <button class="icon" aria-label="Equalizer" onclick={() => (panel = 'eq')}><SlidersVertical size={22} /></button>
      <button class="icon" aria-label="Playlist" onclick={() => (panel = 'list')}><ListMusic size={22} /></button>
    </div>
  </div>

  <div class={['cover', { spin: theme === 'vinyl' }]} style:animation-play-state={playing ? 'running' : 'paused'}>
    {#if tags.cover}<img src={tags.cover} alt="" />{/if}
  </div>

  <div>
    <h2>{tags.title || tracks[index]?.name || 'Belum ada lagu'}</h2>
    <p>{error || tags.artist}</p>
  </div>
  <div class="wave">{#each bars as h}<i style:height="{h}px"></i>{/each}</div>

  <div>
    <input type="range" aria-label="Posisi" min="0" max={duration || 1} value={position} disabled={!duration}
      oninput={(e) => (audio.currentTime = Number(e.currentTarget.value))} />
    <div class="times"><span>{time(position)}</span><span>{time(duration)}</span></div>
  </div>

  <div class="controls">
    <button class="icon" class:on={shuffle} aria-label="Shuffle" onclick={() => (shuffle = !shuffle)}><Shuffle size={20} /></button>
    <button class="icon" aria-label="Sebelumnya" onclick={previous}><SkipBack size={26} /></button>
    <button class="play" aria-label="Putar atau jeda" onclick={toggle}>
      {#if playing}<Pause size={28} />{:else}<Play size={28} />{/if}
    </button>
    <button class="icon" aria-label="Berikutnya" onclick={() => next()}><SkipForward size={26} /></button>
    <button class="icon" class:on={repeat !== 'Off'} aria-label="Repeat"
      onclick={() => (repeat = repeat === 'Off' ? 'All' : repeat === 'All' ? 'One' : 'Off')}>
      {#if repeat === 'One'}<Repeat1 size={20} />{:else}<Repeat size={20} />{/if}
    </button>
  </div>

  <div class="volume">
    <Volume2 size={18} />
    <input type="range" aria-label="Volume" min="0" max="100" value={volume}
      oninput={(e) => { volume = Number(e.currentTarget.value); audio.volume = volume / 100; localStorage.setItem('volume', String(volume)) }} />
  </div>

  <input bind:this={picker} type="file" accept="audio/mpeg,.mp3" multiple hidden onchange={add} />

  {#if panel}
    <div class="drawer">
      <div class="head">
        <b>{panel === 'eq' ? 'Equalizer' : 'Playlist'}</b>
        <button class="icon" aria-label="Tutup" onclick={() => (panel = '')}><X size={22} /></button>
      </div>
      {#if panel === 'eq'}
        <div class="presets">
          {#each Object.entries(presets) as [name, values]}
            <button onclick={() => { gains = [...values]; applyEq() }}>{name}</button>
          {/each}
        </div>
        {#each freqs as hz, i}
          <label class="band">
            <span>{hz < 1000 ? hz : `${hz / 1000}K`}</span>
            <input type="range" min="-12" max="12" step="1" value={gains[i]}
              oninput={(e) => { gains[i] = Number(e.currentTarget.value); applyEq() }} />
            <span>{gains[i] > 0 ? '+' : ''}{gains[i]}</span>
          </label>
        {/each}
      {:else}
        <ul>
          {#each tracks as file, i}
            <li class:active={i === index}>
              <button class="song" onclick={() => load(i)}>{i + 1}. {file.name}</button>
              <button class="icon" aria-label="Keluarkan" onclick={() => remove(i)}><X size={16} /></button>
            </li>
          {:else}
            <li>Belum ada lagu.</li>
          {/each}
        </ul>
        <button class="add" onclick={() => picker.click()}><ListPlus size={20} /> Pilih lagu MP3</button>
      {/if}
    </div>
  {/if}
</div>

<style>
  .card { position: relative; box-sizing: border-box; max-width: 480px; height: 100dvh; margin: 0 auto; padding: 24px; display: flex; flex-direction: column; justify-content: space-between; gap: 10px; text-align: center; font-family: system-ui, sans-serif; background: var(--bg); color: var(--fg); overflow: hidden; }
  .kaca { --a: #8b5cf6; --fg: #fff; --bg: linear-gradient(150deg, #4c2a85, #1b2a4a 55%, #0f4c5c); --sheet: #1b2147; --art: linear-gradient(135deg, #f0abfc, #6366f1, #22d3ee); }
  .vinyl { --a: #e08a4e; --fg: #f5e9dc; --bg: linear-gradient(170deg, #2b211c, #15110f); --sheet: #211915; }
  .minimal { --a: #111827; --fg: #111827; --bg: #f7f5f2; --sheet: #f7f5f2; --art: linear-gradient(160deg, #fcd9bd, #f4a7a0, #a5b4fc); }
  button { background: none; border: 0; color: inherit; padding: 0; font: inherit; }
  .head { display: flex; justify-content: space-between; align-items: center; }
  .dots, .tools { display: flex; gap: 12px; }
  .dots button { width: 20px; height: 20px; border-radius: 50%; border: 1px solid #8888; }
  .dots button.sel { outline: 2px solid var(--a); outline-offset: 2px; }
  .icon { display: grid; place-items: center; width: 44px; height: 44px; border-radius: 12px; flex-shrink: 0; }
  .icon.on { background: #8883; color: var(--a); }
  .kaca .icon.on { color: #c4b5fd; }
  .cover { position: relative; width: min(76vw, 38dvh); aspect-ratio: 1; margin: 0 auto; flex-shrink: 0; border-radius: 28px; overflow: hidden; background: var(--art); }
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
  .wave i { width: 4px; border-radius: 4px; background: var(--a); }
  input { width: 100%; accent-color: var(--a); }
  .times { display: flex; justify-content: space-between; font-size: 12px; opacity: 0.6; }
  .controls { display: flex; justify-content: space-between; align-items: center; }
  .play { display: grid; place-items: center; width: 68px; height: 68px; border-radius: 50%; background: var(--a); color: #fff; }
  .volume { display: flex; align-items: center; gap: 10px; }
  .drawer { position: absolute; inset: 0; z-index: 3; padding: 24px; background: var(--sheet); display: flex; flex-direction: column; gap: 12px; text-align: left; overflow-y: auto; }
  .presets { display: flex; flex-wrap: wrap; gap: 8px; }
  .presets button, .add { border-radius: 14px; background: #8883; padding: 10px 14px; }
  .band { display: grid; grid-template-columns: 40px 1fr 32px; align-items: center; gap: 10px; font-size: 13px; min-height: 34px; }
  ul { flex: 1; min-height: 0; overflow-y: auto; list-style: none; margin: 0; padding: 0; }
  li { display: flex; align-items: center; border-radius: 10px; padding-left: 10px; font-size: 14px; }
  li.active { background: #8883; font-weight: 700; }
  .song { flex: 1; min-width: 0; padding: 12px 0; text-align: left; overflow: hidden; white-space: nowrap; text-overflow: ellipsis; }
  .add { display: flex; justify-content: center; align-items: center; gap: 8px; }
</style>
