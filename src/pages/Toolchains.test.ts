import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { mockIPC } from '@tauri-apps/api/mocks';
import { describe, expect, it } from 'vitest';
import App from '../App.svelte';

const TOOLCHAINS = [
  {
    name: 'Node',
    installed: { state: 'Version', version: '24.11.1' },
    latest: '26.13.1',
    warn: true,
  },
  { name: 'Go', installed: { state: 'NotInstalled' }, latest: '1.27.4', warn: false },
  {
    name: 'Python',
    installed: { state: 'Version', version: '3.14.10' },
    latest: null,
    warn: false,
  },
];

function rowNamed(name: string): HTMLElement {
  const row = screen
    .getAllByTestId('toolchain-row')
    .find(
      (candidate) => candidate.querySelector('[data-testid="toolchain-name"]')?.textContent === name,
    );
  if (!row) throw new Error(`No row for ${name}`);
  return row;
}

function cell(row: HTMLElement, id: string): string {
  return row.querySelector(`[data-testid="${id}"]`)?.textContent?.trim() ?? '';
}

describe('the Toolchains page', () => {
  it('shows warnings, not installed and the offline note', async () => {
    mockIPC((command) => {
      if (command === 'toolchains') return TOOLCHAINS;
      return undefined;
    });

    render(App);
    await fireEvent.click(screen.getByText('Toolchains'));

    await waitFor(() => expect(screen.getAllByTestId('toolchain-row')).toHaveLength(3));

    expect(cell(rowNamed('Node'), 'toolchain-installed')).toBe('24.11.1');
    expect(cell(rowNamed('Node'), 'toolchain-latest')).toBe('26.13.1');
    expect(cell(rowNamed('Node'), 'toolchain-status')).toContain('Update available');
    expect(cell(rowNamed('Go'), 'toolchain-installed')).toBe('Not installed');
    expect(cell(rowNamed('Go'), 'toolchain-status')).toBe('');
    expect(cell(rowNamed('Python'), 'toolchain-status')).toBe('could not check latest');
  });
});
