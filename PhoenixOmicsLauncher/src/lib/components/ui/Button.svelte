<script lang="ts" module>
  export type Variant = 'default' | 'action' | 'secondary' | 'outline' | 'ghost' | 'destructive' | 'success' | 'warning';
  export type Size = 'sm' | 'md' | 'lg' | 'icon';
</script>

<script lang="ts">
  import { cn } from '$lib/utils';
  import type { Snippet } from 'svelte';
  import type { HTMLButtonAttributes } from 'svelte/elements';

  interface Props extends HTMLButtonAttributes {
    variant?: Variant;
    size?: Size;
    class?: string;
    children?: Snippet;
  }
  let { variant = 'default', size = 'md', class: className = '', children, ...rest }: Props = $props();

  const variants: Record<Variant, string> = {
    default: 'bg-primary text-primary-foreground hover:bg-[hsl(var(--primary-strong))] shadow-sm',
    action: 'button-action border border-primary/45 bg-accent text-accent-foreground shadow-[0_3px_0_hsl(var(--primary)/.55),0_8px_17px_rgba(35,93,104,0.10)] hover:-translate-y-px hover:bg-secondary hover:shadow-[0_4px_0_hsl(var(--primary)/.55),0_10px_19px_rgba(35,93,104,0.12)] active:translate-y-[2px] active:shadow-[0_1px_0_hsl(var(--primary)/.55)]',
    secondary: 'bg-secondary text-secondary-foreground hover:bg-secondary/80',
    outline: 'border border-border bg-transparent hover:bg-accent hover:text-accent-foreground',
    ghost: 'hover:bg-accent hover:text-accent-foreground',
    destructive: 'bg-destructive text-destructive-foreground hover:bg-destructive/90',
    success: 'border border-success/40 bg-success/10 text-success shadow-[0_2px_0_hsl(var(--success)/.45)] hover:-translate-y-px hover:bg-success/15 active:translate-y-[1px] active:shadow-none',
    warning: 'border border-warning/45 bg-warning/15 text-[hsl(var(--warning-ink))] shadow-[0_2px_0_hsl(var(--warning)/.4)] hover:-translate-y-px hover:bg-warning/20 active:translate-y-[1px] active:shadow-none'
  };
  const sizes: Record<Size, string> = {
    sm: 'h-9 px-[14px] text-[13px]',
    md: 'h-11 px-[18px] text-[15px]',
    lg: 'h-12 px-6 text-base',
    icon: 'h-10 w-10'
  };
</script>

<button
  class={cn(
    'inline-flex items-center justify-center gap-2 whitespace-nowrap rounded-[5px] font-medium transition-[color,background-color,box-shadow,transform] focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background disabled:pointer-events-none disabled:opacity-45 select-none',
    variants[variant], sizes[size], className
  )}
  {...rest}
>
  {@render children?.()}
</button>
