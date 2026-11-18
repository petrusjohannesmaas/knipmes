// The debug build the e2e run drives.
export const APP_BINARY = './src-tauri/target/debug/knipmes';
// A port of its own, so a run never collides with another Tauri project's
// embedded WebDriver server (the service's default is 4445).
export const EMBEDDED_PORT = 4661;

// Set on the old page so the wait below can tell the reloaded page apart.
const OLD_PAGE_MARKER = '__knipmesOldPage';

// The Tauri service launches the app once for the whole run, so every spec's
// session drives the same window and starts on the page the last spec left
// open. Reloading the webview puts the frontend back at its first page, as a
// launch does, without the cost of relaunching the app.
export async function resetToFirstPage() {
  await $('[data-testid="app-shell"]').waitForExist({ timeout: 20_000 });
  await browser.execute((marker) => {
    (window as unknown as Record<string, boolean>)[marker] = true;
    setTimeout(() => location.reload(), 0);
  }, OLD_PAGE_MARKER);
  await browser.waitUntil(
    async () => {
      try {
        return await browser.execute(
          (marker) =>
            !(window as unknown as Record<string, boolean>)[marker] &&
            document.querySelector('[data-testid="app-shell"]') !== null,
          OLD_PAGE_MARKER,
        );
      } catch {
        return false;
      }
    },
    { timeout: 20_000, interval: 100, timeoutMsg: 'The app did not come back after reloading' },
  );
}
