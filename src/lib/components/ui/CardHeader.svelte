<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { HTMLAttributes } from 'svelte/elements';
  import { cn } from '$lib/utils';

  type Props = HTMLAttributes<HTMLDivElement> & {
    title?: string;
    description?: string;
    actions?: Snippet;
    class?: string;
    children?: Snippet;
  };

  let { title, description, actions, class: className = '', children, ...rest }: Props = $props();
</script>

<div class={cn('flex items-start justify-between gap-4 p-5', className)} {...rest}>
  <div class="min-w-0 space-y-1">
    {#if title}
      <h2 class="text-sm font-semibold leading-none tracking-tight">{title}</h2>
    {/if}
    {#if description}
      <p class="text-xs text-muted-foreground">{description}</p>
    {/if}
    {@render children?.()}
  </div>
  {#if actions}
    <div class="flex shrink-0 items-center gap-2">{@render actions()}</div>
  {/if}
</div>
