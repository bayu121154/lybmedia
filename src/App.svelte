<script lang="ts">
  import Sidebar from './components/common/Sidebar.svelte'
  import StateView from './components/common/StateView.svelte'
  import PlayerBar from './components/player/PlayerBar.svelte'
  import PlayerEngine from './components/player/PlayerEngine.svelte'
  import RetroPlayer from './components/player/RetroPlayer.svelte'
  import { look } from './app/look.svelte'
  import Spectrum from './components/player/Spectrum.svelte'
  import { isTauri } from '@tauri-apps/api/core'
  import NowPlaying from './pages/NowPlaying.svelte'
  import Settings from './pages/Settings.svelte'
  import Support from './pages/Support.svelte'
  import About from './pages/About.svelte'
  import Updates from './pages/Updates.svelte'
  import Library from './pages/Library.svelte'
  import Playlists from './pages/Playlists.svelte'
  import Lyrics from './pages/Lyrics.svelte'
  import AudioLab from './pages/AudioLab.svelte'
  import Header from './components/common/Header.svelte'

  let page = $state('Home')
  let mini = $state(!isTauri() && location.search.includes('mini'))
  const libraryPages = ['Home', 'Search', 'All Music', 'Albums', 'Artists', 'Videos', 'Folders', 'Favorites', 'Recently Played', 'Most Played']
</script>

{#if look.name === 'kartu'}
<RetroPlayer />
{:else}
<div class={["shell", { mini }]}>
  {#if !mini}
  <Sidebar active={page} onselect={(next) => (page = next)} />
  <main>
    <Header title={page} onselect={(next) => (page = next)} />
    {#if libraryPages.includes(page)}
      {#key page}<Library {page} />{/key}
    {:else if page === 'Audio Lab'}
      <AudioLab />
    {:else if page === 'Lyrics Studio'}
      <Lyrics />
    {:else if page === 'Playlists'}
      <Playlists />
    {:else if page === 'Now Playing'}
      <NowPlaying />
    {:else if page === 'Settings'}
      <Settings />
    {:else if page === 'Support'}
      <Support />
    {:else if page === 'Updates'}
      <Updates />
    {:else if page === 'About'}
      <About />
    {:else}
      <StateView title={page} message="This page is not implemented yet." />
    {/if}
  </main>
  {/if}
  {#if mini || page === 'Now Playing'}<Spectrum {mini} />{/if}
  <PlayerBar bind:mini />
  <PlayerEngine />
</div>

{/if}
<style>
  .shell { display: grid; grid-template-columns: 220px 1fr; grid-template-rows: 1fr 80px; height: 100vh; }
  .shell :global(nav), main { min-height: 0; }
  main { overflow-y: auto; padding: 24px 32px; }
  .shell.mini { grid-template-columns: 1fr; grid-template-rows: 1fr; }
  .shell { position: relative; isolation: isolate; }
  .shell.mini :global(footer) { background: transparent; }
</style>
