/// <reference types="@wdio/globals/types" />
/// <reference types="@wdio/native-types" />
import { Given, Then, When } from '@wdio/cucumber-framework';
import { fakeBackend } from './fakes';

const SIDEBAR = '[data-testid="sidebar"]';
const SIDEBAR_TITLES = `${SIDEBAR} button`;
const PAGE_HEADING = '[data-testid="content-panel"] h1';
const ROW = '[data-testid="toolchain-row"]';

When('I open Toolchains', async () => {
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
    'Toolchains',
  );
  if (!clicked) throw new Error('No sidebar title reads "Toolchains"');
  await browser.waitUntil(
    () =>
      browser.execute(
        (selector, wanted) => document.querySelector(selector)?.textContent?.trim() === wanted,
        PAGE_HEADING,
        'Toolchains',
      ),
    { timeout: 5_000, timeoutMsg: 'The Toolchains page did not open' },
  );
});

Then('Node, Rust, Python and Go each show an installed version number', async () => {
  await browser.waitUntil(
    async () => {
      const rows = await browser.execute(
        (selector) =>
          [...document.querySelectorAll<HTMLElement>(selector)].map((row) => ({
            name: row.querySelector('[data-testid="toolchain-name"]')?.textContent?.trim() ?? '',
            installed:
              row.querySelector('[data-testid="toolchain-installed"]')?.textContent?.trim() ?? '',
          })),
        ROW,
      );
      return ['Node', 'Rust', 'Python', 'Go'].every((wanted) => {
        const row = rows.find((candidate) => candidate.name === wanted);
        return row !== undefined && /\d+\.\d+/.test(row.installed);
      });
    },
    { timeout: 30_000, timeoutMsg: 'Not every language showed an installed version' },
  );
});

Given('the backend reports an outdated Node and a current Go', async () => {
  await fakeBackend({
    toolchains: [
      { name: 'Node', installed: { state: 'Version', version: '24.11.1' }, latest: '26.13.1', warn: true },
      { name: 'Go', installed: { state: 'Version', version: '1.27.4' }, latest: '1.27.4', warn: false },
    ],
  });
});

async function toolchainText(name: string): Promise<string> {
  return browser.execute(
    (selector, wanted) =>
      [...document.querySelectorAll(selector)].find(
        (row) => row.querySelector('[data-testid="toolchain-name"]')?.textContent?.trim() === wanted,
      )?.textContent ?? '',
    ROW,
    name,
  );
}

Then('{word} says {string}', async (name: string, text: string) => {
  await browser.waitUntil(async () => (await toolchainText(name)).includes(text), {
    timeout: 5_000,
    timeoutMsg: `${name} did not say "${text}"`,
  });
});

Then('{word} says nothing about being behind', async (name: string) => {
  const text = await toolchainText(name);
  expect(text).toContain('Up to date');
  expect(text).not.toContain('behind');
});
