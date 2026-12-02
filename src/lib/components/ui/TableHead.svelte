<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { HTMLThAttributes } from 'svelte/elements';
  import { cn } from '$lib/utils';

  type Props = HTMLThAttributes & {
    class?: string;
    children?: Snippet;
  };

  let { class: className = '', children, ...rest }: Props = $props();
</script>

<th
  class={cn(
    'h-9 whitespace-nowrap px-3 text-left align-middle text-xs font-medium text-muted-foreground',
    className,
  )}
  {...rest}
>
  {@render children?.()}
</th>
