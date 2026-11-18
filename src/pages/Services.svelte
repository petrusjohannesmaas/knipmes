<script lang="ts">
  import ConfirmDialog from '$lib/components/ConfirmDialog.svelte';
  import {
    listServices,
    serviceAction,
    type ServiceAction,
    type ServiceScope,
    type ServiceUnit,
  } from '$lib/api';

  let units = $state<ServiceUnit[]>([]);
  let listErrors = $state<string[]>([]);
  let nameFilter = $state('');
  let scopeChoice = $state<'all' | ServiceScope>('all');
  let confirming = $state<ServiceUnit | null>(null);
  let error = $state('');

  function scopeLabel(scope: ServiceScope): string {
    return scope === 'system' ? 'System' : 'User';
  }

  const shown = $derived.by(() => {
    const needle = nameFilter.trim().toLowerCase();
    return units.filter((unit) => {
      const matchesName = needle === '' || unit.name.toLowerCase().includes(needle);
      const matchesScope = scopeChoice === 'all' || unit.scope === scopeChoice;
      return matchesName && matchesScope;
    });
  });

  async function load() {
    try {
      const list = await listServices();
      units = list.units;
      listErrors = list.errors;
    } catch (problem) {
      listErrors = [String(problem)];
    }
  }

  async function run(unit: ServiceUnit, action: ServiceAction) {
    error = '';
    try {
      const state = await serviceAction(unit.scope, unit.name, action);
      units = units.map((row) =>
        row.name === unit.name && row.scope === unit.scope ? { ...row, ...state } : row,
      );
    } catch (problem) {
      error = String(problem);
    }
  }

  async function stop() {
    if (!confirming) return;
    const unit = confirming;
    confirming = null;
    await run(unit, 'stop');
  }

  $effect(() => {
    load();
  });
</script>

<div class="flex flex-col gap-4">
  <h1 class="text-2xl font-semibold tracking-tight">Services</h1>

  {#if error}
    <p class="text-sm text-red-600" role="alert" data-testid="service-error">{error}</p>
  {/if}

  <div class="flex gap-3">
    <input
      class="min-w-0 flex-1 rounded-md border border-border bg-background px-3 py-2 text-sm"
      type="text"
      placeholder="Filter by name"
      aria-label="Filter services by name"
      data-testid="service-filter"
      bind:value={nameFilter}
    />
    <select
      class="rounded-md border border-border bg-background px-3 py-2 text-sm"
      aria-label="Filter services by scope"
      data-testid="service-scope"
      bind:value={scopeChoice}
    >
      <option value="all">All scopes</option>
      <option value="system">System</option>
      <option value="user">User</option>
    </select>
  </div>

  {#if listErrors.length > 0}
    <div class="flex flex-col gap-1 text-sm text-muted" data-testid="service-errors">
      {#each listErrors as note}
        <p>{note}</p>
      {/each}
    </div>
  {/if}

  <table class="w-full text-left text-sm">
    <thead class="text-muted">
      <tr>
        <th class="py-1 font-medium">Name</th>
        <th class="font-medium">Scope</th>
        <th class="font-medium">Active</th>
        <th class="font-medium">Enabled</th>
        <th class="font-medium">Actions</th>
      </tr>
    </thead>
    <tbody>
      {#each shown as unit (`${unit.scope}:${unit.name}`)}
        <tr data-testid="service-row">
          <td class="py-0.5 font-mono" data-testid="service-name">{unit.name}</td>
          <td data-testid="service-scope-cell">{scopeLabel(unit.scope)}</td>
          <td data-testid="service-active">{unit.active}</td>
          <td data-testid="service-enabled">{unit.enabled}</td>
          <td class="flex gap-2 py-1">
            {#if unit.active === 'active'}
              <button
                class="rounded-md border border-border px-2 py-1 text-xs"
                type="button"
                data-testid="service-stop-button"
                onclick={() => (confirming = unit)}
              >
                Stop
              </button>
            {:else}
              <button
                class="rounded-md border border-border px-2 py-1 text-xs"
                type="button"
                data-testid="service-start-button"
                onclick={() => run(unit, 'start')}
              >
                Start
              </button>
            {/if}
            {#if unit.enabled === 'enabled'}
              <button
                class="rounded-md border border-border px-2 py-1 text-xs"
                type="button"
                data-testid="service-disable-button"
                onclick={() => run(unit, 'disable')}
              >
                Disable
              </button>
            {:else}
              <button
                class="rounded-md border border-border px-2 py-1 text-xs"
                type="button"
                data-testid="service-enable-button"
                onclick={() => run(unit, 'enable')}
              >
                Enable
              </button>
            {/if}
          </td>
        </tr>
      {/each}
    </tbody>
  </table>

  {#if confirming}
    <ConfirmDialog
      message={`Stop ${confirming.name}?`}
      confirmLabel="Stop"
      onconfirm={stop}
      oncancel={() => (confirming = null)}
    />
  {/if}
</div>
