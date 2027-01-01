<script lang="ts">
  import { onMount } from 'svelte'
  import { invoke, isTauri } from '@tauri-apps/api/core'
  import { getCurrentWebview } from '@tauri-apps/api/webview'
  import { FolderOpen, ListPlus, Shuffle, SkipBack, Play, Pause, SkipForward, Repeat, Volume2, VolumeX, PictureInPicture2, Maximize2 } from '@lucide/svelte'

  type Status = {
    state: string; title: string | null; position: number; duration: number
    queue_pos: number; queue_len: number; has_prev: boolean; has_next: boolean
    shuffle: boolean; repeat: 'Off' | 'One' | 'All'
    speed: number; muted: boolean
  }
  const desktop = isTauri()
  let status = $state<Status>({
    state: 'Idle', title: null, position: 0, duration: 0,
    queue_pos: 0, queue_len: 0, has_prev: false, has_next: false, shuffle: false, repeat: 'Off', speed: 1, muted: false,
  })
  let error = $state('')
  let drag = $state<number | null>(null)
  let volume = $state(Number(localStorage.getItem('lybmedia.volume') ?? 80))

  const time = (s: number) => `${Math.floor(s / 60)}:${String(Math.floor(s % 60)).padStart(2, '0')}`

  let volumeSent = false
  let { mini = $bindable(false) } = $props()
  let cover = $state('')
  let title = $derived(status.title)
  $effect(() => {
    if (!mini || !title) return
    invoke<{ cover?: string | null }>('player_track').then((t) => (cover = t.cover ?? '')).catch(() => (cover = ''))
  })
  async function toggleMini() {
    await run('window_mini', { on: !mini })
    if (!error) mini = !mini
  }
  async function refresh() {
    status = await invoke<Status>('player_status')
    if (!volumeSent && status.state !== 'Idle') {
      volumeSent = true
      await invoke('player_volume', { volume })
    }
  }
  async function run(command: string, args?: Record<string, unknown>) {
    try {
      error = ''
      await invoke(command, args)
      await refresh()
    } catch (e) {
      error = String(e)
    }
  }
  async function pick(command: 'player_open' | 'player_add') {
    await run(command)
    if (!error) await run('player_volume', { volume })
  }
  async function seek(seconds: number) {
    await run('player_seek', { seconds })
    drag = null
  }
  function setVolume(value: number) {
    volume = value
    localStorage.setItem('lybmedia.volume', String(value))
    run('player_volume', { volume })
  }
  onMount(() => {
    if (!desktop) return
    const timer = setInterval(() => refresh().catch((e) => (error = String(e))), 500)
    return () => clearInterval(timer)
  })

  onMount(() => {
    if (!desktop) return
    const unlisten = getCurrentWebview().onDragDropEvent(async ({ payload }) => {
      if (payload.type !== 'drop') return
      await run('player_drop', { paths: payload.paths })
      if (!error) await run('player_volume', { volume })
    })
    return () => { unlisten.then((stop) => stop()) }
  })

  function key(e: KeyboardEvent) {
    if (!desktop || e.altKey || e.metaKey) return
    const target = e.target as HTMLElement
    if (target.matches('input:not([type=range]), textarea, select')) return
    const slider = target.matches('input[type=range]')
    let action: (() => void) | undefined
    if (e.code === 'Space' && !e.ctrlKey) action = () => { if (!e.repeat) run('player_toggle') }
    else if (!e.ctrlKey && e.code === 'KeyM') action = () => { if (!e.repeat) run('player_mute') }
    else if (e.ctrlKey && e.code === 'KeyO') action = () => pick('player_open')
    else if (e.ctrlKey && e.code === 'ArrowRight') action = () => run('player_next')
    else if (e.ctrlKey && e.code === 'ArrowLeft') action = () => run('player_prev')
    else if (e.ctrlKey && e.code === 'ArrowUp') action = () => setVolume(Math.min(100, volume + 5))
    else if (e.ctrlKey && e.code === 'ArrowDown') action = () => setVolume(Math.max(0, volume - 5))
    else if (!slider && e.code === 'ArrowRight') action = () => seek(status.position + 5)
    else if (!slider && e.code === 'ArrowLeft') action = () => seek(Math.max(0, status.position - 5))
    if (!action) return
    e.preventDefault()
    action()
  }

  function wheelVolume(node: HTMLInputElement) {
    const onwheel = (e: WheelEvent) => {
      if (node.disabled || e.deltaY === 0) return
      e.preventDefault()
      const min = Number(node.min || 0)
      const max = Number(node.max || 100)
      const next = Number(node.value) - Math.sign(e.deltaY) * (max - min) / 20
      node.value = String(Math.min(max, Math.max(min, next)))
      node.dispatchEvent(new Event('input', { bubbles: true }))
      node.dispatchEvent(new Event('change', { bubbles: true }))
    }
    node.addEventListener('wheel', onwheel, { passive: false })
    return { destroy: () => node.removeEventListener('wheel', onwheel) }
  }
</script>
<svelte:window onkeydown={key} />
<footer class={{ mini }}>
  <div class="meta">
    {#if mini && cover}<img src={cover} alt="" />{/if}
    <span class="title">{status.title ?? 'No media loaded'}</span>
    {#if status.queue_len > 1}
      <span class="queue">{status.queue_pos} / {status.queue_len}</span>
    {/if}
  </div>
  <div class="center">
    <div class="buttons">
      <button class:on={status.shuffle} disabled={status.queue_len === 0} aria-label="Shuffle" title="Shuffle" onclick={() => run('player_toggle_shuffle')}><Shuffle size={16} /></button>
      <button disabled={!status.has_prev} aria-label="Previous" title="Previous" onclick={() => run('player_prev')}><SkipBack size={16} /></button>
      <button class="main" disabled={status.state === 'Idle'} aria-label="Play or pause" onclick={() => run('player_toggle')}>
        {#if status.state === 'Playing'}<Pause size={18} />{:else}<Play size={18} />{/if}
      </button>
      <button disabled={!status.has_next} aria-label="Next" title="Next" onclick={() => run('player_next')}><SkipForward size={16} /></button>
      <button class="repeat" class:on={status.repeat !== 'Off'} disabled={status.queue_len === 0} aria-label="Repeat" title={`Repeat: ${status.repeat}`} onclick={() => run('player_cycle_repeat')}>
        <Repeat size={16} />
        {#if status.repeat === 'One'}<span class="one">1</span>{/if}
      </button>
    </div>
    <div class="seek">
      <span>{time(drag ?? status.position)}</span>
      <input type="range" aria-label="Posisi" min="0" max={status.duration || 1} step="1"
        value={drag ?? status.position} disabled={status.duration <= 0}
        oninput={(e) => (drag = Number(e.currentTarget.value))}
        onchange={(e) => seek(Number(e.currentTarget.value))} />
      <span>{time(status.duration)}</span>
    </div>
  </div>
  <div class="right">
    {#if !desktop}
      <span>Hanya di aplikasi desktop</span>
    {:else if error || status.state === 'Error'}
      <span class="error" title={error}>{error || 'Gagal memutar file'}</span>
    {/if}
    <select aria-label="Kecepatan" title="Kecepatan" disabled={status.queue_len === 0} value={status.speed || 1}
      onchange={(e) => run('player_speed', { speed: Number(e.currentTarget.value) })}>
      {#each [0.5, 0.75, 1, 1.25, 1.5, 1.75, 2] as s}<option value={s}>{s}x</option>{/each}
    </select>
    <button disabled={status.queue_len === 0} aria-label="Mute" title="Mute (M)" onclick={() => run('player_mute')}>
      {#if status.muted}<VolumeX size={16} />{:else}<Volume2 size={16} />{/if}
    </button>
    <input use:wheelVolume class="volume" type="range" aria-label="Volume" min="0" max="100" value={volume}
      oninput={(e) => setVolume(Number(e.currentTarget.value))} />
    <button disabled={!desktop} aria-label="Mini player" title={mini ? 'Kembali' : 'Mini player'} onclick={toggleMini}>
      {#if mini}<Maximize2 size={16} />{:else}<PictureInPicture2 size={16} />{/if}
    </button>
    <button disabled={!desktop} aria-label="Tambah ke antrean" title="Tambah ke antrean" onclick={() => pick('player_add')}><ListPlus size={18} /></button>
    <button disabled={!desktop} aria-label="Buka file" title="Buka file" onclick={() => pick('player_open')}><FolderOpen size={18} /></button>
  </div>
</footer>
<style>
  footer { grid-column: 1 / -1; display: grid; grid-template-columns: 1fr minmax(240px, 2fr) 1fr; align-items: center; gap: 12px; padding: 0 16px; background: var(--bg-surface); border-top: 1px solid var(--border-color); }
  span { color: var(--text-secondary); font-size: 12px; }
  .meta { display: flex; align-items: baseline; gap: 8px; min-width: 0; }
  .title, .error { overflow: hidden; white-space: nowrap; text-overflow: ellipsis; min-width: 0; }
  .queue { flex-shrink: 0; opacity: 0.75; }
  .center { display: flex; flex-direction: column; gap: 4px; min-width: 0; }
  .buttons { display: flex; justify-content: center; align-items: center; gap: 8px; }
  .buttons button.on { color: var(--accent-primary); }
  .repeat { position: relative; }
  .one { position: absolute; right: 0; bottom: 0; font-size: 9px; font-weight: 700; color: var(--accent-primary); }
  .main { display: grid; place-items: center; width: 36px; height: 36px; border-radius: 50%; background: var(--accent-primary); color: #fff; }
  .main:disabled { opacity: 0.5; }
  .seek { display: flex; align-items: center; gap: 8px; }
  .seek input { flex: 1; min-width: 0; }
  .right { display: flex; align-items: center; justify-content: flex-end; gap: 8px; min-width: 0; color: var(--text-secondary); }
  .volume { width: 80px; }
  select { background: var(--bg-hover); color: var(--text-primary); border: 1px solid var(--border-color); border-radius: 8px; font-size: 12px; padding: 2px 4px; }
  input { accent-color: var(--accent-primary); }
  footer.mini { grid-template-columns: 1fr; align-content: center; gap: 10px; padding: 12px; }
  footer.mini .meta { align-items: center; justify-content: center; }
  .meta img { width: 64px; height: 64px; border-radius: 8px; object-fit: cover; }
  footer.mini .right { justify-content: center; }
</style>
