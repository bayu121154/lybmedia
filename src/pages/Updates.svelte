<script lang="ts">
  import { isTauri } from '@tauri-apps/api/core'
  import { getVersion } from '@tauri-apps/api/app'
  import { check, type Update } from '@tauri-apps/plugin-updater'
  import { changelog } from '../app/changelog'

  let message = $state('')
  let version = $state('')
  let busy = $state(false)
  let update = $state.raw<Update | null>(null)
  if (isTauri()) getVersion().then((v) => (version = v)).catch(() => (version = ''))

  async function find() {
    if (!isTauri()) return void (message = 'Hanya tersedia di aplikasi desktop.')
    busy = true
    message = 'Memeriksa...'
    try {
      update = await check()
      message = update ? `Versi ${update.version} tersedia.` : 'Sudah versi terbaru.'
    } catch (e) {
      message = `Gagal memeriksa update: ${e}`
    }
    busy = false
  }
  async function install() {
    if (!update) return
    busy = true
    let total = 0
    let done = 0
    try {
      await update.downloadAndInstall((event) => {
        if (event.event === 'Started') total = event.data.contentLength ?? 0
        if (event.event === 'Progress') {
          done += event.data.chunkLength
          message = total ? `Mengunduh ${Math.round((done / total) * 100)}%` : 'Mengunduh...'
        }
        if (event.event === 'Finished') message = 'Memasang, aplikasi akan dimulai ulang...'
      })
    } catch (e) {
      message = `Gagal memasang update: ${e}`
      busy = false
    }
  }
</script>

<p class="sub">Yang baru di LYBMEDIA.</p>
<section>
  <p>{version ? `Versi terpasang: v${version}` : 'Cek apakah ada versi baru.'}</p>
  <button disabled={busy} onclick={update ? install : find}>
    {update ? 'Pasang update' : 'Check for updates'}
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
  button:disabled { opacity: 0.6; }
</style>
