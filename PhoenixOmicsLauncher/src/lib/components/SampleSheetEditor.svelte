<script lang="ts">
  import type { FastqSample, FastqScanResult, PipelineId } from '$lib/types';

  let {
    scan,
    rows,
    pipeline = 'rnaseq',
    editable = false,
    onChange
  }: {
    scan: FastqScanResult;
    rows: FastqSample[];
    pipeline?: PipelineId;
    editable?: boolean;
    onChange: (rows: FastqSample[]) => void;
  } = $props();

  const r1Files = $derived([...new Set(scan.samples.map((sample) => sample.fastq1))].sort());
  const r2Files = $derived([...new Set(scan.samples.flatMap((sample) => sample.fastq2 ? [sample.fastq2] : []))].sort());
  const strandedness = ['auto', 'unstranded', 'forward', 'reverse'];
  const isCutAndRun = $derived(pipeline === 'cutandrun');
  const cutAndRunGroups = $derived([...new Set(rows.map((row) => (row.group || row.sample).trim()).filter(Boolean))].sort());

  function update(index: number, field: keyof FastqSample, value: string) {
    const next = rows.map((row, rowIndex) => rowIndex === index
      ? { ...row, [field]: field === 'fastq2' ? value || null : value }
      : row);
    onChange(next);
  }
</script>

<div class="sheet-wrap">
  <table class:cutandrun={isCutAndRun}>
    <thead>
      {#if isCutAndRun}
        <tr><th>group</th><th>replicate</th><th>fastq_1</th><th>fastq_2</th><th>control</th></tr>
      {:else}
        <tr><th>sample</th><th>fastq_1</th><th>fastq_2</th><th>strandedness</th></tr>
      {/if}
    </thead>
    <tbody>
      {#each rows as row, index}
        <tr>
          {#if isCutAndRun}
            <td>{#if editable}<input name={`group-${index + 1}`} value={row.group ?? row.sample} oninput={(event) => update(index, 'group', event.currentTarget.value)} aria-label={`Group ${index + 1}`} />{:else}<strong>{row.group || row.sample}</strong>{/if}</td>
            <td>{#if editable}<input name={`replicate-${index + 1}`} type="number" min="1" value={row.replicate ?? '1'} oninput={(event) => update(index, 'replicate', event.currentTarget.value)} aria-label={`Replicate ${index + 1}`} />{:else}{row.replicate || '1'}{/if}</td>
          {:else}
            <td>{#if editable}<input name={`sample-${index + 1}`} value={row.sample} oninput={(event) => update(index, 'sample', event.currentTarget.value)} aria-label={`Sample name ${index + 1}`} />{:else}<strong>{row.sample}</strong>{/if}</td>
          {/if}
          <td>{#if editable}<select name={`fastq-r1-${index + 1}`} value={row.fastq1} onchange={(event) => update(index, 'fastq1', event.currentTarget.value)} aria-label={`R1 file ${row.sample}`}>{#each r1Files as file}<option value={file}>{file}</option>{/each}</select>{:else}<code>{row.fastq1}</code>{/if}</td>
          <td>{#if editable}<select name={`fastq-r2-${index + 1}`} value={row.fastq2 ?? ''} onchange={(event) => update(index, 'fastq2', event.currentTarget.value)} aria-label={`R2 file ${row.sample}`}><option value="">Single-end</option>{#each r2Files as file}<option value={file}>{file}</option>{/each}</select>{:else}<code>{row.fastq2 ?? 'Single-end'}</code>{/if}</td>
          {#if isCutAndRun}
            <td>{#if editable}<select name={`control-${index + 1}`} value={row.control ?? ''} onchange={(event) => update(index, 'control', event.currentTarget.value)} aria-label={`Control group ${index + 1}`}><option value="">None</option>{#each cutAndRunGroups as group}<option value={group}>{group}</option>{/each}</select>{:else}{row.control || 'None'}{/if}</td>
          {:else}
            <td>{#if editable}<select name={`strandedness-${index + 1}`} value={row.strandedness} onchange={(event) => update(index, 'strandedness', event.currentTarget.value)} aria-label={`Strandedness ${row.sample}`}>{#each strandedness as value}<option value={value}>{value}</option>{/each}</select>{:else}{row.strandedness}{/if}</td>
          {/if}
        </tr>
      {/each}
    </tbody>
  </table>
</div>

<style>
  .sheet-wrap { overflow-x: auto; border: 1px solid #d6e3e7; }
  table { width: 100%; min-width: 760px; border-collapse: collapse; font-size: .875rem; }
  th { background: hsl(var(--muted) / .65); padding: .7rem .75rem; color: hsl(var(--muted-foreground)); font-size: .75rem; font-weight: 500; text-align: left; text-transform: uppercase; }
  td { border-top: 1px solid hsl(var(--border) / .7); padding: .65rem .75rem; color: hsl(var(--foreground)); } strong { color: hsl(var(--foreground)); font-weight: 500; } code { font-size: .8rem; }
  input, select { width: 100%; border: 1px solid #b9ced5; border-radius: 3px; background: white; padding: .45rem .52rem; color: #294855; font-size: .85rem; }
  input:focus, select:focus { outline: 2px solid rgb(54 125 176 / .2); outline-offset: 1px; }
</style>
