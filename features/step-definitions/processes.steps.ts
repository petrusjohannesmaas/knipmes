/// <reference types="@wdio/globals/types" />
/// <reference types="@wdio/native-types" />
import { After, Given, Then, When } from '@wdio/cucumber-framework';
import { spawn, type ChildProcess } from 'node:child_process';
import { fakeBackend } from './fakes';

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

function fakeProcess(pid: number, name: string, cpu: number, megabytes: number) {
  return {
    pid,
    name,
    user: 'alice',
    cpu,
    memory_bytes: megabytes * 1_048_576,
    nice: 0,
    command_line: `/usr/bin/${name}`,
  };
}

const SHEET = '[data-testid="inspect-panel"]';

// Each sort gives a different order, and none is the order sent.
Given('the backend reports three processes', async () => {
  const bravo = fakeProcess(200, 'bravo', 50, 100);
  await fakeBackend({
    list_processes: [fakeProcess(300, 'alpha', 1, 900), bravo, fakeProcess(100, 'charlie', 10, 500)],
    inspect_process: { ...bravo, ppid: 1, state: 'S (sleeping)', start_time: 1_795_000_000, threads: 3 },
  });
});

When('I sort the processes by {string}', async (label: string) => {
  await $('[aria-label="Sort processes by"]').$(`button=${label}`).click();
});

Then('the processes are listed as {string}', async (names: string) => {
  await browser.waitUntil(
    async () =>
      (await browser.execute(() =>
        [...document.querySelectorAll('[data-testid="process-name"]')]
          .map((cell) => cell.textContent?.trim())
          .join(', '),
      )) === names,
    { timeout: 5_000, timeoutMsg: `The processes were not listed as ${names}` },
  );
});

When('I press Inspect on {string}', async (name: string) => {
  await browser.waitUntil(
    () =>
      browser.execute((wanted) => {
        const row = [...document.querySelectorAll('[data-testid="process-row"]')].find(
          (candidate) =>
            candidate.querySelector('[data-testid="process-name"]')?.textContent?.trim() === wanted,
        );
        const button = row?.querySelector<HTMLElement>('[data-testid="inspect-button"]');
        button?.click();
        return Boolean(button);
      }, name),
    { timeout: 5_000, timeoutMsg: `No Inspect button for ${name}` },
  );
});

// The sheet slides in, so wait for it to come to rest against the edge.
Then('a side sheet for {string} covers the right edge of the window', async (name: string) => {
  await browser.waitUntil(
    () =>
      browser.execute(
        (selector, wanted) => {
          const sheet = document.querySelector(selector);
          if (!sheet) return false;
          const box = sheet.getBoundingClientRect();
          return (
            sheet.querySelector('[data-testid="inspect-name"]')?.textContent?.trim() === wanted &&
            Math.abs(box.right - document.documentElement.clientWidth) < 1 &&
            Math.abs(box.top) < 1 &&
            Math.abs(box.height - window.innerHeight) < 1 &&
            box.width < window.innerWidth
          );
        },
        SHEET,
        name,
      ),
    { timeout: 5_000, timeoutMsg: `No side sheet for ${name} at the right edge` },
  );
});

When('I close the side sheet', async () => {
  await $('[data-testid="inspect-close-button"]').click();
});

Then('the side sheet is gone', async () => {
  await $(SHEET).waitForExist({ reverse: true, timeout: 5_000 });
});
