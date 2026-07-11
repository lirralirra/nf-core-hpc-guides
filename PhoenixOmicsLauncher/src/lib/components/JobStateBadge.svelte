<script lang="ts">
  import { Badge } from '$lib/components/ui';
  import type { JobState } from '$lib/types';
  import type { BadgeVariant } from '$lib/components/ui';
  let { state }: { state: JobState } = $props();
  const map: Record<JobState, { variant: BadgeVariant; label: string; pulse?: boolean }> = {
    PENDING:   { variant: 'warning', label: 'Pending' },
    RUNNING:   { variant: 'default', label: 'Running', pulse: true },
    COMPLETED: { variant: 'success', label: 'Completed' },
    FAILED:    { variant: 'destructive', label: 'Failed' },
    CANCELLED: { variant: 'secondary', label: 'Cancelled' },
    UNKNOWN:   { variant: 'outline', label: 'Unknown' }
  };
  const m = $derived(map[state] ?? map.UNKNOWN);
</script>
<Badge variant={m.variant}>
  {#if m.pulse}<span class="h-1.5 w-1.5 rounded-full bg-current animate-pulse-dot"></span>{/if}
  {m.label}
</Badge>
