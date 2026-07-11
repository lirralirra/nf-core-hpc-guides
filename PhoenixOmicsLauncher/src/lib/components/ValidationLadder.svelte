<script lang="ts">
  import { Badge, Button } from '$lib/components/ui';
  import { app } from '$lib/stores/project.svelte';
  import { AlertTriangle, BarChart3, Beaker, CheckCircle2, Gauge, Loader2, Play, Rocket, ShieldCheck } from 'lucide-svelte';
  import type { RunStage, RunStageId } from '$lib/types';

  let { onSubmit, submitting = false, canSubmit = false }: {
    onSubmit: (stage: RunStageId) => void;
    submitting?: boolean;
    canSubmit?: boolean;
  } = $props();

  const meta: Record<RunStageId, { title: string; question: string; detail: string; icon: typeof Beaker }> = {
    smoke: { title: 'Smoke test', question: 'Can Phoenix run this nf-core pipeline offline?', detail: 'Modules, pipeline cache, containers and test profile', icon: Beaker },
    one_sample: { title: 'One-sample validation', question: 'Can this project configuration survive a real sample?', detail: 'Representative sample plus resource evidence', icon: Gauge },
    full: { title: 'Full run', question: 'Run all reviewed samples with resume enabled.', detail: 'SLURM controller, Nextflow tasks and pipeline outputs', icon: Rocket },
    report: { title: 'Report and sync', question: 'Build the project report and bring the evidence back.', detail: 'MultiQC, QC summary, provenance and report bundle', icon: BarChart3 }
  };

  const stages = $derived(app.runStages);
  const next = $derived(stages.find((stage) => stage.state !== 'passed' && stage.state !== 'skipped'));
  const actionLabel = $derived(next?.state === 'failed' ? `Retry ${next ? meta[next.id].title : 'stage'}` : next?.id === 'report' ? 'Generate report' : `Run ${next ? meta[next.id].title : 'sequence'}`);

  function tone(stage: RunStage) {
    if (stage.state === 'passed') return 'passed';
    if (stage.state === 'running') return 'running';
    if (stage.state === 'failed' || stage.state === 'blocked') return 'failed';
    return 'pending';
  }
</script>

<section class="run-console" aria-label="Run sequence">
  <div class="run-header">
    <div class="run-icon"><Play class="h-5 w-5 fill-current" /></div>
    <div class="min-w-0">
      <div class="eyebrow"><ShieldCheck class="h-3.5 w-3.5" /> Guided run</div>
      <h2>{next ? meta[next.id].title : 'Run complete'}</h2>
      <p>{next ? meta[next.id].question : 'All validation stages and the project report are complete.'}</p>
    </div>
    <Button class="run-button" onclick={() => next && onSubmit(next.id)} disabled={!canSubmit || submitting || !next}>
      {#if submitting}<Loader2 class="h-4 w-4 animate-spin" />{:else}<Play class="h-4 w-4 fill-current" />{/if}
      {submitting ? 'Starting…' : actionLabel}
    </Button>
  </div>

  {#if !canSubmit}
    <div class="run-notice"><AlertTriangle class="h-4 w-4" /> Create and prepare the project on Phoenix before starting the run.</div>
  {/if}

  <div class="stage-list">
    {#each stages as stage, index}
      {@const item = meta[stage.id]}
      {@const Icon = item.icon}
      <div class="stage-row {tone(stage)}">
        <div class="stage-number">{#if stage.state === 'passed'}<CheckCircle2 class="h-4 w-4" />{:else if stage.state === 'failed'}<AlertTriangle class="h-4 w-4" />{:else}<span>{index + 1}</span>{/if}</div>
        <div class="stage-copy">
          <div class="stage-title"><Icon class="h-4 w-4" /> {item.title}</div>
          <div class="stage-question">{item.question}</div>
          <div class="stage-detail">{item.detail}{#if stage.message} · {stage.message}{/if}</div>
        </div>
        <Badge variant={stage.state === 'passed' ? 'success' : stage.state === 'failed' ? 'destructive' : stage.state === 'running' ? 'secondary' : 'outline'}>{stage.state}</Badge>
      </div>
    {/each}
  </div>
</section>

<style>
  .run-console { border: 1px solid rgba(157, 199, 221, .72); border-radius: .65rem; background: white; box-shadow: 0 18px 46px rgb(23 49 38 / .07); overflow: hidden; }
  .run-header { display: grid; grid-template-columns: auto minmax(0, 1fr) auto; align-items: center; gap: 1rem; padding: 1.1rem 1.2rem; background: linear-gradient(90deg, #f7fbfd, #fbfdf9); border-bottom: 1px solid rgba(157, 199, 221, .45); }
  .run-icon { display: flex; height: 2.9rem; width: 2.9rem; align-items: center; justify-content: center; border-radius: .65rem; background: #367db0; color: white; box-shadow: 0 10px 24px rgb(54 125 176 / .2); }
  .eyebrow { display: inline-flex; align-items: center; gap: .35rem; color: #367db0; font-size: .7rem; font-weight: 800; letter-spacing: .08em; text-transform: uppercase; }
  h2 { margin-top: .15rem; font-size: 1.45rem; font-weight: 800; letter-spacing: 0; line-height: 1.15; }
  p { margin-top: .25rem; color: hsl(var(--muted-foreground)); font-size: .88rem; }
  :global(.run-button) { min-width: 8.2rem; background: #367db0; font-weight: 750; }
  .run-notice { display: flex; align-items: center; gap: .5rem; border-bottom: 1px solid rgba(245, 158, 11, .28); background: #fff9ed; padding: .65rem 1.2rem; color: #a16207; font-size: .78rem; }
  .stage-list { display: grid; gap: 0; }
  .stage-row { display: grid; grid-template-columns: 2rem minmax(0, 1fr) auto; align-items: center; gap: .8rem; padding: .85rem 1.2rem; border-bottom: 1px solid hsl(var(--border)); }
  .stage-row:last-child { border-bottom: 0; }
  .stage-row.running { background: #f4f9fc; box-shadow: inset 3px 0 #367db0; }
  .stage-row.passed { background: #f7fcf7; }
  .stage-row.failed { background: #fff7f4; box-shadow: inset 3px 0 #c2410c; }
  .stage-number { display: flex; height: 1.75rem; width: 1.75rem; align-items: center; justify-content: center; border: 1px solid hsl(var(--border)); border-radius: 50%; color: hsl(var(--muted-foreground)); font-size: .76rem; font-weight: 700; }
  .passed .stage-number { border-color: #3d9f3c; color: #3d9f3c; }
  .failed .stage-number { border-color: #c2410c; color: #c2410c; }
  .stage-copy { min-width: 0; }
  .stage-title { display: flex; align-items: center; gap: .45rem; font-size: .9rem; font-weight: 750; }
  .stage-question { margin-top: .12rem; font-size: .8rem; color: hsl(var(--muted-foreground)); }
  .stage-detail { margin-top: .2rem; font-size: .7rem; color: #668078; }
  @media (max-width: 760px) { .run-header { grid-template-columns: auto minmax(0, 1fr); } :global(.run-button) { grid-column: 1 / -1; width: 100%; } .stage-row { grid-template-columns: 2rem minmax(0, 1fr); } .stage-row :global(.badge) { grid-column: 2; justify-self: start; } }
</style>
