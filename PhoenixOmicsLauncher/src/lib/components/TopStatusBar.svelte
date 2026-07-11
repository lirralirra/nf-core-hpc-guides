<script lang="ts">
  import { app } from '$lib/stores/project.svelte';
  import { getPipeline } from '$lib/pipelines';
  import { Server } from 'lucide-svelte';

  const pipeline = $derived(getPipeline(app.project.pipeline));
</script>

<header class="sticky top-0 z-20 border-b border-[#D4E2E5] bg-[#F8FCFB]/95 backdrop-blur-xl">
  <div class="flex h-16 items-center justify-between gap-4 px-10">
    <div class="min-w-0">
      <div class="text-[10px] font-extrabold uppercase tracking-[0.1em] text-[#5c7d89]">Phoenix workspace</div>
      <div class="truncate text-sm font-semibold text-[#153449]">{app.project.name || 'Projects'}</div>
    </div>

    <div class="flex items-center gap-2 text-sm">
      <div class="hidden items-center gap-2 border-l border-[#D4E2E5] pl-4 font-medium md:inline-flex">
        <span class="h-2 w-2 rounded-full bg-[#3D9F3C]"></span>
        <span class="text-muted-foreground">Pipeline</span>
        <span class="font-medium text-foreground">{pipeline.shortLabel}</span>
      </div>
      <div class="inline-flex items-center gap-2 border-l border-[#D4E2E5] pl-4 text-muted-foreground">
        <Server class="h-3.5 w-3.5" />
        {app.selectedAlias ?? 'p2 not tested'}
      </div>
    </div>
  </div>
</header>
