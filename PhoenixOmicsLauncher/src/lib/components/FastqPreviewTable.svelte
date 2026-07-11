<script lang="ts">
  import type { FastqScanResult } from '$lib/types';
  import { Badge } from '$lib/components/ui';
  import { CheckCircle2, AlertTriangle } from 'lucide-svelte';

  let { scan }: { scan: FastqScanResult } = $props();
</script>

<div class="space-y-3">
  <div class="samplesheet-heading">Generated samplesheet.csv</div>
  <div class="flex flex-wrap items-center gap-2 text-sm">
    <Badge variant="success"><CheckCircle2 class="h-3 w-3" /> {scan.samples.length} samples</Badge>
    {#if scan.detectedConvention}
      <Badge variant="secondary">Naming: {scan.detectedConvention}</Badge>
    {/if}
    {#if scan.missingMates.length}
      <Badge variant="warning"><AlertTriangle class="h-3 w-3" /> {scan.missingMates.length} unpaired</Badge>
    {/if}
    {#if scan.duplicates.length}
      <Badge variant="destructive"><AlertTriangle class="h-3 w-3" /> {scan.duplicates.length} duplicates</Badge>
    {/if}
  </div>

  <div class="overflow-hidden rounded-lg border border-border">
    <table class="w-full text-sm">
      <thead class="bg-secondary/60 text-xs uppercase tracking-wide text-muted-foreground">
        <tr>
          <th class="px-3 py-2 text-left font-medium">sample</th>
          <th class="px-3 py-2 text-left font-medium">fastq_1</th>
          <th class="px-3 py-2 text-left font-medium">fastq_2</th>
          <th class="px-3 py-2 text-left font-medium">strandedness</th>
        </tr>
      </thead>
      <tbody class="divide-y divide-border">
        {#each scan.samples as s}
          <tr class="hover:bg-secondary/30">
            <td class="px-3 py-2 font-medium">{s.sample}</td>
            <td class="px-3 py-2 font-mono text-xs text-muted-foreground">{s.fastq1}</td>
            <td class="px-3 py-2 font-mono text-xs text-muted-foreground">{s.fastq2 ?? '—'}</td>
            <td class="px-3 py-2 text-xs text-muted-foreground">{s.strandedness}</td>
          </tr>
        {/each}
      </tbody>
    </table>
  </div>

  {#if scan.warnings.length}
    <ul class="space-y-1 text-xs text-warning">
      {#each scan.warnings as w}<li class="flex gap-1.5"><AlertTriangle class="mt-0.5 h-3 w-3 shrink-0" /> {w}</li>{/each}
    </ul>
  {/if}
</div>

<style>
  .samplesheet-heading { color: hsl(var(--foreground)); font-size: .86rem; font-weight: 750; }
</style>
