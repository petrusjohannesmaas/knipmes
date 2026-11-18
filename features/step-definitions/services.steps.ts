/// <reference types="@wdio/globals/types" />
/// <reference types="@wdio/native-types" />
import { Then, When } from '@wdio/cucumber-framework';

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
