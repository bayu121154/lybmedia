<script lang="ts">
  import { isTauri } from '@tauri-apps/api/core'
  import { getVersion } from '@tauri-apps/api/app'
  import LinkList from '../components/common/LinkList.svelte'
  import LicenseInfo from '../components/common/LicenseInfo.svelte'
  import { socialLinks } from '../app/links'

  let version = $state('')
  if (isTauri()) getVersion().then((v) => (version = v)).catch(() => (version = ''))
</script>

<p class="sub">Tentang aplikasi dan pembuatnya.</p>
<section>
  <img src="/logo.png" alt="Logo LYBMEDIA" width="72" height="72" />
  <h2>LYBMEDIA</h2>
  <p class="sub">{version ? `Version ${version}` : 'Versi tampil di aplikasi desktop'}</p>
  <p>Pemutar musik dan video offline-first untuk Windows, sedang dalam pengembangan.</p>
  <p class="sub">Created by <strong>Bayu Adji Setiawan</strong></p>
  <LinkList links={socialLinks} />
</section>

<LicenseInfo />

<style>
  section { max-width: 520px; padding: 24px; text-align: center; }
  h2 { font-size: 18px; margin: 8px 0 0; }
  .sub { color: var(--text-secondary); }
  section :global(.links) { justify-content: center; }
</style>
