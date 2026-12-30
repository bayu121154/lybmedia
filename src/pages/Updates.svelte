<script lang="ts">
  import { isTauri } from '@tauri-apps/api/core'
  import { getVersion } from '@tauri-apps/api/app'
  import { changelog } from '../app/changelog'

  let message = $state('')
  let version = $state('')
  if (isTauri()) getVersion().then((v) => (version = v)).catch(() => (version = ''))
</script>

<p class="sub">Yang baru di LYBMEDIA.</p>
<section>
  <p>{version ? `Versi terpasang: v${version}` : 'Cek apakah ada versi baru.'}</p>
  <button onclick={() => (message = 'Update otomatis belum aktif. Untuk sementara, pasang versi baru secara manual.')}>
    Check for updates
  </button>
  {#if message}<p class="sub" role="status">{message}</p>{/if}
</section>

{#each changelog as item}
  <section>
    <h2><span>v{item.version}</span> · {item.title}</h2>
    <p>{item.notes}</p>
  </section>
{/each}

<style>
  .sub { color: var(--text-secondary); }
  section { padding: 16px 20px; margin-bottom: 12px; max-width: 640px; }
  h2 { font-size: 14px; margin: 0; padding-bottom: 10px; border-bottom: 1px solid var(--border-color); }
  span { color: var(--accent-primary); }
  button { padding: 8px 16px; border-radius: 8px; background: var(--accent-primary); color: #fff; }
</style>
