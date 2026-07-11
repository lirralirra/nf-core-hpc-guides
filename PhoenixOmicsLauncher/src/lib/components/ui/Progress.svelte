<script lang="ts">
  import { cn } from '$lib/utils';
  let { value = 0, class: className = '' }: { value?: number; class?: string } = $props();
  const pct = $derived(Math.max(0, Math.min(100, value)));
</script>
<div class={cn('relative h-2 w-full overflow-hidden rounded-full bg-secondary', className)}>
  <div class="h-full bg-primary transition-all duration-300 ease-out" style={`width:${pct}%`}></div>
</div>
