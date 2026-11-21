<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { HTMLAttributes } from 'svelte/elements';
  import {
    CircleCheck,
    CircleExclamationPoint,
    Info,
    TriangleExclamationPoint,
  } from '@lucide/svelte';
  import { cn } from '$lib/utils';

  type Variant = 'error' | 'warning' | 'success' | 'info';

  type Props = HTMLAttributes<HTMLDivElement> & {
    variant?: Variant;
    class?: string;
    children?: Snippet;
  };

  let { variant = 'info', class: className = '', children, ...rest }: Props = $props();

  const styles: Record<Variant, string> = {
    error: 'border-destructive/25 bg-destructive/10 text-destructive',
    warning: 'border-warning/25 bg-warning/10 text-warning',
    success: 'border-success/25 bg-success/10 text-success',
    info: 'border-border bg-muted/40 text-foreground',
  };

  const icons = {
    error: CircleExclamationPoint,
    warning: TriangleExclamationPoint,
    success: CircleCheck,
    info: Info,
  };

  const Icon = $derived(icons[variant]);
</script>

<div
  role={variant === 'error' ? 'alert' : 'status'}
  class={cn('flex items-start gap-2.5 rounded-lg border px-3.5 py-3 text-sm', styles[variant], className)}
  {...rest}
>
  <Icon class="mt-0.5 size-4 shrink-0" />
  <div class="min-w-0 space-y-1">{@render children?.()}</div>
</div>
