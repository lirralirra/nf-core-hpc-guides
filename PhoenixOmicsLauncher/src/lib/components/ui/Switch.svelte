<script lang="ts">
  import { cn } from '$lib/utils';
  let { checked = $bindable(false), disabled = false, id, class: className = '', ariaLabel = 'toggle' }:
    { checked?: boolean; disabled?: boolean; id?: string; class?: string; ariaLabel?: string } = $props();
</script>
<button
  {id}
  type="button"
  role="switch"
  aria-label={ariaLabel}
  aria-checked={checked}
  {disabled}
  onclick={() => (checked = !checked)}
  class={cn(
    'peer inline-flex h-5 w-9 shrink-0 cursor-pointer items-center rounded-full border-2 border-transparent transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring disabled:opacity-50',
    checked ? 'bg-primary' : 'bg-input', className
  )}
>
  <span class={cn('pointer-events-none block h-4 w-4 rounded-full bg-white shadow transition-transform', checked ? 'translate-x-4' : 'translate-x-0')}></span>
</button>
