<script lang="ts">
  import Sidebar from './components/common/Sidebar.svelte'
  import StateView from './components/common/StateView.svelte'
  import PlayerBar from './components/player/PlayerBar.svelte'
  import NowPlaying from './pages/NowPlaying.svelte'
  import Settings from './pages/Settings.svelte'
  import Support from './pages/Support.svelte'
  import About from './pages/About.svelte'
  import Updates from './pages/Updates.svelte'
  import Header from './components/common/Header.svelte'

  let page = $state('Home')
</script>

<div class="shell">
  <Sidebar active={page} onselect={(next) => (page = next)} />
  <main>
    <Header title={page} onselect={(next) => (page = next)} />
    {#if page === 'Home'}
      <StateView title="Your library is empty" message="Adding music and video folders is not implemented yet." />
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
  <PlayerBar />
</div>

<style>
  .shell { display: grid; grid-template-columns: 220px 1fr; grid-template-rows: 1fr 80px; height: 100vh; }
  .shell :global(nav), main { min-height: 0; }
  main { overflow-y: auto; padding: 24px 32px; }
</style>
