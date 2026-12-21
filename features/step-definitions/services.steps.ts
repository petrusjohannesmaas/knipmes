/// <reference types="@wdio/globals/types" />
/// <reference types="@wdio/native-types" />
import { Given, Then, When } from '@wdio/cucumber-framework';
import { fakeBackend } from './fakes';

const SIDEBAR_TITLES = '[data-testid="sidebar"] button';
const PAGE_HEADING = '[data-testid="content-panel"] h1';
const ROW = '[data-testid="service-row"]';

async function rowNamed(name: string): Promise<{ scope: string; state: string } | null> {
  return browser.execute(
    (selector, wanted) => {
      const row = [...document.querySelectorAll<HTMLElement>(selector)].find(
        (candidate) =>
          candidate.querySelector('[data-testid="service-name"]')?.textContent?.trim() === wanted,
      );
      if (!row) return null;
      return {
        scope: row.querySelector('[data-testid="service-scope-cell"]')?.textContent?.trim() ?? '',
        state: row.querySelector('[data-testid="service-active"]')?.textContent?.trim() ?? '',
      };
    },
    ROW,
    name,
  );
}

When('I open Services', async () => {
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
    'Services',
  );
  if (!clicked) throw new Error('No sidebar title reads "Services"');
  await browser.waitUntil(
    () =>
      browser.execute(
        (selector, wanted) => document.querySelector(selector)?.textContent?.trim() === wanted,
        PAGE_HEADING,
        'Services',
      ),
    { timeout: 5_000, timeoutMsg: 'The Services page did not open' },
  );
});

Then(
  '{string} is listed with scope {string} and state {string}',
  async (name: string, scope: string, state: string) => {
    await browser.waitUntil(async () => (await rowNamed(name)) !== null, {
      timeout: 10_000,
      timeoutMsg: `No row for ${name}`,
    });
    const row = await rowNamed(name);
    expect(row?.scope).toBe(scope);
    expect(row?.state).toBe(state);
  },
);

Given('the backend reports running, stopped and failed units', async () => {
  const unit = (name: string, active: string) => ({ name, scope: 'system', active, enabled: 'enabled' });
  await fakeBackend({
    list_services: {
      units: [unit('backup.service', 'failed'), unit('rsync.service', 'inactive'), unit('ssh.service', 'active')],
      errors: [],
    },
  });
});

Then('the header counts {string} and {string}', async (running: string, failed: string) => {
  await browser.waitUntil(
    () =>
      browser.execute(
        (wanted) => {
          const panel = document.querySelector('[data-testid="content-panel"]');
          const texts = [...(panel?.querySelectorAll('span') ?? [])].map((span) =>
            span.textContent?.trim(),
          );
          return wanted.every((text) => texts.includes(text));
        },
        [running, failed],
      ),
    { timeout: 5_000, timeoutMsg: `The header did not count ${running} and ${failed}` },
  );
});

Then('only the row for {string} is tinted', async (name: string) => {
  const tinted = await browser.execute((selector) => {
    return [...document.querySelectorAll(selector)]
      .filter((row) => getComputedStyle(row).backgroundColor !== 'rgba(0, 0, 0, 0)')
      .map((row) => row.querySelector('[data-testid="service-name"]')?.textContent?.trim());
  }, ROW);
  expect(tinted).toEqual([name]);
});

When('I filter services by the state {string}', async (label: string) => {
  // Choosing an option through the embedded driver fires no change event, so
  // set the value and fire it, as a choice by hand would.
  await browser.execute((wanted) => {
    const select = document.querySelector<HTMLSelectElement>(
      'select[aria-label="Filter services by state"]',
    )!;
    select.value = [...select.options].find((option) => option.text === wanted)!.value;
    select.dispatchEvent(new Event('change', { bubbles: true }));
  }, label);
});

Then('the services listed are {string}', async (names: string) => {
  await browser.waitUntil(
    async () =>
      (await browser.execute(() =>
        [...document.querySelectorAll('[data-testid="service-name"]')]
          .map((cell) => cell.textContent?.trim())
          .join(', '),
      )) === names,
    { timeout: 5_000, timeoutMsg: `The services listed were not ${names}` },
  );
});
