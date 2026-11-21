import { parse } from 'smol-toml';
import { COLOR_TOKENS, type ColorToken } from './tokens';
import type { AppTheme, ThemePalette, ThemePreview } from './types';

const TOP_LEVEL_KEYS = new Set(['name', 'description', 'radius', 'light', 'dark']);
const TOKENS = new Set<string>(COLOR_TOKENS);
const HEX = /^#[0-9a-f]+$/i;
const COLOR_FUNCTION = /^(rgb|rgba|hsl|hsla|oklch|oklab|lab|lch|color)\(\s*[0-9a-z.%/,\s+-]+\)$/i;
const LENGTH = /^(0|(?:\d+(?:\.\d+)?|\.\d+)(?:px|rem|em|%))$/;

const FALLBACK = {
  background: '#0f172a',
  card: '#1e293b',
  foreground: '#f8fafc',
  accent: '#3b82f6',
};

/** A theme file the user picked could not be used. The message is shown in the page. */
export class ThemeFileError extends Error {
  constructor(message: string) {
    super(message);
    this.name = 'ThemeFileError';
  }
}

type ParseOptions = {
  /** The id to give a theme that ships with the app. */
  id?: string;
  builtin?: boolean;
};

function table(value: unknown, label: string): Record<string, unknown> {
  if (value === undefined) return {};
  if (value === null || typeof value !== 'object' || Array.isArray(value)) {
    throw new ThemeFileError(`"${label}" must be a table of colour values.`);
  }
  return value as Record<string, unknown>;
}

function text(value: unknown, label: string): string {
  if (typeof value !== 'string') {
    throw new ThemeFileError(`"${label}" must be text in quotes.`);
  }
  return value.trim();
}

function colorValue(value: unknown, key: string, section: string): string {
  if (typeof value !== 'string') {
    throw new ThemeFileError(`"${key}" in [${section}] must be a colour in quotes.`);
  }
  const color = value.trim();
  const isHex = HEX.test(color) && [4, 5, 7, 9].includes(color.length);
  if (!isHex && !COLOR_FUNCTION.test(color)) {
    throw new ThemeFileError(
      `"${key}" in [${section}] is not a colour. Use a hex value such as "#1f2937", or rgb(), hsl() or oklch().`,
    );
  }
  return color;
}

function readPalette(value: unknown, section: 'light' | 'dark'): ThemePalette {
  const source = table(value, section);
  const palette: ThemePalette = {};

  for (const [rawKey, rawValue] of Object.entries(source)) {
    const key = rawKey.replaceAll('_', '-');
    if (!TOKENS.has(key)) {
      throw new ThemeFileError(
        `"${rawKey}" in [${section}] is not a theme colour. Use a name such as background, card or primary, or open "All colour names" on the Appearance page.`,
      );
    }
    palette[key as ColorToken] = colorValue(rawValue, rawKey, section);
  }

  return palette;
}

function previewFor(light: ThemePalette, dark: ThemePalette): ThemePreview {
  const source = Object.keys(dark).length > 0 ? dark : light;
  const background = source.background ?? FALLBACK.background;
  return {
    background,
    card: source.card ?? background,
    foreground: source.foreground ?? FALLBACK.foreground,
    accent: source.primary ?? source.accent ?? FALLBACK.accent,
  };
}

function slugFor(name: string): string {
  const slug = name
    .toLowerCase()
    .normalize('NFKD')
    .replace(/[^a-z0-9]+/g, '-')
    .replace(/^-+|-+$/g, '')
    .slice(0, 40);
  return slug || 'theme';
}

/**
 * Reads a theme TOML file. The file names its colours under `[light]`,
 * `[dark]` or both, and may set a corner radius. A palette may leave colours
 * out; the app's default colours fill the gaps.
 */
export function parseThemeFile(source: string, options: ParseOptions = {}): AppTheme {
  if (source.length > 64_000) {
    throw new ThemeFileError('The theme file is larger than 64 KB.');
  }

  let parsed: unknown;
  try {
    parsed = parse(source);
  } catch (problem) {
    const detail = problem instanceof Error ? problem.message.split('\n')[0] : 'Unknown error.';
    throw new ThemeFileError(`The theme file is not valid TOML. ${detail}`);
  }

  const root = table(parsed, 'theme');
  for (const key of Object.keys(root)) {
    if (!TOP_LEVEL_KEYS.has(key)) {
      throw new ThemeFileError(
        `"${key}" is not a theme setting. A theme may set name, description, radius, [light] and [dark].`,
      );
    }
  }

  const name = text(root.name, 'name');
  if (name.length === 0) throw new ThemeFileError('The theme needs a name.');
  if (name.length > 60) throw new ThemeFileError('The theme name is longer than 60 characters.');

  const description =
    root.description === undefined ? undefined : text(root.description, 'description');
  if (description !== undefined && description.length > 120) {
    throw new ThemeFileError('The theme description is longer than 120 characters.');
  }

  let radius: string | undefined;
  if (root.radius !== undefined) {
    radius = text(root.radius, 'radius');
    if (!LENGTH.test(radius)) {
      throw new ThemeFileError('"radius" must be a length such as "0.625rem" or "8px".');
    }
  }

  const light = readPalette(root.light, 'light');
  const dark = readPalette(root.dark, 'dark');
  if (Object.keys(light).length === 0 && Object.keys(dark).length === 0) {
    throw new ThemeFileError('The theme has no colours. Add a [light] or [dark] table.');
  }

  const slug = slugFor(name);
  return {
    id: options.id ?? (options.builtin ? slug : `custom:${slug}`),
    name,
    description,
    light,
    dark,
    radius,
    preview: previewFor(light, dark),
    builtin: options.builtin ?? false,
  };
}

export const EXAMPLE_THEME = `# A Knipmes theme. Pick this file in Appearance.
name = "Midnight"
description = "Deep blue with a warm accent"
radius = "0.75rem"

[dark]
background = "#0b1120"
foreground = "#e2e8f0"
card = "#111b2e"
primary = "#f59e0b"
primary-foreground = "#1c1917"
muted = "#1e293b"
muted-foreground = "#94a3b8"
border = "#26334d"
`;

/** A ready-made instruction for an AI agent that has to write a theme file. */
export const THEME_AGENT_PROMPT = `Build a Knipmes theme file in TOML.

Rules:
- Start with a name, for example name = "Midnight".
- description and radius are optional. radius is a CSS length such as "0.75rem".
- Put colours under [light], [dark] or both. A file with only one table uses that palette in both modes.
- Use these colour names: ${COLOR_TOKENS.join(', ')}.
- A dash in a name may be written as an underscore.
- Use hex colours such as "#0b1120", or rgb(), hsl() and oklch().
- Leave out any colour that should keep the default.
- Answer with one TOML code block and nothing else.

Example:

${EXAMPLE_THEME}`;
