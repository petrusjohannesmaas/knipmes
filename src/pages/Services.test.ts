import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { mockIPC } from '@tauri-apps/api/mocks';
import { describe, expect, it } from 'vitest';
import Services from './Services.svelte';

const LIST = {
  units: [
    { name: 'getty@tty1.service', scope: 'system', active: 'active', enabled: '-' },
    { name: 'rsync.service', scope: 'system', active: 'inactive', enabled: 'disabled' },
    { name: 'ssh.service', scope: 'system', active: 'active', enabled: 'enabled' },
    { name: 'syncthing.service', scope: 'user', active: 'inactive', enabled: 'disabled' },
  ],
  errors: [],
};

describe('the Services page', () => {
  it('filters by name and scope', async () => {
    mockIPC((command) => {
      if (command === 'list_services') return LIST;
      return undefined;
    });

    render(Services);
    expect(await screen.findAllByTestId('service-row')).toHaveLength(4);

    await fireEvent.input(screen.getByTestId('service-filter'), {
      target: { value: 'SS' },
    });
    expect(screen.getAllByTestId('service-name').map((cell) => cell.textContent)).toEqual([
      'ssh.service',
    ]);

    await fireEvent.change(screen.getByTestId('service-scope'), {
      target: { value: 'user' },
    });
    expect(screen.queryAllByTestId('service-row')).toHaveLength(0);

    await fireEvent.input(screen.getByTestId('service-filter'), {
      target: { value: '' },
    });
    expect(screen.getAllByTestId('service-name').map((cell) => cell.textContent)).toEqual([
      'syncthing.service',
    ]);
  });

  it('stop asks first', async () => {
    const actions: { command: string; args: unknown }[] = [];
    mockIPC((command, args) => {
      if (command === 'list_services') {
        return {
          units: [{ name: 'ssh.service', scope: 'system', active: 'active', enabled: 'enabled' }],
          errors: [],
        };
      }
      actions.push({ command, args });
      if (command === 'service_action') return { active: 'inactive', enabled: 'enabled' };
      return undefined;
    });

    render(Services);
    await screen.findByText('ssh.service');

    await fireEvent.click(screen.getByTestId('service-stop-button'));
    expect(actions).toHaveLength(0);

    await screen.findByTestId('confirm-dialog');
    await fireEvent.click(screen.getByTestId('cancel-button'));
    expect(actions).toHaveLength(0);
    expect(screen.queryByTestId('confirm-dialog')).toBeNull();

    await fireEvent.click(screen.getByTestId('service-stop-button'));
    await fireEvent.click(screen.getByTestId('confirm-button'));

    await waitFor(() =>
      expect(screen.getByTestId('service-active').textContent).toBe('inactive'),
    );
    expect(actions).toEqual([
      {
        command: 'service_action',
        args: { scope: 'system', name: 'ssh.service', action: 'stop' },
      },
    ]);
  });

  it('a refusal shows the error and keeps the state', async () => {
    mockIPC((command) => {
      if (command === 'list_services') {
        return {
          units: [
            { name: 'ssh.service', scope: 'system', active: 'inactive', enabled: 'disabled' },
          ],
          errors: [],
        };
      }
      if (command === 'service_action') {
        return Promise.reject('Failed to start ssh.service: Access denied');
      }
      return undefined;
    });

    render(Services);
    await screen.findByText('ssh.service');
    expect(screen.getByTestId('service-active').textContent).toBe('inactive');

    await fireEvent.click(screen.getByTestId('service-start-button'));

    const error = await screen.findByTestId('service-error');
    expect(error.textContent).toContain('Failed to start ssh.service: Access denied');
    expect(screen.getByTestId('service-active').textContent).toBe('inactive');
  });
});
