<script lang="ts">
  import { RotateCw, Search, SearchX, X } from '@lucide/svelte';
  import ConfirmDialog from '$lib/components/ConfirmDialog.svelte';
  import PageHeader from '$lib/components/PageHeader.svelte';
  import Alert from '$lib/components/ui/Alert.svelte';
  import Badge from '$lib/components/ui/Badge.svelte';
  import Button from '$lib/components/ui/Button.svelte';
  import Card from '$lib/components/ui/Card.svelte';
  import EmptyState from '$lib/components/ui/EmptyState.svelte';
  import Input from '$lib/components/ui/Input.svelte';
  import Meter from '$lib/components/ui/Meter.svelte';
  import Table from '$lib/components/ui/Table.svelte';
  import TableBody from '$lib/components/ui/TableBody.svelte';
  import TableCell from '$lib/components/ui/TableCell.svelte';
  import TableHead from '$lib/components/ui/TableHead.svelte';
  import TableHeader from '$lib/components/ui/TableHeader.svelte';
  import TableRow from '$lib/components/ui/TableRow.svelte';
  import { dateText } from '$lib/dates';
  import { cn } from '$lib/utils';
  import {
    inspectProcess,
    killProcess,
    listProcesses,
    reniceProcess,
    type ProcessDetail,
    type ProcessRow,
  } from '$lib/api';

  type SortKey = 'cpu' | 'memory' | 'pid';

  const sorts: { id: SortKey; label: string }[] = [
    { id: 'cpu', label: 'CPU' },
    { id: 'memory', label: 'Memory' },
    { id: 'pid', label: 'PID' },
  ];

  let rows = $state<ProcessRow[]>([]);
  let search = $state('');
  let sortKey = $state<SortKey>('cpu');
  let error = $state('');
  let confirming = $state<{ row: ProcessRow; force: boolean } | null>(null);
  let niceDrafts = $state<Record<number, string>>({});
  let detail = $state<ProcessDetail | null>(null);

  const shown = $derived.by(() => {
    const needle = search.trim().toLowerCase();
    const matching =
      needle === ''
        ? rows
        : rows.filter(
            (row) =>
              row.name.toLowerCase().includes(needle) ||
              row.command_line.toLowerCase().includes(needle),
          );
    const sorted = [...matching];
    if (sortKey === 'cpu') sorted.sort((a, b) => b.cpu - a.cpu || a.pid - b.pid);
    if (sortKey === 'memory') {
      sorted.sort((a, b) => b.memory_bytes - a.memory_bytes || a.pid - b.pid);
    }
    if (sortKey === 'pid') sorted.sort((a, b) => a.pid - b.pid);
    return sorted;
  });

  // Memory bars are relative to the largest process in the list, so the
  // biggest one fills its bar and the rest compare against it.
  const largestMemory = $derived(Math.max(1, ...rows.map((row) => row.memory_bytes)));
  const totalCpu = $derived(rows.reduce((sum, row) => sum + row.cpu, 0));
  const totalMemory = $derived(rows.reduce((sum, row) => sum + row.memory_bytes, 0));

  function megabytes(bytes: number): string {
    return (bytes / 1_048_576).toFixed(1);
  }

  function cpuTone(cpu: number): 'primary' | 'warning' | 'destructive' {
    if (cpu >= 80) return 'destructive';
    if (cpu >= 40) return 'warning';
    return 'primary';
  }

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

  <Card class="min-w-0 overflow-hidden">
    <div class="flex flex-wrap items-center gap-x-4 gap-y-3 border-b border-border p-4">
      <div class="relative min-w-0 flex-1 basis-60">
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
      <div
        class="flex items-center gap-0.5 rounded-lg border border-border bg-muted/40 p-0.5"
        role="group"
        aria-label="Sort processes by"
      >
        <span class="px-2 text-xs text-muted-foreground">Sort by</span>
        {#each sorts as sort (sort.id)}
          <button
            type="button"
            class={cn(
              'rounded-md px-2.5 py-1 text-xs font-medium transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring/60',
              sortKey === sort.id
                ? 'bg-card text-foreground shadow-sm'
                : 'text-muted-foreground hover:text-foreground',
            )}
            aria-pressed={sortKey === sort.id}
            onclick={() => (sortKey = sort.id)}
          >
            {sort.label}
          </button>
        {/each}
      </div>
    </div>

    <div
      class="flex flex-wrap items-center justify-between gap-2 border-b border-border bg-muted/30 px-4 py-2 text-xs text-muted-foreground"
    >
      <p>
        <span class="font-mono tabular-nums text-foreground">{totalCpu.toFixed(1)}%</span> CPU and
        <span class="font-mono tabular-nums text-foreground">{megabytes(totalMemory)} MB</span>
        memory in use{#if shown.length !== rows.length}, showing
          <span class="font-mono tabular-nums text-foreground">{shown.length}</span> of
          {rows.length}{/if}
      </p>
      <p class="flex items-center gap-1.5">
        <RotateCw class="size-3.5" />
        Refreshes every 5 seconds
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
            <TableHead class="pl-4">Process</TableHead>
            <TableHead class="text-right">PID</TableHead>
            <TableHead>User</TableHead>
            <TableHead class="w-24">CPU %</TableHead>
            <TableHead class="w-24">Memory MB</TableHead>
            <TableHead class="text-right">Nice</TableHead>
            <TableHead class="pr-4 text-right">Actions</TableHead>
          </TableRow>
        </TableHeader>
        <TableBody>
          {#each shown as row (row.pid)}
            <TableRow data-testid="process-row" data-selected={detail?.pid === row.pid}>
              <TableCell class="max-w-52 pl-4">
                <p class="truncate font-medium" data-testid="process-name">{row.name}</p>
                <p
                  class="truncate font-mono text-[11px] text-muted-foreground"
                  title={row.command_line}
                >
                  {row.command_line}
                </p>
              </TableCell>
              <TableCell
                class="text-right font-mono text-xs tabular-nums text-muted-foreground"
                data-testid="process-pid">{row.pid}</TableCell
              >
              <TableCell class="text-muted-foreground" data-testid="process-user"
                >{row.user}</TableCell
              >
              <TableCell>
                <span class="block font-mono text-xs tabular-nums" data-testid="process-cpu"
                  >{row.cpu.toFixed(1)}</span
                >
                <Meter class="mt-1" value={row.cpu / 100} tone={cpuTone(row.cpu)} />
              </TableCell>
              <TableCell>
                <span class="block font-mono text-xs tabular-nums" data-testid="process-memory"
                  >{megabytes(row.memory_bytes)}</span
                >
                <Meter class="mt-1" value={row.memory_bytes / largestMemory} />
              </TableCell>
              <TableCell
                class="text-right font-mono text-xs tabular-nums"
                data-testid="process-nice">{row.nice}</TableCell
              >
              <TableCell class="pr-4">
                <div class="flex items-center justify-end gap-1.5">
                  <div
                    class="flex h-8 items-center overflow-hidden rounded-md border border-input bg-background shadow-sm focus-within:ring-2 focus-within:ring-ring/50"
                  >
                    <input
                      class="h-full w-11 bg-transparent px-1 text-center font-mono text-xs focus-visible:outline-none"
                      type="number"
                      min="-20"
                      max="19"
                      aria-label={`Nice value for ${row.name}`}
                      data-testid="nice-input"
                      value={niceDrafts[row.pid] ?? String(row.nice)}
                      oninput={(event) => (niceDrafts[row.pid] = event.currentTarget.value)}
                      onkeydown={(event) => {
                        if (event.key === 'Enter') void applyNice(row);
                      }}
                    />
                    <button
                      type="button"
                      class="h-full border-l border-input bg-secondary px-2.5 text-xs font-medium text-secondary-foreground transition-colors hover:bg-accent focus-visible:bg-accent focus-visible:outline-none"
                      data-testid="apply-nice-button"
                      onclick={() => applyNice(row)}
                    >
                      Renice
                    </button>
                  </div>
                  <Button
                    variant="outline"
                    size="sm"
                    data-testid="inspect-button"
                    onclick={() => inspectRow(row)}
                  >
                    Inspect
                  </Button>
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
                    title="Send SIGKILL, which the process cannot ignore"
                    data-testid="force-kill-button"
                    onclick={() => (confirming = { row, force: true })}
                  >
                    Force kill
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
    <aside
      class="sheet-in fixed inset-y-0 right-0 z-40 flex w-full max-w-sm flex-col border-l border-border bg-card text-card-foreground shadow-2xl"
      aria-label={`Details for ${detail.name}`}
      data-testid="inspect-panel"
    >
      <div class="flex items-start justify-between gap-4 border-b border-border p-5">
        <div class="min-w-0 space-y-1">
          <h2 class="truncate text-base font-semibold tracking-tight" data-testid="inspect-name">
            {detail.name}
          </h2>
          <p class="text-xs text-muted-foreground">
            Started <span data-testid="inspect-start-time"
              >{dateText(new Date(detail.start_time * 1_000))}</span
            >
          </p>
        </div>
        <Button
          variant="ghost"
          size="icon-sm"
          aria-label="Close details"
          data-testid="inspect-close-button"
          onclick={() => (detail = null)}
        >
          <X />
        </Button>
      </div>

      <div class="min-h-0 flex-1 overflow-y-auto">
        <div class="border-b border-border p-5">
          <p class="mb-2 text-xs text-muted-foreground">Command line</p>
          <pre
            class="whitespace-pre-wrap break-all rounded-md bg-muted/50 p-3 font-mono text-xs leading-relaxed"
            data-testid="inspect-command-line">{detail.command_line}</pre>
        </div>

        {#snippet fact(label: string, value: string, testid: string, mono: boolean)}
          <div class="bg-card px-5 py-3">
            <dt class="text-xs text-muted-foreground">{label}</dt>
            <dd class={cn('mt-0.5', mono && 'font-mono tabular-nums')} data-testid={testid}
              >{value}</dd
            >
          </div>
        {/snippet}

        <dl class="grid grid-cols-2 gap-px border-b border-border bg-border text-sm">
          {@render fact('User', detail.user, 'inspect-user', false)}
          {@render fact('State', detail.state, 'inspect-state', false)}
          {@render fact('PID', String(detail.pid), 'inspect-pid', true)}
          {@render fact('Parent PID', String(detail.ppid), 'inspect-ppid', true)}
          {@render fact('CPU %', detail.cpu.toFixed(1), 'inspect-cpu', true)}
          {@render fact('Memory MB', megabytes(detail.memory_bytes), 'inspect-memory', true)}
          {@render fact('Nice', String(detail.nice), 'inspect-nice', true)}
          {@render fact('Threads', String(detail.threads), 'inspect-threads', true)}
        </dl>
      </div>
    </aside>
  {/if}

  {#if confirming}
    <ConfirmDialog
      message={`${confirming.force ? 'Force kill' : 'Kill'} ${confirming.row.name} (PID ${confirming.row.pid})?`}
      confirmLabel={confirming.force ? 'Force kill' : 'Kill'}
      onconfirm={confirm}
      oncancel={() => (confirming = null)}
    />
  {/if}
</div>

<style>
  /* The details sheet slides in from the right edge when it opens. */
  .sheet-in {
    animation: sheet-in 180ms ease-out;
  }

  @keyframes sheet-in {
    from {
      transform: translateX(100%);
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .sheet-in {
      animation: none;
    }
  }
</style>
