<script lang="ts">
  import { tools, type ToolId } from '$lib/tools';

  let { current, onselect }: { current: ToolId; onselect: (id: ToolId) => void } = $props();
</script>

<nav
  class="flex w-50 shrink-0 flex-col gap-1 border-r border-border bg-sidebar p-3"
  aria-label="Tools"
  data-testid="sidebar"
>
  {#each tools as tool (tool.id)}
    <button
      type="button"
      class="rounded-md px-3 py-2 text-left text-sm {current === tool.id
        ? 'bg-accent text-accent-foreground'
        : 'text-muted hover:bg-background hover:text-foreground'}"
      aria-current={current === tool.id ? 'page' : undefined}
      onclick={() => onselect(tool.id)}
    >
      {tool.title}
    </button>
  {/each}
</nav>
