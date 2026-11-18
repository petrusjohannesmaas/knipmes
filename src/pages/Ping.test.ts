import { fireEvent, render, screen } from '@testing-library/svelte';
import { mockIPC } from '@tauri-apps/api/mocks';
import { describe, expect, it } from 'vitest';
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
});
