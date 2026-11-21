<script lang="ts">
  import type { AppTheme } from '$lib/theme/types';

  let { theme, class: className = '' }: { theme: AppTheme; class?: string } = $props();

  const colors = $derived(theme.preview);
</script>

<div
  class="flex h-20 overflow-hidden rounded-lg border border-border/70 {className}"
  aria-hidden="true"
  style:background={colors.background}
>
  <div class="flex flex-1 flex-col justify-between p-2.5">
    <div class="flex items-center gap-1.5">
      <span class="h-1.5 w-10 rounded-full" style:background={colors.foreground}></span>
      <span class="h-1.5 w-5 rounded-full opacity-40" style:background={colors.foreground}></span>
    </div>
    <div class="flex items-end gap-1.5">
      <span
        class="h-8 w-16 rounded-md shadow-sm"
        style:background={colors.card}
      ></span>
      <span class="h-5 flex-1 rounded-md" style:background={colors.accent}></span>
      <span class="h-2.5 w-6 rounded-full opacity-30" style:background={colors.foreground}></span>
    </div>
  </div>
</div>
