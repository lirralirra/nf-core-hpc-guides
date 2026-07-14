<script lang="ts">
  import type { Snippet } from 'svelte';
  let { title, subtitle, step, children }:
    { title: string; subtitle?: string; step?: number; children?: Snippet } = $props();
</script>
<div class="mb-6 flex items-end justify-between gap-4 border-b border-border/80 pb-4">
  <div>
    {#if step}<div class="mb-2 text-[13px] font-medium uppercase tracking-normal text-[#257D7A]">Step {step}</div>{/if}
    <h1 class="text-[24px] font-medium tracking-normal text-foreground">{title}</h1>
    {#if subtitle}<p class="mt-1.5 max-w-3xl text-[15px] leading-6 text-muted-foreground">{subtitle}</p>{/if}
  </div>
  {#if children}<div class="flex items-center gap-2">{@render children()}</div>{/if}
</div>
