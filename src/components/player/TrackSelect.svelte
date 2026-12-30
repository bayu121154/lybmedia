<script lang="ts">
  import { onMount } from 'svelte'
  import { invoke } from '@tauri-apps/api/core'

  type Track = { id: number; type: string; title: string | null; lang: string | null; selected: boolean; albumart: boolean }

  let tracks = $state<Track[]>([])
  let delay = $state(0)
  let error = $state('')
  let audio = $derived(tracks.filter((t) => t.type === 'audio'))
  let subs = $derived(tracks.filter((t) => t.type === 'sub'))
  let video = $derived(tracks.some((t) => t.type === 'video' && !t.albumart))

  const label = (t: Track) => [`Track ${t.id}`, t.lang, t.title].filter(Boolean).join(' · ')
  const selected = (list: Track[]) => String(list.find((t) => t.selected)?.id ?? '')

  async function refresh() {
    const info = await invoke<{ tracks: Track[]; sub_delay: number }>('player_tracks')
    tracks = info.tracks
    delay = info.sub_delay
  }

  async function run(command: string, args: Record<string, unknown> = {}) {
    try {
      error = ''
      await invoke(command, args)
      await refresh()
    } catch (e) {
      error = String(e)
    }
  }

  const choose = (kind: string, value: string) =>
    run('player_select_track', { kind, id: value === '' ? null : Number(value) })

  onMount(() => {
    const update = () => refresh().catch((e) => (error = String(e)))
    update()
    const timer = setInterval(update, 1000)
    return () => clearInterval(timer)
  })
</script>

{#if video || audio.length > 1 || subs.length > 0}
  <div class="tracks">
    <label>Audio
      <select value={selected(audio)} onchange={(e) => choose('audio', e.currentTarget.value)}>
        <option value="">Mati</option>
        {#each audio as t (t.id)}<option value={String(t.id)}>{label(t)}</option>{/each}
      </select>
    </label>
    <label>Subtitle
      <select value={selected(subs)} onchange={(e) => choose('sub', e.currentTarget.value)}>
        <option value="">Mati</option>
        {#each subs as t (t.id)}<option value={String(t.id)}>{label(t)}</option>{/each}
      </select>
    </label>
    <button onclick={() => run('player_add_subtitle')}>Tambah file subtitle</button>
    {#if subs.length > 0}
      <span>Jeda subtitle: {delay.toFixed(1)} dtk</span>
      <button onclick={() => run('player_sub_delay', { seconds: delay - 0.5 })}>-0,5</button>
      <button onclick={() => run('player_sub_delay', { seconds: delay + 0.5 })}>+0,5</button>
      <button onclick={() => run('player_sub_delay', { seconds: 0 })}>Reset</button>
    {/if}
  </div>
{/if}
{#if error}<p class="error">{error}</p>{/if}

<style>
  .tracks { display: flex; flex-wrap: wrap; align-items: center; gap: 12px; margin-bottom: 20px; font-size: 13px; }
  label { display: flex; align-items: center; gap: 8px; }
  select, button { padding: 6px 10px; border: 1px solid var(--border-color); border-radius: 8px; background: var(--bg-surface); color: var(--text-primary); }
  select { max-width: 220px; }
  .error { color: var(--error); font-size: 12px; }
</style>
