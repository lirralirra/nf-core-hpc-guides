<script lang="ts">
  import { Badge } from '$lib/components/ui';
  import type { ResultsInfo } from '$lib/types';
  import { CheckCircle2, CircleDashed, FileBarChart } from 'lucide-svelte';

  let { info, pipeline }: { info: ResultsInfo | null; pipeline: string } = $props();

  const genericChecks = $derived([
    { label: 'MultiQC report', ok: Boolean(info?.multiqcReportPath), detail: info?.multiqcReportPath ?? 'not detected yet' },
    { label: 'Pipeline output folder', ok: Boolean(info?.hasResults), detail: info?.remoteOutputDir ?? 'results/' },
    { label: 'Software versions', ok: Boolean(info?.hasResults), detail: 'pipeline_info/*software_mqc_versions.yml' },
    { label: 'Run logs linked to job ID', ok: Boolean(info?.hasResults), detail: '.nextflow.log + SLURM output' }
  ]);

  const oatChecks = [
    { label: 'sample_qc_key_metrics.tsv', detail: 'manual QC summary table from oat oil RNA-seq' },
    { label: 'salmon.merged.gene_counts.tsv', detail: 'gene-level count matrix' },
    { label: 'salmon.merged.gene_counts_scaled.tsv', detail: 'scaled expression matrix' },
    { label: 'STAR / Salmon evidence', detail: 'BAM, CSI, quant.sf and quant.genes.sf outputs' },
    { label: 'Qualimap / RSeQC evidence', detail: 'alignment and strandedness QC folders' }
  ];
</script>

<div class="grid gap-4 lg:grid-cols-2">
  <div class="rounded-xl border border-border bg-card p-4">
    <div class="mb-3 flex items-center justify-between gap-3">
      <div class="flex items-center gap-2 font-semibold">
        <FileBarChart class="h-4 w-4 text-[#367DB0]" /> Generic nf-core delivery
      </div>
      <Badge variant="secondary">{pipeline}</Badge>
    </div>
    <div class="space-y-3">
      {#each genericChecks as check}
        <div class="flex gap-3 rounded-lg bg-[#F8FCF9] p-3">
          {#if check.ok}
            <CheckCircle2 class="mt-0.5 h-4 w-4 shrink-0 text-success" />
          {:else}
            <CircleDashed class="mt-0.5 h-4 w-4 shrink-0 text-muted-foreground" />
          {/if}
          <div>
            <div class="text-sm font-medium">{check.label}</div>
            <div class="font-mono text-xs text-muted-foreground">{check.detail}</div>
          </div>
        </div>
      {/each}
    </div>
  </div>

  <div class="rounded-xl border border-border bg-card p-4">
    <div class="mb-3 flex items-center justify-between gap-3">
      <div class="flex items-center gap-2 font-semibold">
        <FileBarChart class="h-4 w-4 text-[#3D9F3C]" /> Oat oil RNA-seq template
      </div>
      <Badge variant="outline">project-specific</Badge>
    </div>
    <div class="space-y-3">
      {#each oatChecks as check}
        <div class="flex gap-3 rounded-lg bg-[#F3F8FB] p-3">
          <CircleDashed class="mt-0.5 h-4 w-4 shrink-0 text-[#367DB0]" />
          <div>
            <div class="text-sm font-medium">{check.label}</div>
            <div class="text-xs text-muted-foreground">{check.detail}</div>
          </div>
        </div>
      {/each}
    </div>
  </div>
</div>
