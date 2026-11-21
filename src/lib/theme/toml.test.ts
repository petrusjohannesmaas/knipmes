import { describe, expect, it } from 'vitest';
import { EXAMPLE_THEME, ThemeFileError, parseThemeFile } from './toml';

describe('theme files', () => {
  it('reads both palettes, the radius and underscored names', () => {
    const theme = parseThemeFile(`
name = "Test Theme"
description = "A test"
radius = "0.5rem"

[light]
background = "#fff"
card_foreground = "#000"

[dark]
background = "rgb(0 0 0)"
`);

    expect(theme.id).toBe('custom:test-theme');
    expect(theme.name).toBe('Test Theme');
    expect(theme.description).toBe('A test');
    expect(theme.radius).toBe('0.5rem');
    expect(theme.light.background).toBe('#fff');
    expect(theme.light['card-foreground']).toBe('#000');
    expect(theme.dark.background).toBe('rgb(0 0 0)');
    expect(theme.builtin).toBe(false);
  });

  it('uses the given id for a built-in theme', () => {
    const theme = parseThemeFile('name = "Nord"\n[dark]\nbackground = "#2e3440"', {
      id: 'nord',
      builtin: true,
    });
    expect(theme.id).toBe('nord');
    expect(theme.builtin).toBe(true);
  });

  it('rejects a file with no name', () => {
    expect(() => parseThemeFile('[dark]\nbackground = "#000"')).toThrow(
      /needs a name|must be text/,
    );
  });

  it('rejects an unknown colour name', () => {
    expect(() =>
      parseThemeFile('name = "Test"\n[dark]\nbackground = "#000"\nbanana = "#fff"'),
    ).toThrow(/banana.*not a theme colour/);
  });

  it('rejects an unknown top-level setting', () => {
    expect(() => parseThemeFile('name = "Test"\nbanana = "yes"\n[dark]\nbackground = "#000"')).toThrow(
      /banana.*not a theme setting/,
    );
  });

  it('rejects a value that is not a colour', () => {
    expect(() => parseThemeFile('name = "Test"\n[dark]\nbackground = "chrome"')).toThrow(
      /not a colour/,
    );
  });

  it('rejects a theme with no colours', () => {
    expect(() => parseThemeFile('name = "Test"')).toThrow(/no colours/);
  });

  it('rejects broken TOML with a readable message', () => {
    expect(() => parseThemeFile('name = "Test"\n[dark')).toThrow(ThemeFileError);
    expect(() => parseThemeFile('name = "Test"\n[dark')).toThrow(/not valid TOML/);
  });

  it('parses the example shown in Appearance', () => {
    const theme = parseThemeFile(EXAMPLE_THEME);
    expect(theme.name).toBe('Midnight');
    expect(theme.dark.background).toBe('#0b1120');
    expect(theme.preview.accent).toBe('#f59e0b');
  });
});
