<script lang="ts">
  import { Shuffle, SkipBack, Play, SkipForward, Repeat, Volume2 } from '@lucide/svelte'
</script>

<footer>
  <span>No media loaded</span>
  <div>
    <button disabled aria-label="Shuffle"><Shuffle size={18} /></button>
    <button disabled aria-label="Previous"><SkipBack size={18} /></button>
    <button disabled aria-label="Play"><Play size={24} /></button>
    <button disabled aria-label="Next"><SkipForward size={18} /></button>
    <button disabled aria-label="Repeat"><Repeat size={18} /></button>
  </div>
  <span class="note"><Volume2 size={18} /> Playback not implemented</span>
</footer>

<style>
  footer { grid-column: 1 / -1; display: grid; grid-template-columns: 1fr auto 1fr; align-items: center; padding: 0 20px; background: var(--bg-surface); border-top: 1px solid var(--border-color); }
  div { display: flex; gap: 8px; }
  span { color: var(--text-secondary); font-size: 12px; }
  .note { display: flex; align-items: center; justify-content: flex-end; gap: 8px; }
</style>
