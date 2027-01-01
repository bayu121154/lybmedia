<script lang="ts">
  import { onMount } from 'svelte'
  import { invoke, isTauri } from '@tauri-apps/api/core'
  import { ArrowLeft, Trash2 } from '@lucide/svelte'

  let { onclose }: { onclose: () => void } = $props()
  const desktop = isTauri()
  const freqs = [31,62,125,250,500,1000,2000,4000,8000,16000]
  const presets: Record<string, number[]> = {
    Normal: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    Bass: [7, 6, 4, 2, 0, 0, 0, 0, 0, 0],
    Pop: [-1, 1, 3, 4, 3, 1, 0, -1, -1, -1],
    Rock: [5, 4, 2, -1, -3, -1, 2, 4, 5, 5],
    Vokal: [-3, -2, 0, 2, 4, 4, 3, 1, 0, -1],
  }
  let gains = $state<number[]>(Array(11).fill(0))
  let saved = $state<Record<string, number[]>>(JSON.parse(localStorage.getItem('lybmedia.eqSaved') ?? '{}'))
  let name = $state('')
  let error = $state('')
  const same = (a: number[], b: number[]) => String(a) === String(b)

  onMount(() => {
    if (!desktop) return
    invoke<number[]>('player_eq_get')
      .then((g) => { if (g.length === 11) gains = g })
      .catch((e) => (error = String(e)))
  })
  function send() {
    if (!desktop) return
    error = ''
    const flat = gains.every((g) => g === 0)
    invoke('player_eq_set', { gains: flat ? [] : [...gains] }).catch((e) => (error = String(e)))
  }
  function use(values: number[]) {
    gains = [...values]
    send()
  }
  function store() {
    localStorage.setItem('lybmedia.eqSaved', JSON.stringify(saved))
  }
  function save() {
    const key = name.trim()
    if (!key) return
    saved[key] = [...gains]
    name = ''
    store()
  }
  function remove(key: string) {
    delete saved[key]
    store()
  }
</script>

<div class="eq">
  <div class="bar">
    <button aria-label="Kembali" onclick={onclose}><ArrowLeft size={18} /></button>
    <b>Equalizer</b>
  </div>
  <div class="chips">
    {#each Object.entries(presets) as [key, values]}
      <button class="chip" class:sel={same(gains.slice(1), values)} onclick={() => use([0, ...values])}>{key}</button>
    {/each}
    {#each Object.entries(saved) as [key, values]}
      <span class="chip" class:sel={same(gains, values)}>
        <button onclick={() => use(values)}>{key}</button>
        <button aria-label="Hapus preset" onclick={() => remove(key)}><Trash2 size={12} /></button>
      </span>
    {/each}
  </div>
  <div class="save">
    <input type="text" maxlength="20" placeholder="Nama preset" bind:value={name} />
    <button class="chip" onclick={save}>Simpan</button>
  </div>
  {#if error}<small>{error}</small>{/if}
  {#each gains as gain, i}
    <label>
      <span>{i === 0 ? 'Pre' : freqs[i - 1] < 1000 ? freqs[i - 1] : freqs[i - 1] / 1000 + 'K'}</span>
      <input type="range" min="-12" max="12" step="1" value={gain}
        oninput={(e) => { gains[i] = Number(e.currentTarget.value); send() }} />
      <span>{gain > 0 ? '+' : ''}{gain}</span>
    </label>
  {/each}
</div>

<style>
  .eq { position: absolute; inset: 0; z-index: 3; padding: 20px 24px; overflow-y: auto; background: var(--sheet); display: flex; flex-direction: column; gap: 8px; text-align: left; }
  button { display: flex; align-items: center; background: none; border: 0; padding: 0; color: inherit; font: inherit; cursor: pointer; }
  .bar { display: flex; align-items: center; gap: 10px; }
  .chips { display: flex; flex-wrap: wrap; gap: 6px; }
  .chip { display: flex; align-items: center; gap: 8px; padding: 6px 10px; border-radius: 10px; background: #8883; font-size: 12px; }
  .chip.sel { background: var(--a); color: #fff; }
  .save { display: flex; gap: 6px; }
  .save input { flex: 1; min-width: 0; padding: 6px 10px; border-radius: 10px; border: 1px solid #8886; background: none; color: inherit; font-size: 12px; }
  label { display: grid; grid-template-columns: 30px 1fr 24px; align-items: center; gap: 8px; font-size: 11px; }
  label input { width: 100%; accent-color: var(--a); }
</style>
