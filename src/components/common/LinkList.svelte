<script lang="ts">
  import { isTauri } from '@tauri-apps/api/core'
  import { openUrl } from '@tauri-apps/plugin-opener'
  import type { ExternalLink } from '../../app/links'
  import SocialIcon from './SocialIcon.svelte'

  let { links }: { links: ExternalLink[] } = $props()
  let error = $state('')

  async function open(url: string) {
    error = ''
    try {
      if (isTauri()) await openUrl(url)
      else window.open(url, '_blank', 'noopener')
    } catch {
      error = 'Link gagal dibuka.'
    }
  }
</script>

<div class="links">
  {#each links as link}
    <button disabled={!link.url} onclick={() => open(link.url)}>
      <SocialIcon kind={link.icon} />
      <span>{link.label}</span>
      {#if !link.url}<small>(belum diisi)</small>{/if}
    </button>
  {/each}
</div>
{#if error}<p class="err" role="alert">{error}</p>{/if}

<style>
  .links { display: flex; flex-wrap: wrap; gap: 10px; }
  button { display: inline-flex; align-items: center; gap: 8px; padding: 10px 14px; border-radius: 10px; border: 1px solid var(--border-color); background: var(--bg-surface); }
  button:not(:disabled):hover { background: var(--bg-hover); border-color: var(--accent-primary); }
  small { color: var(--text-secondary); font-size: 12px; }
  .err { color: var(--error); margin-top: 8px; }
</style>
