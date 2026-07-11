<script lang="ts">
  import { Progress } from '$lib/components/ui';
  import { formatBytes, formatDuration } from '$lib/utils';
  import type { UploadProgress } from '$lib/types';
  import { FileUp } from 'lucide-svelte';
  let { progress }: { progress: UploadProgress | null } = $props();
</script>

{#if progress}
  <div class="space-y-2">
    <div class="flex items-center justify-between text-sm">
      <span class="flex items-center gap-1.5 truncate text-muted-foreground">
        <FileUp class="h-3.5 w-3.5 shrink-0" />
        <span class="truncate font-mono text-xs">{progress.currentFile}</span>
      </span>
      <span class="shrink-0 font-medium tabular-nums">{progress.percent.toFixed(0)}%</span>
    </div>
    <Progress value={progress.percent} />
    <div class="flex justify-between text-xs text-muted-foreground tabular-nums">
      <span>{formatBytes(progress.transferredBytes)} / {formatBytes(progress.totalBytes)}</span>
      <span>{formatBytes(progress.speedBytesPerSec)}/s</span>
      <span>ETA {formatDuration(progress.etaSeconds)}</span>
    </div>
  </div>
{/if}
