<script lang="ts">
  import { onMount } from 'svelte'
  import { invoke, isTauri } from '@tauri-apps/api/core'
  const desktop = isTauri()
  const labels = ['Preamp', '31', '62', '125', '250', '500', '1k', '2k', '4k', '8k', '16k']
  const presets: Record<string, number[]> = {
    Flat: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    'Bass Boost': [-5, 6, 5, 4, 2, 0, 0, 0, 0, 0, 0],
    Vocal: [-3, -2, -2, -1, 1, 3, 3, 2, 1, 0, -1],
    Rock: [-4, 4, 3, 2, 0, -1, -1, 1, 2, 3, 4],
    Treble: [-5, 0, 0, 0, 0, 0, 1, 2, 4, 5, 6],
  }
  let gains = $state<number[]>([...presets.Flat])
  let error = $state('')
  type Audio = { devices: { name: string; description: string }[]; device: string; replaygain: string }
  let audio = $state<Audio | null>(null)
  async function change(command: string, args: Record<string, unknown>) {
    try {
      error = ''
      await invoke(command, args)
      audio = await invoke<Audio>('player_audio')
    } catch (e) {
      error = String(e)
    }
  }
  async function apply(next: number[]) {
    gains = [...next]
    try {
      error = ''
      await invoke('player_eq_set', { gains: next })
    } catch (e) {
      error = String(e)
    }
  }
  onMount(() => {
    if (!desktop) return
    invoke<Audio>('player_audio').then((v) => (audio = v)).catch((e) => (error = String(e)))
    invoke<number[]>('player_eq_get')
      .then((v) => { if (v.length === 11) gains = v })
      .catch((e) => (error = String(e)))
  })
</script>
{#if !desktop}
  <p class="sub">Equalizer hanya tersedia di aplikasi desktop.</p>
{:else}
  {#if error}<p class="error">{error}</p>{/if}
  <div class="bar">
    {#each Object.entries(presets) as [name, values]}
      <button class="btn" onclick={() => apply(values)}>{name}</button>
    {/each}
  </div>
  {#each labels as label, i}
    <label>
      <span>{label}</span>
      <input type="range" min="-12" max="12" step="1" value={gains[i]}
        onchange={(e) => apply(gains.map((g, at) => (at === i ? Number(e.currentTarget.value) : g)))} />
      <span>{gains[i] > 0 ? '+' : ''}{gains[i]} dB</span>
    </label>
  {/each}
  <p class="sub">Preamp negatif membantu mencegah suara pecah saat band dinaikkan.</p>
  {#if audio}
    <label>
      <span>Output</span>
      <select value={audio.device} onchange={(e) => change('player_set_device', { name: e.currentTarget.value })}>
        {#each audio.devices as d}<option value={d.name}>{d.description || d.name}</option>{/each}
      </select>
    </label>
    <label>
      <span>ReplayGain</span>
      <select value={audio.replaygain} onchange={(e) => change('player_set_replaygain', { mode: e.currentTarget.value })}>
        <option value="no">Off</option>
        <option value="track">Track</option>
        <option value="album">Album</option>
      </select>
    </label>
    <p class="sub">ReplayGain hanya berpengaruh pada file yang punya tag ReplayGain.</p>
  {/if}
{/if}
<style>
  .bar { display: flex; flex-wrap: wrap; gap: 8px; margin-bottom: 16px; }
  .btn { padding: 8px 14px; border: 1px solid var(--border-color); border-radius: 10px; }
  label { display: grid; grid-template-columns: 64px 1fr 56px; align-items: center; gap: 12px; max-width: 560px; padding: 3px 0; }
  span, .sub { color: var(--text-secondary); font-size: 12px; }
  input { accent-color: var(--accent-primary); }
  select { padding: 6px; border-radius: 8px; border: 1px solid var(--border-color); background: var(--bg-surface); color: var(--text-primary); }
  .error { color: var(--error); font-size: 12px; }
</style>
