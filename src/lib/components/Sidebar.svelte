<script lang="ts">
  import { Monitor, Moon, Sun, Wrench } from '@lucide/svelte';
  import MachineSwitcher from '$lib/components/MachineSwitcher.svelte';
  import { appearance } from '$lib/theme/appearance.svelte';
  import { appearanceTool, mainTools, type Tool, type ToolId } from '$lib/tools';
  import { cn } from '$lib/utils';

  let { current, onselect }: { current: ToolId; onselect: (id: ToolId) => void } = $props();

  const modes = [
    { id: 'light', label: 'Light', icon: Sun },
    { id: 'dark', label: 'Dark', icon: Moon },
    { id: 'system', label: 'System', icon: Monitor },
  ] as const;

  const SettingsIcon = appearanceTool.icon;

  function toolClass(tool: Tool, active: boolean): string {
    return cn(
      'group flex w-full items-center gap-3 rounded-lg px-3 py-2 text-left text-sm font-medium transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-sidebar-ring/60',
      active
        ? 'bg-sidebar-accent text-sidebar-accent-foreground shadow-sm'
        : 'text-muted-foreground hover:bg-sidebar-accent/60 hover:text-sidebar-accent-foreground',
    );
  }
</script>

<aside class="flex w-60 shrink-0 flex-col border-r border-sidebar-border bg-sidebar">
  <div class="shrink-0 border-b border-sidebar-border p-3">
    <MachineSwitcher />
  </div>

  <nav
    class="flex min-h-0 flex-1 flex-col gap-0.5 overflow-y-auto p-3"
    aria-label="Tools"
    data-testid="sidebar"
  >
    <p
      class="px-3 pb-1.5 pt-1 text-[11px] font-semibold uppercase tracking-wider text-muted-foreground"
    >
      Tools
    </p>
    {#each mainTools as tool (tool.id)}
      {@const Icon = tool.icon}
      <button
        type="button"
        class={toolClass(tool, current === tool.id)}
        aria-current={current === tool.id ? 'page' : undefined}
        data-testid="sidebar-tool"
        onclick={() => onselect(tool.id)}
      >
        <Icon
          class={cn(
            'size-4 shrink-0',
            current === tool.id ? 'text-primary' : 'text-muted-foreground',
          )}
        />
        <span class="truncate">{tool.title}</span>
      </button>
    {/each}

    <div class="my-2 h-px bg-sidebar-border"></div>

    <button
      type="button"
      class={toolClass(appearanceTool, current === appearanceTool.id)}
      aria-current={current === appearanceTool.id ? 'page' : undefined}
      data-testid="sidebar-tool"
      onclick={() => onselect(appearanceTool.id)}
    >
      <SettingsIcon
        class={cn(
          'size-4 shrink-0',
          current === appearanceTool.id ? 'text-primary' : 'text-muted-foreground',
        )}
      />
      <span class="truncate">{appearanceTool.title}</span>
    </button>
  </nav>

  <div class="shrink-0 border-t border-sidebar-border p-3">
    <div
      class="mb-3 flex items-center gap-3 rounded-lg border border-sidebar-border bg-background/60 p-2"
      data-testid="app-brand"
    >
      <div
        class="flex size-9 shrink-0 items-center justify-center rounded-md bg-primary text-primary-foreground shadow-sm"
      >
        <Wrench class="size-4" />
      </div>
      <div class="min-w-0">
        <p class="truncate text-sm font-semibold leading-tight">Knipmes</p>
        <p class="truncate text-xs text-muted-foreground">System tools</p>
      </div>
    </div>
    <p class="px-1 pb-2 text-[11px] font-semibold uppercase tracking-wider text-muted-foreground">
      Colour mode
    </p>
    <div
      class="grid grid-cols-3 gap-1 rounded-lg border border-sidebar-border bg-background/60 p-1"
      role="group"
      aria-label="Colour mode"
    >
      {#each modes as mode (mode.id)}
        {@const Icon = mode.icon}
        <button
          type="button"
          class={cn(
            'flex items-center justify-center rounded-md py-1.5 transition-colors',
            appearance.mode === mode.id
              ? 'bg-background text-foreground shadow-sm'
              : 'text-muted-foreground hover:bg-background/70 hover:text-foreground',
          )}
          aria-pressed={appearance.mode === mode.id}
          data-testid={`color-mode-${mode.id}`}
          title={mode.label}
          onclick={() => appearance.setMode(mode.id)}
        >
          <Icon class="size-4" />
          <span class="sr-only">{mode.label}</span>
        </button>
      {/each}
    </div>
  </div>
</aside>
