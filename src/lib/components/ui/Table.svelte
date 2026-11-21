<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { HTMLAttributes } from 'svelte/elements';
  import { cn } from '$lib/utils';

  type Props = HTMLAttributes<HTMLDivElement> & {
    class?: string;
    children?: Snippet;
  };

  let { class: className = '', children, ...rest }: Props = $props();
</script>

<div class={cn('relative w-full overflow-x-auto', className)} {...rest}>
  <table class="w-full caption-bottom text-sm">
    {@render children?.()}
  </table>
</div>
