import type { ColorToken } from './tokens';

export type ThemePalette = Partial<Record<ColorToken, string>>;

export type ThemePreview = {
  background: string;
  card: string;
  foreground: string;
  accent: string;
};

export type AppTheme = {
  id: string;
  name: string;
  description?: string;
  light: ThemePalette;
  dark: ThemePalette;
  radius?: string;
  preview: ThemePreview;
  builtin?: boolean;
};

export type AppearanceMode = 'light' | 'dark' | 'system';

export type AppearanceSettings = {
  mode: AppearanceMode;
  themeId: string;
  customThemes: AppTheme[];
};
