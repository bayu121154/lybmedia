<script lang="ts">
  import { onMount } from 'svelte'
  import { invoke } from '@tauri-apps/api/core'

  let canvas: HTMLCanvasElement
  let error = $state('')

  onMount(() => {
    let alive = true
    let bars: number[] = new Array(48).fill(0)

    async function tick() {
      if (!alive) return
      try {
        const levels = await invoke<number[]>('visualizer_levels')
        if (!alive) return
        bars = levels.map((v, i) => Math.max(v, bars[i] * 0.85))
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
      ctx.clearRect(0, 0, width, height)
      ctx.fillStyle = '#e11d2e'
      bars.forEach((v, i) => {
        const h = Math.max(3, v * height)
        ctx.fillRect(i * step + 2, height - h, step - 4, h)
      })
    }

    tick()
    return () => (alive = false)
  })
</script>

{#if error}<p>{error}</p>{/if}
<canvas bind:this={canvas} width="960" height="360"></canvas>

<style>
  canvas { width: 100%; height: auto; }
</style>
