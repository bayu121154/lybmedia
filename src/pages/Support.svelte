<script lang="ts">
  import { isTauri } from '@tauri-apps/api/core'
  import { openUrl } from '@tauri-apps/plugin-opener'
  import { Coffee, Heart } from '@lucide/svelte'
  import { supportConfig } from '../app/links'

  const url = supportConfig.links[0].url
  let error = $state('')

  async function donate() {
    error = ''
    try {
      if (isTauri()) await openUrl(url)
      else window.open(url, '_blank', 'noopener')
    } catch {
      error = 'Link gagal dibuka.'
    }
  }
</script>

<p class="sub">
  Kalau aplikasi ini bermanfaat, kamu bisa mendukung pengembangnya. Donasi bersifat sukarela.
  <Coffee size={16} aria-hidden="true" style="vertical-align: -3px" />
</p>

<section>
  <img src={supportConfig.imagePath} alt="QR donasi Saweria" />
  <p class="sub">Pindai QR atau buka halaman Saweria.</p>
  <button onclick={donate} disabled={!url}>
    <Heart size={16} fill="currentColor" /> Dukung lewat Saweria
  </button>
  {#if error}<p role="alert">{error}</p>{/if}
</section>

<style>
  .sub { color: var(--text-secondary); max-width: 480px; }
  section { max-width: 480px; padding: 20px; text-align: center; }
  img { display: block; width: 200px; margin: 0 auto; padding: 8px; background: #fff; border-radius: 12px; }
  button { display: inline-flex; align-items: center; gap: 8px; padding: 10px 18px; border-radius: 8px; background: var(--accent-primary); color: #fff; font-weight: 600; }
  button:hover { filter: brightness(1.1); }
</style>
