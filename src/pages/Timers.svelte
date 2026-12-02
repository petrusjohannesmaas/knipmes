<script lang="ts">
  import PageHeader from '$lib/components/PageHeader.svelte';
  import Alert from '$lib/components/ui/Alert.svelte';
  import Badge from '$lib/components/ui/Badge.svelte';
  import Card from '$lib/components/ui/Card.svelte';
  import CardHeader from '$lib/components/ui/CardHeader.svelte';
  import EmptyState from '$lib/components/ui/EmptyState.svelte';
  import Table from '$lib/components/ui/Table.svelte';
  import TableBody from '$lib/components/ui/TableBody.svelte';
  import TableCell from '$lib/components/ui/TableCell.svelte';
  import TableHead from '$lib/components/ui/TableHead.svelte';
  import TableHeader from '$lib/components/ui/TableHeader.svelte';
  import TableRow from '$lib/components/ui/TableRow.svelte';
  import {
    listCron,
    listTimers,
    type CronEntry,
    type NextRun,
    type Timer,
  } from '$lib/api';
  import { dateText } from '$lib/dates';
  import { scopeLabel } from '$lib/scope';
  import { cn } from '$lib/utils';

  let timers = $state<Timer[]>([]);
  let cronEntries = $state<CronEntry[]>([]);
  let listErrors = $state<string[]>([]);
  let loading = $state(true);
  let now = $state(Date.now());

  // Timers in the order they will fire. One that will not run again goes last.
  const ordered = $derived(
    [...timers].sort(
      (a, b) => (a.next_run ?? Number.POSITIVE_INFINITY) - (b.next_run ?? Number.POSITIVE_INFINITY),
    ),
  );
  const soonest = $derived(ordered.find((timer) => timer.next_run !== null) ?? null);

  function runText(seconds: number | null, whenNone: string): string {
    return seconds === null ? whenNone : dateText(new Date(seconds * 1000));
  }

  function nextText(run: NextRun): string {
    if (run.state === 'AtBoot') return 'at boot';
    if (run.state === 'Unknown') return 'unknown';
    return dateText(new Date(run.at));
  }

  /** "in 3 hours" or "2 days ago", for a time in milliseconds. */
  function relative(ms: number): string {
    const diff = ms - now;
    const minutes = Math.round(Math.abs(diff) / 60_000);
    let amount: string;
    if (minutes < 1) return diff >= 0 ? 'in under a minute' : 'just now';
    if (minutes < 60) amount = `${minutes} min`;
    else if (minutes < 60 * 48) {
      const hours = Math.round(minutes / 60);
      amount = `${hours} hour${hours === 1 ? '' : 's'}`;
    } else {
      const days = Math.round(minutes / (60 * 24));
      amount = `${days} days`;
    }
    return diff >= 0 ? `in ${amount}` : `${amount} ago`;
  }

  $effect(() => {
    Promise.all([listTimers(), listCron()])
      .then(([timerList, cronList]) => {
        timers = timerList.timers;
        cronEntries = cronList.entries;
        listErrors = [...timerList.errors, ...cronList.errors];
      })
      .catch((problem) => {
        listErrors = [String(problem)];
      })
      .finally(() => {
        loading = false;
      });
    const clock = setInterval(() => (now = Date.now()), 30_000);
    return () => clearInterval(clock);
  });
</script>

<div class="flex flex-col gap-6">
  <PageHeader
    title={'Timers & Cron'}
    description="Scheduled work from systemd timers and cron, with the last and next run."
  />

  {#if listErrors.length > 0}
    <Alert variant="warning" data-testid="timers-errors">
      {#each listErrors as note}
        <p>{note}</p>
      {/each}
    </Alert>
  {/if}

  {#if soonest && soonest.next_run !== null}
    <div
      class="flex flex-wrap items-baseline gap-x-3 gap-y-1 rounded-xl border border-primary/25 bg-primary/5 px-5 py-4"
    >
      <span class="text-sm text-muted-foreground">Next to run</span>
      <span class="font-mono text-lg font-semibold">{soonest.name}</span>
      <span class="text-sm font-medium text-primary">{relative(soonest.next_run * 1000)}</span>
      <span class="text-sm text-muted-foreground">at {runText(soonest.next_run, '')}</span>
    </div>
  {/if}

  <Card class="overflow-hidden">
    <CardHeader title="Timers" description="systemd timers for the system and for your user, soonest first.">
      {#snippet actions()}
        <Badge variant="secondary">{timers.length} found</Badge>
      {/snippet}
    </CardHeader>
    {#if loading}
      <EmptyState title="Loading timers" description="Reading systemd timers." />
    {:else if timers.length === 0}
      <EmptyState title="No timers found" description="This machine has no system or user timers." />
    {:else}
      <Table class="border-t border-border">
        <TableHeader>
          <TableRow class="hover:bg-transparent">
            <TableHead class="pl-5">Timer</TableHead>
            <TableHead>Schedule</TableHead>
            <TableHead>Last run</TableHead>
            <TableHead>Next run</TableHead>
            <TableHead class="pr-5">Scope</TableHead>
          </TableRow>
        </TableHeader>
        <TableBody>
          {#each ordered as timer (`${timer.scope}:${timer.name}`)}
            <TableRow data-testid="timers-row">
              <TableCell class="whitespace-nowrap pl-5">
                <span class="flex items-center gap-2">
                  <span
                    class={cn(
                      'size-1.5 shrink-0 rounded-full',
                      timer === soonest ? 'bg-primary' : 'bg-transparent',
                    )}
                    aria-hidden="true"
                  ></span>
                  <span>
                    <span class="block font-mono text-xs font-medium" data-testid="timers-name"
                      >{timer.name}</span
                    >
                    {#if timer.activates}
                      <span class="block font-mono text-[11px] text-muted-foreground"
                        >runs {timer.activates}</span
                      >
                    {/if}
                  </span>
                </span>
              </TableCell>
              <TableCell class="font-mono text-xs" data-testid="timers-schedule">
                {timer.schedule}
              </TableCell>
              <TableCell class="whitespace-nowrap">
                <span
                  class={cn('block text-xs tabular-nums', timer.last_run === null && 'text-muted-foreground')}
                  data-testid="timers-last">{runText(timer.last_run, 'never')}</span
                >
                {#if timer.last_run !== null}
                  <span class="block text-[11px] text-muted-foreground"
                    >{relative(timer.last_run * 1000)}</span
                  >
                {/if}
              </TableCell>
              <TableCell class="whitespace-nowrap">
                <span
                  class={cn('block text-xs tabular-nums', timer.next_run === null && 'text-muted-foreground')}
                  data-testid="timers-next">{runText(timer.next_run, '—')}</span
                >
                {#if timer.next_run !== null}
                  <span
                    class={cn(
                      'block text-[11px]',
                      timer === soonest ? 'font-medium text-primary' : 'text-muted-foreground',
                    )}>{relative(timer.next_run * 1000)}</span
                  >
                {/if}
              </TableCell>
              <TableCell class="pr-5 text-xs text-muted-foreground" data-testid="timers-scope"
                >{scopeLabel(timer.scope)}</TableCell
              >
            </TableRow>
          {/each}
        </TableBody>
      </Table>
    {/if}
  </Card>

  <Card class="overflow-hidden">
    <CardHeader
      title="Cron"
      description="Crontab lines for your user and the system files. Cron keeps no record of past runs, so only the next run shows."
    >
      {#snippet actions()}
        <Badge variant="secondary">{cronEntries.length} found</Badge>
      {/snippet}
    </CardHeader>
    {#if loading}
      <EmptyState title="Loading cron" description="Reading crontabs and drop-in files." />
    {:else if cronEntries.length === 0}
      <EmptyState
        title="No cron entries found"
        description="No crontab lines were found for this machine."
      />
    {:else}
      <Table class="border-t border-border">
        <TableHeader>
          <TableRow class="hover:bg-transparent">
            <TableHead class="pl-5">Schedule</TableHead>
            <TableHead>Command</TableHead>
            <TableHead>Next run</TableHead>
            <TableHead>User</TableHead>
            <TableHead class="pr-5">Source</TableHead>
          </TableRow>
        </TableHeader>
        <TableBody>
          {#each cronEntries as entry}
            <TableRow data-testid="timers-cron-row">
              <TableCell
                class="whitespace-nowrap pl-5 font-mono text-xs font-medium"
                data-testid="timers-cron-schedule"
              >
                {entry.schedule}
              </TableCell>
              <TableCell class="max-w-80">
                <span
                  class="block truncate font-mono text-xs"
                  title={entry.command}
                  data-testid="timers-cron-command">{entry.command}</span
                >
              </TableCell>
              <TableCell class="whitespace-nowrap">
                <span
                  class={cn(
                    'block text-xs tabular-nums',
                    entry.next_run.state !== 'At' && 'text-muted-foreground',
                  )}
                  data-testid="timers-cron-next">{nextText(entry.next_run)}</span
                >
                {#if entry.next_run.state === 'At'}
                  <span class="block text-[11px] text-muted-foreground"
                    >{relative(new Date(entry.next_run.at).getTime())}</span
                  >
                {/if}
              </TableCell>
              <TableCell class="whitespace-nowrap text-xs" data-testid="timers-cron-user">
                {entry.user}
              </TableCell>
              <TableCell
                class="whitespace-nowrap pr-5 font-mono text-xs text-muted-foreground"
                data-testid="timers-cron-source"
              >
                {entry.source}
              </TableCell>
            </TableRow>
          {/each}
        </TableBody>
      </Table>
    {/if}
  </Card>
</div>
