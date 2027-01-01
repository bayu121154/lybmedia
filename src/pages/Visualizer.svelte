<script lang="ts">
  import { onMount } from 'svelte'
  import { invoke } from '@tauri-apps/api/core'

  const modes = ['Batang', 'Mirror', 'Lingkaran']
  let mode = $state(localStorage.getItem('visualizer-mode') ?? 'Batang')
  let canvas: HTMLCanvasElement
  let error = $state('')

  function choose(next: string) {
    mode = next
    localStorage.setItem('visualizer-mode', next)
  }

  onMount(() => {
    let alive = true
    let bars: number[] = new Array(48).fill(0)
    let peaks: number[] = new Array(48).fill(0)
    const cover = new Image()

    async function loadCover() {
      try {
        const track = await invoke<{ cover?: string | null }>('player_track')
        const src = track.cover ?? ''
        if (cover.getAttribute('src') !== src) cover.setAttribute('src', src)
      } catch {
        cover.setAttribute('src', '')
      }
    }

    async function tick() {
      if (!alive) return
      try {
        const levels = await invoke<number[]>('visualizer_levels')
        if (!alive) return
        bars = levels.map((v, i) => Math.max(v, bars[i] * 0.85))
        peaks = bars.map((v, i) => Math.max(v, peaks[i] - 0.012))
        draw()
        setTimeout(tick, 33)
      } catch (e) {
        error = String(e)
      }
    }

    function draw() {
      const ctx = canvas.getContext('2d')!
      const { width, height } = canvas
      const step = width / bars.length
      const color = getComputedStyle(canvas).getPropertyValue('--accent').trim() || '#e11d2e'
      ctx.clearRect(0, 0, width, height)
      ctx.fillStyle = color
      ctx.strokeStyle = color

      if (mode === 'Lingkaran') {
        const x = width / 2, y = height / 2, r = 100
        ctx.lineWidth = 6
        ctx.lineCap = 'round'
        bars.forEach((v, i) => {
          const a = (i / bars.length) * Math.PI * 2 - Math.PI / 2
          const end = r + 12 + v * 95
          ctx.beginPath()
          ctx.moveTo(x + Math.cos(a) * (r + 10), y + Math.sin(a) * (r + 10))
          ctx.lineTo(x + Math.cos(a) * end, y + Math.sin(a) * end)
          ctx.stroke()
        })
        ctx.save()
        ctx.beginPath()
        ctx.arc(x, y, r, 0, Math.PI * 2)
        ctx.clip()
        if (cover.complete && cover.naturalWidth) {
          ctx.drawImage(cover, x - r, y - r, r * 2, r * 2)
        } else {
          ctx.globalAlpha = 0.2
          ctx.fill()
        }
        ctx.restore()
        return
      }

      bars.forEach((v, i) => {
        const left = i * step + 2
        if (mode === 'Mirror') {
          const h = Math.max(3, v * height)
          ctx.fillRect(left, (height - h) / 2, step - 4, h)
        } else {
          const h = Math.max(3, v * (height - 10))
          ctx.fillRect(left, height - h, step - 4, h)
          ctx.fillRect(left, height - Math.max(3, peaks[i] * (height - 10)) - 6, step - 4, 3)
        }
      })
    }

    loadCover()
    const timer = setInterval(loadCover, 3000)
    tick()
    return () => {
      alive = false
      clearInterval(timer)
    }
  })
</script>

<div class="modes">
  {#each modes as name}
    <button class={{ on: mode === name }} onclick={() => choose(name)}>{name}</button>
  {/each}
</div>
{#if error}<p>{error}</p>{/if}
<canvas bind:this={canvas} width="960" height="420"></canvas>

<style>
  .modes { display: flex; gap: 8px; margin-bottom: 16px; }
  button.on { outline: 2px solid var(--accent-primary, #e11d2e); }
  canvas { width: 100%; height: auto; }
</style>
