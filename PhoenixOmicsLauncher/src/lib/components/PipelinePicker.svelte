<script lang="ts">
  import { pipelineList } from '$lib/pipelines';
  import type { PipelineId } from '$lib/types';
  import { cn } from '$lib/utils';
  import { Dna, Activity, Check } from 'lucide-svelte';

  let { value = $bindable('rnaseq'), onSelect }:
    { value?: PipelineId; onSelect?: (id: PipelineId) => void } = $props();

  const icons: Record<string, typeof Dna> = { Dna, Activity };
  const comingSoon = [
    { label: 'ATAC-seq', accent: 'border-[#3D9F3C]/30 bg-[#3D9F3C]/8' },
    { label: 'methylseq', accent: 'border-[#9ED17B]/40 bg-[#9ED17B]/12' },
    { label: 'smRNA-seq', accent: 'border-[#9DC7DD]/50 bg-[#9DC7DD]/18' },
    { label: 'scRNA-seq', accent: 'border-[#367DB0]/30 bg-[#367DB0]/8' },
    { label: 'fetchngs', accent: 'border-slate-300 bg-slate-50' },
    { label: 'differentialabundance', accent: 'border-rose-200 bg-rose-50' }
  ];
</script>

<div class="space-y-4">
  <div>
    <div class="mb-2 text-xs font-semibold uppercase tracking-wide text-muted-foreground">Available now</div>
    <div class="grid grid-cols-2 gap-2">
      {#each pipelineList as p}
        {@const Icon = icons[p.icon] ?? Dna}
        {@const active = value === p.id}
        <button
          type="button"
          onclick={() => { value = p.id; onSelect?.(p.id); }}
          class={cn(
            'group relative overflow-hidden rounded-lg border p-3 text-left transition-all',
            active ? 'border-primary ring-2 ring-primary/30' : 'border-border hover:border-primary/40'
          )}
        >
          <div class={cn('absolute inset-0 bg-gradient-to-br opacity-70', p.accent)}></div>
          <div class="relative">
            <div class="mb-1.5 flex items-center justify-between">
              <div class="flex h-8 w-8 items-center justify-center rounded-md bg-background/80 shadow-sm">
                <Icon class="h-4 w-4 text-foreground" />
              </div>
              {#if active}
                <span class="flex h-5 w-5 items-center justify-center rounded-full bg-primary text-primary-foreground">
                  <Check class="h-3 w-3" />
                </span>
              {/if}
            </div>
            <div class="text-sm font-semibold">{p.label}</div>
            <div class="mt-0.5 text-xs text-muted-foreground">{p.repo} · v{p.defaultVersion}</div>
            <p class="mt-1 text-xs text-muted-foreground/90">{p.description}</p>
          </div>
        </button>
      {/each}
    </div>
  </div>

  <div>
    <div class="mb-2 text-xs font-semibold uppercase tracking-wide text-muted-foreground">Coming soon</div>
    <div class="flex flex-wrap gap-2">
      {#each comingSoon as p}
        <div class={cn('rounded-full border px-3 py-1 text-xs font-medium text-muted-foreground', p.accent)}>
          {p.label}
        </div>
      {/each}
    </div>
  </div>
</div>
