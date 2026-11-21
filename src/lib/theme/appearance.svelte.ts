import { DEFAULT_THEME_ID, builtinThemes } from './builtin';
import { ThemeFileError, parseThemeFile } from './toml';
import { loadSettings, saveSettings } from './storage';
import { COLOR_TOKENS } from './tokens';
import type { AppTheme, AppearanceMode, AppearanceSettings } from './types';

const CUSTOM_LIMIT = 24;

function isMode(value: unknown): value is AppearanceMode {
  return value === 'light' || value === 'dark' || value === 'system';
}

function isPlainObject(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

function isStoredTheme(value: unknown): value is AppTheme {
  if (!isPlainObject(value)) return false;
  return (
    typeof value.id === 'string' &&
    typeof value.name === 'string' &&
    isPlainObject(value.light) &&
    isPlainObject(value.dark) &&
    isPlainObject(value.preview) &&
    typeof value.preview.background === 'string' &&
    typeof value.preview.card === 'string' &&
    typeof value.preview.foreground === 'string' &&
    typeof value.preview.accent === 'string'
  );
}

class Appearance {
  mode = $state<AppearanceMode>('system');
  themeId = $state(DEFAULT_THEME_ID);
  customThemes = $state<AppTheme[]>([]);
  error = $state('');
  ready = $state(false);

  readonly themes = $derived([...builtinThemes, ...this.customThemes]);
  readonly active = $derived(
    this.themes.find((theme) => theme.id === this.themeId) ?? builtinThemes[0],
  );

  #media: MediaQueryList | null = null;

  async init(): Promise<void> {
    if (this.ready) return;

    const saved = await loadSettings();
    if (saved) {
      this.mode = isMode(saved.mode) ? saved.mode : 'system';
      this.customThemes = Array.isArray(saved.customThemes)
        ? saved.customThemes.filter(
            (theme): theme is AppTheme => isStoredTheme(theme) && theme.id.startsWith('custom:'),
          )
        : [];
      const wanted = typeof saved.themeId === 'string' ? saved.themeId : DEFAULT_THEME_ID;
      this.themeId = this.themes.some((theme) => theme.id === wanted) ? wanted : DEFAULT_THEME_ID;
    }

    this.ready = true;
    this.apply();
    this.watchSystem();
  }

  setMode(mode: AppearanceMode): void {
    this.mode = mode;
    this.apply();
    void this.persist();
  }

  setTheme(id: string): void {
    if (!this.themes.some((theme) => theme.id === id)) return;
    this.themeId = id;
    this.apply();
    void this.persist();
  }

  /** Reads a picked file, saves the theme and makes it active. */
  async importTheme(source: string): Promise<AppTheme> {
    let theme: AppTheme;
    try {
      theme = parseThemeFile(source);
    } catch (problem) {
      this.error = problem instanceof Error ? problem.message : String(problem);
      throw problem;
    }

    const existing = this.customThemes.findIndex((candidate) => candidate.id === theme.id);
    if (existing === -1 && this.customThemes.length >= CUSTOM_LIMIT) {
      throw new ThemeFileError(
        `Knipmes keeps ${CUSTOM_LIMIT} uploaded themes. Remove one before adding another.`,
      );
    }

    this.customThemes =
      existing === -1
        ? [...this.customThemes, theme]
        : this.customThemes.map((candidate) => (candidate.id === theme.id ? theme : candidate));
    this.themeId = theme.id;
    this.error = '';
    this.apply();
    await this.persist();
    return theme;
  }

  async removeTheme(id: string): Promise<void> {
    if (!this.customThemes.some((theme) => theme.id === id)) return;
    this.customThemes = this.customThemes.filter((theme) => theme.id !== id);
    if (this.themeId === id) this.themeId = DEFAULT_THEME_ID;
    this.apply();
    await this.persist();
  }

  clearError(): void {
    this.error = '';
  }

  private resolvedDark(): boolean {
    if (this.mode === 'dark') return true;
    if (this.mode === 'light') return false;
    if (typeof window === 'undefined' || typeof window.matchMedia !== 'function') return false;
    return window.matchMedia('(prefers-color-scheme: dark)').matches;
  }

  private palette(dark: boolean): Record<string, string> {
    const theme = this.active;
    const hasLight = Object.keys(theme.light).length > 0;
    const hasDark = Object.keys(theme.dark).length > 0;

    if (!hasDark) return { ...theme.light };
    if (!hasLight) return { ...theme.dark };
    return { ...(dark ? theme.dark : theme.light) };
  }

  private apply(): void {
    if (typeof document === 'undefined') return;

    const root = document.documentElement;
    const dark = this.resolvedDark();
    root.classList.toggle('dark', dark);

    const hasLight = Object.keys(this.active.light).length > 0;
    const hasDark = Object.keys(this.active.dark).length > 0;
    if (hasDark && !hasLight) root.style.colorScheme = 'dark';
    else if (hasLight && !hasDark) root.style.colorScheme = 'light';
    else root.style.removeProperty('color-scheme');

    for (const token of COLOR_TOKENS) {
      root.style.removeProperty(`--${token}`);
    }

    for (const [token, value] of Object.entries(this.palette(dark))) {
      root.style.setProperty(`--${token}`, value);
    }

    if (this.active.radius) root.style.setProperty('--radius', this.active.radius);
    else root.style.removeProperty('--radius');

    root.dataset.theme = this.active.id;
  }

  private watchSystem(): void {
    if (typeof window === 'undefined' || typeof window.matchMedia !== 'function') return;
    if (this.#media) return;

    this.#media = window.matchMedia('(prefers-color-scheme: dark)');
    this.#media.addEventListener('change', () => {
      if (this.mode === 'system') this.apply();
    });
  }

  private async persist(): Promise<void> {
    const saved: AppearanceSettings = $state.snapshot({
      mode: this.mode,
      themeId: this.themeId,
      customThemes: this.customThemes,
    });
    await saveSettings(saved);
  }
}

export const appearance = new Appearance();
