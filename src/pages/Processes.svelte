<script lang="ts">
  import { List, ListFilter, RotateCw, Search, SearchX, X } from '@lucide/svelte';
  import ConfirmDialog from '$lib/components/ConfirmDialog.svelte';
  import PageHeader from '$lib/components/PageHeader.svelte';
  import Alert from '$lib/components/ui/Alert.svelte';
  import Badge from '$lib/components/ui/Badge.svelte';
  import Button from '$lib/components/ui/Button.svelte';
  import Card from '$lib/components/ui/Card.svelte';
  import CardContent from '$lib/components/ui/CardContent.svelte';
  import CardHeader from '$lib/components/ui/CardHeader.svelte';
  import EmptyState from '$lib/components/ui/EmptyState.svelte';
  import Input from '$lib/components/ui/Input.svelte';
  import Stat from '$lib/components/ui/Stat.svelte';
  import Table from '$lib/components/ui/Table.svelte';
  import TableBody from '$lib/components/ui/TableBody.svelte';
  import TableCell from '$lib/components/ui/TableCell.svelte';
  import TableHead from '$lib/components/ui/TableHead.svelte';
  import TableHeader from '$lib/components/ui/TableHeader.svelte';
  import TableRow from '$lib/components/ui/TableRow.svelte';
  import { dateText } from '$lib/dates';
  import {
    inspectProcess,
    killProcess,
    listProcesses,
    reniceProcess,
    type ProcessDetail,
    type ProcessRow,
  } from '$lib/api';

  let rows = $state<ProcessRow[]>([]);
  let search = $state('');
  let error = $state('');
  let confirming = $state<{ row: ProcessRow; force: boolean } | null>(null);
  let niceDrafts = $state<Record<number, string>>({});
  let detail = $state<ProcessDetail | null>(null);

  const shown = $derived.by(() => {
    const needle = search.trim().toLowerCase();
    if (needle === '') return rows;
    return rows.filter(
      (row) =>
        row.name.toLowerCase().includes(needle) ||
        row.command_line.toLowerCase().includes(needle),
    );
  });

  async function load() {
    try {
      rows = await listProcesses();
    } catch (problem) {
      error = String(problem);
    }
  }

  async function confirm() {
    if (!confirming) return;
    const { row, force } = confirming;
    confirming = null;
    error = '';
    try {
      await killProcess(row.pid, force);
      await load();
    } catch (problem) {
      error = String(problem);
    }
  }

  async function applyNice(row: ProcessRow) {
    const draft = niceDrafts[row.pid];
    const nice = draft === undefined || draft === '' ? row.nice : Number(draft);
    error = '';
    try {
      await reniceProcess(row.pid, nice);
      delete niceDrafts[row.pid];
      await load();
    } catch (problem) {
      error = String(problem);
    }
  }

  async function inspectRow(row: ProcessRow) {
    error = '';
    try {
      detail = await inspectProcess(row.pid);
    } catch (problem) {
      error = String(problem);
    }
  }

  $effect(() => {
    load();
    const timer = setInterval(load, 5_000);
    return () => clearInterval(timer);
  });
</script>

<div class="flex flex-col gap-6">
  <PageHeader
    title="Processes"
    description="Every process on this machine, with controls to kill, renice and inspect."
  >
    {#snippet actions()}
      <Badge variant="secondary" data-testid="process-count">{rows.length} processes</Badge>
    {/snippet}
  </PageHeader>

  {#if error}
    <Alert variant="error" data-testid="process-error">{error}</Alert>
  {/if}

  <div class="grid gap-3 sm:grid-cols-3">
    <Stat label="Total processes" value={rows.length} hint="Loaded from the system" icon={List} />
    <Stat
      label="Showing"
      value={shown.length}
      hint="After the search filter"
      icon={ListFilter}
    />
    <Stat
      label="Search active"
      value={search.trim() === '' ? 'No' : 'Yes'}
      hint="Filters name and command line"
      icon={Search}
    />
  </div>

  <div class="grid items-start gap-6 xl:grid-cols-[minmax(0,1fr)_22rem]">
    <Card class="min-w-0 overflow-hidden">
      <div class="flex flex-wrap items-center gap-3 border-b border-border p-4">
        <div class="relative min-w-0 flex-1 basis-64">
          <Search
            class="pointer-events-none absolute left-3 top-1/2 size-4 -translate-y-1/2 text-muted-foreground"
          />
          <Input
            class="pl-9"
            type="text"
            placeholder="Search name or command line"
            aria-label="Search processes"
            data-testid="process-search"
            bind:value={search}
          />
        </div>
        <p class="flex items-center gap-1.5 text-xs text-muted-foreground">
          <RotateCw class="size-3.5" />
          Auto refresh every 5 seconds
        </p>
      </div>

      {#if shown.length === 0 && !error}
        <EmptyState
          title={search.trim() === '' ? 'No processes' : 'No processes match'}
          description={search.trim() === ''
            ? 'The system returned an empty list.'
            : 'Change or clear the search to see the full list.'}
          icon={SearchX}
        />
      {:else}
        <Table>
          <TableHeader>
            <TableRow class="hover:bg-transparent">
              <TableHead>Name</TableHead>
              <TableHead>PID</TableHead>
              <TableHead>User</TableHead>
              <TableHead>CPU %</TableHead>
              <TableHead>Memory MB</TableHead>
              <TableHead>Nice</TableHead>
              <TableHead class="text-right">Actions</TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            {#each shown as row (row.pid)}
              <TableRow data-testid="process-row">
                <TableCell class="font-medium" data-testid="process-name">{row.name}</TableCell>
                <TableCell class="font-mono text-xs text-muted-foreground" data-testid="process-pid"
                  >{row.pid}</TableCell
                >
                <TableCell class="text-muted-foreground" data-testid="process-user"
                  >{row.user}</TableCell
                >
                <TableCell class="font-mono tabular-nums" data-testid="process-cpu"
                  >{row.cpu.toFixed(1)}</TableCell
                >
                <TableCell class="font-mono tabular-nums" data-testid="process-memory"
                  >{(row.memory_bytes / 1_048_576).toFixed(1)}</TableCell
                >
                <TableCell class="font-mono tabular-nums" data-testid="process-nice"
                  >{row.nice}</TableCell
                >
                <TableCell>
                  <div class="flex flex-wrap items-center justify-end gap-1.5">
                    <Button
                      variant="outline"
                      size="sm"
                      data-testid="kill-button"
                      onclick={() => (confirming = { row, force: false })}
                    >
                      Kill
                    </Button>
                    <Button
                      variant="ghost"
                      size="sm"
                      class="text-destructive hover:bg-destructive/10 hover:text-destructive"
                      data-testid="force-kill-button"
                      onclick={() => (confirming = { row, force: true })}
                    >
                      Force kill
                    </Button>
                    <input
                      class="h-8 w-16 rounded-md border border-input bg-background px-2 py-1 text-center font-mono text-xs shadow-sm focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring/50"
                      type="number"
                      min="-20"
                      max="19"
                      aria-label={`Nice value for ${row.name}`}
                      data-testid="nice-input"
                      value={niceDrafts[row.pid] ?? String(row.nice)}
                      oninput={(event) => (niceDrafts[row.pid] = event.currentTarget.value)}
                    />
                    <Button
                      variant="secondary"
                      size="sm"
                      data-testid="apply-nice-button"
                      onclick={() => applyNice(row)}
                    >
                      Apply
                    </Button>
                    <Button
                      variant="outline"
                      size="sm"
                      data-testid="inspect-button"
                      onclick={() => inspectRow(row)}
                    >
                      Inspect
                    </Button>
                  </div>
                </TableCell>
              </TableRow>
            {/each}
          </TableBody>
        </Table>
      {/if}
    </Card>

    {#if detail}
      <Card class="min-w-0 xl:sticky xl:top-6" data-testid="inspect-panel">
        <CardHeader>
          {#snippet actions()}
            <Button
              variant="outline"
              size="sm"
              data-testid="inspect-close-button"
              onclick={() => (detail = null)}
            >
              <X />
              Close
            </Button>
          {/snippet}
          <h2 class="truncate text-sm font-semibold leading-none tracking-tight" data-testid="inspect-name">
            {detail.name}
          </h2>
          <p class="text-xs text-muted-foreground">
            PID <span class="font-mono">{detail.pid}</span>
          </p>
        </CardHeader>
        <CardContent class="p-0">
          <dl class="border-t border-border text-sm">
            <div class="flex items-start justify-between gap-4 border-b border-border/60 px-5 py-2.5">
              <dt class="text-xs text-muted-foreground">Command line</dt>
              <dd
                class="min-w-0 break-all text-right font-mono text-xs"
                data-testid="inspect-command-line">{detail.command_line}</dd
              >
            </div>
            <div class="flex items-center justify-between gap-4 border-b border-border/60 px-5 py-2.5">
              <dt class="text-xs text-muted-foreground">User</dt>
              <dd data-testid="inspect-user">{detail.user}</dd>
            </div>
            <div class="flex items-center justify-between gap-4 border-b border-border/60 px-5 py-2.5">
              <dt class="text-xs text-muted-foreground">PID</dt>
              <dd class="font-mono" data-testid="inspect-pid">{detail.pid}</dd>
            </div>
            <div class="flex items-center justify-between gap-4 border-b border-border/60 px-5 py-2.5">
              <dt class="text-xs text-muted-foreground">Parent PID</dt>
              <dd class="font-mono" data-testid="inspect-ppid">{detail.ppid}</dd>
            </div>
            <div class="flex items-center justify-between gap-4 border-b border-border/60 px-5 py-2.5">
              <dt class="text-xs text-muted-foreground">State</dt>
              <dd data-testid="inspect-state"><Badge variant="secondary">{detail.state}</Badge></dd>
            </div>
            <div class="flex items-center justify-between gap-4 border-b border-border/60 px-5 py-2.5">
              <dt class="text-xs text-muted-foreground">CPU %</dt>
              <dd class="font-mono tabular-nums" data-testid="inspect-cpu">{detail.cpu.toFixed(1)}</dd>
            </div>
            <div class="flex items-center justify-between gap-4 border-b border-border/60 px-5 py-2.5">
              <dt class="text-xs text-muted-foreground">Memory MB</dt>
              <dd class="font-mono tabular-nums" data-testid="inspect-memory">{(detail.memory_bytes / 1_048_576).toFixed(1)}</dd>
            </div>
            <div class="flex items-center justify-between gap-4 border-b border-border/60 px-5 py-2.5">
              <dt class="text-xs text-muted-foreground">Nice</dt>
              <dd class="font-mono tabular-nums" data-testid="inspect-nice">{detail.nice}</dd>
            </div>
            <div class="flex items-center justify-between gap-4 border-b border-border/60 px-5 py-2.5">
              <dt class="text-xs text-muted-foreground">Started</dt>
              <dd class="text-right font-mono text-xs" data-testid="inspect-start-time">{dateText(new Date(detail.start_time * 1_000))}</dd>
            </div>
            <div class="flex items-center justify-between gap-4 px-5 py-2.5">
              <dt class="text-xs text-muted-foreground">Threads</dt>
              <dd class="font-mono tabular-nums" data-testid="inspect-threads">{detail.threads}</dd>
            </div>
          </dl>
        </CardContent>
      </Card>
    {/if}
  </div>

  {#if confirming}
    <ConfirmDialog
      message={`${confirming.force ? 'Force kill' : 'Kill'} ${confirming.row.name} (PID ${confirming.row.pid})?`}
      confirmLabel={confirming.force ? 'Force kill' : 'Kill'}
      onconfirm={confirm}
      oncancel={() => (confirming = null)}
    />
  {/if}
</div>
