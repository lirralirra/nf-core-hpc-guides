<script lang="ts">
  import { goto } from '$app/navigation';
  import { app } from '$lib/stores/project.svelte';
  import { Check, FileBarChart, FolderPlus, FolderSearch, PlayCircle, Settings2 } from 'lucide-svelte';

  type FlowStep = 'setup' | 'inputs' | 'create' | 'run' | 'results';
  let { active, onSelect }: { active: FlowStep; onSelect?: (step: FlowStep) => void } = $props();

  const steps = [
    { id: 'setup', label: 'Project setup', icon: Settings2 },
    { id: 'inputs', label: 'Inputs validation', icon: FolderSearch },
    { id: 'create', label: 'Create project', icon: FolderPlus },
    { id: 'run', label: 'Run', icon: PlayCircle },
    { id: 'results', label: 'Results', icon: FileBarChart }
  ] as const;

  const setupDone = $derived(Boolean(app.activeProject.pipelineSettingsConfirmed));
  const inputsDone = $derived(Boolean(app.activeProject.inputValidationConfirmed));
  const created = $derived(Boolean(app.generatedDir));

  function isDone(step: FlowStep) {
    return step === 'setup' ? setupDone
      : step === 'inputs' ? inputsDone
      : step === 'create' ? created
      : false;
  }

  function select(step: FlowStep) {
    if (onSelect) { onSelect(step); return; }
    if (step === 'run') void goto('/monitor');
    else if (step === 'results') void goto('/results');
    else void goto(`/?step=${step}`);
  }
</script>

<aside class="flow-rail" aria-label="Project workflow">
  {#each steps as step, index}
    <button type="button" class:active={active === step.id} class:done={isDone(step.id)} onclick={() => select(step.id)}>
      <span class="step-mark">{#if isDone(step.id)}<Check class="h-3 w-3" />{:else}{index + 1}{/if}</span>
      <span class="step-label">{step.label}</span>
    </button>
    {#if index === 2}<div class="flow-divider"></div>{/if}
  {/each}
</aside>

<style>
  .flow-rail { position: sticky; top: .35rem; display: grid; width: var(--rail-width); max-height: calc(100vh - 9.5rem); align-content: start; gap: .34rem; align-self: start; border-right: 1px solid #d6e3e6; margin-left: .5rem; padding: .25rem 1rem .25rem 0; }
  .flow-rail button { display: flex; min-height: 3.15rem; min-width: 0; align-items: center; gap: .7rem; border-radius: 5px; padding: .6rem .8rem; color: #698087; font-size: .94rem; font-weight: 500; text-align: left; }
  .flow-rail button:hover { background: hsl(var(--accent) / .55); color: hsl(var(--foreground)); } .flow-rail button.active { background: hsl(var(--accent)); color: hsl(var(--foreground)); font-weight: 500; }
  .step-mark { display: grid; width: 1.6rem; height: 1.6rem; flex: none; place-items: center; border: 1px solid hsl(var(--border)); border-radius: 50%; background: hsl(var(--card)); color: hsl(var(--muted-foreground)); font-size: .78rem; font-weight: 500; }
  .step-label { min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .active .step-mark { border-color: hsl(var(--primary)); background: hsl(var(--primary)); color: hsl(var(--primary-foreground)); } .done .step-mark { border-color: hsl(var(--success)); background: hsl(var(--success)); color: hsl(var(--success-foreground)); }
  .flow-divider { height: 1px; margin: .5rem .65rem; background: #d6e3e2; }
  @media (max-width: 900px) {
    .flow-rail { position: static; display: flex; width: 100%; max-height: none; overflow-x: auto; border-right: 0; border-bottom: 1px solid #d6e3e6; margin-left: 0; padding: 0 0 .8rem; scrollbar-width: thin; }
    .flow-rail button { min-width: 12rem; }
    .flow-divider { width: 1px; height: 2.2rem; flex: none; margin: .4rem .25rem; }
  }
</style>
