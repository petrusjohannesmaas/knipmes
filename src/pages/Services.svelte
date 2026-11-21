<script lang="ts">
  import { Search } from '@lucide/svelte';
  import ConfirmDialog from '$lib/components/ConfirmDialog.svelte';
  import PageHeader from '$lib/components/PageHeader.svelte';
  import Alert from '$lib/components/ui/Alert.svelte';
  import Badge from '$lib/components/ui/Badge.svelte';
  import Button from '$lib/components/ui/Button.svelte';
  import Card from '$lib/components/ui/Card.svelte';
  import CardContent from '$lib/components/ui/CardContent.svelte';
  import EmptyState from '$lib/components/ui/EmptyState.svelte';
  import Input from '$lib/components/ui/Input.svelte';
  import Select from '$lib/components/ui/Select.svelte';
  import Table from '$lib/components/ui/Table.svelte';
  import TableBody from '$lib/components/ui/TableBody.svelte';
  import TableCell from '$lib/components/ui/TableCell.svelte';
  import TableHead from '$lib/components/ui/TableHead.svelte';
  import TableHeader from '$lib/components/ui/TableHeader.svelte';
  import TableRow from '$lib/components/ui/TableRow.svelte';
  import {
    listServices,
    serviceAction,
    type ServiceAction,
    type Scope,
    type ServiceUnit,
  } from '$lib/api';
  import { scopeLabel } from '$lib/scope';

  let units = $state<ServiceUnit[]>([]);
  let listErrors = $state<string[]>([]);
  let nameFilter = $state('');
  let scopeChoice = $state<'all' | Scope>('all');
  let confirming = $state<ServiceUnit | null>(null);
  let error = $state('');

  const shown = $derived.by(() => {
    const needle = nameFilter.trim().toLowerCase();
    return units.filter((unit) => {
      const matchesName = needle === '' || unit.name.toLowerCase().includes(needle);
      const matchesScope = scopeChoice === 'all' || unit.scope === scopeChoice;
      return matchesName && matchesScope;
    });
  });

  function chooseScope(event: Event) {
    const value = (event.currentTarget as HTMLSelectElement).value;
    scopeChoice = value === 'system' || value === 'user' ? value : 'all';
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
      <Badge variant="secondary">{shown.length} of {units.length} shown</Badge>
      <Badge variant="outline">
        {scopeChoice === 'all' ? 'All scopes' : scopeLabel(scopeChoice)}
      </Badge>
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
      <div class="relative min-w-0 flex-1 sm:max-w-xs">
        <Search
          class="pointer-events-none absolute left-2.5 top-1/2 size-4 -translate-y-1/2 text-muted-foreground"
        />
        <Input
          class="pl-8"
          type="text"
          placeholder="Filter by name"
          aria-label="Filter services by name"
          data-testid="service-filter"
          bind:value={nameFilter}
        />
      </div>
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
    </div>

    <CardContent class="p-0">
      {#if shown.length === 0}
        <EmptyState
          title="No services found"
          description="Try a different name or choose another scope."
        />
      {:else}
        <Table>
          <TableHeader class="bg-muted/40">
            <TableRow class="hover:bg-transparent">
              <TableHead>Name</TableHead>
              <TableHead>Scope</TableHead>
              <TableHead>Active</TableHead>
              <TableHead>Enabled</TableHead>
              <TableHead class="text-right">Actions</TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            {#each shown as unit (`${unit.scope}:${unit.name}`)}
              <TableRow data-testid="service-row">
                <TableCell class="font-mono text-xs" data-testid="service-name">{unit.name}</TableCell>
                <TableCell data-testid="service-scope-cell"><Badge variant="outline">{scopeLabel(unit.scope)}</Badge></TableCell>
                <TableCell data-testid="service-active"><Badge variant={unit.active === 'active' ? 'success' : 'outline'}>{unit.active}</Badge></TableCell>
                <TableCell data-testid="service-enabled"><Badge variant={unit.enabled === 'enabled' ? 'success' : 'outline'}>{unit.enabled}</Badge></TableCell>
                <TableCell>
                  <div class="flex items-center justify-end gap-2">
                    {#if unit.active === 'active'}
                      <Button
                        variant="destructive"
                        size="sm"
                        data-testid="service-stop-button"
                        onclick={() => (confirming = unit)}
                      >
                        Stop
                      </Button>
                    {:else}
                      <Button
                        variant="outline"
                        size="sm"
                        data-testid="service-start-button"
                        onclick={() => run(unit, 'start')}
                      >
                        Start
                      </Button>
                    {/if}
                    {#if unit.enabled === 'enabled'}
                      <Button
                        variant="outline"
                        size="sm"
                        data-testid="service-disable-button"
                        onclick={() => run(unit, 'disable')}
                      >
                        Disable
                      </Button>
                    {:else}
                      <Button
                        variant="outline"
                        size="sm"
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
    </CardContent>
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
