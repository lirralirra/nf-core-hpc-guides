<script lang="ts">
  import { cn } from '$lib/utils';
  import type { Snippet } from 'svelte';
  let { class: className = '', for: htmlFor, children }:
    { class?: string; for?: string; children?: Snippet } = $props();
</script>
<label for={htmlFor} class={cn('text-sm font-medium leading-none text-foreground/90', className)}>
  {@render children?.()}
</label>
