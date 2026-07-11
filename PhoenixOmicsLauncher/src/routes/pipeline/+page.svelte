<script lang="ts">
  import { goto } from '$app/navigation';
  import PageHeader from '$lib/components/PageHeader.svelte';
  import { Badge, Button, Card, CardContent, CardDescription, CardHeader, CardTitle } from '$lib/components/ui';
  import { app } from '$lib/stores/project.svelte';
  import { pipelineList } from '$lib/pipelines';
  import type { PipelineId } from '$lib/types';
  import { CheckCircle2, FlaskConical } from 'lucide-svelte';

  const upcoming = [
    'ATAC-seq',
    'methylseq',
    'smRNA-seq',
    'scRNA-seq',
    'fetchngs',
    'differentialabundance'
  ];

  function selectPipeline(id: PipelineId) {
    app.setPipeline(id);
  }

  async function continueToProjects(id: PipelineId) {
    selectPipeline(id);
    await goto('/');
  }
</script>

<PageHeader step={2} title="Select pipeline" subtitle="Choose the workflow first, then create or open a project.">
  <Badge variant="secondary">{app.project.pipeline}</Badge>
</PageHeader>

<div class="grid gap-4 md:grid-cols-2">
  {#each pipelineList as pipeline}
    {@const active = app.project.pipeline === pipeline.id}
    <Card class={active ? 'border-[#3D9F3C]/55 shadow-[0_16px_34px_rgba(61,159,60,0.10)]' : ''}>
      <CardHeader>
        <div class="flex items-start justify-between gap-3">
          <div>
            <CardTitle>{pipeline.shortLabel}</CardTitle>
            <CardDescription>{pipeline.repo} · {pipeline.defaultVersion}</CardDescription>
          </div>
          {#if active}
            <Badge variant="success"><CheckCircle2 class="h-3 w-3" /> selected</Badge>
          {/if}
        </div>
      </CardHeader>
      <CardContent class="space-y-4">
        <p class="text-sm text-muted-foreground">{pipeline.description}</p>
        <div class="flex items-center justify-between gap-3">
          <Button variant={active ? 'success' : 'outline'} onclick={() => selectPipeline(pipeline.id)}>
            Select
          </Button>
          <Button onclick={() => continueToProjects(pipeline.id)}>
            Projects
          </Button>
        </div>
      </CardContent>
    </Card>
  {/each}
</div>

<Card class="mt-5">
  <CardHeader>
    <CardTitle>Coming later</CardTitle>
    <CardDescription>These will use the same project flow when added.</CardDescription>
  </CardHeader>
  <CardContent class="flex flex-wrap gap-2">
    {#each upcoming as item}
      <span class="inline-flex items-center gap-2 rounded-full border border-[#9DC7DD]/50 bg-[#F8FBFD] px-3 py-1.5 text-sm font-medium text-muted-foreground">
        <FlaskConical class="h-3.5 w-3.5 text-[#367DB0]" />
        {item}
      </span>
    {/each}
  </CardContent>
</Card>
