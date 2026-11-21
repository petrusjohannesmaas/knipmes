<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { HTMLAttributes } from 'svelte/elements';
  import { cn } from '$lib/utils';

  type Props = HTMLAttributes<HTMLTableRowElement> & {
    class?: string;
    children?: Snippet;
  };

  let { class: className = '', children, ...rest }: Props = $props();
</script>

<tr
  class={cn(
    'border-b border-border/60 transition-colors hover:bg-muted/40 data-[selected=true]:bg-muted/60',
    className,
  )}
  {...rest}
>
  {@render children?.()}
</tr>
