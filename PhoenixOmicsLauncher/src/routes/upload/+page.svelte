<script lang="ts">
  import { goto } from '$app/navigation';
  import { Card, CardHeader, CardTitle, CardDescription, CardContent, Button, Badge } from '$lib/components/ui';
  import PageHeader from '$lib/components/PageHeader.svelte';
  import TransferPanel from '$lib/components/TransferPanel.svelte';
  import { app } from '$lib/stores/project.svelte';
  import { startUpload } from '$lib/tauri/api';
  import type { UploadProgress } from '$lib/types';
  import { UploadCloud, Loader2, CheckCircle2 } from 'lucide-svelte';

  let uploading = $state(false);
  let done = $state(false);
  let error = $state<string | null>(null);
  let progress = $state<UploadProgress | null>(null);

  async function upload() {
    if (!app.selectedAlias) return;
    uploading = true; done = false; error = null;
    try {
      await startUpload(app.generatedDir, app.selectedAlias, app.remoteProjectDir, (p) => (progress = p));
      done = true;
    } catch (e) { error = String(e); }
    finally { uploading = false; }
  }
</script>

<PageHeader step={3} title="Upload to HPC"
  subtitle="Sync the project folder to the cluster with rsync (resumable, skips work/ & results/)." />

<div class="space-y-5">
  <Card>
    <CardHeader><CardTitle>Transfer</CardTitle></CardHeader>
    <CardContent class="space-y-4">
      <div class="grid grid-cols-[auto_1fr] gap-x-4 gap-y-2 text-sm">
        <span class="text-muted-foreground">Local</span>
        <code class="font-mono text-xs">{app.generatedDir || '— generate a project first —'}</code>
        <span class="text-muted-foreground">Alias</span>
        <span>{app.selectedAlias ? '' : '— select an SSH alias —'}<Badge variant="secondary">{app.selectedAlias ?? 'none'}</Badge></span>
        <span class="text-muted-foreground">Remote</span>
        <code class="font-mono text-xs">{app.remoteProjectDir || '—'}</code>
      </div>

      <TransferPanel {progress} />

      {#if done}
        <div class="flex items-center gap-2 rounded-lg border border-success/30 bg-success/10 p-3 text-sm text-success">
          <CheckCircle2 class="h-4 w-4" /> Upload complete.
        </div>
      {/if}
      {#if error}
        <div class="rounded-lg border border-destructive/30 bg-destructive/10 p-3 text-sm text-destructive">{error}</div>
      {/if}

      <Button onclick={upload} disabled={!app.canUpload || uploading}>
        {#if uploading}<Loader2 class="h-4 w-4 animate-spin" />{:else}<UploadCloud class="h-4 w-4" />{/if}
        {uploading ? 'Uploading…' : 'Start Upload'}
      </Button>
    </CardContent>
  </Card>

  <div class="flex justify-between">
    <Button variant="outline" onclick={() => goto('/settings')}>← Back</Button>
    <Button onclick={() => goto('/monitor')} disabled={!done}>Continue to Validate →</Button>
  </div>
</div>
