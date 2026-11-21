<script lang="ts">
  import PageHeader from '$lib/components/PageHeader.svelte';
  import Alert from '$lib/components/ui/Alert.svelte';
  import Badge from '$lib/components/ui/Badge.svelte';
  import Card from '$lib/components/ui/Card.svelte';
  import CardContent from '$lib/components/ui/CardContent.svelte';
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

  let timers = $state<Timer[]>([]);
  let cronEntries = $state<CronEntry[]>([]);
  let listErrors = $state<string[]>([]);
  let loading = $state(true);

  function runText(seconds: number | null, whenNone: string): string {
    return seconds === null ? whenNone : dateText(new Date(seconds * 1000));
  }

  function nextText(run: NextRun): string {
    if (run.state === 'AtBoot') return 'at boot';
    if (run.state === 'Unknown') return 'unknown';
    return dateText(new Date(run.at));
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

  <Card class="overflow-hidden">
    <CardHeader
      title="Timers"
      description="systemd timers for the system and for your user."
    >
      {#snippet actions()}
        <Badge variant="secondary">{timers.length} found</Badge>
      {/snippet}
    </CardHeader>
    <CardContent class="p-0 pt-0">
      {#if loading}
        <EmptyState title="Loading timers" description="Reading systemd timers." />
      {:else if timers.length === 0}
        <EmptyState
          title="No timers found"
          description="This machine has no system or user timers."
        />
      {:else}
        <Table>
          <TableHeader class="bg-muted/40">
            <TableRow>
              <TableHead>Name</TableHead>
              <TableHead>Scope</TableHead>
              <TableHead>Schedule</TableHead>
              <TableHead>Last run</TableHead>
              <TableHead>Next run</TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            {#each timers as timer (`${timer.scope}:${timer.name}`)}
              <TableRow data-testid="timers-row">
                <TableCell class="whitespace-nowrap font-mono font-medium" data-testid="timers-name">
                  {timer.name}
                </TableCell>
                <TableCell class="whitespace-nowrap" data-testid="timers-scope">
                  <Badge variant="outline">{scopeLabel(timer.scope)}</Badge>
                </TableCell>
                <TableCell class="whitespace-nowrap font-mono" data-testid="timers-schedule">
                  {timer.schedule}
                </TableCell>
                <TableCell class="whitespace-nowrap tabular-nums" data-testid="timers-last">
                  {runText(timer.last_run, 'never')}
                </TableCell>
                <TableCell class="whitespace-nowrap tabular-nums" data-testid="timers-next">
                  {runText(timer.next_run, '—')}
                </TableCell>
              </TableRow>
            {/each}
          </TableBody>
        </Table>
      {/if}
    </CardContent>
  </Card>

  <Card class="overflow-hidden">
    <CardHeader
      title="Cron"
      description="Crontab lines for every user, with the next run where it can be worked out."
    >
      {#snippet actions()}
        <Badge variant="secondary">{cronEntries.length} found</Badge>
      {/snippet}
    </CardHeader>
    <CardContent class="p-0 pt-0">
      {#if loading}
        <EmptyState title="Loading cron" description="Reading crontabs and drop-in files." />
      {:else if cronEntries.length === 0}
        <EmptyState
          title="No cron entries found"
          description="No crontab lines were found for this machine."
        />
      {:else}
        <Table>
          <TableHeader class="bg-muted/40">
            <TableRow>
              <TableHead>Schedule</TableHead>
              <TableHead>Command</TableHead>
              <TableHead>Source</TableHead>
              <TableHead>User</TableHead>
              <TableHead>Next run</TableHead>
              <TableHead>Last run</TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            {#each cronEntries as entry}
              <TableRow data-testid="timers-cron-row">
                <TableCell
                  class="whitespace-nowrap font-mono font-medium"
                  data-testid="timers-cron-schedule"
                >
                  {entry.schedule}
                </TableCell>
                <TableCell class="whitespace-nowrap font-mono" data-testid="timers-cron-command">
                  {entry.command}
                </TableCell>
                <TableCell
                  class="whitespace-nowrap font-mono text-muted-foreground"
                  data-testid="timers-cron-source"
                >
                  {entry.source}
                </TableCell>
                <TableCell class="whitespace-nowrap" data-testid="timers-cron-user">
                  {entry.user}
                </TableCell>
                <TableCell class="whitespace-nowrap tabular-nums" data-testid="timers-cron-next">
                  {nextText(entry.next_run)}
                </TableCell>
                <TableCell
                  class="whitespace-nowrap text-muted-foreground"
                  data-testid="timers-cron-last"
                >
                  not recorded
                </TableCell>
              </TableRow>
            {/each}
          </TableBody>
        </Table>
      {/if}
    </CardContent>
  </Card>
</div>
