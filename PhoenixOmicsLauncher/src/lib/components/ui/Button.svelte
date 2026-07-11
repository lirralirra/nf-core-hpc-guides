<script lang="ts" module>
  export type Variant = 'default' | 'secondary' | 'outline' | 'ghost' | 'destructive' | 'success';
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
    default: 'bg-[#257D7A] text-white hover:bg-[#1D6765] shadow-sm',
    secondary: 'bg-secondary text-secondary-foreground hover:bg-secondary/80',
    outline: 'border border-border bg-transparent hover:bg-accent hover:text-accent-foreground',
    ghost: 'hover:bg-accent hover:text-accent-foreground',
    destructive: 'bg-destructive text-destructive-foreground hover:bg-destructive/90',
    success: 'bg-[#3D9F3C] text-white hover:bg-[#2F7D31]'
  };
  const sizes: Record<Size, string> = {
    sm: 'h-[34px] px-3 text-xs',
    md: 'h-10 px-4 text-sm',
    lg: 'h-11 px-6 text-base',
    icon: 'h-10 w-10'
  };
</script>

<button
  class={cn(
    'inline-flex items-center justify-center gap-2 whitespace-nowrap rounded-[5px] font-medium transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background disabled:pointer-events-none disabled:opacity-45 select-none',
    variants[variant], sizes[size], className
  )}
  {...rest}
>
  {@render children?.()}
</button>
