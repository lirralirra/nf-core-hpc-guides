<script lang="ts">
  import { Select, Switch, Label } from '$lib/components/ui';
  import Field from './Field.svelte';
  import { rnaseqOptions } from '$lib/pipelines/rnaseq';
  import type { RnaseqSettings } from '$lib/types';
  let { settings = $bindable() }: { settings: RnaseqSettings } = $props();
</script>

<div class="settings-grid">
  <div class="settings-column">
    <Field label="Run mode" htmlFor="rna-mode" hint="STAR+Salmon aligns reads; Salmon-only is faster.">
      <Select id="rna-mode" bind:value={settings.runMode} options={rnaseqOptions.runMode} />
    </Field>
    <Field label="Strandedness" htmlFor="rna-strand" hint="Auto is safe for most modern libraries.">
      <Select id="rna-strand" bind:value={settings.strandedness} options={rnaseqOptions.strandedness} />
    </Field>
    <Field label="Trimmer" htmlFor="rna-trim">
      <Select id="rna-trim" bind:value={settings.trimmer} options={rnaseqOptions.trimmer} />
    </Field>
  </div>
  <div class="switch-column">
    <div class="flex items-center justify-between">
      <Label for="rna-gcbias">Salmon GC bias correction</Label>
      <Switch id="rna-gcbias" bind:checked={settings.gcBias} />
    </div>
    <div class="flex items-center justify-between">
      <Label for="rna-bam">Save BAM files</Label>
      <Switch id="rna-bam" bind:checked={settings.saveBam} />
    </div>
    <div class="flex items-center justify-between">
      <Label for="rna-ref">Save reference index</Label>
      <Switch id="rna-ref" bind:checked={settings.saveReference} />
    </div>
  </div>
</div>

<style>
  .settings-grid { display: grid; grid-template-columns: minmax(0, 1.25fr) minmax(220px, .75fr); gap: 1rem; }
  .settings-column { display: grid; gap: .85rem; }
  .switch-column { display: grid; align-content: start; gap: .85rem; padding: 1.55rem .25rem .15rem; }
  .switch-column > div { min-height: 2.7rem; align-items: center; }

  @media (max-width: 700px) {
    .settings-grid { grid-template-columns: 1fr; }
    .switch-column { padding: 0; }
  }
</style>
