<script lang="ts">
  import type { BrandIcon } from '../../app/links'
  let { kind, size = 18 }: { kind: BrandIcon; size?: number } = $props()
</script>

{#if kind === 'github'}
  <svg width={size} height={size} viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
    <path d="M12 2C6.48 2 2 6.58 2 12.23c0 4.52 2.87 8.35 6.84 9.7.5.09.68-.22.68-.49 0-.24-.01-.88-.01-1.73-2.78.62-3.37-1.37-3.37-1.37-.45-1.18-1.11-1.5-1.11-1.5-.91-.64.07-.63.07-.63 1 .07 1.53 1.05 1.53 1.05.89 1.56 2.34 1.11 2.91.85.09-.66.35-1.11.63-1.37-2.22-.26-4.56-1.14-4.56-5.07 0-1.12.39-2.03 1.03-2.75-.1-.26-.45-1.3.1-2.71 0 0 .84-.27 2.75 1.05A9.4 9.4 0 0 1 12 6.84c.85 0 1.71.12 2.51.35 1.91-1.32 2.75-1.05 2.75-1.05.55 1.41.2 2.45.1 2.71.64.72 1.03 1.63 1.03 2.75 0 3.94-2.34 4.81-4.57 5.06.36.32.68.94.68 1.9 0 1.37-.01 2.47-.01 2.81 0 .27.18.59.69.49A10.22 10.22 0 0 0 22 12.23C22 6.58 17.52 2 12 2Z" />
  </svg>
{:else if kind === 'instagram'}
  <svg width={size} height={size} viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
    <rect x="2" y="2" width="20" height="20" rx="5" />
    <circle cx="12" cy="12" r="4" />
    <circle cx="17.5" cy="6.5" r="1" fill="currentColor" stroke="none" />
  </svg>
{:else if kind === 'threads'}
  <svg width={size} height={size} viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
    <path d="M19.3 11.4c-.2-4.6-3-7.4-7.2-7.4-4.6 0-7.8 3.3-7.8 8s3.2 8 7.8 8c2.7 0 5-.9 6.4-2.5" />
    <path d="M15.4 11.8c0 2.5-1.5 4.2-3.7 4.2-1.9 0-3.2-1.2-3.2-2.9 0-1.8 1.4-2.9 3.6-2.9 1.3 0 2.4.4 3.3 1.1.1-2-1-3.3-3-3.3-1.4 0-2.5.6-3.1 1.6" />
    <path d="M15.4 11.2c.2 3.1 1.3 4.8 2.9 4.8 1.4 0 2.2-1.2 2.2-3.1" />
  </svg>
{:else if kind === 'telegram'}
  <svg width={size} height={size} viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
    <path d="M21.5 3.6 2.8 10.9c-1.3.5-1.3 1.3-.2 1.6l4.8 1.5 1.8 5.6c.2.6.1.9.8.9.5 0 .8-.2 1.1-.5l2.7-2.6 5.5 4.1c1 .6 1.7.3 2-.9L23.5 5c.4-1.4-.5-2-2-1.4ZM8.6 13.7l9.8-6.2c.5-.3.9-.1.5.2l-8 7.2-.3 3.4-2-4.6Z" />
  </svg>
{:else}
  <svg width={size} height={size} viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
    <path d="M19 14c1.49-1.46 3-3.21 3-5.5A5.5 5.5 0 0 0 16.5 3c-1.76 0-3 .5-4.5 2-1.5-1.5-2.74-2-4.5-2A5.5 5.5 0 0 0 2 8.5c0 2.3 1.5 4.05 3 5.5l7 7Z" />
  </svg>
{/if}
