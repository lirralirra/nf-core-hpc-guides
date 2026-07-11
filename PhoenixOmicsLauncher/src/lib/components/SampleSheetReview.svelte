<script lang="ts">
  import type { FastqScanResult, SampleMetadata } from '$lib/types';
  import { Badge, Button } from '$lib/components/ui';
  import { inferSampleMetadata, metadataStatus } from '$lib/utils/sampleMetadata';
  import { CheckCircle2, AlertTriangle, ClipboardCheck } from 'lucide-svelte';

  let {
    scan,
    confirmed = false,
    onChange,
    onConfirm
  }: {
    scan: FastqScanResult;
    confirmed?: boolean;
    onChange?: (rows: SampleMetadata[]) => void;
    onConfirm?: (rows: SampleMetadata[]) => void;
  } = $props();
  let rows = $state<SampleMetadata[]>([]);
  const status = $derived(metadataStatus(rows));

  $effect(() => {
    rows = scan.samples.map(inferSampleMetadata);
  });

  function update(index: number, field: keyof SampleMetadata, value: string) {
    rows[index] = { ...rows[index], [field]: value, status: field === 'status' ? value as SampleMetadata['status'] : rows[index].status };
    rows = [...rows];
    onChange?.(rows);
  }
</script>

<div class="space-y-4">
  <div class="flex flex-wrap items-center gap-2">
    {#if status === 'ready'}
      <Badge variant="success"><CheckCircle2 class="h-3 w-3" /> draft from sample names</Badge>
    {:else}
      <Badge variant="warning"><AlertTriangle class="h-3 w-3" /> metadata needs review</Badge>
    {/if}
    {#if confirmed}
      <Badge variant="success"><ClipboardCheck class="h-3 w-3" /> confirmed</Badge>
    {:else}
      <Badge variant="secondary">waiting for confirmation</Badge>
    {/if}
    <Badge variant="secondary">nf-core columns stay: sample, fastq_1, fastq_2, strandedness</Badge>
  </div>

  <div class="overflow-hidden rounded-lg border border-border bg-card">
    <table class="w-full text-sm">
      <thead class="bg-[#F3FAF4] text-xs uppercase tracking-wide text-muted-foreground">
        <tr>
          <th class="px-3 py-2 text-left font-medium">Sample</th>
          <th class="px-3 py-2 text-left font-medium">Genotype</th>
          <th class="px-3 py-2 text-left font-medium">Treatment</th>
          <th class="px-3 py-2 text-left font-medium">Timepoint</th>
          <th class="px-3 py-2 text-left font-medium">Replicate</th>
          <th class="px-3 py-2 text-left font-medium">Status</th>
        </tr>
      </thead>
      <tbody class="divide-y divide-border">
        {#each rows.slice(0, 8) as row}
          <tr class="hover:bg-[#F8FCF9]">
            <td class="px-3 py-2 font-medium">{row.sample}</td>
            <td class="px-2 py-1"><input class="metadata-input" value={row.genotype} oninput={(e) => update(rows.indexOf(row), 'genotype', e.currentTarget.value)} aria-label={`${row.sample} genotype`} /></td>
            <td class="px-2 py-1"><input class="metadata-input" value={row.treatment} placeholder="Confirm treatment" oninput={(e) => update(rows.indexOf(row), 'treatment', e.currentTarget.value)} aria-label={`${row.sample} treatment`} /></td>
            <td class="px-2 py-1"><input class="metadata-input" value={row.timepoint} placeholder="e.g. 4DAP" oninput={(e) => update(rows.indexOf(row), 'timepoint', e.currentTarget.value)} aria-label={`${row.sample} timepoint`} /></td>
            <td class="px-2 py-1"><input class="metadata-input w-16" value={row.replicate} placeholder="1" oninput={(e) => update(rows.indexOf(row), 'replicate', e.currentTarget.value)} aria-label={`${row.sample} replicate`} /></td>
            <td class="px-3 py-2">
              <select class="metadata-status" value={row.status} onchange={(e) => update(rows.indexOf(row), 'status', e.currentTarget.value)} aria-label={`${row.sample} status`}>
                <option value="included">included</option>
                <option value="review">review</option>
                <option value="excluded">excluded</option>
              </select>
            </td>
          </tr>
        {/each}
      </tbody>
    </table>
  </div>

  {#if scan.samples.length > 8}
    <p class="text-xs text-muted-foreground">Showing 8 of {scan.samples.length} samples. Full metadata will be written to the run review manifest.</p>
  {/if}

  <div class="review-confirm">
    <div>
      <div class="confirm-title">Experimental metadata</div>
      <p>These draft values are parsed from FASTQ sample names. Confirm or correct genotype, treatment, timepoint, and replicate before creating the project.</p>
    </div>
    <Button variant={confirmed ? 'success' : 'default'} onclick={() => onConfirm?.(rows)}>
      <ClipboardCheck class="h-4 w-4" />
      {confirmed ? 'Metadata confirmed' : 'Confirm metadata'}
    </Button>
  </div>
</div>

<style>
  .metadata-input, .metadata-status {
    width: 100%;
    border: 1px solid rgba(157, 199, 221, 0.62);
    border-radius: 0.35rem;
    background: white;
    padding: 0.35rem 0.45rem;
    color: hsl(var(--foreground));
    font-size: 0.78rem;
  }

  .metadata-input:focus, .metadata-status:focus {
    outline: 2px solid rgba(54, 125, 176, 0.22);
    outline-offset: 1px;
  }

  .review-confirm {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 1rem;
    border: 1px solid rgba(61, 159, 60, 0.24);
    border-left: 4px solid #3d9f3c;
    border-radius: 0.4rem;
    background: linear-gradient(90deg, #f3faf4, #fbfdfd);
    padding: 0.9rem 1rem;
  }

  .confirm-title {
    color: #286f2b;
    font-size: 0.86rem;
    font-weight: 800;
  }

  .review-confirm p {
    margin: 0.18rem 0 0;
    color: hsl(var(--muted-foreground));
    font-size: 0.76rem;
  }

  @media (max-width: 700px) {
    .review-confirm {
      align-items: stretch;
      flex-direction: column;
    }
  }
</style>
