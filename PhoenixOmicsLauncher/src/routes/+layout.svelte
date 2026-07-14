<script lang="ts">
  import '../app.css';
  import { goto } from '$app/navigation';
  import { page } from '$app/state';
  import AppToolbar from '$lib/components/AppToolbar.svelte';
  import EnvironmentNotice from '$lib/components/EnvironmentNotice.svelte';
  import { app } from '$lib/stores/project.svelte';
  import { AlertTriangle } from 'lucide-svelte';
  import type { Snippet } from 'svelte';
  let { children }: { children: Snippet } = $props();
</script>

<div class="flex h-screen flex-col overflow-hidden bg-background text-foreground">
  <div class="desktop-title-band" aria-hidden="true"></div>
  <AppToolbar />
  {#if page.url.pathname !== '/projects' && !app.connection?.ok}
    <button class="ssh-warning" type="button" onclick={() => goto('/settings')}>
      <AlertTriangle class="h-4 w-4" />
      <span><strong>SSH not tested.</strong> Test the Phoenix connection before creating HPC folders, uploading files, or submitting a run.</span>
    </button>
  {/if}
  {#if app.saveError}
    <div class="save-warning" role="alert"><AlertTriangle class="h-4 w-4" /><span>{app.saveError}</span></div>
  {/if}
  {#if page.url.pathname !== '/projects' && page.url.pathname !== '/settings'}<EnvironmentNotice />{/if}
  <main class="min-h-0 flex-1 overflow-y-auto">
    <div class="mx-auto w-full max-w-[1680px] px-8 py-6 animate-fade-in max-sm:px-4">
      {@render children()}
    </div>
  </main>
</div>

<style>
  .desktop-title-band {
    height: 3.5rem;
    flex: none;
    border-bottom: 1px solid rgb(255 255 255 / .55);
    background: hsl(185 22% 95%);
  }

  .ssh-warning {
    display: flex;
    flex: none;
    align-items: center;
    gap: .6rem;
    border-bottom: 1px solid hsl(var(--warning) / .42);
    background: hsl(38 64% 95%);
    padding: .72rem 1.15rem;
    color: hsl(var(--warning-ink));
    font-size: .9rem;
    text-align: left;
  }

  .ssh-warning:hover { background: hsl(38 68% 92%); }
  .ssh-warning strong { color: hsl(var(--warning-ink)); }
  .save-warning { display: flex; align-items: center; gap: .6rem; border-bottom: 1px solid hsl(var(--destructive) / .35); background: hsl(8 55% 96%); padding: .7rem 1.15rem; color: hsl(var(--destructive)); font-size: .9rem; }
</style>
