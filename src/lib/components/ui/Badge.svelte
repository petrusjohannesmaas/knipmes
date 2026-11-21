<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { HTMLAttributes } from 'svelte/elements';
  import { cn } from '$lib/utils';

  type Variant = 'default' | 'secondary' | 'outline' | 'success' | 'warning' | 'destructive';

  type Props = HTMLAttributes<HTMLSpanElement> & {
    variant?: Variant;
    class?: string;
    children?: Snippet;
  };

  let { variant = 'default', class: className = '', children, ...rest }: Props = $props();

  const variants: Record<Variant, string> = {
    default: 'border-transparent bg-primary text-primary-foreground',
    secondary: 'border-transparent bg-secondary text-secondary-foreground',
    outline: 'border-border text-foreground',
    success: 'border-success/20 bg-success/10 text-success',
    warning: 'border-warning/20 bg-warning/10 text-warning',
    destructive: 'border-destructive/20 bg-destructive/10 text-destructive',
  };
</script>

<span
  class={cn(
    'inline-flex h-5 items-center gap-1 rounded-md border px-2 text-[11px] font-medium leading-none',
    variants[variant],
    className,
  )}
  {...rest}
>
  {@render children?.()}
</span>
