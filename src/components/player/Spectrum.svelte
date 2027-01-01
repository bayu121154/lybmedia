<script lang="ts">
  import { onMount } from 'svelte'
  import { invoke, isTauri } from '@tauri-apps/api/core'

  let { mini = false } = $props()
  const modes = ['Gelombang', 'Batang', 'Mirror', 'Lingkaran', 'Mati']
  const saved = localStorage.getItem('visualizer-mode') ?? ''
  let mode = $state(modes.includes(saved) ? saved : 'Gelombang')
  let canvas: HTMLCanvasElement

  function cycle() {
    mode = modes[(modes.indexOf(mode) + 1) % modes.length]
    localStorage.setItem('visualizer-mode', mode)
  }

  // Data tiruan untuk pratinjau di browser
  function demo() {
    const t = performance.now() / 300
    return Array.from({ length: 48 }, (_, i) =>
      Math.max(0, 0.55 - i / 140 + 0.25 * Math.sin(t + i / 3) + 0.15 * Math.sin(t * 2.3 + i)))
  }

  onMount(() => {
    let alive = true
    let bars: number[] = new Array(48).fill(0)

    function draw() {
      const w = canvas.clientWidth, h = canvas.clientHeight
      if (canvas.width !== w || canvas.height !== h) {
        canvas.width = w
        canvas.height = h
      }
      const ctx = canvas.getContext('2d')!
      ctx.clearRect(0, 0, w, h)
      if (mode === 'Mati') return
      const shape = mini && mode === 'Lingkaran' ? 'Gelombang' : mode
      const color = getComputedStyle(canvas).getPropertyValue('--accent-primary').trim() || '#e11d2e'
      ctx.fillStyle = color
      ctx.strokeStyle = color
      const step = w / bars.length

      if (shape === 'Gelombang') {
        ctx.beginPath()
        ctx.moveTo(0, h)
        ctx.lineTo(0, h - bars[0] * h * 0.6)
        for (let i = 0; i < bars.length - 1; i++) {
          const x = (i + 0.5) * step
          const y = h - bars[i] * h * 0.6
          const next = h - bars[i + 1] * h * 0.6
          ctx.quadraticCurveTo(x, y, x + step / 2, (y + next) / 2)
        }
        ctx.lineTo(w, h - bars[bars.length - 1] * h * 0.6)
        ctx.lineTo(w, h)
        ctx.fill()
        return
      }

      if (shape === 'Lingkaran') {
        const cover = document.querySelector('.now > :not(.backdrop)')?.getBoundingClientRect()
        const base = canvas.getBoundingClientRect()
        const x = cover ? cover.left + cover.width / 2 - base.left : w / 2
        const y = cover ? cover.top + cover.height / 2 - base.top : h / 2
        const r = cover ? cover.width * 0.6 : 110
        ctx.lineWidth = 7
        ctx.lineCap = 'round'
        bars.forEach((v, i) => {
          const a = (i / bars.length) * Math.PI * 2 - Math.PI / 2
          const end = r + 8 + v * 110
          ctx.beginPath()
          ctx.moveTo(x + Math.cos(a) * r, y + Math.sin(a) * r)
          ctx.lineTo(x + Math.cos(a) * end, y + Math.sin(a) * end)
          ctx.stroke()
        })
        return
      }

      bars.forEach((v, i) => {
        const size = v * h * 0.6
        ctx.fillRect(i * step + 2, shape === 'Mirror' ? (h - size) / 2 : h - size, step - 4, size)
      })
    }

    async function tick() {
      if (!alive) return
      let delay = 33
      if (mode !== 'Mati') {
        try {
          const levels = isTauri() ? await invoke<number[]>('visualizer_levels') : demo()
          if (!alive) return
          bars = levels.map((v, i) => Math.max(v, bars[i] * 0.85))
        } catch {
          delay = 2000
        }
      }
      draw()
      setTimeout(tick, delay)
    }

    tick()
    return () => (alive = false)
  })
</script>

<div class={['layer', { mini }]}><canvas bind:this={canvas}></canvas></div>
<button class={{ mini }} onclick={cycle} title="Ganti bentuk visualizer">{mode}</button>

<style>
  .layer { position: absolute; top: 0; right: 0; bottom: 80px; left: 220px; z-index: -1; opacity: 0.28; filter: blur(2px); pointer-events: none; overflow: hidden; }
  .layer.mini { bottom: 0; left: 0; opacity: 0.22; }
  canvas { display: block; width: 100%; height: 100%; }
  button { position: absolute; top: 30px; right: 90px; z-index: 5; font-size: 11px; color: var(--text-secondary); }
  button.mini { top: 6px; right: 8px; }
</style>
