<script lang="ts">
  import { goto } from '$app/navigation';
  import { app } from '$lib/stores/project.svelte';
  import { Check, FileBarChart, FolderSearch, PlayCircle, Settings2, SlidersHorizontal } from 'lucide-svelte';

  type FlowStep = 'setup' | 'inputs' | 'configure' | 'run' | 'results';
  let { active, onSelect }: { active: FlowStep; onSelect?: (step: FlowStep) => void } = $props();

  const steps = [
    { id: 'setup', label: 'Project setup', icon: Settings2 },
    { id: 'inputs', label: 'Inputs validation', icon: FolderSearch },
    { id: 'configure', label: 'Configure pipeline', icon: SlidersHorizontal },
    { id: 'run', label: 'Run', icon: PlayCircle },
    { id: 'results', label: 'Results', icon: FileBarChart }
  ] as const;

  const runReady = $derived(app.hpcPrepared);
  const resultsReady = $derived(app.latestAttempt?.lifecycle === 'completed');
  const setupDone = $derived(app.hpcPrepared);

  function disabled(step: FlowStep) {
    return (step === 'run' && !runReady)
      || (step === 'results' && !resultsReady);
  }

  function select(step: FlowStep) {
    if (disabled(step)) return;
    if (onSelect) { onSelect(step); return; }
    if (step === 'run') void goto('/monitor');
    else if (step === 'results') void goto('/results');
    else void goto('/');
  }
</script>

<aside class="flow-rail" aria-label="Project workflow">
  {#each steps as step, index}
    <button type="button" class:active={active === step.id} class:done={setupDone && index < 3} disabled={disabled(step.id)} onclick={() => select(step.id)}>
      <span class="step-mark">{#if setupDone && index < 3}<Check class="h-3 w-3" />{:else}{index + 1}{/if}</span>
      <span>{step.label}</span>
    </button>
    {#if index === 2}<div class="flow-divider"></div>{/if}
  {/each}
</aside>

<style>
  .flow-rail { display: grid; align-content: start; gap: .34rem; min-width: 12.5rem; border-right: 1px solid #d6e3e2; padding: .25rem 1rem .25rem 0; }
  .flow-rail button { display: flex; min-height: 2.8rem; align-items: center; gap: .65rem; border-radius: 5px; padding: .55rem .7rem; color: #698087; font-size: .82rem; font-weight: 620; text-align: left; }
  .flow-rail button:hover:not(:disabled) { background: #edf6f4; color: #254753; } .flow-rail button.active { background: #dff0ed; color: #173a43; }
  .flow-rail button:disabled { cursor: not-allowed; opacity: .43; }
  .step-mark { display: grid; width: 1.48rem; height: 1.48rem; flex: none; place-items: center; border: 1px solid #bdd0d5; border-radius: 50%; background: white; color: #5e7b85; font-size: .63rem; font-weight: 850; }
  .active .step-mark { border-color: #257d7a; background: #257d7a; color: white; } .done .step-mark { border-color: #3d9f3c; background: #3d9f3c; color: white; }
  .flow-divider { height: 1px; margin: .5rem .65rem; background: #d6e3e2; }
</style>
