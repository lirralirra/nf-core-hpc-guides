<script lang="ts">
  import { onMount } from 'svelte';
  import { Button, Input, Select, Separator } from '$lib/components/ui';
  import InfoTip from '$lib/components/InfoTip.svelte';
  import { app } from '$lib/stores/project.svelte';
  import { ensureHpcWorkspace, listSshAliases, testConnection, remoteWorkingDir } from '$lib/tauri/api';
  import { CheckCircle2, XCircle, RefreshCw, Loader2, Server } from 'lucide-svelte';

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
    app.hpcWorkspaceDir = '';
    // auto-detect remote working dir on selection
    try {
      await remoteWorkingDir(alias);
    } catch { /* surfaced on Test Connection */ }
  }

  async function test() {
    if (!app.selectedAlias) return;
    testing = true; error = null;
    try {
      app.connection = await testConnection(app.selectedAlias, app.phoenixUserId);
      if (app.connection.ok) {
        app.hpcWorkspaceDir = await ensureHpcWorkspace(app.selectedAlias, app.phoenixUserId);
      }
      app.remoteProjectDir = app.project.name ? app.computeRemoteDir() : '';
      app.save();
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
    <div class="user-id-field">
      <div class="flex items-center gap-1.5 text-sm font-medium">Phoenix user ID</div>
      <Input bind:value={app.phoenixUserId} placeholder="a1659073" spellcheck={false} />
    </div>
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
        <Select value={app.selectedAlias ?? ''} options={aliasOptions} onchange={onSelect} placeholder="Choose p1 or p2" />
      {/if}
    </div>
    <Button class="reload-button" variant="outline" size="icon" onclick={loadAliases} title="Reload ~/.ssh/config">
      <RefreshCw class="h-4 w-4" />
    </Button>
    <Button onclick={test} disabled={!app.selectedAlias || testing}>
      {#if testing}<Loader2 class="h-4 w-4 animate-spin" />{/if}
      Test Connection
    </Button>
  </div>

  {#if app.connection}
    <Separator />
    <div class:connection-success={app.connection.ok} class:connection-failed={!app.connection.ok} class="connection-status">
      <div class="flex items-center gap-2">
        {#if app.connection.ok}
          <CheckCircle2 class="h-5 w-5 text-success" />
          <span class="font-medium text-success">Connected</span>
        {:else}
          <XCircle class="h-5 w-5 text-destructive" />
          <span class="font-medium text-destructive">Connection failed</span>
        {/if}
      </div>
      {#if app.hpcWorkspaceDir}
        <div class="mt-3 space-y-1 text-sm">
          <div class="flex items-center gap-1 text-xs uppercase tracking-wide text-muted-foreground">HPC project folder <InfoTip text="This parent folder is ready. The run folder is created later from the project name." /></div>
          <code class="block rounded bg-background px-2 py-1 font-mono text-xs">{app.hpcWorkspaceDir}</code>
        </div>
      {/if}
    </div>
  {/if}

  {#if error}
    <div class="rounded-lg border border-destructive/30 bg-destructive/10 p-3 text-sm text-destructive">{error}</div>
  {/if}
</div>

<style>
  .connection-controls { display: grid; grid-template-columns: minmax(150px, .55fr) minmax(230px, 1fr) auto auto; align-items: end; gap: .7rem; }
  .user-id-field { display: grid; gap: .38rem; }
  .user-id-field :global(input) { height: 2.25rem; }
  .connection-status { border: 1px solid #d5e0e2; border-radius: 6px; background: #f7faf9; padding: 1rem; }
  .connection-status.connection-success { border-color: #9aca9b; background: #eef9ee; }
  .connection-status.connection-failed { border-color: #e8b7a4; background: #fff5f1; }
  @media (max-width: 700px) { .connection-controls { grid-template-columns: 1fr auto; } .user-id-field { grid-column: 1 / -1; } .connection-controls > :global(button:last-child) { grid-column: 1 / -1; width: 100%; } }
</style>
