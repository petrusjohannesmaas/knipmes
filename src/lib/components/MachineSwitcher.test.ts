import { render, screen } from '@testing-library/svelte';
import { mockIPC } from '@tauri-apps/api/mocks';
import { describe, expect, it } from 'vitest';
import MachineSwitcher from './MachineSwitcher.svelte';

function answer(hostname: string, user: string) {
  mockIPC((command) => {
    if (command === 'machine_identity') return { hostname, user };
    return undefined;
  });
}

describe('the machine switcher', () => {
  it('shows the hostname, its first letter and the user', async () => {
    answer('workstation', 'alice');

    render(MachineSwitcher);

    await screen.findByText('workstation');
    expect(screen.getByTestId('machine-hostname').textContent?.trim()).toBe('workstation');
    expect(screen.getByTestId('machine-initial').textContent?.trim()).toBe('W');
    expect(screen.getByTestId('machine-user').textContent?.trim()).toBe('alice');
  });

  it('still fills the box when the machine gives no name', async () => {
    answer('', '');

    render(MachineSwitcher);

    expect(await screen.findByText('Unknown host')).toBeTruthy();
    expect(screen.getByTestId('machine-initial').textContent?.trim()).toBe('?');
    expect(screen.getByTestId('machine-user').textContent?.trim()).toBe('Unknown user');
  });
});
