<script lang="ts">
  import { Search, SearchX } from '@lucide/svelte';
  import ConfirmDialog from '$lib/components/ConfirmDialog.svelte';
  import PageHeader from '$lib/components/PageHeader.svelte';
  import Alert from '$lib/components/ui/Alert.svelte';
  import Badge from '$lib/components/ui/Badge.svelte';
  import Button from '$lib/components/ui/Button.svelte';
  import Card from '$lib/components/ui/Card.svelte';
  import EmptyState from '$lib/components/ui/EmptyState.svelte';
  import Input from '$lib/components/ui/Input.svelte';
  import Select from '$lib/components/ui/Select.svelte';
  import Table from '$lib/components/ui/Table.svelte';
  import TableBody from '$lib/components/ui/TableBody.svelte';
  import TableCell from '$lib/components/ui/TableCell.svelte';
  import TableHead from '$lib/components/ui/TableHead.svelte';
  import TableHeader from '$lib/components/ui/TableHeader.svelte';
  import TableRow from '$lib/components/ui/TableRow.svelte';
  import { cn } from '$lib/utils';
  import {
    listServices,
    serviceAction,
    type ServiceAction,
    type Scope,
    type ServiceUnit,
  } from '$lib/api';
  import { scopeLabel } from '$lib/scope';

  type StateChoice = 'all' | 'running' | 'stopped' | 'failed';

  let units = $state<ServiceUnit[]>([]);
  let listErrors = $state<string[]>([]);
  let nameFilter = $state('');
  let scopeChoice = $state<'all' | Scope>('all');
  let stateChoice = $state<StateChoice>('all');
  let confirming = $state<ServiceUnit | null>(null);
  let error = $state('');

  const running = $derived(units.filter((unit) => unit.active === 'active').length);
  const failed = $derived(units.filter((unit) => unit.active === 'failed').length);

  function matchesState(unit: ServiceUnit): boolean {
    if (stateChoice === 'running') return unit.active === 'active';
    if (stateChoice === 'failed') return unit.active === 'failed';
    if (stateChoice === 'stopped') return unit.active !== 'active' && unit.active !== 'failed';
    return true;
  }

  const shown = $derived.by(() => {
    const needle = nameFilter.trim().toLowerCase();
    return units.filter((unit) => {
      const matchesName = needle === '' || unit.name.toLowerCase().includes(needle);
      const matchesScope = scopeChoice === 'all' || unit.scope === scopeChoice;
      return matchesName && matchesScope && matchesState(unit);
    });
  });

  function chooseScope(event: Event) {
    const value = (event.currentTarget as HTMLSelectElement).value;
    scopeChoice = value === 'system' || value === 'user' ? value : 'all';
  }

  function chooseState(event: Event) {
    const value = (event.currentTarget as HTMLSelectElement).value;
    stateChoice =
      value === 'running' || value === 'stopped' || value === 'failed' ? value : 'all';
  }

  function dotClass(active: string): string {
    if (active === 'active') return 'bg-success';
    if (active === 'failed') return 'bg-destructive';
    if (active === 'activating' || active === 'deactivating' || active === 'reloading') {
      return 'bg-warning';
    }
    return 'bg-muted-foreground/40';
  }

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

<div class="flex flex-col gap-6">
  <PageHeader
    title="Services"
    description="Start, stop, enable or disable the system and user units on this machine."
  >
    {#snippet actions()}
      <Badge variant="success">{running} running</Badge>
      {#if failed > 0}
        <Badge variant="destructive">{failed} failed</Badge>
      {/if}
      <Badge variant="secondary">{units.length} units</Badge>
    {/snippet}
  </PageHeader>

  {#if error}
    <Alert variant="error" data-testid="service-error">{error}</Alert>
  {/if}

  {#if listErrors.length > 0}
    <Alert variant="warning" data-testid="service-errors">
      {#each listErrors as note}
        <p>{note}</p>
      {/each}
    </Alert>
  {/if}

  <Card class="overflow-hidden">
    <div class="flex flex-wrap items-center gap-2 border-b border-border p-4">
      <div class="relative min-w-0 flex-1 basis-56">
        <Search
          class="pointer-events-none absolute left-3 top-1/2 size-4 -translate-y-1/2 text-muted-foreground"
        />
        <Input
          class="pl-9"
          type="text"
          placeholder="Filter by name"
          aria-label="Filter services by name"
          data-testid="service-filter"
          bind:value={nameFilter}
        />
      </div>
      <Select
        class="w-full sm:w-36"
        aria-label="Filter services by state"
        value={stateChoice}
        onchange={chooseState}
      >
        <option value="all">All states</option>
        <option value="running">Running</option>
        <option value="stopped">Stopped</option>
        <option value="failed">Failed</option>
      </Select>
      <Select
        class="w-full sm:w-36"
        aria-label="Filter services by scope"
        data-testid="service-scope"
        value={scopeChoice}
        onchange={chooseScope}
      >
        <option value="all">All scopes</option>
        <option value="system">System</option>
        <option value="user">User</option>
      </Select>
      <p class="ml-auto pl-2 text-xs text-muted-foreground tabular-nums">
        {shown.length} of {units.length} shown
      </p>
    </div>

    {#if shown.length === 0}
      <EmptyState
        title="No services found"
        description="Try a different name, or choose another state or scope."
        icon={SearchX}
      />
    {:else}
      <Table>
        <TableHeader>
          <TableRow class="hover:bg-transparent">
            <TableHead class="pl-5">Unit</TableHead>
            <TableHead>State</TableHead>
            <TableHead>At boot</TableHead>
            <TableHead>Scope</TableHead>
            <TableHead class="pr-5 text-right">Actions</TableHead>
          </TableRow>
        </TableHeader>
        <TableBody>
          {#each shown as unit (`${unit.scope}:${unit.name}`)}
            <TableRow
              class={cn(unit.active === 'failed' && 'bg-destructive/5 hover:bg-destructive/10')}
              data-testid="service-row"
            >
              <TableCell class="pl-5 font-mono text-xs font-medium" data-testid="service-name"
                >{unit.name}</TableCell
              >
              <TableCell>
                <span class="inline-flex items-center gap-2">
                  <span class={cn('size-2 shrink-0 rounded-full', dotClass(unit.active))}></span>
                  <span
                    class={cn(
                      'text-xs',
                      unit.active === 'failed' ? 'font-medium text-destructive' : '',
                      unit.active !== 'active' && unit.active !== 'failed'
                        ? 'text-muted-foreground'
                        : '',
                    )}
                    data-testid="service-active">{unit.active}</span
                  >
                </span>
              </TableCell>
              <TableCell
                class={cn(
                  'text-xs',
                  unit.enabled === 'enabled' ? 'text-foreground' : 'text-muted-foreground',
                )}
                data-testid="service-enabled">{unit.enabled}</TableCell
              >
              <TableCell class="text-xs text-muted-foreground" data-testid="service-scope-cell"
                >{scopeLabel(unit.scope)}</TableCell
              >
              <TableCell class="pr-5">
                <div class="flex items-center justify-end gap-1.5">
                  {#if unit.active === 'active'}
                    <Button
                      variant="outline"
                      size="sm"
                      class="w-16 border-destructive/30 text-destructive hover:bg-destructive/10 hover:text-destructive"
                      data-testid="service-stop-button"
                      onclick={() => (confirming = unit)}
                    >
                      Stop
                    </Button>
                  {:else}
                    <Button
                      variant="outline"
                      size="sm"
                      class="w-16"
                      data-testid="service-start-button"
                      onclick={() => run(unit, 'start')}
                    >
                      Start
                    </Button>
                  {/if}
                  {#if unit.enabled === 'enabled'}
                    <Button
                      variant="ghost"
                      size="sm"
                      class="w-20"
                      data-testid="service-disable-button"
                      onclick={() => run(unit, 'disable')}
                    >
                      Disable
                    </Button>
                  {:else}
                    <Button
                      variant="ghost"
                      size="sm"
                      class="w-20"
                      data-testid="service-enable-button"
                      onclick={() => run(unit, 'enable')}
                    >
                      Enable
                    </Button>
                  {/if}
                </div>
              </TableCell>
            </TableRow>
          {/each}
        </TableBody>
      </Table>
    {/if}
  </Card>

  {#if confirming}
    <ConfirmDialog
      message={`Stop ${confirming.name}?`}
      confirmLabel="Stop"
      onconfirm={stop}
      oncancel={() => (confirming = null)}
    />
  {/if}
</div>
