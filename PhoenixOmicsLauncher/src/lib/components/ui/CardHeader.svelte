<script lang="ts">
  import { cn } from '$lib/utils';
  import type { Snippet } from 'svelte';
  let { class: className = '', children }: { class?: string; children?: Snippet } = $props();
</script>
<div class={cn('flex flex-col gap-1.5 px-5 pb-3 pt-5', className)}>{@render children?.()}</div>
