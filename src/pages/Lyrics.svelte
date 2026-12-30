<script lang="ts">
  import { onMount, untrack } from 'svelte'
  import { invoke, isTauri } from '@tauri-apps/api/core'
  const desktop = isTauri()
  let path = $state('')
  let file = $state('')
  let text = $state('')
  let saved = $state('')
  let exists = $state(false)
  let editing = $state(false)
  let confirm = $state(false)
  let position = $state(0)
  let error = $state('')
  let box = $state<HTMLTextAreaElement>()
  let dirty = $derived(text !== saved)
  let offset = $derived(Number(text.match(/\[offset:\s*([+-]?\d+)\]/i)?.[1] ?? 0))
  let lines = $derived(
    text.split('\n').flatMap((raw) => {
      const words = raw.replace(/\[[^\]]*\]/g, '').trim()
      return [...raw.matchAll(/\[(\d+):(\d+(?:\.\d+)?)\]/g)].map((m) => ({ at: Number(m[1]) * 60 + Number(m[2]) - offset / 1000, words }))
    }).sort((a, b) => a.at - b.at),
  )
  let active = $derived(file === path ? lines.findLastIndex((l) => l.at <= position) : -1)
  $effect(() => {
    if (active >= 0) document.getElementById(`lirik-${active}`)?.scrollIntoView({ block: 'center', behavior: 'smooth' })
  })
  async function open(wanted: string) {
    try {
      error = ''
      const found = await invoke<string | null>('lyrics_load', { path: wanted })
      if (wanted !== path) return
      file = wanted
      text = saved = (found ?? '').replace(/\r/g, '')
      exists = found !== null
      editing = false
      confirm = false
    } catch (e) {
      error = String(e)
    }
  }
  $effect(() => {
    const wanted = path
    untrack(() => { if (wanted && wanted !== file && !dirty) open(wanted) })
  })
  async function save() {
    if (exists && !confirm) {
      confirm = true
      return
    }
    try {
      error = ''
      await invoke('lyrics_save', { path: file, text })
      saved = text
      exists = true
      confirm = false
      editing = false
      if (path !== file) await open(path)
    } catch (e) {
      error = String(e)
    }
  }
  function cancel() {
    text = saved
    editing = false
    confirm = false
    if (path !== file) open(path)
  }
  function stamp() {
    if (!box) return
    const start = text.lastIndexOf('\n', box.selectionStart - 1) + 1
    const found = text.indexOf('\n', start)
    const end = found < 0 ? text.length : found
    const minutes = String(Math.floor(position / 60)).padStart(2, '0')
    const seconds = (position % 60).toFixed(2).padStart(5, '0')
    const line = `[${minutes}:${seconds}]${text.slice(start, end).replace(/^(\[\d+:\d+(\.\d+)?\])+/, '')}`
    text = text.slice(0, start) + line + text.slice(end)
    const next = Math.min(start + line.length + 1, text.length)
    requestAnimationFrame(() => { box?.focus(); box?.setSelectionRange(next, next) })
  }
  function shift(ms: number) {
    text = `[offset:${offset + ms}]\n` + text.replace(/\[offset:[^\]]*\]\n?/gi, '')
  }
  onMount(() => {
    if (!desktop) return
    const update = async () => {
      try {
        const queue = await invoke<{ path: string; current: boolean }[]>('player_queue')
        path = queue.find((i) => i.current)?.path ?? ''
        position = (await invoke<{ position: number }>('player_status')).position
      } catch (e) {
        error = String(e)
      }
    }
    update()
    const timer = setInterval(update, 300)
    return () => clearInterval(timer)
  })
</script>
{#if !desktop}
  <p class="sub">Lyrics Studio hanya tersedia di aplikasi desktop.</p>
{:else if !file}
  <p class="sub">Putar lagu dulu.</p>
  {#if error}<p class="error">{error}</p>{/if}
{:else}
  {#if error}<p class="error">{error}</p>{/if}
  <p class="sub">{file.split(/[\\/]/).pop()}</p>
  {#if file !== path}<p class="error">Lagu sudah berganti. Simpan atau batalkan dulu.</p>{/if}
  <div class="bar">
    {#if editing || dirty}
      <button class="btn" disabled={file !== path} onclick={stamp}>Cap waktu baris</button>
      <button class="btn" disabled={!dirty || !text.trim()} onclick={save}>{confirm ? 'Timpa file .lrc?' : 'Simpan .lrc'}</button>
      <button class="btn" onclick={cancel}>Batal</button>
    {:else}
      <button class="btn" onclick={() => (editing = true)}>{exists ? 'Edit lirik' : 'Tulis lirik'}</button>
    {/if}
    {#if lines.length > 0}
      <button class="btn" onclick={() => shift(500)}>Lirik lebih cepat</button>
      <button class="btn" onclick={() => shift(-500)}>Lirik lebih lambat</button>
    {/if}
  </div>
  {#if editing || dirty}
    <textarea bind:this={box} bind:value={text} rows="16" aria-label="Lirik" placeholder="Tulis satu baris lirik per baris"></textarea>
  {:else if lines.length > 0}
    <ul>
      {#each lines as line, i}
        <li id={`lirik-${i}`}>
          <button class={['line', { now: i === active }]} onclick={() => invoke('player_seek', { seconds: Math.max(0, line.at) })}>{line.words || '♪'}</button>
        </li>
      {/each}
    </ul>
  {:else if text}
    <pre>{text}</pre>
  {:else}
    <p class="sub">Belum ada file .lrc untuk lagu ini.</p>
  {/if}
{/if}
<style>
  .bar { display: flex; flex-wrap: wrap; gap: 8px; margin-bottom: 12px; }
  .btn { padding: 8px 14px; border: 1px solid var(--border-color); border-radius: 10px; }
  button:disabled { opacity: 0.4; }
  textarea { width: 100%; box-sizing: border-box; padding: 12px; border-radius: 10px; border: 1px solid var(--border-color); background: var(--bg-surface); color: inherit; font: inherit; }
  ul { list-style: none; margin: 0; padding: 0; text-align: center; }
  .line { padding: 6px; font-size: 16px; color: var(--text-secondary); }
  .line.now { font-size: 22px; font-weight: 700; color: var(--accent-primary); }
  pre { white-space: pre-wrap; font: inherit; }
  .sub { color: var(--text-secondary); }
  .error { color: var(--error); font-size: 12px; }
</style>
