<script lang="ts">
  import { cn } from '$lib/utils';

  // A thin horizontal bar, like the meters in top or htop. `value` is a
  // fraction from 0 to 1; anything outside is clamped.
  let {
    value,
    tone = 'primary',
    class: className = '',
  }: { value: number; tone?: 'primary' | 'warning' | 'destructive'; class?: string } = $props();

  const width = $derived(`${Math.round(Math.min(1, Math.max(0, value)) * 100)}%`);

  const tones = {
    primary: 'bg-primary',
    warning: 'bg-warning',
    destructive: 'bg-destructive',
  };
</script>

<span
  class={cn('block h-1 w-full overflow-hidden rounded-full bg-muted', className)}
  aria-hidden="true"
>
  <span class={cn('block h-full rounded-full', tones[tone])} style:width></span>
</span>
