<script lang="ts">
  import { onMount } from 'svelte';
  import { Button, Select } from '$lib/components/ui';
  import OperationAction from '$lib/components/OperationAction.svelte';
  import { app } from '$lib/stores/project.svelte';
  import { listSshAliases, testConnection } from '$lib/tauri/api';
  import { revealNextStep } from '$lib/utils/flowNavigation';
  import { XCircle, RefreshCw, Loader2, Server } from 'lucide-svelte';

  let loading = $state(false);
  let testing = $state(false);
  let error = $state<string | null>(null);

  onMount(loadAliases);

  async function loadAliases() {
    loading = true; error = null;
    try {
      app.aliases = await listSshAliases();
      if (!app.selectedAlias && aliasOptions.length) app.selectedAlias = aliasOptions[0].value;
    } catch (e) { error = String(e); }
    finally { loading = false; }
  }

  async function onSelect(alias: string) {
    app.selectedAlias = alias;
    app.connection = null;
    app.save();
  }

  async function test() {
    if (!app.selectedAlias) return;
    testing = true; error = null;
    try {
      app.connection = await testConnection(app.selectedAlias);
      if (app.connection.ok) app.applyDetectedAccount(app.connection.userId);
      if (!app.activeProject.hpcWorkspaceParent && app.connection.ok) {
        app.activeProject.hpcWorkspaceParent = app.connection.hpcWorkspaceDir ?? '';
      }
      app.remoteProjectDir = app.project.name ? app.computeRemoteDir() : '';
      app.save();
      if (app.connection.ok) revealNextStep('hpc-environment');
    } catch (e) { error = String(e); }
    finally { testing = false; }
  }

  const PHOENIX_LOGIN_LABELS: Record<string, string> = {
    'p2-log-1.hpc.adelaide.edu.au': 'p1',
    'p2-log-2.hpc.adelaide.edu.au': 'p2'
  };
  const isPhoenixLogin = (a: { hostname?: string | null; user?: string | null }) =>
    a.user !== 'git' && Boolean(a.hostname && PHOENIX_LOGIN_LABELS[a.hostname]);

  // One entry per unique host+user. The extra p2* aliases only differ by their
  // auto-cd (RemoteCommand), which the app ignores — so they're duplicates here.
  const aliasOptions = $derived.by(() => {
    const seen = new Set<string>();
    const opts: { value: string; label: string }[] = [];
    for (const a of app.aliases.filter(isPhoenixLogin)) {
      const key = `${a.user ?? ''}@${a.hostname ?? a.alias}`;
      if (seen.has(key)) continue;
      seen.add(key);
      opts.push({
        value: a.alias,
        label: a.hostname ? `${PHOENIX_LOGIN_LABELS[a.hostname]} - ${a.user ? a.user + '@' : ''}${a.hostname}` : a.alias
      });
    }
    return opts;
  });
</script>

<div class="space-y-4">
  <div class="connection-controls">
    <div class="flex-1 space-y-1.5">
      <div class="flex items-center gap-1.5 text-sm font-medium">
        <Server class="h-4 w-4 text-muted-foreground" /> SSH Alias
      </div>
      {#if loading}
        <div class="flex h-9 items-center gap-2 text-sm text-muted-foreground">
          <Loader2 class="h-4 w-4 animate-spin" /> Reading ~/.ssh/config…
        </div>
      {:else if app.aliases.length === 0}
        <div class="text-sm text-muted-foreground">No aliases found in ~/.ssh/config</div>
      {:else}
        <Select id="ssh-alias" value={app.selectedAlias ?? ''} options={aliasOptions} onchange={onSelect} placeholder="Choose p1 or p2" />
      {/if}
    </div>
    <Button class="reload-button" variant="outline" size="icon" onclick={loadAliases} title="Reload ~/.ssh/config">
      <RefreshCw class="h-4 w-4" />
    </Button>
    <OperationAction operation="sshConnect" phase={testing ? 'working' : app.connection?.ok ? 'done' : 'action'} onclick={test} disabled={!app.selectedAlias} />
  </div>

  {#if app.connection}
    {#if app.connection.ok}
      <div class="connection-details">
        <div><span>HPC project parent</span><code>{app.connection.hpcWorkspaceDir}</code></div>
      </div>
    {:else}
      <div class="connection-message"><XCircle class="h-4 w-4" /><span>{app.connection.message}</span></div>
    {/if}
  {/if}

  {#if error}
    <div class="rounded-lg border border-destructive/30 bg-destructive/10 p-3 text-sm text-destructive">{error}</div>
  {/if}
</div>

<style>
  .connection-controls { display: grid; grid-template-columns: minmax(230px, 1fr) auto auto; align-items: end; gap: .7rem; }
  .connection-details { display: grid; grid-template-columns: minmax(0, 1fr); gap: .65rem; border-top: 1px solid hsl(var(--border)); padding-top: .9rem; }
  .connection-details div { display: grid; grid-template-columns: 9.5rem minmax(0, 1fr); gap: .75rem; align-items: start; }
  .connection-details span { color: hsl(var(--muted-foreground)); font-size: .875rem; font-weight: 500; }
  .connection-details code { overflow-wrap: anywhere; color: hsl(var(--foreground)); font-size: .875rem; }
  .connection-message { display: flex; align-items: flex-start; gap: .5rem; border-top: 1px solid hsl(var(--destructive) / .25); padding-top: .85rem; color: hsl(var(--destructive)); font-size: .9rem; line-height: 1.5; }
  @media (max-width: 700px) { .connection-controls { grid-template-columns: 1fr auto; } .connection-controls > :global(button:last-child) { grid-column: 1 / -1; width: 100%; } .connection-details { grid-template-columns: 1fr; } .connection-details div { grid-template-columns: 1fr; gap: .2rem; } }
</style>
