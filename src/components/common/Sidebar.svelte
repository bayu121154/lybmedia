<script lang="ts">
  import { navigation } from '../../app/navigation'
  let { active, onselect }: { active: string; onselect: (page: string) => void } = $props()
</script>

<nav>
  <strong><img src="/logo.png" alt="" width="28" height="28" style="vertical-align: middle; margin-right: 8px" />LYBMEDIA</strong>
  {#each navigation as group}
    <h2>{group.title}</h2>
    {#each group.items as item}
      <button class:active={active === item.label} onclick={() => onselect(item.label)}
        aria-current={active === item.label ? 'page' : undefined}>
        <item.icon size={18} /> {item.label}
      </button>
    {/each}
  {/each}
</nav>

<style>
  nav { background: var(--bg-sidebar); border-right: 1px solid var(--border-color); padding: 16px 12px; overflow-y: auto; }
  strong { font-size: 18px; padding: 0 10px; letter-spacing: 1px; }
  h2 { font-size: 12px; color: var(--text-secondary); margin: 20px 10px 6px; }
  button { display: flex; align-items: center; gap: 10px; width: 100%; padding: 8px 10px; border-radius: 8px; }
  button:hover { background: var(--bg-hover); }
  button.active { background: var(--bg-surface); color: var(--accent-secondary); }
</style>
