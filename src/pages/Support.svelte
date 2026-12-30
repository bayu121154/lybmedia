<script lang="ts">
  import LinkList from '../components/common/LinkList.svelte'
  import { supportConfig } from '../app/links'
</script>

<section class="card">
  <h2>Support LYBMEDIA</h2>
  <p class="desc">Dukung pengembangan LYBMEDIA oleh Bayu Adji Setiawan.</p>

  <div class="media-slot">
    {#if supportConfig.imagePath}
      <img src={supportConfig.imagePath} alt="Donation QR or banner" />
    {:else}
      <div class="placeholder">Slot gambar donasi / QRIS (belum diisi)</div>
    {/if}
  </div>

  <LinkList links={supportConfig.links} />
</section>

<style>
  .card { background: var(--bg-surface); border: 1px solid var(--border-color); border-radius: 14px; padding: 24px; max-width: 520px; }
  h2 { font-size: 18px; margin: 0 0 6px; }
  .desc { color: var(--text-secondary); margin: 0 0 16px; }
  .media-slot { margin-bottom: 16px; }
  .placeholder { border: 1px dashed var(--border-color); border-radius: 12px; padding: 48px 16px; text-align: center; color: var(--text-secondary); background: var(--bg-primary); }
  img { max-width: 100%; max-height: 420px; border-radius: 12px; display: block; }
</style>
