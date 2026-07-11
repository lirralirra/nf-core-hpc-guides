<script lang="ts">
  import { cn } from '$lib/utils';
  import type { Snippet } from 'svelte';
  let { class: className = '', children }: { class?: string; children?: Snippet } = $props();
</script>
<h3 class={cn('text-base font-semibold leading-none tracking-tight text-foreground', className)}>{@render children?.()}</h3>
