<script lang="ts" module>
  export type BadgeVariant = 'default' | 'secondary' | 'outline' | 'success' | 'warning' | 'destructive';
</script>
<script lang="ts">
  import { cn } from '$lib/utils';
  import type { Snippet } from 'svelte';
  let { variant = 'default', class: className = '', children }:
    { variant?: BadgeVariant; class?: string; children?: Snippet } = $props();
  const variants: Record<BadgeVariant, string> = {
    default: 'bg-primary/15 text-primary border-primary/20',
    secondary: 'bg-secondary text-secondary-foreground border-transparent',
    outline: 'text-foreground border-border',
    success: 'bg-success/15 text-success border-success/25',
    warning: 'bg-warning/15 text-warning border-warning/25',
    destructive: 'bg-destructive/15 text-destructive border-destructive/25'
  };
</script>
<span class={cn('inline-flex items-center gap-1 rounded-full border px-2.5 py-1 text-[13px] font-medium', variants[variant], className)}>
  {@render children?.()}
</span>
