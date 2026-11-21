import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import Appearance from './Appearance.svelte';
import { appearance } from '$lib/theme/appearance.svelte';

vi.mock('$lib/theme/storage', () => ({
  loadSettings: vi.fn(async () => null),
  saveSettings: vi.fn(async () => {}),
}));

function reset(): void {
  appearance.customThemes = [];
  appearance.themeId = 'knipmes';
  appearance.mode = 'system';
  appearance.clearError();
  appearance.setTheme('knipmes');
  appearance.setMode('system');
  document.documentElement.className = '';
  document.documentElement.removeAttribute('style');
  document.documentElement.removeAttribute('data-theme');
}

beforeEach(reset);

afterEach(() => {
  cleanup();
  Reflect.deleteProperty(navigator, 'clipboard');
});

async function pickFile(source: string, name = 'theme.toml'): Promise<void> {
  const input = screen.getByTestId('theme-upload') as HTMLInputElement;
  const file = new File([source], name, { type: 'text/plain' });
  Object.defineProperty(input, 'files', { value: [file], configurable: true });
  await fireEvent.change(input);
}

describe('the Appearance page', () => {
  it('lists the built-in themes', () => {
    render(Appearance);

    const ids = screen.getAllByTestId('theme-card').map((card) => card.getAttribute('data-theme-id'));
    expect(ids).toEqual(['knipmes', 'nord', 'rose-pine']);
    expect(screen.getByTestId('theme-count').textContent).toContain('3');
  });

  it('changes the colour mode and the document class', async () => {
    render(Appearance);

    await fireEvent.click(screen.getByTestId('appearance-mode-dark'));
    expect(appearance.mode).toBe('dark');
    expect(document.documentElement.classList.contains('dark')).toBe(true);

    await fireEvent.click(screen.getByTestId('appearance-mode-light'));
    expect(appearance.mode).toBe('light');
    expect(document.documentElement.classList.contains('dark')).toBe(false);

    await fireEvent.click(screen.getByTestId('appearance-mode-system'));
    expect(appearance.mode).toBe('system');
  });

  it('applies an uploaded theme and shows it in the list', async () => {
    render(Appearance);

    await pickFile(`
name = "E2E Test"
description = "Uploaded in a test"
[dark]
background = "#123456"
foreground = "#fedcba"
`);

    const message = await screen.findByTestId('theme-message');
    expect(message.textContent).toContain('E2E Test');
    expect(screen.getByTestId('theme-count').textContent).toContain('4');
    expect(document.documentElement.style.getPropertyValue('--background')).toBe('#123456');
    expect(document.documentElement.dataset.theme).toBe('custom:e2e-test');
    expect(screen.getByText('E2E Test')).toBeTruthy();
  });

  it('copies an agent prompt and has no format block', async () => {
    const writeText = vi.fn(async () => {});
    Object.defineProperty(navigator, 'clipboard', { value: { writeText }, configurable: true });

    render(Appearance);

    expect(screen.queryByText('Theme format')).toBeNull();

    await fireEvent.click(screen.getByTestId('theme-copy-prompt'));

    await waitFor(() => expect(writeText).toHaveBeenCalledTimes(1));
    const prompt = writeText.mock.calls[0][0] as string;
    expect(prompt).toContain('name = "Midnight"');
    expect(prompt).toContain('card-foreground');
    expect(prompt).toContain('sidebar-accent-foreground');
    await waitFor(() =>
      expect(screen.getByTestId('theme-copy-prompt').textContent).toContain('Copied'),
    );
  });

  it('shows a readable error for a broken theme file', async () => {
    render(Appearance);

    await pickFile('name = "Broken"\n[dark]\nbackground = "chrome"');

    const error = await screen.findByTestId('theme-error');
    expect(error.textContent).toContain('not a colour');
    expect(screen.queryByTestId('theme-message')).toBeNull();
  });

  it('removes an uploaded theme and returns to the default', async () => {
    render(Appearance);
    await pickFile('name = "Disposable"\n[dark]\nbackground = "#222222"');
    await waitFor(() =>
      expect(screen.getByTestId('theme-count').textContent).toContain('4'),
    );

    await fireEvent.click(screen.getByTestId('theme-delete'));

    await waitFor(() =>
      expect(screen.getByTestId('theme-count').textContent).toContain('3'),
    );
    expect(appearance.themeId).toBe('knipmes');
    expect(document.documentElement.style.getPropertyValue('--background')).toBe('');
  });
});
