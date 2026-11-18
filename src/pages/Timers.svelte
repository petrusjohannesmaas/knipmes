<script lang="ts">
  import {
    listCron,
    listTimers,
    type CronEntry,
    type NextRun,
    type Timer,
    type TimerScope,
  } from '$lib/api';

  let timers = $state<Timer[]>([]);
  let cronEntries = $state<CronEntry[]>([]);
  let listErrors = $state<string[]>([]);

  const MONTHS = [
    'January',
    'February',
    'March',
    'April',
    'May',
    'June',
    'July',
    'August',
    'September',
    'October',
    'November',
    'December',
  ];

  /** A date as "18 November 2026, 10:15", in 24-hour time. */
  function dateText(date: Date): string {
    const hours = String(date.getHours()).padStart(2, '0');
    const minutes = String(date.getMinutes()).padStart(2, '0');
    return `${date.getDate()} ${MONTHS[date.getMonth()]} ${date.getFullYear()}, ${hours}:${minutes}`;
  }

  function runText(seconds: number | null, whenNone: string): string {
    return seconds === null ? whenNone : dateText(new Date(seconds * 1000));
  }

  function nextText(run: NextRun): string {
    if (run.state === 'AtBoot') return 'at boot';
    if (run.state === 'Unknown') return 'unknown';
    return dateText(new Date(run.at));
  }

  function scopeLabel(scope: TimerScope): string {
    return scope === 'system' ? 'System' : 'User';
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
      });
  });
</script>

<div class="flex flex-col gap-6">
  <h1 class="text-2xl font-semibold tracking-tight">Timers &amp; Cron</h1>

  {#if listErrors.length > 0}
    <div class="flex flex-col gap-1 text-sm text-muted" data-testid="timers-errors">
      {#each listErrors as note}
        <p>{note}</p>
      {/each}
    </div>
  {/if}

  <section class="flex flex-col gap-2">
    <h2 class="text-lg font-medium">Timers</h2>
    <table class="w-full text-left text-sm">
      <thead class="text-muted">
        <tr>
          <th class="py-1 font-medium">Name</th>
          <th class="font-medium">Scope</th>
          <th class="font-medium">Schedule</th>
          <th class="font-medium">Last run</th>
          <th class="font-medium">Next run</th>
        </tr>
      </thead>
      <tbody>
        {#each timers as timer (`${timer.scope}:${timer.name}`)}
          <tr data-testid="timers-row">
            <td class="py-0.5 font-mono" data-testid="timers-name">{timer.name}</td>
            <td data-testid="timers-scope">{scopeLabel(timer.scope)}</td>
            <td class="font-mono" data-testid="timers-schedule">{timer.schedule}</td>
            <td data-testid="timers-last">{runText(timer.last_run, 'never')}</td>
            <td data-testid="timers-next">{runText(timer.next_run, '—')}</td>
          </tr>
        {/each}
      </tbody>
    </table>
  </section>

  <section class="flex flex-col gap-2">
    <h2 class="text-lg font-medium">Cron</h2>
    <table class="w-full text-left text-sm">
      <thead class="text-muted">
        <tr>
          <th class="py-1 font-medium">Schedule</th>
          <th class="font-medium">Command</th>
          <th class="font-medium">Source</th>
          <th class="font-medium">User</th>
          <th class="font-medium">Next run</th>
          <th class="font-medium">Last run</th>
        </tr>
      </thead>
      <tbody>
        {#each cronEntries as entry (`${entry.source}:${entry.schedule}:${entry.command}`)}
          <tr data-testid="timers-cron-row">
            <td class="py-0.5 font-mono" data-testid="timers-cron-schedule">{entry.schedule}</td>
            <td class="font-mono" data-testid="timers-cron-command">{entry.command}</td>
            <td class="font-mono" data-testid="timers-cron-source">{entry.source}</td>
            <td data-testid="timers-cron-user">{entry.user}</td>
            <td data-testid="timers-cron-next">{nextText(entry.next_run)}</td>
            <td data-testid="timers-cron-last">not recorded</td>
          </tr>
        {/each}
      </tbody>
    </table>
  </section>
</div>
