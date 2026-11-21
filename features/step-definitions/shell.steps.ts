import { Given, When, Then } from '@wdio/cucumber-framework';
import { hostname, userInfo } from 'node:os';

const SIDEBAR = '[data-testid="sidebar"]';
const SIDEBAR_TITLES = '[data-testid="sidebar-tool"]';
const PAGE_HEADING = '[data-testid="content-panel"] h1';
const MACHINE_HOSTNAME = '[data-testid="machine-hostname"]';
const MACHINE_USER = '[data-testid="machine-user"]';
const MACHINE_INITIAL = '[data-testid="machine-initial"]';

async function waitForShell() {
  await $(SIDEBAR).waitForExist({ timeout: 20_000 });
}

Given('the app has started', waitForShell);

Given('the app is open', waitForShell);

When('the window shows', async () => {
  await browser.waitUntil(async () => (await browser.getTitle()) === 'Knipmes', {
    timeout: 20_000,
    timeoutMsg: 'The window title was not Knipmes',
  });
});

Then(
  'the sidebar lists exactly {string}, {string}, {string}, {string}, {string}, {string}, {string} in that order',
  async (
    first: string,
    second: string,
    third: string,
    fourth: string,
    fifth: string,
    sixth: string,
    seventh: string,
  ) => {
    const listed = await $$(SIDEBAR_TITLES).map((button) => button.getText());
    expect(listed.map((title) => title.trim())).toEqual([
      first,
      second,
      third,
      fourth,
      fifth,
      sixth,
      seventh,
    ]);
  },
);

Then('the sidebar has no headings', async () => {
  const headings = await browser.execute((selector) => {
    const sidebar = document.querySelector(selector);
    if (!sidebar) throw new Error('The sidebar is missing');
    return sidebar.querySelectorAll('h1, h2, h3, h4, h5, h6, [role="heading"]').length;
  }, SIDEBAR);
  expect(headings).toBe(0);
});

Then('the page heading is {string}', async (title: string) => {
  const heading = await $(PAGE_HEADING).getText();
  expect(heading.trim()).toBe(title);
});

Then("the machine box shows this machine's hostname and user", async () => {
  const expected = hostname();
  await browser.waitUntil(
    async () => (await $(MACHINE_HOSTNAME).getText()).trim() === expected,
    { timeout: 5_000, timeoutMsg: `The machine box did not show ${expected}` },
  );

  expect((await $(MACHINE_USER).getText()).trim()).toBe(userInfo().username);
  expect((await $(MACHINE_INITIAL).getText()).trim()).toBe(expected.charAt(0).toUpperCase());
});

When('I click {string}', async (title: string) => {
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
    title,
  );
  if (!clicked) {
    throw new Error(`No sidebar title reads "${title}"`);
  }
  await browser.waitUntil(
    () =>
      browser.execute(
        (selector, wanted) => document.querySelector(selector)?.textContent?.trim() === wanted,
        PAGE_HEADING,
        title,
      ),
    { timeout: 5_000, timeoutMsg: `The ${title} page did not open` },
  );
});

Then('only the {string} title has aria-current="page"', async (title: string) => {
  const marked = await browser.execute((selector) => {
    return [...document.querySelectorAll<HTMLElement>(selector)]
      .filter((button) => button.getAttribute('aria-current') === 'page')
      .map((button) => button.textContent?.trim() ?? '');
  }, SIDEBAR_TITLES);
  expect(marked).toEqual([title]);
});
