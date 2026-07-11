<script lang="ts">
  import { Label } from '$lib/components/ui';
  import InfoTip from '$lib/components/InfoTip.svelte';
  import type { Snippet } from 'svelte';
  let { label, hint, htmlFor, children }:
    { label: string; hint?: string; htmlFor?: string; children?: Snippet } = $props();
</script>
<div class="space-y-1.5">
  <div class="flex items-center gap-1.5">
    <Label for={htmlFor}>{label}</Label>
    {#if hint}<InfoTip text={hint} />{/if}
  </div>
  {@render children?.()}
</div>
