<script lang="ts">
  import { cn } from '$lib/utils';
  import type { HTMLTextareaAttributes } from 'svelte/elements';
  interface Props extends HTMLTextareaAttributes { class?: string; value?: string }
  let { class: className = '', value = $bindable(''), ...rest }: Props = $props();
</script>
<textarea
  bind:value
  class={cn('flex min-h-[80px] w-full rounded-md border border-input bg-background px-3 py-2 text-sm font-mono shadow-sm focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring', className)}
  {...rest}
></textarea>
