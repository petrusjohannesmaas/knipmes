<script lang="ts">
  import { ChevronsUpDown } from '@lucide/svelte';
  import { onMount } from 'svelte';
  import { machineIdentity, type MachineIdentity } from '$lib/api';

  let identity = $state<MachineIdentity | null>(null);

  const hostname = $derived(identity?.hostname.trim() || 'Unknown host');
  const user = $derived(identity?.user.trim() || 'Unknown user');
  const initial = $derived(identity?.hostname.trim().charAt(0).toUpperCase() || '?');

  onMount(() => {
    void (async () => {
      try {
        identity = await machineIdentity();
      } catch {
        identity = null;
      }
    })();
  });
</script>

<!-- Only this machine exists for now, so the box has nothing to switch to yet. -->
<button
  type="button"
  class="flex w-full items-center gap-3 rounded-lg border border-sidebar-border bg-background/60 p-2 text-left transition-colors hover:bg-background/80 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-sidebar-ring/60"
  title={hostname}
  data-testid="machine-switcher"
>
  <span
    class="flex size-9 shrink-0 items-center justify-center rounded-md bg-primary text-sm font-semibold text-primary-foreground shadow-sm"
    aria-hidden="true"
    data-testid="machine-initial"
  >
    {initial}
  </span>
  <span class="min-w-0 flex-1">
    <span
      class="block truncate text-sm font-semibold leading-tight"
      data-testid="machine-hostname"
    >
      {hostname}
    </span>
    <span class="block truncate text-xs text-muted-foreground" data-testid="machine-user">
      {user}
    </span>
  </span>
  <ChevronsUpDown class="size-4 shrink-0 text-muted-foreground" aria-hidden="true" />
</button>
