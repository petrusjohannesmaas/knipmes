import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { mockIPC } from '@tauri-apps/api/mocks';
import { describe, expect, it } from 'vitest';
import App from '../App.svelte';

const INFO = {
  interfaces: [{ name: 'eth0', state: 'UP', mac: 'aa:bb:cc:dd:ee:ff' }],
  addresses: [{ interface: 'eth0', address: '192.0.2.116/24' }],
  gateway: '192.0.2.1 (eth0)',
  dns: ['100.100.100.100'],
  tailscale: { state: 'Connected', ip: '100.64.0.7' },
};

describe('the Network Info page', () => {
  it('public IP is fetched only on open and refresh', async () => {
    const calls: string[] = [];
    mockIPC((command) => {
      if (command === 'network_info') return INFO;
      if (command === 'public_ip') {
        calls.push(command);
        return '203.0.113.7';
      }
      return undefined;
    });

    render(App);
    await screen.findByTestId('host-input');
    expect(calls).toHaveLength(0);

    await fireEvent.click(screen.getByText('Network Info'));
    await waitFor(() => expect(calls).toHaveLength(1));

    await fireEvent.click(screen.getByTestId('network-refresh'));
    await waitFor(() => expect(calls).toHaveLength(2));
  });

  it('offline shows unavailable and the rest', async () => {
    mockIPC((command) => {
      if (command === 'network_info') return INFO;
      if (command === 'public_ip') return null;
      return undefined;
    });

    render(App);
    await fireEvent.click(screen.getByText('Network Info'));

    const row = await screen.findByTestId('public-ip');
    await waitFor(() => expect(row.textContent).toBe('unavailable'));

    expect((await screen.findByTestId('gateway')).textContent).toBe('192.0.2.1 (eth0)');
  });
});
