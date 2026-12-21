/// <reference types="@wdio/globals/types" />
import { After } from '@wdio/cucumber-framework';
import { resetToFirstPage } from './app';

// Fixed backend answers, for scenarios whose result would otherwise depend on
// what this machine is doing.
//
// `browser.tauri.mock()` does not reach this app. It wraps
// `window.__TAURI__.core.invoke`, while the app's imported `invoke` calls
// `__TAURI_INTERNALS__.invoke`, which Tauri defines as read only. Underneath,
// each command is a `fetch` of `ipc://localhost/<command>`, so answer there.
let faked = false;

export async function fakeBackend(answers: Record<string, unknown>) {
  // Reload first, so the page asked for next mounts afresh and reads the fakes.
  await resetToFirstPage();
  faked = true;
  await browser.execute((replies) => {
    const realFetch = window.fetch.bind(window);
    window.fetch = (input, init) => {
      const url = String(input instanceof Request ? input.url : input);
      const command = url.replace('ipc://localhost/', '');
      if (!url.startsWith('ipc://') || !(command in replies)) return realFetch(input, init);
      return Promise.resolve(
        new Response(JSON.stringify(replies[command]), {
          headers: { 'Content-Type': 'application/json', 'Tauri-Response': 'ok' },
        }),
      );
    };
  }, answers);
}

// The next scenario in the same file must see the real backend again.
After(async () => {
  if (!faked) return;
  faked = false;
  await resetToFirstPage();
});
