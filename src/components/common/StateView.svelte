<script lang="ts">
  let { kind = 'empty', title, message }:
    { kind?: 'empty' | 'loading' | 'error'; title: string; message: string } = $props()
</script>

<section class={kind} role={kind === 'error' ? 'alert' : 'status'}>
  <h2>{title}</h2>
  <p>{message}</p>
</section>

<style>
  section { border: 1px solid var(--border-color); background: var(--bg-surface); border-radius: 16px; padding: 48px 24px; text-align: center; }
  h2 { font-size: 18px; margin: 0 0 8px; }
  p { color: var(--text-secondary); margin: 0; }
  .error { border-color: var(--error); }
</style>
