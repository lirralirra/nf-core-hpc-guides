<script lang="ts">
  import { Badge } from '$lib/components/ui';
  import { getPipeline } from '$lib/pipelines';
  import type { FastqScanResult, Project } from '$lib/types';
  import { FileCheck2, Route, ShieldCheck } from 'lucide-svelte';

  let { project, scan }: { project: Project; scan: FastqScanResult | null } = $props();
  const pipeline = $derived(getPipeline(project.pipeline));
  const sampleCount = $derived(scan?.samples.length ?? 0);
  const hasBlockingIssue = $derived(Boolean(scan?.duplicates.length));
  const hasReviewIssue = $derived(Boolean(scan?.missingMates.length || scan?.warnings.length));
</script>

<div class="grid gap-3 md:grid-cols-3">
  <div class="rounded-lg border border-border bg-[#F8FCF9] p-4">
    <div class="mb-2 flex items-center gap-2 text-sm font-semibold">
      <Route class="h-4 w-4 text-[#3D9F3C]" /> Run identity
    </div>
    <div class="space-y-1 text-sm">
      <div class="flex justify-between gap-3"><span class="text-muted-foreground">Pipeline</span><span class="font-medium">{pipeline.repo}</span></div>
      <div class="flex justify-between gap-3"><span class="text-muted-foreground">Version</span><span class="font-medium">{project.pipelineVersion}</span></div>
      <div class="flex justify-between gap-3"><span class="text-muted-foreground">Samples</span><span class="font-medium">{sampleCount}</span></div>
    </div>
  </div>

  <div class="rounded-lg border border-border bg-[#F3F8FB] p-4">
    <div class="mb-2 flex items-center gap-2 text-sm font-semibold">
      <FileCheck2 class="h-4 w-4 text-[#367DB0]" /> nf-core contract
    </div>
    <div class="space-y-2 text-xs text-muted-foreground">
      <p><code class="font-mono">-params-file configs/params.yaml</code></p>
      <p><code class="font-mono">sample, fastq_1, fastq_2, strandedness</code></p>
      <p>Extra treatment metadata is reviewed separately and kept in the manifest.</p>
    </div>
  </div>

  <div class="rounded-lg border border-border bg-[#F7FBF8] p-4">
    <div class="mb-2 flex items-center gap-2 text-sm font-semibold">
      <ShieldCheck class="h-4 w-4 text-[#9ED17B]" /> Readiness
    </div>
    <div class="flex flex-wrap gap-2">
      {#if hasBlockingIssue}
        <Badge variant="destructive">blocked: duplicates</Badge>
      {:else}
        <Badge variant="success">no duplicate sample IDs</Badge>
      {/if}
      {#if hasReviewIssue}
        <Badge variant="warning">review FASTQ warnings</Badge>
      {:else}
        <Badge variant="success">FASTQ pairing clean</Badge>
      {/if}
      {#if project.reference && project.annotation}
        <Badge variant="success">reference selected</Badge>
      {:else}
        <Badge variant="warning">reference required</Badge>
      {/if}
    </div>
  </div>
</div>
