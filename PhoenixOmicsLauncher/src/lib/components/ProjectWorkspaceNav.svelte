<script lang="ts">
  import { goto } from '$app/navigation';
  import { app } from '$lib/stores/project.svelte';
  import { cn } from '$lib/utils';
  import { ArrowLeft, FileBarChart, PlayCircle, SlidersHorizontal } from 'lucide-svelte';

  let { active }: { active: 'setup' | 'run' | 'results' } = $props();
  const hasWorkspace = $derived(Boolean(app.hpcPrepared));

  const views = [
    { id: 'setup', label: 'Setup', icon: SlidersHorizontal, href: '/' },
    { id: 'run', label: 'Run', icon: PlayCircle, href: '/monitor' },
    { id: 'results', label: 'Results', icon: FileBarChart, href: '/results' }
  ] as const;

  function open(view: typeof views[number]) {
    if (view.id !== 'setup' && !hasWorkspace) return;
    goto(view.href);
  }
</script>

<div class="workspace-nav">
  <button class="back-projects" type="button" onclick={() => goto('/projects')}>
    <ArrowLeft class="h-3.5 w-3.5" /> Projects
  </button>
  <div class="workspace-identity">
    <span>Project</span>
    <strong>{app.project.name || 'New project'}</strong>
  </div>
  <nav class="local-nav" aria-label="Project views">
    {#each views as view}
      <button
        type="button"
        title={view.id !== 'setup' && !hasWorkspace ? 'Create the workspace before opening this view' : view.label}
        disabled={view.id !== 'setup' && !hasWorkspace}
        class={cn('local-nav-item', active === view.id && 'active')}
        onclick={() => open(view)}
      >
        <view.icon class="h-3.5 w-3.5" /> {view.label}
      </button>
    {/each}
  </nav>
</div>

<style>
  .workspace-nav { display: flex; align-items: center; gap: 1rem; min-height: 2.25rem; margin-bottom: 1rem; border-bottom: 1px solid #d8e5e6; padding-bottom: .65rem; }
  .back-projects { display: inline-flex; align-items: center; gap: .3rem; color: #52717d; font-size: .72rem; font-weight: 700; } .back-projects:hover { color: #1f6f9e; }
  .workspace-identity { min-width: 0; margin-right: auto; border-left: 1px solid #d8e5e6; padding-left: 1rem; line-height: 1.15; }
  .workspace-identity span, .workspace-identity strong { display: block; } .workspace-identity span { color: #71858d; font-size: .6rem; font-weight: 800; letter-spacing: .08em; text-transform: uppercase; } .workspace-identity strong { overflow: hidden; margin-top: .12rem; color: #153449; font-size: .78rem; font-weight: 750; text-overflow: ellipsis; white-space: nowrap; }
  .local-nav { display: inline-flex; gap: .2rem; } .local-nav-item { display: inline-flex; align-items: center; gap: .35rem; border-bottom: 2px solid transparent; padding: .45rem .55rem; color: #6b7e86; font-size: .74rem; font-weight: 750; } .local-nav-item:hover:not(:disabled) { color: #1f6f9e; } .local-nav-item.active { border-color: #367db0; color: #153449; } .local-nav-item:disabled { cursor: not-allowed; opacity: .42; }
  @media (max-width: 650px) { .workspace-nav { align-items: flex-start; flex-wrap: wrap; } .workspace-identity { order: 3; width: 100%; margin-right: 0; border-left: 0; padding-left: 0; } }
</style>
