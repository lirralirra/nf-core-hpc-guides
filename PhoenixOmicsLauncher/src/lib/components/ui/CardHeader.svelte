<script lang="ts">
  import { cn } from '$lib/utils';
  import type { Snippet } from 'svelte';
  let { class: className = '', children }: { class?: string; children?: Snippet } = $props();
</script>
<div class={cn('flex min-h-[4.1rem] flex-col justify-center gap-1.5 border-b border-border bg-accent/45 px-5 py-3.5', className)}>{@render children?.()}</div>
