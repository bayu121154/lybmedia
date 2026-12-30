<script lang="ts">
  const credits = [
    { name: 'mpv / libmpv, FFmpeg', license: 'GPL' },
    { name: 'Tauri', license: 'MIT / Apache-2.0' },
    { name: 'Rust crates: Serde, log, Lofty, base64, rusqlite, walkdir', license: 'MIT / Apache-2.0' },
    { name: 'Svelte', license: 'MIT' },
    { name: 'Vite', license: 'MIT' },
    { name: 'Lucide Icons', license: 'ISC (sebagian MIT)' },
    { name: 'Inter Font', license: 'SIL Open Font License 1.1' },
  ]
</script>

<section>
  <h3>Lisensi & Atribusi</h3>
  <p>© 2026 Bayu Adji Setiawan. Dilisensikan di bawah GNU GPL v3.0 atau versi lebih baru, tanpa garansi. Nama dan logo LYB tidak termasuk dalam lisensi ini.</p>
  <p class="sub">LYBMEDIA dibuat dengan komponen open source berikut:</p>
  <ul>
    {#each credits as item}
      <li><span>{item.name}</span><span class="sub">{item.license}</span></li>
    {/each}
  </ul>
  <p class="sub">Nama dan logo GitHub, Instagram, Threads, dan Telegram adalah milik pemiliknya masing-masing.</p>
</section>

<style>
  section { max-width: 520px; padding: 20px 24px; margin-top: 16px; }
  h3 { font-size: 14px; margin: 0 0 8px; }
  p { font-size: 12px; }
  .sub { color: var(--text-secondary); }
  ul { list-style: none; padding: 0; margin: 0; font-size: 12px; }
  li { display: flex; justify-content: space-between; gap: 12px; padding: 6px 0; border-bottom: 1px solid var(--border-color); }
</style>
