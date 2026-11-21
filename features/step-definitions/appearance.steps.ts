/// <reference types="@wdio/globals/types" />
/// <reference types="@wdio/native-types" />
import { Then, When } from '@wdio/cucumber-framework';

const PAGE_HEADING = '[data-testid="content-panel"] h1';
const THEME_CARD = '[data-testid="theme-card"]';

type ThemeCard = { active: boolean; text: string };

async function cardNamed(name: string): Promise<ThemeCard | null> {
  return browser.execute(
    (selector, wanted) => {
      const card = [...document.querySelectorAll<HTMLElement>(selector)].find(
        (candidate) => candidate.querySelector('p')?.textContent?.trim() === wanted,
      );
      if (!card) return null;
      return {
        active: card.querySelector('[data-testid="theme-active"]') !== null,
        text: card.textContent?.trim() ?? '',
      };
    },
    THEME_CARD,
    name,
  );
}

const THEME_FILE = `name = "E2E Theme"
description = "Created by the end-to-end run"

[dark]
background = "#123456"
foreground = "#f8fafc"
card = "#1e3a5f"
primary = "#38bdf8"
`;

When('I upload a theme file', async () => {
  await $(PAGE_HEADING).waitForExist({ timeout: 5_000 });
  await browser.execute((source) => {
    const input = document.querySelector<HTMLInputElement>('[data-testid="theme-upload"]');
    if (!input) throw new Error('The theme file input is missing');
    const file = new File([source], 'e2e-theme.toml', { type: 'text/plain' });
    Object.defineProperty(input, 'files', { value: [file], configurable: true });
    input.dispatchEvent(new Event('change', { bubbles: true }));
  }, THEME_FILE);
});

Then('the theme {string} is listed', async (name: string) => {
  await browser.waitUntil(async () => (await cardNamed(name)) !== null, {
    timeout: 10_000,
    timeoutMsg: `The theme "${name}" is not in the list`,
  });
});

Then('the agent prompt button is on the Appearance page', async () => {
  await $('[data-testid="theme-copy-prompt"]').waitForExist({ timeout: 5_000 });
});

Then('the theme {string} is active', async (name: string) => {
  await browser.waitUntil(async () => (await cardNamed(name))?.active === true, {
    timeout: 10_000,
    timeoutMsg: `The theme "${name}" did not become active`,
  });
});

Then('the page background is {string}', async (colour: string) => {
  await browser.waitUntil(
    async () =>
      (await browser.execute(
        () =>
          getComputedStyle(document.documentElement).getPropertyValue('--background').trim(),
      )) === colour,
    { timeout: 5_000, timeoutMsg: `The page background did not become ${colour}` },
  );
});

When('I remove the theme {string}', async (name: string) => {
  const removed = await browser.execute(
    (selector, wanted) => {
      const card = [...document.querySelectorAll<HTMLElement>(selector)].find(
        (candidate) => candidate.querySelector('p')?.textContent?.trim() === wanted,
      );
      const button = card?.querySelector<HTMLElement>('[data-testid="theme-delete"]');
      if (!button) return false;
      button.click();
      return true;
    },
    THEME_CARD,
    name,
  );
  if (!removed) throw new Error(`No remove button for the theme "${name}"`);
});
