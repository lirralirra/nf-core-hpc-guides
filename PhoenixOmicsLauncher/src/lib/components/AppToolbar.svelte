<script lang="ts">
  import { onMount } from 'svelte';
  import { goto } from '$app/navigation';
  import { app } from '$lib/stores/project.svelte';
  import { listSshAliases, testConnection } from '$lib/tauri/api';
  import { FolderKanban, Loader2, Plus, ServerCog, Sprout } from 'lucide-svelte';

  let creating = $state(false);
  let connecting = $state(false);

  async function newProject() {
    creating = true;
    try {
      app.createProject();
      await goto('/?new=1');
    } finally {
      creating = false;
    }
  }

  onMount(async () => {
    connecting = true;
    try {
      app.aliases = await listSshAliases();
      const alias = app.selectedAlias ?? app.aliases.find((item) => item.alias === 'p2')?.alias ?? app.aliases[0]?.alias;
      if (!alias) return;
      app.selectedAlias = alias;
      app.connection = await testConnection(alias);
      if (app.connection.ok) app.applyDetectedAccount(app.connection.userId);
      if (!app.activeProject.hpcWorkspaceParent && app.connection.ok) {
        app.activeProject.hpcWorkspaceParent = app.connection.hpcWorkspaceDir ?? '';
      }
      app.save();
    } catch {
      app.connection = null;
    } finally {
      connecting = false;
    }
  });
</script>

<header class="app-toolbar">
  <button class="brand" type="button" onclick={() => goto('/projects')}>
    <span class="brand-mark"><Sprout class="h-4 w-4" /></span>
    <strong>Ginger Island</strong>
  </button>
  <span class="toolbar-divider"></span>
  <button class="toolbar-command" type="button" onclick={newProject} disabled={creating}>
    {#if creating}<Loader2 class="h-4 w-4 animate-spin" />{:else}<Plus class="h-4 w-4" />{/if}
    {creating ? 'Creating...' : 'New Project'}
  </button>
  <button class="toolbar-command" type="button" onclick={() => goto('/projects/all')}>
    <FolderKanban class="h-4 w-4" />
    All Projects
  </button>
  <span class="toolbar-spacer"></span>
  <button class="toolbar-command prerequisite-command" type="button" onclick={() => goto('/settings')} title={app.connection?.ok ? `SSH connected as ${app.connection.userId}` : 'SSH not tested'}>
    {#if connecting}<Loader2 class="h-4 w-4 animate-spin" />{:else}<ServerCog class="h-4 w-4" />{/if}
    Prerequisites
  </button>
</header>

<style>
  .app-toolbar { position: relative; display: flex; height: 3.75rem; flex: none; align-items: center; gap: .35rem; border-bottom: 1px solid hsl(var(--border)); background: hsl(var(--card) / .94); padding: 0 1.15rem; }
  .brand, .toolbar-command { display: inline-flex; height: 2.7rem; align-items: center; gap: .55rem; border-radius: 5px; padding: 0 .9rem; color: hsl(var(--muted-foreground)); font-size: .94rem; font-weight: 500; }
  .brand { padding-left: .15rem; color: hsl(var(--foreground)); font-size: 1rem; font-weight: 600; } .brand:hover, .toolbar-command:hover { background: hsl(var(--accent) / .7); color: hsl(var(--foreground)); }
  .brand-mark { display: grid; height: 2rem; width: 2rem; place-items: center; border-radius: 5px; background: hsl(var(--primary)); color: hsl(var(--primary-foreground)); }
  .toolbar-divider { height: 1.7rem; width: 1px; margin: 0 .35rem; background: #d4e2e1; }
  .toolbar-spacer { flex: 1; }
  .toolbar-command:active:not(:disabled) { transform: translateY(1px); background: #dbeceb; }
  .toolbar-command:disabled { cursor: wait; opacity: .62; }
</style>
