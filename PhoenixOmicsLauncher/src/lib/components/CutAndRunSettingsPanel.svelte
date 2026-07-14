<script lang="ts">
  import { Select, Switch, Label, Input } from '$lib/components/ui';
  import Field from './Field.svelte';
  import PathPicker from './PathPicker.svelte';
  import { cutandrunOptions } from '$lib/pipelines/cutandrun';
  import type { CutAndRunSettings } from '$lib/types';
  let { settings = $bindable() }: { settings: CutAndRunSettings } = $props();
  let gsize = $state(settings.effectiveGenomeSize ?? '');
  let blacklist = $state(settings.blacklist ?? '');
  let spikeinFasta = $state(settings.spikeinFasta ?? '');
  $effect(() => { settings.effectiveGenomeSize = gsize.trim() || null; });
  $effect(() => { settings.blacklist = blacklist.trim() || null; });
  $effect(() => { settings.spikeinFasta = spikeinFasta.trim() || null; });
</script>

<div class="grid grid-cols-2 gap-4">
  <Field label="Peak caller" htmlFor="cr-peak">
    <Select id="cr-peak" bind:value={settings.peakCaller} options={cutandrunOptions.peakCaller} />
  </Field>
  <Field label="Normalisation" htmlFor="cr-norm" hint="Spike-in is recommended for quantitative comparisons.">
    <Select id="cr-norm" bind:value={settings.normalisationMode} options={cutandrunOptions.normalisationMode} />
  </Field>
  <Field label="Effective genome size" htmlFor="cr-gsize" hint="Required for MACS2 (e.g. 2.7e9 for human).">
    <Input id="cr-gsize" bind:value={gsize} placeholder="2.7e9" />
  </Field>
  <Field label="Blacklist BED (optional)" htmlFor="cr-blacklist" hint="ENCODE-style problematic regions.">
    <Input id="cr-blacklist" bind:value={blacklist} placeholder="input/blacklist.bed" />
  </Field>
  <Field
    label={settings.normalisationMode === 'Spikein' ? 'Spike-in FASTA' : 'Spike-in FASTA (optional)'}
    htmlFor="cr-spikein"
    hint={settings.normalisationMode === 'Spikein'
      ? 'Required only when Normalisation is Spike-in, so Phoenix can align the spike-in genome.'
      : 'Not required for the selected normalisation mode.'}
  >
    <PathPicker id="cr-spikein" bind:value={spikeinFasta} kind="file" placeholder="/path/to/ecoli_K12_MG1655.fa" />
  </Field>
  <div class="self-end pb-1">
    <div class="flex items-center justify-between">
      <Label for="cr-control">Use IgG control</Label>
      <Switch id="cr-control" bind:checked={settings.useControl} />
    </div>
  </div>
</div>
