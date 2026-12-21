/// <reference types="@wdio/globals/types" />
/// <reference types="@wdio/native-types" />
import { Given, Then, When } from '@wdio/cucumber-framework';
import { fakeBackend } from './fakes';

const SIDEBAR_TITLES = '[data-testid="sidebar"] button';
const PAGE_HEADING = '[data-testid="content-panel"] h1';
const ADDRESS_ROW = '[data-testid="address-row"]';
const GATEWAY = '[data-testid="gateway"]';
const DNS_SERVER = '[data-testid="dns-server"]';
const TAILSCALE = '[data-testid="tailscale"]';

When('I open Network Info', async () => {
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
    'Network Info',
  );
  if (!clicked) throw new Error('No sidebar title reads "Network Info"');
  await browser.waitUntil(
    () =>
      browser.execute(
        (selector, wanted) => document.querySelector(selector)?.textContent?.trim() === wanted,
        PAGE_HEADING,
        'Network Info',
      ),
    { timeout: 5_000, timeoutMsg: 'The Network Info page did not open' },
  );
});

Then('an IPv4 address, a gateway and at least one DNS server show', async () => {
  await browser.waitUntil(
    async () => {
      const shown = await browser.execute(
        (selectors) => ({
          addresses: [...document.querySelectorAll<HTMLElement>(selectors.addresses)].map(
            (row) => row.textContent?.trim() ?? '',
          ),
          gateway:
            document.querySelector<HTMLElement>(selectors.gateway)?.textContent?.trim() ?? '',
          dns: [...document.querySelectorAll<HTMLElement>(selectors.dns)].map(
            (server) => server.textContent?.trim() ?? '',
          ),
        }),
        { addresses: ADDRESS_ROW, gateway: GATEWAY, dns: DNS_SERVER },
      );
      const ipv4 = /\b\d{1,3}(\.\d{1,3}){3}\/\d+\b/;
      return (
        shown.addresses.some((text) => ipv4.test(text)) &&
        shown.gateway.length > 0 &&
        shown.dns.filter((text) => text.length > 0).length > 0
      );
    },
    { timeout: 10_000, timeoutMsg: 'The local network values did not show' },
  );
});

Then('Tailscale shows one of Connected, Disconnected or Not installed', async () => {
  await browser.waitUntil(
    async () => {
      const text = await browser.execute(
        (selector) => document.querySelector<HTMLElement>(selector)?.textContent?.trim() ?? '',
        TAILSCALE,
      );
      return /^(Connected|Disconnected|Not installed)/.test(text);
    },
    { timeout: 10_000, timeoutMsg: 'No Tailscale state showed' },
  );
});

// Loopback and IPv6 come first, so the route has to pick the LAN address.
Given('the backend reports a network behind a gateway', async () => {
  await fakeBackend({
    network_info: {
      interfaces: [
        { name: 'lo', state: 'UNKNOWN', mac: null },
        { name: 'eth0', state: 'UP', mac: 'aa:bb:cc:dd:ee:ff' },
      ],
      addresses: [
        { interface: 'lo', address: '127.0.0.1/8' },
        { interface: 'eth0', address: '2001:db8::1/64' },
        { interface: 'eth0', address: '192.0.2.116/24' },
      ],
      gateway: '192.0.2.1 (eth0)',
      dns: ['192.0.2.1'],
      tailscale: { state: 'Disconnected' },
    },
    public_ip: '203.0.113.7',
  });
});

Then(
  'the route reads {string}, {string} and {string} from left to right',
  async (local: string, gateway: string, publicAddress: string) => {
    const wanted = [local, gateway, publicAddress];
    await browser.waitUntil(
      () =>
        browser.execute((values) => {
          const route = document.querySelector('[aria-label="Network summary"]');
          if (!route) return false;
          const spans = [...route.querySelectorAll('span')];
          const boxes = values.map((value) =>
            spans.find((span) => span.textContent?.trim() === value)?.getBoundingClientRect(),
          );
          return boxes.every(
            (box, index) =>
              box !== undefined &&
              (index === 0 ||
                (box.left > boxes[index - 1]!.right && Math.abs(box.top - boxes[index - 1]!.top) < 1)),
          );
        }, wanted),
      { timeout: 5_000, timeoutMsg: `The route did not read ${wanted.join(', ')}` },
    );
  },
);
