<script lang="ts">
  import ConfirmDialog from '$lib/components/ConfirmDialog.svelte';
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

<div class="flex flex-col gap-4">
  <h1 class="text-2xl font-semibold tracking-tight">Processes</h1>

  {#if error}
    <p class="text-sm text-red-600" role="alert" data-testid="process-error">{error}</p>
  {/if}

  <input
    class="w-full rounded-md border border-border bg-background px-3 py-2 text-sm"
    type="text"
    placeholder="Search name or command line"
    aria-label="Search processes"
    data-testid="process-search"
    bind:value={search}
  />

  <div class="flex min-w-0 gap-6">
    <table class="w-full text-left text-sm">
      <thead class="text-muted">
        <tr>
          <th class="py-1 font-medium">Name</th>
          <th class="font-medium">PID</th>
          <th class="font-medium">User</th>
          <th class="font-medium">CPU %</th>
          <th class="font-medium">Memory MB</th>
          <th class="font-medium">Nice</th>
          <th class="font-medium">Actions</th>
        </tr>
      </thead>
      <tbody>
        {#each shown as row (row.pid)}
          <tr data-testid="process-row">
            <td class="py-0.5" data-testid="process-name">{row.name}</td>
            <td class="font-mono" data-testid="process-pid">{row.pid}</td>
            <td data-testid="process-user">{row.user}</td>
            <td data-testid="process-cpu">{row.cpu.toFixed(1)}</td>
            <td data-testid="process-memory">{(row.memory_bytes / 1_048_576).toFixed(1)}</td>
            <td data-testid="process-nice">{row.nice}</td>
            <td class="flex gap-2 py-1">
              <button
                class="rounded-md border border-border px-2 py-1 text-xs"
                type="button"
                data-testid="kill-button"
                onclick={() => (confirming = { row, force: false })}
              >
                Kill
              </button>
              <button
                class="rounded-md border border-border px-2 py-1 text-xs"
                type="button"
                data-testid="force-kill-button"
                onclick={() => (confirming = { row, force: true })}
              >
                Force kill
              </button>
              <input
                class="w-16 rounded-md border border-border bg-background px-2 py-1 text-xs"
                type="number"
                min="-20"
                max="19"
                aria-label={`Nice value for ${row.name}`}
                data-testid="nice-input"
                value={niceDrafts[row.pid] ?? String(row.nice)}
                oninput={(event) => (niceDrafts[row.pid] = event.currentTarget.value)}
              />
              <button
                class="rounded-md border border-border px-2 py-1 text-xs"
                type="button"
                data-testid="apply-nice-button"
                onclick={() => applyNice(row)}
              >
                Apply
              </button>
              <button
                class="rounded-md border border-border px-2 py-1 text-xs"
                type="button"
                data-testid="inspect-button"
                onclick={() => inspectRow(row)}
              >
                Inspect
              </button>
            </td>
          </tr>
        {/each}
      </tbody>
    </table>

    {#if detail}
      <aside
        class="w-80 shrink-0 self-start rounded-lg border border-border p-4 text-sm"
        data-testid="inspect-panel"
      >
        <div class="mb-3 flex items-center justify-between">
          <h2 class="font-medium" data-testid="inspect-name">{detail.name}</h2>
          <button
            class="rounded-md border border-border px-2 py-1 text-xs"
            type="button"
            data-testid="inspect-close-button"
            onclick={() => (detail = null)}
          >
            Close
          </button>
        </div>
        <dl class="grid grid-cols-[auto_1fr] gap-x-3 gap-y-1">
          <dt class="text-muted">Command line</dt>
          <dd class="break-all font-mono text-xs" data-testid="inspect-command-line">
            {detail.command_line}
          </dd>
          <dt class="text-muted">User</dt>
          <dd data-testid="inspect-user">{detail.user}</dd>
          <dt class="text-muted">PID</dt>
          <dd data-testid="inspect-pid">{detail.pid}</dd>
          <dt class="text-muted">Parent PID</dt>
          <dd data-testid="inspect-ppid">{detail.ppid}</dd>
          <dt class="text-muted">State</dt>
          <dd data-testid="inspect-state">{detail.state}</dd>
          <dt class="text-muted">CPU %</dt>
          <dd data-testid="inspect-cpu">{detail.cpu.toFixed(1)}</dd>
          <dt class="text-muted">Memory MB</dt>
          <dd data-testid="inspect-memory">{(detail.memory_bytes / 1_048_576).toFixed(1)}</dd>
          <dt class="text-muted">Nice</dt>
          <dd data-testid="inspect-nice">{detail.nice}</dd>
          <dt class="text-muted">Started</dt>
          <dd data-testid="inspect-start-time">
            {dateText(new Date(detail.start_time * 1_000))}
          </dd>
          <dt class="text-muted">Threads</dt>
          <dd data-testid="inspect-threads">{detail.threads}</dd>
        </dl>
      </aside>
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
