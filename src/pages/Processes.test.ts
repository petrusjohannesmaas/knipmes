import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { mockIPC } from '@tauri-apps/api/mocks';
import { afterEach, describe, expect, it, vi } from 'vitest';
import Processes from './Processes.svelte';

const SLEEP = {
  pid: 4242,
  name: 'sleep',
  user: 'alice',
  cpu: 0,
  memory_bytes: 2_097_152,
  nice: 0,
  command_line: '/usr/bin/sleep 600',
};

const FIREFOX = {
  pid: 5150,
  name: 'firefox',
  user: 'alice',
  cpu: 1.5,
  memory_bytes: 1_048_576,
  nice: 0,
  command_line: '/usr/lib/firefox/firefox',
};

afterEach(() => {
  vi.useRealTimers();
});

describe('the Processes page', () => {
  it('refreshes every 5 seconds', async () => {
    vi.useFakeTimers();
    const calls: string[] = [];
    mockIPC((command) => {
      if (command === 'list_processes') {
        calls.push(command);
        return [SLEEP];
      }
      return undefined;
    });

    render(Processes);
    await vi.advanceTimersByTimeAsync(0);
    expect(calls).toHaveLength(1);

    await vi.advanceTimersByTimeAsync(5_000);
    expect(calls).toHaveLength(2);
  });

  it('search matches name or command line', async () => {
    mockIPC((command) => {
      if (command === 'list_processes') return [FIREFOX, SLEEP];
      return undefined;
    });

    render(Processes);
    expect(await screen.findAllByTestId('process-row')).toHaveLength(2);

    const search = screen.getByTestId('process-search');
    await fireEvent.input(search, { target: { value: '600' } });
    expect(screen.getAllByTestId('process-name').map((cell) => cell.textContent)).toEqual([
      'sleep',
    ]);

    await fireEvent.input(search, { target: { value: 'FIRE' } });
    expect(screen.getAllByTestId('process-name').map((cell) => cell.textContent)).toEqual([
      'firefox',
    ]);
  });

  it('confirming sends the chosen signal', async () => {
    const calls: { command: string; args: unknown }[] = [];
    mockIPC((command, args) => {
      if (command === 'list_processes') return [SLEEP];
      calls.push({ command, args });
      return undefined;
    });

    render(Processes);
    await screen.findByText('sleep');

    await fireEvent.click(screen.getByTestId('kill-button'));
    await fireEvent.click(screen.getByTestId('confirm-button'));
    expect(calls).toContainEqual({
      command: 'kill_process',
      args: { pid: 4242, force: false },
    });

    await fireEvent.click(screen.getByTestId('force-kill-button'));
    await fireEvent.click(screen.getByTestId('confirm-button'));
    expect(calls).toContainEqual({
      command: 'kill_process',
      args: { pid: 4242, force: true },
    });
  });

  it('cancel sends no signal', async () => {
    const calls: string[] = [];
    mockIPC((command) => {
      if (command === 'list_processes') return [SLEEP];
      calls.push(command);
      return undefined;
    });

    render(Processes);
    await screen.findByText('sleep');

    await fireEvent.click(screen.getByTestId('kill-button'));
    expect(screen.getByTestId('confirm-dialog')).toBeTruthy();

    await fireEvent.click(screen.getByTestId('cancel-button'));

    expect(calls).not.toContain('kill_process');
    expect(screen.queryByTestId('confirm-dialog')).toBeNull();
  });

  it('renice shows the new value', async () => {
    let nice = 0;
    const calls: unknown[] = [];
    mockIPC((command, args) => {
      if (command === 'list_processes') return [{ ...SLEEP, nice }];
      if (command === 'renice_process') {
        calls.push(args);
        nice = 10;
      }
      return undefined;
    });

    render(Processes);
    await screen.findByText('sleep');
    expect(screen.getByTestId('process-nice').textContent).toBe('0');

    await fireEvent.input(screen.getByTestId('nice-input'), { target: { value: '10' } });
    await fireEvent.click(screen.getByTestId('apply-nice-button'));

    await waitFor(() => expect(screen.getByTestId('process-nice').textContent).toBe('10'));
    expect(calls).toContainEqual({ pid: 4242, nice: 10 });
  });

  it('a refusal shows the system message', async () => {
    mockIPC((command) => {
      if (command === 'list_processes') {
        return [{ ...SLEEP, pid: 1, name: 'systemd', user: 'root', command_line: '/sbin/init' }];
      }
      if (command === 'kill_process') {
        return Promise.reject('kill: (1) - Operation not permitted');
      }
      return undefined;
    });

    render(Processes);
    await screen.findByText('systemd');

    await fireEvent.click(screen.getByTestId('kill-button'));
    await fireEvent.click(screen.getByTestId('confirm-button'));

    const error = await screen.findByTestId('process-error');
    expect(error.textContent).toContain('kill: (1) - Operation not permitted');
    expect(screen.getAllByTestId('process-pid').map((cell) => cell.textContent)).toEqual(['1']);
  });

  it('inspect shows the details', async () => {
    mockIPC((command) => {
      if (command === 'list_processes') return [SLEEP];
      if (command === 'inspect_process') {
        return {
          ...SLEEP,
          ppid: 1,
          state: 'S (sleeping)',
          start_time: 1_795_000_123,
          threads: 3,
        };
      }
      return undefined;
    });

    render(Processes);
    await screen.findByText('sleep');

    await fireEvent.click(screen.getByTestId('inspect-button'));

    await screen.findByTestId('inspect-panel');
    expect(screen.getByTestId('inspect-command-line').textContent).toBe('/usr/bin/sleep 600');
    expect(screen.getByTestId('inspect-user').textContent).toBe('alice');
    expect(screen.getByTestId('inspect-pid').textContent).toBe('4242');
    expect(screen.getByTestId('inspect-ppid').textContent).toBe('1');
    expect(screen.getByTestId('inspect-state').textContent).toBe('S (sleeping)');
    expect(screen.getByTestId('inspect-cpu').textContent).toBe('0.0');
    expect(screen.getByTestId('inspect-memory').textContent).toBe('2.0');
    expect(screen.getByTestId('inspect-nice').textContent).toBe('0');
    expect(screen.getByTestId('inspect-start-time').textContent).toBe(
      new Date(1_795_000_123 * 1_000).toLocaleString(),
    );
    expect(screen.getByTestId('inspect-threads').textContent).toBe('3');
  });
});
