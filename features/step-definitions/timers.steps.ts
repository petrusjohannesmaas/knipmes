/// <reference types="@wdio/globals/types" />
/// <reference types="@wdio/native-types" />
import { Given, Then, When } from '@wdio/cucumber-framework';

const SIDEBAR = '[data-testid="sidebar"]';
const SIDEBAR_TITLES = `${SIDEBAR} button`;
const PAGE_HEADING = '[data-testid="content-panel"] h1';
const ROW = '[data-testid="timers-row"]';
const NAME = '[data-testid="timers-name"]';
const SCHEDULE = '[data-testid="timers-schedule"]';
const NEXT = '[data-testid="timers-next"]';

Given('the app is open on this machine', async () => {
  await $(SIDEBAR).waitForExist({ timeout: 20_000 });
});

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
