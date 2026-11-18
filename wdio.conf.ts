import '@wdio/tauri-service';
import { APP_BINARY, EMBEDDED_PORT } from './features/step-definitions/app';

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
};
