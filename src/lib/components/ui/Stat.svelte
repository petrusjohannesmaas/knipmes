<script lang="ts">
  import type { Component } from 'svelte';
  import { cn } from '$lib/utils';

  let {
    label,
    value,
    hint,
    icon,
    class: className = '',
  }: {
    label: string;
    value: string | number;
    hint?: string;
    icon?: Component;
    class?: string;
  } = $props();
</script>

<div class={cn('rounded-xl border border-border bg-card p-4 shadow-sm', className)}>
  <div class="flex items-center justify-between gap-2">
    <p class="text-[11px] font-semibold uppercase tracking-wider text-muted-foreground">
      {label}
    </p>
    {#if icon}
      {@const Icon = icon}
      <Icon class="size-4 shrink-0 text-muted-foreground" />
    {/if}
  </div>
  <p class="mt-2 truncate text-2xl font-semibold tracking-tight tabular-nums">{value}</p>
  {#if hint}
    <p class="mt-1 truncate text-xs text-muted-foreground">{hint}</p>
  {/if}
</div>
