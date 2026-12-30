<script lang="ts">
  import StateView from '../components/common/StateView.svelte'
  import { themes, getTheme, setTheme, type ThemeId } from '../app/theme'
  import { accents, getPrefs, setPrefs, type Prefs } from '../app/prefs'

  const tabs = ['General', 'Appearance', 'Playback', 'Audio', 'Video', 'Library', 'Lyrics', 'Shortcuts', 'Storage']
  let tab = $state('General')
  let theme = $state(getTheme())
  let prefs = $state(getPrefs())

  function choose(id: ThemeId) {
    theme = id
    setTheme(id)
  }
  function update(change: Partial<Prefs>) {
    setPrefs(change)
    prefs = getPrefs()
  }
  function reset() {
    choose('red')
    update({ accent: '', glass: 'soft', motion: 'on' })
  }
</script>

<div class="row">
  {#each tabs as name}
    <button class:active={tab === name} onclick={() => (tab = name)}>{name}</button>
  {/each}
</div>

{#if tab === 'General'}
  <section>
    <h2>Saat tombol X diklik</h2>
    <div class="row">
      <button class:active={!prefs.closeToTray} onclick={() => update({ closeToTray: false })}>Keluar aplikasi</button>
      <button class:active={prefs.closeToTray} onclick={() => update({ closeToTray: true })}>Sembunyi ke tray</button>
    </div>
  </section>
{:else if tab === 'Appearance'}
  <section>
    <h2>Tema</h2>
    <div class="themes">
      {#each themes as item}
        <button class:active={theme === item.id} onclick={() => choose(item.id)}>
          <span style:background={item.preview}></span>
          {item.label}
        </button>
      {/each}
    </div>
    <h2>Warna aksen</h2>
    <div class="row">
      {#each accents as item}
        <button class:active={prefs.accent === item.value} onclick={() => update({ accent: item.value })}>{item.label}</button>
      {/each}
    </div>
    <h2>Efek kaca</h2>
    <div class="row">
      <button class:active={prefs.glass === 'off'} onclick={() => update({ glass: 'off' })}>Mati</button>
      <button class:active={prefs.glass === 'soft'} onclick={() => update({ glass: 'soft' })}>Halus</button>
      <button class:active={prefs.glass === 'strong'} onclick={() => update({ glass: 'strong' })}>Kuat</button>
    </div>
    <h2>Animasi</h2>
    <div class="row">
      <button class:active={prefs.motion === 'on'} onclick={() => update({ motion: 'on' })}>Normal</button>
      <button class:active={prefs.motion === 'off'} onclick={() => update({ motion: 'off' })}>Mati</button>
    </div>
    <button onclick={reset}>Reset ke default</button>
  </section>
{:else}
  <StateView title={tab} message="These settings are not implemented yet." />
{/if}

<style>
  section { padding: 20px; }
  h2 { font-size: 14px; margin: 0 0 10px; }
  .row { display: flex; flex-wrap: wrap; gap: 8px; margin-bottom: 20px; }
  button { padding: 6px 12px; border-radius: 8px; border: 1px solid var(--border-color); }
  button:hover { background: var(--bg-hover); }
  button.active { border-color: var(--accent-primary); box-shadow: 0 0 0 1px var(--accent-primary); }
  .themes { display: grid; grid-template-columns: repeat(auto-fill, minmax(150px, 1fr)); gap: 12px; margin-bottom: 20px; }
  .themes button { display: flex; flex-direction: column; gap: 8px; padding: 10px; }
  .themes span { height: 60px; border-radius: 8px; border: 1px solid var(--border-color); }
</style>
