<script lang="ts">
  import { Search, Settings } from '@lucide/svelte'
  let { title, onselect }: { title: string; onselect: (page: string) => void } = $props()
</script>

<header>
  <h1>{title}</h1>
  <div>
    <button aria-label="Search" title="Search" onclick={() => onselect('Search')}><Search size={18} /></button>
    <button aria-label="Settings" title="Settings" onclick={() => onselect('Settings')}><Settings size={18} /></button>
  </div>
</header>

<style>
  header { display: flex; align-items: center; justify-content: space-between; margin-bottom: 20px; }
  h1 { font-size: 24px; margin: 0; }
  div { display: flex; gap: 8px; }
  button { display: grid; place-items: center; width: 36px; height: 36px; border-radius: 10px; border: 1px solid var(--border-color); }
  button:hover { background: var(--bg-hover); }
</style>
