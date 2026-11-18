import { Given, Then, When } from '@wdio/cucumber-framework';

const HOST_INPUT = '[data-testid="host-input"]';
const PING_BUTTON = '[data-testid="ping-button"]';
const TRACEROUTE_BUTTON = '[data-testid="traceroute-button"]';
const STATUS = '[data-testid="net-status"]';
const REPLY_ROW = '[data-testid="reply-row"]';
const HOP_ROW = '[data-testid="hop-row"]';

// The app opens on Ping & Traceroute, so the page is there once the shell and
// its host field are.
Given('the Ping & Traceroute page is open', async () => {
  await $('[data-testid="sidebar"]').waitForExist({ timeout: 20_000 });
  await $(HOST_INPUT).waitForExist({ timeout: 20_000 });
});

When('I type {string} and press Ping', async (host: string) => {
  await $(HOST_INPUT).setValue(host);
  await $(PING_BUTTON).click();
});

When('I type {string} and press Traceroute', async (host: string) => {
  await $(HOST_INPUT).setValue(host);
  await $(TRACEROUTE_BUTTON).click();
});

Then('at least one reply row appears', async () => {
  await browser.waitUntil(async () => (await $$(REPLY_ROW)).length > 0, {
    timeout: 20_000,
    timeoutMsg: 'No reply row appeared',
  });
});

Then('the page says {string}', async (text: string) => {
  await browser.waitUntil(
    async () => (await $(STATUS).getText()).trim() === text,
    { timeout: 20_000, timeoutMsg: `The page did not say "${text}"` },
  );
});

Then('hop 1 appears', async () => {
  await browser.waitUntil(
    async () => {
      const rows = await $$(HOP_ROW).map((row) => row.getText());
      return rows.some((row) => row.trim().startsWith('1'));
    },
    { timeout: 20_000, timeoutMsg: 'Hop 1 did not appear' },
  );
});
