<script lang="ts">
  import { Select, Switch, Label } from '$lib/components/ui';
  import Field from './Field.svelte';
  import PathPicker from './PathPicker.svelte';
  import { cutandrunOptions } from '$lib/pipelines/cutandrun';
  import type { CutAndRunSettings } from '$lib/types';

  let { settings = $bindable(), macsGenomeSize = null, onPeakCallerChange }:
    { settings: CutAndRunSettings; macsGenomeSize?: string | null; onPeakCallerChange?: () => void } = $props();
  let blacklist = $state(settings.blacklist ?? '');
  let spikeinFasta = $state(settings.spikeinFasta ?? '');

  $effect(() => { settings.blacklist = blacklist.trim() || null; });
  $effect(() => { settings.spikeinFasta = spikeinFasta.trim() || null; });
</script>

<div class="settings-grid">
  <Field label="Peak caller" htmlFor="cr-peak">
    <Select
      id="cr-peak"
      value={settings.peakCaller}
      options={cutandrunOptions.peakCaller}
      onchange={(value) => { settings.peakCaller = value as CutAndRunSettings['peakCaller']; onPeakCallerChange?.(); }}
    />
  </Field>
  <Field label="Normalisation" htmlFor="cr-norm" hint="Choose Spike-in only when this project has a matching spike-in reference.">
    <Select id="cr-norm" bind:value={settings.normalisationMode} options={cutandrunOptions.normalisationMode} />
  </Field>
  <Field label="Duplicate handling" htmlFor="cr-dedup" hint="nf-core always deduplicates controls. Enable target deduplication only when PCR duplication is a concern.">
    <Select
      id="cr-dedup"
      value={settings.deduplicateTargets ? 'targets_and_controls' : 'controls_only'}
      options={[
        { value: 'controls_only', label: 'Controls only (nf-core default)' },
        { value: 'targets_and_controls', label: 'Targets + controls' }
      ]}
      onchange={(value) => { settings.deduplicateTargets = value === 'targets_and_controls'; }}
    />
  </Field>
  <Field label="Blacklist BED (optional)" htmlFor="cr-blacklist" hint="ENCODE-style problematic regions.">
    <PathPicker id="cr-blacklist" bind:value={blacklist} kind="file" placeholder="/path/to/blacklist.bed" />
  </Field>
  {#if settings.peakCaller.includes('macs2')}
    <div class="derived-value">
      <span>MACS2 genome size</span>
      <code>{macsGenomeSize ? `${Number(macsGenomeSize).toLocaleString()} bp` : 'Validate reference FASTA'}</code>
    </div>
  {/if}
  {#if settings.normalisationMode === 'Spikein'}
    <Field label="Spike-in FASTA" htmlFor="cr-spikein" hint="Required for spike-in normalisation.">
      <PathPicker id="cr-spikein" bind:value={spikeinFasta} kind="file" placeholder="/path/to/ecoli_K12_MG1655.fa" />
    </Field>
  {/if}
  <div class="control-switch">
    <div class="flex items-center justify-between">
      <Label for="cr-control">Use IgG control</Label>
      <Switch id="cr-control" bind:checked={settings.useControl} />
    </div>
  </div>
</div>

<style>
  .settings-grid { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: .9rem; }
  .derived-value { display: grid; align-content: end; gap: .38rem; min-height: 4.2rem; }
  .derived-value > span { color: hsl(var(--foreground)); font-size: var(--ui-text-sm); }
  .derived-value code { overflow-wrap: anywhere; color: hsl(var(--muted-foreground)); font-size: var(--ui-text-sm); }
  .control-switch { display: grid; align-content: end; min-height: 4.2rem; padding-bottom: .05rem; }
  @media (max-width: 700px) { .settings-grid { grid-template-columns: 1fr; } }
</style>
