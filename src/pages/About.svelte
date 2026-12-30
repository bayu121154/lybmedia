<script lang="ts">
  import { invoke, isTauri } from '@tauri-apps/api/core'
  import LinkList from '../components/common/LinkList.svelte'
  import { socialLinks } from '../app/links'

  interface AppInfo { name: string; version: string }
  let version = $state(isTauri() ? '...' : 'Desktop app only')
  if (isTauri()) {
    invoke<AppInfo>('app_info')
      .then((info) => (version = info.version))
      .catch(() => (version = 'Unavailable'))
  }
</script>

<section class="card">
  <h2>LYBMEDIA</h2>
  <p class="tagline">Your Media. Your Experience. No Limits.</p>
  <p class="meta">Version: {version}</p>
  <p class="meta">Created by Bayu Adji Setiawan</p>
</section>

<section class="card">
  <h3>Social Media</h3>
  <LinkList links={socialLinks} />
</section>

<style>
  .card { background: var(--bg-surface); border: 1px solid var(--border-color); border-radius: 14px; padding: 20px; margin-bottom: 16px; }
  h2 { font-size: 18px; margin: 0 0 6px; }
  h3 { font-size: 14px; color: var(--text-secondary); margin: 0 0 12px; }
  .tagline { margin: 0 0 12px; color: var(--accent-secondary); }
  .meta { margin: 4px 0; color: var(--text-secondary); }
</style>
