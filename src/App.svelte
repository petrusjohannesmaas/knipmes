<script lang="ts">
  import Sidebar from '$lib/components/Sidebar.svelte';
  import type { ToolId } from '$lib/tools';
  import NetworkInfo from './pages/NetworkInfo.svelte';
  import Ping from './pages/Ping.svelte';
  import Processes from './pages/Processes.svelte';
  import Services from './pages/Services.svelte';
  import Timers from './pages/Timers.svelte';
  import Toolchains from './pages/Toolchains.svelte';

  const pages = {
    ping: Ping,
    processes: Processes,
    network: NetworkInfo,
    services: Services,
    toolchains: Toolchains,
    timers: Timers,
  };

  let current = $state<ToolId>('ping');
  const Page = $derived(pages[current]);
</script>

<div class="flex h-screen" data-testid="app-shell">
  <Sidebar {current} onselect={(id) => (current = id)} />
  <main class="min-w-0 flex-1 overflow-y-auto p-8" data-testid="content-panel">
    <Page />
  </main>
</div>
