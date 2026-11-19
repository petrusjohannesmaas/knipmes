import { render, screen } from '@testing-library/svelte';
import { mockIPC } from '@tauri-apps/api/mocks';
import { describe, expect, it } from 'vitest';
import Timers from './Timers.svelte';

const TIMERS = {
  timers: [
    {
      name: 'apt-daily.timer',
      scope: 'system',
      schedule: 'OnCalendar=*-*-* 06,18:00:00',
      activates: 'apt-daily.service',
      last_run: 1794989700,
      next_run: 1794989820,
    },
    {
      name: 'backup.timer',
      scope: 'user',
      schedule: 'OnCalendar=*-*-* 03:00:00',
      activates: 'backup.service',
      last_run: null,
      next_run: null,
    },
  ],
  errors: [],
};

const CRON = {
  entries: [
    {
      source: 'crontab',
      user: 'alice',
      schedule: '*/15 * * * *',
      command: '/home/alice/bin/sync',
      next_run: { state: 'At', at: '2026-11-18T10:15:00+02:00' },
    },
    {
      source: '/etc/crontab',
      user: 'root',
      schedule: '17 * * * *',
      command: 'cd / && run-parts --report /etc/cron.hourly',
      next_run: { state: 'At', at: '2026-11-18T10:17:00+02:00' },
    },
    {
      source: 'crontab',
      user: 'alice',
      schedule: '@reboot',
      command: '/home/alice/bin/start',
      next_run: { state: 'AtBoot' },
    },
    {
      source: 'crontab',
      user: 'alice',
      schedule: '@daily',
      command: '/home/alice/bin/clean',
      next_run: { state: 'At', at: '2026-11-19T00:00:00+02:00' },
    },
    {
      source: 'crontab',
      user: 'alice',
      schedule: 'not-a-schedule',
      command: 'echo',
      next_run: { state: 'Unknown' },
    },
  ],
  errors: [],
};

function rowNamed(rowId: string, nameId: string, name: string): HTMLElement {
  const row = screen
    .getAllByTestId(rowId)
    .find(
      (candidate) => candidate.querySelector(`[data-testid="${nameId}"]`)?.textContent === name,
    );
  if (!row) throw new Error(`No row for ${name}`);
  return row;
}

function cell(row: HTMLElement, id: string): string {
  return row.querySelector(`[data-testid="${id}"]`)?.textContent?.trim() ?? '';
}

function cronRow(schedule: string): HTMLElement {
  const row = screen
    .getAllByTestId('timers-cron-row')
    .find((candidate) => cell(candidate, 'timers-cron-schedule') === schedule);
  if (!row) throw new Error(`No cron row for ${schedule}`);
  return row;
}

describe('the Timers & Cron page', () => {
  it('shows timers and cron entries with their runs', async () => {
    mockIPC((command) => {
      if (command === 'list_timers') return TIMERS;
      if (command === 'list_cron') return CRON;
      return undefined;
    });

    render(Timers);

    expect(await screen.findAllByTestId('timers-row')).toHaveLength(2);

    const apt = rowNamed('timers-row', 'timers-name', 'apt-daily.timer');
    expect(cell(apt, 'timers-scope')).toBe('System');
    expect(cell(apt, 'timers-schedule')).toBe('OnCalendar=*-*-* 06,18:00:00');
    expect(cell(apt, 'timers-last')).toBe('18 November 2026, 10:15');
    expect(cell(apt, 'timers-next')).toBe('18 November 2026, 10:17');

    const backup = rowNamed('timers-row', 'timers-name', 'backup.timer');
    expect(cell(backup, 'timers-scope')).toBe('User');
    expect(cell(backup, 'timers-last')).toBe('never');
    expect(cell(backup, 'timers-next')).toBe('—');

    expect(await screen.findAllByTestId('timers-cron-row')).toHaveLength(5);

    const mine = cronRow('*/15 * * * *');
    expect(cell(mine, 'timers-cron-command')).toBe('/home/alice/bin/sync');
    expect(cell(mine, 'timers-cron-source')).toBe('crontab');
    expect(cell(mine, 'timers-cron-user')).toBe('alice');
    expect(cell(mine, 'timers-cron-next')).toBe('18 November 2026, 10:15');
    expect(cell(mine, 'timers-cron-last')).toBe('not recorded');

    expect(cell(cronRow('17 * * * *'), 'timers-cron-source')).toBe('/etc/crontab');
    expect(cell(cronRow('17 * * * *'), 'timers-cron-user')).toBe('root');
    expect(cell(cronRow('17 * * * *'), 'timers-cron-next')).toBe('18 November 2026, 10:17');

    expect(cell(cronRow('@reboot'), 'timers-cron-next')).toBe('at boot');
    expect(cell(cronRow('@daily'), 'timers-cron-next')).toBe('19 November 2026, 00:00');
    expect(cell(cronRow('not-a-schedule'), 'timers-cron-next')).toBe('unknown');
  });

  it('identical cron lines both show', async () => {
    const line = {
      source: '/etc/crontab',
      user: 'root',
      schedule: '17 * * * *',
      command: 'cd / && run-parts --report /etc/cron.hourly',
      next_run: { state: 'At', at: '2026-11-18T10:17:00+02:00' },
    };
    mockIPC((command) => {
      if (command === 'list_timers') return { timers: [], errors: [] };
      if (command === 'list_cron') return { entries: [line, { ...line }], errors: [] };
      return undefined;
    });

    render(Timers);

    expect(await screen.findAllByTestId('timers-cron-row')).toHaveLength(2);
  });
});
