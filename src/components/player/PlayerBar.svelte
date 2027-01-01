<script lang="ts">
  import { invoke, isTauri } from '@tauri-apps/api/core'
  import { FolderOpen, ListPlus, Shuffle, SkipBack, Play, Pause, SkipForward, Repeat, Volume2, VolumeX, PictureInPicture2, Maximize2 } from '@lucide/svelte'
  import { player, run, pick, seek, setVolume, time, wheelVolume } from './player.svelte'

  const desktop = isTauri()
  let status = $derived(player.status)
  let error = $derived(player.error)
  let volume = $derived(player.volume)
  let { mini = $bindable(false) } = $props()
  let cover = $state('')
  let title = $derived(player.status.title)

  $effect(() => {
    if (!mini || !title) return
    invoke<{ cover?: string | null }>('player_track').then((t) => (cover = t.cover ?? '')).catch(() => (cover = ''))
  })

  async function toggleMini() {
    await run('window_mini', { on: !mini })
    if (!player.error) mini = !mini
  }
</script>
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
      <span>{time(player.drag ?? status.position)}</span>
      <input type="range" aria-label="Posisi" min="0" max={status.duration || 1} step="1"
        value={player.drag ?? status.position} disabled={status.duration <= 0}
        oninput={(e) => (player.drag = Number(e.currentTarget.value))}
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
