<script lang="ts">
  import { onMount } from 'svelte'
  import { invoke, isTauri } from '@tauri-apps/api/core'
  import { FolderOpen, Shuffle, SkipBack, Play, Pause, SkipForward, Repeat } from '@lucide/svelte'

  type Status = { state: string; title: string | null; position: number; duration: number }
  const desktop = isTauri()
  let status = $state<Status>({ state: 'Idle', title: null, position: 0, duration: 0 })
  let error = $state('')

  const time = (s: number) => `${Math.floor(s / 60)}:${String(Math.floor(s % 60)).padStart(2, '0')}`

  async function refresh() {
    status = await invoke<Status>('player_status')
  }
  async function run(command: string) {
    try {
      error = ''
      await invoke(command)
      await refresh()
    } catch (e) {
      error = String(e)
    }
  }
  onMount(() => {
    if (!desktop) return
    const timer = setInterval(() => refresh().catch((e) => (error = String(e))), 500)
    return () => clearInterval(timer)
  })
</script>
<footer>
  <span class="title">{status.title ?? 'No media loaded'}</span>
  <div>
    <button disabled aria-label="Shuffle"><Shuffle size={18} /></button>
    <button disabled aria-label="Previous"><SkipBack size={18} /></button>
    <button disabled={status.state === 'Idle'} aria-label="Play or pause" onclick={() => run('player_toggle')}>
      {#if status.state === 'Playing'}<Pause size={24} />{:else}<Play size={24} />{/if}
    </button>
    <button disabled aria-label="Next"><SkipForward size={18} /></button>
    <button disabled aria-label="Repeat"><Repeat size={18} /></button>
  </div>
  <span class="note">
    {#if !desktop}
      Pemutaran hanya di aplikasi desktop
    {:else if error || status.state === 'Error'}
      {error || 'Gagal memutar file'}
    {:else if status.duration > 0}
      {time(status.position)} / {time(status.duration)}
    {/if}
    <button disabled={!desktop} aria-label="Buka file" title="Buka file" onclick={() => run('player_open')}><FolderOpen size={18} /></button>
  </span>
</footer>
<style>
  footer { grid-column: 1 / -1; display: grid; grid-template-columns: 1fr auto 1fr; align-items: center; gap: 12px; padding: 0 20px; background: var(--bg-surface); border-top: 1px solid var(--border-color); }
  div { display: flex; gap: 8px; }
  span { color: var(--text-secondary); font-size: 12px; }
  .title { overflow: hidden; white-space: nowrap; text-overflow: ellipsis; min-width: 0; }
  .note { display: flex; align-items: center; justify-content: flex-end; gap: 8px; }
</style>
