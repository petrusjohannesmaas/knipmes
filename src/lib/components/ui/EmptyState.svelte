<script lang="ts">
  import type { Component } from 'svelte';

  let {
    title,
    description,
    icon,
  }: { title: string; description?: string; icon?: Component } = $props();
</script>

<div class="flex flex-col items-center justify-center gap-2 px-6 py-12 text-center">
  {#if icon}
    {@const Icon = icon}
    <div class="mb-1 flex size-10 items-center justify-center rounded-full bg-muted text-muted-foreground">
      <Icon class="size-5" />
    </div>
  {/if}
  <p class="text-sm font-medium">{title}</p>
  {#if description}
    <p class="max-w-sm text-xs text-muted-foreground">{description}</p>
  {/if}
</div>
