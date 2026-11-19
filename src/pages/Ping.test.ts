import { fireEvent, render, screen } from '@testing-library/svelte';
import { mockIPC } from '@tauri-apps/api/mocks';
import { tick } from 'svelte';
import { describe, expect, it, vi } from 'vitest';
import Ping from './Ping.svelte';

describe('the Ping & Traceroute page', () => {
  it("shows the backend's error message", async () => {
    mockIPC((command) => {
      if (command === 'start_net_run') {
        return Promise.reject('"-f" is not a valid host');
      }
      return undefined;
    });

    render(Ping);

    await fireEvent.input(screen.getByTestId('host-input'), { target: { value: '-f' } });
    await fireEvent.click(screen.getByTestId('ping-button'));

    const error = await screen.findByTestId('net-error');
    expect(error.textContent).toContain('"-f" is not a valid host');
    expect(screen.queryAllByTestId('reply-row')).toHaveLength(0);
  });

  it('leaving the page stops the run', async () => {
    const calls: { command: string; args: unknown }[] = [];
    mockIPC((command, args) => {
      calls.push({ command, args });
      if (command === 'start_net_run') return 7;
      return undefined;
    });

    const { unmount } = render(Ping);

    await fireEvent.input(screen.getByTestId('host-input'), { target: { value: '127.0.0.1' } });
    await fireEvent.click(screen.getByTestId('traceroute-button'));
    await vi.waitFor(() => expect(calls.some((c) => c.command === 'start_net_run')).toBe(true));
    await tick();

    unmount();

    const stops = calls.filter((c) => c.command === 'stop_net_run');
    expect(stops).toHaveLength(1);
    expect(stops[0].args).toEqual({ id: 7 });
  });
});
