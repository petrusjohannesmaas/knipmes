<script lang="ts">
  import { TriangleExclamationPoint } from '@lucide/svelte';
  import { toolchains, type Installed, type Toolchain } from '$lib/api';

  let rows = $state<Toolchain[]>([]);
  let error = $state('');

  function installedText(installed: Installed): string {
    return installed.state === 'Version' ? installed.version : 'Not installed';
  }

  $effect(() => {
    toolchains()
      .then((list) => {
        rows = list;
      })
      .catch((problem) => {
        error = String(problem);
      });
  });
</script>

<div class="flex flex-col gap-4">
  <h1 class="text-2xl font-semibold tracking-tight">Toolchains</h1>

  {#if error}
    <p class="text-sm text-red-600" role="alert" data-testid="toolchain-error">{error}</p>
  {/if}

  <table class="w-full text-left text-sm">
    <thead class="text-muted">
      <tr>
        <th class="py-1 font-medium">Language</th>
        <th class="font-medium">Installed</th>
        <th class="font-medium">Latest</th>
        <th class="font-medium">Status</th>
      </tr>
    </thead>
    <tbody>
      {#each rows as row (row.name)}
        <tr data-testid="toolchain-row">
          <td class="py-0.5 font-mono" data-testid="toolchain-name">{row.name}</td>
          <td class="font-mono" data-testid="toolchain-installed">{installedText(row.installed)}</td>
          <td class="font-mono" data-testid="toolchain-latest">{row.latest ?? 'unknown'}</td>
          <td data-testid="toolchain-status">
            {#if row.installed.state === 'NotInstalled'}
              <!-- nothing to compare -->
            {:else if row.latest === null}
              could not check latest
            {:else if row.warn}
              <span class="flex items-center gap-1 text-amber-600">
                <TriangleExclamationPoint size={14} />
                Update available
              </span>
            {:else}
              Up to date
            {/if}
          </td>
        </tr>
      {/each}
    </tbody>
  </table>
</div>
