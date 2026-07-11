<script lang="ts">
  import { cn } from '$lib/utils';
  import type { Snippet } from 'svelte';
  let { class: className = '', children }: { class?: string; children?: Snippet } = $props();
</script>
<div class={cn('rounded-[6px] border border-border bg-card text-card-foreground shadow-[0_8px_22px_rgba(23,49,38,0.028)]', className)}>
  {@render children?.()}
</div>
