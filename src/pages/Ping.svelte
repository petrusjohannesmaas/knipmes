<script lang="ts">
  import { Play, Route, Square, Terminal } from '@lucide/svelte';
  import PageHeader from '$lib/components/PageHeader.svelte';
  import Alert from '$lib/components/ui/Alert.svelte';
  import Badge from '$lib/components/ui/Badge.svelte';
  import Button from '$lib/components/ui/Button.svelte';
  import Card from '$lib/components/ui/Card.svelte';
  import CardContent from '$lib/components/ui/CardContent.svelte';
  import CardHeader from '$lib/components/ui/CardHeader.svelte';
  import Input from '$lib/components/ui/Input.svelte';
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

  const statusBadge = $derived.by(() => {
    if (running) return { label: 'Running', variant: 'warning' as const };
    if (status === 'Stopped') return { label: 'Stopped', variant: 'secondary' as const };
    if (status.endsWith('is not reachable')) {
      return { label: 'Unreachable', variant: 'destructive' as const };
    }
    if (status.endsWith('is reachable')) return { label: 'Reachable', variant: 'success' as const };
    return null;
  });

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

<div class="flex flex-col gap-6">
  <PageHeader
    title="Ping & Traceroute"
    description="Send a ping or trace the route to a host."
  />

  <Card>
    <CardHeader
      title="Run"
      description="Enter a host name or address, then choose a check."
    />
    <CardContent class="space-y-4 pt-0">
      <div class="flex flex-col gap-3 sm:flex-row sm:items-end">
        <div class="min-w-0 flex-1 space-y-1.5">
          <label class="text-xs font-medium text-muted-foreground" for="ping-host">Host</label>
          <Input
            id="ping-host"
            type="text"
            placeholder="Host or address"
            aria-label="Host"
            data-testid="host-input"
            bind:value={host}
            disabled={running}
          />
        </div>
        <div class="flex flex-wrap items-center gap-2">
          <Button
            data-testid="ping-button"
            onclick={() => start('ping')}
            disabled={running}
          >
            <Play />
            Ping
          </Button>
          <Button
            variant="outline"
            data-testid="traceroute-button"
            onclick={() => start('traceroute')}
            disabled={running}
          >
            <Route />
            Traceroute
          </Button>
          {#if running}
            <Button
              variant="outline"
              class="border-destructive/30 text-destructive hover:bg-destructive/10 hover:text-destructive"
              data-testid="stop-button"
              onclick={stop}
            >
              <Square />
              Stop
            </Button>
          {/if}
        </div>
      </div>

      {#if error}
        <Alert variant="error" data-testid="net-error">{error}</Alert>
      {/if}

      <div class="flex flex-wrap items-center gap-2 border-t border-border pt-4">
        <p class="min-h-5 text-sm text-muted-foreground" data-testid="net-status">{status}</p>
        {#if statusBadge}
          <Badge variant={statusBadge.variant}>{statusBadge.label}</Badge>
        {/if}
      </div>
    </CardContent>
  </Card>

  <Card>
    <CardHeader title="Output" description="Replies, hops and lines appear as the run proceeds.">
      {#snippet actions()}
        <Badge variant="secondary" class="tabular-nums">
          {rows.length} {rows.length === 1 ? 'row' : 'rows'}
        </Badge>
      {/snippet}
    </CardHeader>
    <CardContent class="pt-0">
      {#if rows.length > 0}
        <ul
          class="divide-y divide-border overflow-hidden rounded-lg border border-border bg-muted/30 font-mono text-xs"
          data-testid="net-rows"
        >
          {#each rows as row, index (index)}
            {#if row.kind === 'reply'}
              <li class="px-3.5 py-2 leading-relaxed" data-testid="reply-row">
                64 bytes: seq {row.seq}, {row.timeMs} ms
              </li>
            {:else if row.kind === 'hop'}
              <li class="px-3.5 py-2 leading-relaxed" data-testid="hop-row">
                {row.n}
                {row.host ?? '* * *'}
                {#if row.timesMs.length > 0}
                  <span class="text-muted-foreground">{row.timesMs.join(' ms, ')} ms</span>
                {/if}
              </li>
            {:else}
              <li class="px-3.5 py-2 leading-relaxed" data-testid="line-row">{row.text}</li>
            {/if}
          {/each}
        </ul>
      {:else}
        <div
          class="flex flex-col items-center justify-center gap-2 rounded-lg border border-dashed border-border bg-muted/20 px-6 py-10 text-center"
        >
          <div
            class="mb-1 flex size-10 items-center justify-center rounded-full bg-card text-muted-foreground shadow-sm"
          >
            <Terminal class="size-5" />
          </div>
          <p class="text-sm font-medium">No output yet</p>
          <p class="text-xs text-muted-foreground">Run a ping or traceroute to see output.</p>
        </div>
      {/if}
    </CardContent>
  </Card>
</div>
