<script lang="ts">
  import { onMount } from 'svelte';
  import { goto } from '$app/navigation';
  import { app } from '$lib/stores/project.svelte';
  import { ensureHpcWorkspace, listSshAliases, loadProjectManifest, pickFolder, testConnection } from '$lib/tauri/api';
  import { CheckCircle2, FolderOpen, Loader2, Plus, Settings2, Sprout } from 'lucide-svelte';

  let opening = $state(false);
  let connecting = $state(false);
  let error = $state<string | null>(null);

  function newProject() {
    app.createProject();
    goto('/?new=1');
  }

  async function openProject() {
    const folder = await pickFolder('Open Ginger Island project');
    if (!folder) return;
    opening = true;
    error = null;
    try {
      const record = app.openProject(await loadProjectManifest(folder));
      goto(record.hpcPrepared ? '/monitor' : '/');
    } catch (cause) {
      error = String(cause).replace(/^Error:\s*/, '');
    } finally {
      opening = false;
    }
  }

  onMount(async () => {
    connecting = true;
    try {
      app.aliases = await listSshAliases();
      const alias = app.selectedAlias ?? app.aliases.find((item) => item.alias === 'p2')?.alias ?? app.aliases[0]?.alias;
      if (!alias) return;
      app.selectedAlias = alias;
      app.connection = await testConnection(alias, app.phoenixUserId);
      if (app.connection.ok) app.hpcWorkspaceDir = await ensureHpcWorkspace(alias, app.phoenixUserId);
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
  <button class="toolbar-command primary" type="button" onclick={newProject}>
    <Plus class="h-4 w-4" /> New Project
  </button>
  <button class="toolbar-command" type="button" onclick={openProject} disabled={opening}>
    {#if opening}<Loader2 class="h-4 w-4 animate-spin" />{:else}<FolderOpen class="h-4 w-4" />{/if}
    Open Project
  </button>
  <span class="toolbar-spacer"></span>
  <button class:connected={app.connection?.ok} class="toolbar-command prerequisite-command" type="button" onclick={() => goto('/settings')}>
    {#if connecting}<Loader2 class="h-4 w-4 animate-spin" />{:else if app.connection?.ok}<CheckCircle2 class="h-4 w-4" />{:else}<Settings2 class="h-4 w-4" />{/if}
    Prerequisites
  </button>
  {#if error}<div class="open-error" role="alert">{error}</div>{/if}
</header>

<style>
  .app-toolbar { position: relative; display: flex; height: 3.75rem; flex: none; align-items: center; gap: .35rem; border-bottom: 1px solid #ccdcdc; background: rgb(255 255 255 / .88); padding: 0 1.15rem; }
  .brand, .toolbar-command { display: inline-flex; height: 2.55rem; align-items: center; gap: .52rem; border-radius: 5px; padding: 0 .82rem; color: #4b6870; font-size: .86rem; font-weight: 620; }
  .brand { padding-left: .15rem; color: #173a43; font-size: .92rem; font-weight: 680; } .brand:hover, .toolbar-command:hover { background: #edf6f4; color: #173a43; }
  .brand-mark { display: grid; height: 2rem; width: 2rem; place-items: center; border-radius: 5px; background: #257d7a; color: white; }
  .toolbar-divider { height: 1.7rem; width: 1px; margin: 0 .35rem; background: #d4e2e1; }
  .toolbar-spacer { flex: 1; }
  .toolbar-command.primary { background: #257d7a; color: white; } .toolbar-command.primary:hover { background: #1d6765; color: white; }
  .toolbar-command.connected { color: #266a36; background: #eef8ef; } .toolbar-command.connected:hover { color: #215d2f; background: #e3f3e5; }
  .toolbar-command:disabled { cursor: wait; opacity: .62; }
  .open-error { position: absolute; left: .8rem; top: calc(100% + .45rem); z-index: 30; max-width: 520px; border: 1px solid #e0a98f; background: #fff7f2; padding: .65rem .8rem; color: #973f1e; font-size: .72rem; box-shadow: 0 10px 24px rgb(58 37 26 / .12); }
</style>
