import '@wdio/tauri-service';
import { APP_BINARY, EMBEDDED_PORT, resetToFirstPage } from './features/step-definitions/app';

// The app asks Cloudflare for the public IP and endoflife.date for versions.
// A proxy that refuses every connection keeps a test run from reaching them.
// The app inherits this process's environment. The driver talks plain HTTP to
// this machine, so it is not affected.
process.env.HTTPS_PROXY = 'http://127.0.0.1:9';
delete process.env.ALL_PROXY;
delete process.env.all_proxy;

// The service reads `tauri:options` at runtime. It is absent from the base
// config capability type, so the cast crosses that gap.
const capabilities = [
  {
    browserName: 'tauri',
    'tauri:options': {
      application: APP_BINARY,
    },
  },
] as unknown as WebdriverIO.Capabilities[];

export const config: WebdriverIO.Config = {
  runner: 'local',
  specs: ['./features/**/*.feature'],
  maxInstances: 1,
  capabilities,
  // The default 4445 is shared with other Tauri projects' test runs.
  services: [['@wdio/tauri-service', { embeddedPort: EMBEDDED_PORT }]],
  framework: 'cucumber',
  cucumberOpts: {
    require: ['./features/step-definitions/*.ts'],
    timeout: 30_000,
  },
  reporters: ['spec'],
  logLevel: 'warn',
  // Every spec gets its own session on the one app the service started, so
  // without this a spec would open on whatever page the last one left.
  async before() {
    await resetToFirstPage();
  },
};
