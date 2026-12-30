<script lang="ts">
  import StateView from '../components/common/StateView.svelte'
  import { themes, getTheme, setTheme, type ThemeId } from '../app/theme'

  const tabs = ['General', 'Appearance', 'Playback', 'Audio', 'Video', 'Library', 'Lyrics', 'Shortcuts', 'Storage']
  let tab = $state('General')
  let theme = $state(getTheme())

  function choose(id: ThemeId) {
    theme = id
    setTheme(id)
  }
</script>

<div class="tabs">
  {#each tabs as name}
    <button class:active={tab === name} onclick={() => (tab = name)}>{name}</button>
  {/each}
</div>

{#if tab === 'Appearance'}
  <section class="panel">
    <h2>Tema</h2>
    <div class="themes">
      {#each themes as item}
        <button class:active={theme === item.id} aria-pressed={theme === item.id} onclick={() => choose(item.id)}>
          <span style:background={item.preview}></span>
          {item.label}
        </button>
      {/each}
    </div>
  </section>
{:else}
  <StateView title={tab} message="These settings are not implemented yet." />
{/if}

<style>
  .tabs { display: flex; flex-wrap: wrap; gap: 8px; margin-bottom: 16px; }
  button { padding: 6px 12px; border-radius: 8px; border: 1px solid var(--border-color); }
  button:hover { background: var(--bg-hover); }
  button.active { border-color: var(--accent-primary); background: var(--bg-surface); }
  .panel { padding: 20px; }
  h2 { font-size: 18px; margin: 0 0 16px; }
  .themes { display: grid; grid-template-columns: repeat(auto-fill, minmax(170px, 1fr)); gap: 12px; }
  .themes button { display: flex; flex-direction: column; gap: 8px; padding: 10px; }
  .themes button.active { box-shadow: 0 0 0 2px var(--accent-primary); }
  .themes span { height: 72px; border-radius: 8px; border: 1px solid var(--border-color); }
</style>
