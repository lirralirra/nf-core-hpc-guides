<script lang="ts">
  import { Badge } from '$lib/components/ui';
  import type { ResultsInfo } from '$lib/types';
  import { CheckCircle2, CircleDashed, FileBarChart } from 'lucide-svelte';

  let { info, pipeline, saveBam = false }: { info: ResultsInfo | null; pipeline: string; saveBam?: boolean } = $props();

  const genericChecks = $derived([
    { label: 'MultiQC report', ok: Boolean(info?.multiqcReportPath), detail: info?.multiqcReportPath ?? 'not detected yet' },
    { label: 'Pipeline output folder', ok: Boolean(info?.hasResults), detail: info?.remoteOutputDir ?? 'results/' },
    { label: 'Software versions', ok: Boolean(info?.hasResults), detail: 'pipeline_info/*software_mqc_versions.yml' },
    { label: 'Run logs linked to job ID', ok: Boolean(info?.hasResults), detail: '.nextflow.log + SLURM output' }
  ]);

  const pipelineChecks = $derived(pipeline === 'rnaseq'
    ? [
        { label: 'Gene count matrix', detail: 'salmon.merged.gene_counts.tsv' },
        { label: 'Salmon quantification', detail: 'per-sample quant.sf and quant.genes.sf' },
        ...(saveBam ? [{ label: 'STAR alignment files', detail: 'BAM and index files requested by this project' }] : []),
        { label: 'Project report', detail: 'project_summary.md generated locally after download' }
      ]
    : [
        { label: 'Peak calls', detail: 'pipeline peak output and consensus peaks' },
        { label: 'Coverage tracks', detail: 'normalised coverage files when produced' },
        { label: 'Quality control', detail: 'fragment, alignment, and peak QC outputs' },
        { label: 'Project report', detail: 'project_summary.md generated locally after download' }
      ]);
</script>

<div class="checklist-grid">
  <section class="checklist-section">
    <header>
      <div class="checklist-title">
        <FileBarChart class="h-4 w-4" /> nf-core delivery
      </div>
      <Badge variant="secondary">{pipeline}</Badge>
    </header>
    <div class="checklist-items">
      {#each genericChecks as check}
        <div class="checklist-item">
          {#if check.ok}
            <CheckCircle2 class="mt-0.5 h-4 w-4 shrink-0 text-success" />
          {:else}
            <CircleDashed class="mt-0.5 h-4 w-4 shrink-0 text-muted-foreground" />
          {/if}
          <div>
            <div class="check-label">{check.label}</div>
            <div class="check-detail mono">{check.detail}</div>
          </div>
        </div>
      {/each}
    </div>
  </section>

  <section class="checklist-section secondary">
    <header>
      <div class="checklist-title">
        <FileBarChart class="h-4 w-4" /> Expected project outputs
      </div>
      <Badge variant="outline">{pipeline === 'rnaseq' ? 'RNA-seq' : 'CUT&RUN'}</Badge>
    </header>
    <div class="checklist-items">
      {#each pipelineChecks as check}
        <div class="checklist-item">
          <CircleDashed class="mt-0.5 h-4 w-4 shrink-0 text-muted-foreground" />
          <div>
            <div class="check-label">{check.label}</div>
            <div class="check-detail">{check.detail}</div>
          </div>
        </div>
      {/each}
    </div>
  </section>
</div>

<style>
  .checklist-grid { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 1rem; }
  .checklist-section { overflow: hidden; border: 1px solid hsl(var(--border)); border-radius: 6px; background: hsl(var(--card)); }
  header { display: flex; min-height: 3.8rem; align-items: center; justify-content: space-between; gap: 1rem; border-bottom: 1px solid hsl(var(--border)); background: hsl(var(--surface-subtle)); padding: .8rem 1rem; }
  .checklist-title { display: flex; align-items: center; gap: .55rem; color: hsl(var(--foreground)); font-size: .96rem; font-weight: 500; }
  .checklist-title :global(svg) { color: hsl(var(--primary)); }
  .secondary .checklist-title :global(svg) { color: hsl(var(--success)); }
  .checklist-items { display: grid; gap: 1px; background: hsl(var(--border) / .55); }
  .checklist-item { display: flex; gap: .7rem; background: hsl(var(--card)); padding: .8rem 1rem; }
  .check-label { color: hsl(var(--foreground)); font-size: var(--ui-text-sm); font-weight: 500; }
  .check-detail { margin-top: .12rem; color: hsl(var(--muted-foreground)); font-size: var(--ui-text-xs); line-height: 1.45; }
  .mono { font-family: ui-monospace, SFMono-Regular, Menlo, monospace; }
  @media (max-width: 880px) { .checklist-grid { grid-template-columns: 1fr; } }
</style>
