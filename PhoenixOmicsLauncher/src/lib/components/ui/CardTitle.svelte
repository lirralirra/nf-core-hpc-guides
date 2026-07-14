<script lang="ts">
  import { cn } from '$lib/utils';
  import type { Snippet } from 'svelte';
  let { class: className = '', children }: { class?: string; children?: Snippet } = $props();
</script>
<h3 class={cn('text-[17px] font-medium leading-tight tracking-normal text-foreground', className)}>{@render children?.()}</h3>
