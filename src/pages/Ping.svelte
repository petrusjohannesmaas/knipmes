<script lang="ts">
  import { startNetRun, stopNetRun, type NetKind, type RunEvent } from '$lib/api';

  type Row =
    | { kind: 'reply'; seq: number; timeMs: number }
    | { kind: 'hop'; n: number; host: string | null; timesMs: number[] }
    | { kind: 'line'; text: string };

  let host = $state('');
  let rows = $state<Row[]>([]);
  let status = $state('');
  let error = $state('');
  let running = $state(false);
  let runId = $state<number | null>(null);

  function show(event: RunEvent, target: string) {
    switch (event.type) {
      case 'Reply':
        rows = [...rows, { kind: 'reply', seq: event.seq, timeMs: event.time_ms }];
        break;
      case 'Hop':
        rows = [...rows, { kind: 'hop', n: event.n, host: event.host, timesMs: event.times_ms }];
        break;
      case 'Line':
        rows = [...rows, { kind: 'line', text: event.text }];
        break;
      case 'Done':
        running = false;
        runId = null;
        if (event.reachable === true) status = `${target} is reachable`;
        else if (event.reachable === false) status = `${target} is not reachable`;
        break;
      case 'Stopped':
        running = false;
        runId = null;
        status = 'Stopped';
        break;
    }
  }

  async function start(kind: NetKind) {
    const target = host.trim();
    rows = [];
    status = '';
    error = '';
    running = true;
    try {
      runId = await startNetRun(kind, target, (event) => show(event, target));
    } catch (problem) {
      running = false;
      runId = null;
      error = String(problem);
    }
  }

  async function stop() {
    if (runId === null) return;
    try {
      await stopNetRun(runId);
    } catch (problem) {
      error = String(problem);
    }
  }

  // Leaving the page must not leave a traceroute running in the background.
  $effect(() => {
    return () => {
      if (runId !== null) void stopNetRun(runId).catch(() => {});
    };
  });
</script>

<div class="flex max-w-3xl flex-col gap-4">
  <h1 class="text-2xl font-semibold tracking-tight">Ping &amp; Traceroute</h1>

  <div class="flex items-center gap-2">
    <input
      class="min-w-0 flex-1 rounded-md border border-border bg-background px-3 py-2 text-sm"
      type="text"
      placeholder="Host or address"
      aria-label="Host"
      data-testid="host-input"
      bind:value={host}
      disabled={running}
    />
    <button
      class="rounded-md bg-accent px-3 py-2 text-sm text-accent-foreground disabled:opacity-50"
      type="button"
      data-testid="ping-button"
      onclick={() => start('ping')}
      disabled={running}
    >
      Ping
    </button>
    <button
      class="rounded-md bg-accent px-3 py-2 text-sm text-accent-foreground disabled:opacity-50"
      type="button"
      data-testid="traceroute-button"
      onclick={() => start('traceroute')}
      disabled={running}
    >
      Traceroute
    </button>
    {#if running}
      <button
        class="rounded-md border border-border px-3 py-2 text-sm"
        type="button"
        data-testid="stop-button"
        onclick={stop}
      >
        Stop
      </button>
    {/if}
  </div>

  {#if error}
    <p class="text-sm text-red-600" role="alert" data-testid="net-error">{error}</p>
  {/if}

  <p class="min-h-5 text-sm text-muted" data-testid="net-status">{status}</p>

  {#if rows.length > 0}
    <ul class="flex flex-col gap-1 font-mono text-sm" data-testid="net-rows">
      {#each rows as row, index (index)}
        {#if row.kind === 'reply'}
          <li data-testid="reply-row">
            64 bytes: seq {row.seq}, {row.timeMs} ms
          </li>
        {:else if row.kind === 'hop'}
          <li data-testid="hop-row">
            {row.n}
            {row.host ?? '* * *'}
            {#if row.timesMs.length > 0}
              <span class="text-muted">{row.timesMs.join(' ms, ')} ms</span>
            {/if}
          </li>
        {:else}
          <li data-testid="line-row">{row.text}</li>
        {/if}
      {/each}
    </ul>
  {/if}
</div>
