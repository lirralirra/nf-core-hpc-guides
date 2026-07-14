<script lang="ts">
  import { goto } from '$app/navigation';
  import { app } from '$lib/stores/project.svelte';
  import { pipelineEnvironmentReady } from '$lib/domain/projectWorkflow.js';
  import { AlertTriangle, ChevronRight, Loader2, ServerCog } from 'lucide-svelte';

  const environment = $derived(app.environment());
  const sharedEnvironment = $derived(app.sharedEnvironment());
  const verificationActive = $derived(['repairing', 'queued', 'running'].includes(environment?.verificationState ?? ''));
  const pipelineReady = $derived(pipelineEnvironmentReady(environment));
  const visible = $derived(Boolean(app.connection?.ok && !pipelineReady));
  const environmentState = $derived(environment?.state ?? 'unknown');
  const sharedState = $derived(sharedEnvironment?.state ?? 'unknown');
  const title = $derived(
    sharedState === 'checking' ? 'Checking environment'
      : sharedState === 'failed' || environmentState === 'failed' || environment?.verificationState === 'failed' ? 'Action required'
      : sharedState !== 'ready' ? 'Environment not ready'
      : environmentState === 'preparing' ? 'Preparing pipeline'
      : verificationActive ? 'Verifying pipeline'
      : 'Pipeline not prepared'
  );
  const requiresAction = $derived(sharedState === 'failed' || environmentState === 'failed' || environment?.verificationState === 'failed');

</script>

{#if visible}
  <button class="environment-notice" class:attention={requiresAction} type="button" onclick={() => goto('/settings')}>
    <span class="notice-icon">
      {#if sharedState === 'checking' || environmentState === 'preparing' || verificationActive}<Loader2 class="h-5 w-5 animate-spin" />
      {:else if requiresAction}<AlertTriangle class="h-5 w-5" />
      {:else}<ServerCog class="h-5 w-5" />{/if}
    </span>
    <strong>{title}</strong>
    <span class="notice-destination">Go to Prerequisites</span>
    <ChevronRight class="h-5 w-5" />
  </button>
{/if}

<style>
  .environment-notice {
    display: flex;
    min-height: 3.75rem;
    flex: none;
    align-items: center;
    justify-content: center;
    gap: .75rem;
    border-bottom: 1px solid hsl(var(--warning) / .48);
    background: hsl(38 66% 94%);
    padding: .65rem 1.25rem;
    color: hsl(var(--warning-ink));
    text-align: left;
  }
  .environment-notice:hover { background: hsl(38 72% 91%); }
  .environment-notice:active { background: hsl(38 72% 88%); }
  .environment-notice.attention { border-bottom-color: hsl(var(--destructive) / .36); background: hsl(9 58% 95%); color: hsl(var(--destructive)); }
  .environment-notice.attention:hover { background: hsl(9 62% 92%); }
  .notice-icon { display: grid; height: 2rem; width: 2rem; place-items: center; }
  .environment-notice strong { font-size: .98rem; font-weight: 500; }
  .notice-destination { border-left: 1px solid currentColor; padding-left: 1rem; font-size: .9rem; font-weight: 400; opacity: .78; }
  @media (max-width: 560px) {
    .environment-notice { justify-content: flex-start; }
    .notice-destination { display: none; }
  }
</style>
