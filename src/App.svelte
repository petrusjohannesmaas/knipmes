<script lang="ts">
  import { onMount } from 'svelte';
  import Sidebar from '$lib/components/Sidebar.svelte';
  import { appearance } from '$lib/theme/appearance.svelte';
  import type { ToolId } from '$lib/tools';
  import Appearance from './pages/Appearance.svelte';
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
    appearance: Appearance,
  };

  let current = $state<ToolId>('ping');
  const Page = $derived(pages[current]);

  onMount(() => {
    void appearance.init();
  });
</script>

<div class="flex h-screen bg-background" data-testid="app-shell">
  <Sidebar {current} onselect={(id) => (current = id)} />
  <main class="min-w-0 flex-1 overflow-y-auto" data-testid="content-panel">
    <div class="mx-auto w-full max-w-6xl p-6 lg:p-8">
      <Page />
    </div>
  </main>
</div>
