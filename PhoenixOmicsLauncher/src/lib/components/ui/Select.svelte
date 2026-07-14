<script lang="ts" module>
  export interface Option { value: string; label: string }
</script>
<script lang="ts">
  import { cn } from '$lib/utils';
  import { ChevronDown } from 'lucide-svelte';
  interface Props {
    value?: string;
    options: Option[];
    placeholder?: string;
    class?: string;
    id?: string;
    name?: string;
    disabled?: boolean;
    onchange?: (value: string) => void;
  }
  let { value = $bindable(''), options, placeholder, class: className = '', id, name, disabled = false, onchange }: Props = $props();
</script>
<div class={cn('relative', className)}>
  <select
    {id}
    name={name ?? id}
    {disabled}
    bind:value
    onchange={(e) => onchange?.((e.currentTarget as HTMLSelectElement).value)}
    class="flex h-11 w-full appearance-none items-center rounded-md border border-input bg-white pl-3 pr-9 text-[15px] shadow-sm focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring disabled:opacity-50"
  >
    {#if placeholder}<option value="" disabled selected={!value}>{placeholder}</option>{/if}
    {#each options as opt}
      <option value={opt.value}>{opt.label}</option>
    {/each}
  </select>
  <ChevronDown class="pointer-events-none absolute right-3 top-1/2 h-4 w-4 -translate-y-1/2 text-muted-foreground" />
</div>
