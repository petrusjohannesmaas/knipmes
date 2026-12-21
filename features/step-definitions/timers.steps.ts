/// <reference types="@wdio/globals/types" />
/// <reference types="@wdio/native-types" />
import { Given, Then, When } from '@wdio/cucumber-framework';
import { fakeBackend } from './fakes';

const SIDEBAR = '[data-testid="sidebar"]';
const SIDEBAR_TITLES = `${SIDEBAR} button`;
const PAGE_HEADING = '[data-testid="content-panel"] h1';
const ROW = '[data-testid="timers-row"]';
const NAME = '[data-testid="timers-name"]';
const SCHEDULE = '[data-testid="timers-schedule"]';
const NEXT = '[data-testid="timers-next"]';

When('I open Timers & Cron', async () => {
  const clicked = await browser.execute(
    (selector, wanted) => {
      const button = [...document.querySelectorAll<HTMLElement>(selector)].find(
        (candidate) => candidate.textContent?.trim() === wanted,
      );
      if (!button) return false;
      button.click();
      return true;
    },
    SIDEBAR_TITLES,
    'Timers & Cron',
  );
  if (!clicked) throw new Error('No sidebar title reads "Timers & Cron"');
  await browser.waitUntil(
    () =>
      browser.execute(
        (selector, wanted) => document.querySelector(selector)?.textContent?.trim() === wanted,
        PAGE_HEADING,
        'Timers & Cron',
      ),
    { timeout: 5_000, timeoutMsg: 'The Timers & Cron page did not open' },
  );
});

Then(
  'apt-daily.timer is listed with the schedule {string} and a next run',
  async (schedule: string) => {
    await browser.waitUntil(
      async () => {
        const row = await browser.execute(
          (selectors) => {
            const found = [...document.querySelectorAll<HTMLElement>(selectors.row)].find(
              (candidate) =>
                candidate.querySelector<HTMLElement>(selectors.name)?.textContent?.trim() ===
                'apt-daily.timer',
            );
            if (!found) return null;
            return {
              schedule:
                found.querySelector<HTMLElement>(selectors.schedule)?.textContent?.trim() ?? '',
              next: found.querySelector<HTMLElement>(selectors.next)?.textContent?.trim() ?? '',
            };
          },
          { row: ROW, name: NAME, schedule: SCHEDULE, next: NEXT },
        );
        return row !== null && row.schedule === schedule && row.next.length > 0 && row.next !== '—';
      },
      {
        timeout: 10_000,
        timeoutMsg: 'apt-daily.timer did not show with its schedule and a next run',
      },
    );
  },
);

// Run times are set from the current time, since the page words them against it.
Given('the backend reports timers out of order', async () => {
  const now = Math.floor(Date.now() / 1000);
  const timer = (name: string, lastRun: number | null, nextRun: number | null) => ({
    name,
    scope: 'system',
    schedule: 'OnCalendar=daily',
    activates: '',
    last_run: lastRun,
    next_run: nextRun,
  });
  await fakeBackend({
    list_timers: {
      timers: [
        timer('never.timer', null, null),
        timer('later.timer', null, now + 3 * 24 * 60 * 60),
        timer('soon.timer', now - 11 * 60, now + 4 * 60),
      ],
      errors: [],
    },
    list_cron: { entries: [], errors: [] },
  });
});

async function timerRow(name: string): Promise<string> {
  return browser.execute(
    (selectors, wanted) =>
      [...document.querySelectorAll(selectors.row)].find(
        (row) => row.querySelector(selectors.name)?.textContent?.trim() === wanted,
      )?.textContent ?? '',
    { row: ROW, name: NAME },
    name,
  );
}

Then('the timers are listed as {string}', async (names: string) => {
  await browser.waitUntil(
    async () =>
      (await browser.execute(
        (selector) =>
          [...document.querySelectorAll(selector)].map((cell) => cell.textContent?.trim()).join(', '),
        NAME,
      )) === names,
    { timeout: 5_000, timeoutMsg: `The timers were not listed as ${names}` },
  );
});

Then('{string} ran {string} and runs next {string}', async (name: string, last: string, next: string) => {
  const row = await timerRow(name);
  expect(row).toContain(last);
  expect(row).toContain(next);
});

Then('{string} runs next {string}', async (name: string, next: string) => {
  expect(await timerRow(name)).toContain(next);
});

Then('the line above the table names {string} as next to run', async (name: string) => {
  const line = await browser.execute(
    () =>
      [...document.querySelectorAll('span')].find((span) => span.textContent?.trim() === 'Next to run')
        ?.parentElement?.textContent ?? '',
  );
  expect(line).toContain(name);
  expect(line).toContain('in 4 min');
});
