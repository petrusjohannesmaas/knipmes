/// <reference types="@wdio/globals/types" />
/// <reference types="@wdio/native-types" />
import { After, Given, Then, When } from '@wdio/cucumber-framework';
import { spawn, type ChildProcess } from 'node:child_process';

const SIDEBAR = '[data-testid="sidebar"]';
const SIDEBAR_TITLES = `${SIDEBAR} button`;
const PAGE_HEADING = '[data-testid="content-panel"] h1';
const SEARCH = '[data-testid="process-search"]';
const ROW = '[data-testid="process-row"]';
const KILL_BUTTON = '[data-testid="kill-button"]';
const CONFIRM_DIALOG = '[data-testid="confirm-dialog"]';
const CONFIRM_BUTTON = '[data-testid="confirm-button"]';

// The process this scenario started, so its row can be found by PID and the
// scenario can check it really exited. One run starts one at a time.
let started: ChildProcess | null = null;

function startedPid(): number {
  const pid = started?.pid;
  if (pid === undefined) throw new Error('No process was started');
  return pid;
}

async function hasRow(pid: number): Promise<boolean> {
  return browser.execute(
    (selector, id) =>
      [...document.querySelectorAll<HTMLElement>(selector)].some(
        (row) => row.querySelector('[data-testid="process-pid"]')?.textContent?.trim() === String(id),
      ),
    ROW,
    pid,
  );
}

async function clickInRow(pid: number, control: string): Promise<boolean> {
  return browser.execute(
    (selector, id, inner) => {
      const row = [...document.querySelectorAll<HTMLElement>(selector)].find(
        (candidate) =>
          candidate.querySelector('[data-testid="process-pid"]')?.textContent?.trim() === String(id),
      );
      const button = row?.querySelector<HTMLElement>(inner);
      if (!button) return false;
      button.click();
      return true;
    },
    ROW,
    pid,
    control,
  );
}

Given('I started {string} and remembered its PID', async (commandLine: string) => {
  const [program, ...args] = commandLine.split(' ');
  started = spawn(program, args, { stdio: 'ignore' });
  await browser.waitUntil(() => Promise.resolve(started?.pid !== undefined), {
    timeout: 5_000,
    timeoutMsg: `"${commandLine}" did not start`,
  });
});

When('I open Processes and search for {string}', async (text: string) => {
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
    'Processes',
  );
  if (!clicked) throw new Error('No sidebar title reads "Processes"');
  await browser.waitUntil(
    () =>
      browser.execute(
        (selector, wanted) => document.querySelector(selector)?.textContent?.trim() === wanted,
        PAGE_HEADING,
        'Processes',
      ),
    { timeout: 5_000, timeoutMsg: 'The Processes page did not open' },
  );
  await $(SEARCH).waitForExist({ timeout: 10_000 });
  await $(SEARCH).setValue(text);
});

When('I press Kill on the remembered process and confirm', async () => {
  const pid = startedPid();
  await browser.waitUntil(() => hasRow(pid), {
    timeout: 10_000,
    timeoutMsg: `No row for PID ${pid}`,
  });
  if (!(await clickInRow(pid, KILL_BUTTON))) {
    throw new Error(`No Kill button in the row for PID ${pid}`);
  }
  await $(CONFIRM_DIALOG).waitForExist({ timeout: 5_000 });
  await $(CONFIRM_BUTTON).click();
});

Then('the remembered process leaves the list within 6 seconds', async () => {
  const pid = startedPid();
  await browser.waitUntil(async () => !(await hasRow(pid)), {
    timeout: 6_000,
    timeoutMsg: `PID ${pid} is still listed`,
  });
});

Then('the remembered process has exited', async () => {
  const child = started;
  if (!child) throw new Error('No process was started');
  await browser.waitUntil(
    () => Promise.resolve(child.exitCode !== null || child.signalCode !== null),
    { timeout: 5_000, timeoutMsg: `PID ${child.pid} did not exit` },
  );
});

// A failed scenario must not leave its sleep behind.
After(async () => {
  if (started && started.exitCode === null && started.signalCode === null) {
    started.kill('SIGKILL');
  }
  started = null;
});
