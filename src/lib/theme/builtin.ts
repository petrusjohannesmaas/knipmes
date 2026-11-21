import { parseThemeFile } from './toml';
import type { AppTheme } from './types';

export const DEFAULT_THEME_ID = 'knipmes';

/**
 * The default theme draws its colours from `src/app.css`. The preview colours
 * repeat that palette so the theme picker can draw its swatch before the
 * stylesheet is read.
 */
const knipmes: AppTheme = {
  id: DEFAULT_THEME_ID,
  name: 'Knipmes',
  description: 'The default palette',
  light: {},
  dark: {},
  preview: {
    background: '#0f172a',
    card: '#1e293b',
    foreground: '#f8fafc',
    accent: '#3b82f6',
  },
  builtin: true,
};

const nord = parseThemeFile(
  `
name = "Nord"
description = "Arctic blues on muted greys"
radius = "0.5rem"

[light]
background = "#eceff4"
foreground = "#2e3440"
card = "#ffffff"
card-foreground = "#2e3440"
popover = "#ffffff"
popover-foreground = "#2e3440"
primary = "#5e81ac"
primary-foreground = "#eceff4"
secondary = "#e5e9f0"
secondary-foreground = "#2e3440"
muted = "#e5e9f0"
muted-foreground = "#4c566a"
accent = "#d8dee9"
accent-foreground = "#2e3440"
destructive = "#bf616a"
destructive-foreground = "#ffffff"
success = "#4f7a43"
success-foreground = "#ffffff"
warning = "#a16a00"
warning-foreground = "#ffffff"
border = "#d8dee9"
input = "#d8dee9"
ring = "#5e81ac"
sidebar = "#e5e9f0"
sidebar-foreground = "#2e3440"
sidebar-primary = "#5e81ac"
sidebar-primary-foreground = "#ffffff"
sidebar-accent = "#d8dee9"
sidebar-accent-foreground = "#2e3440"
sidebar-border = "#d8dee9"
sidebar-ring = "#5e81ac"

[dark]
background = "#2e3440"
foreground = "#eceff4"
card = "#3b4252"
card-foreground = "#eceff4"
popover = "#3b4252"
popover-foreground = "#eceff4"
primary = "#88c0d0"
primary-foreground = "#2e3440"
secondary = "#434c5e"
secondary-foreground = "#eceff4"
muted = "#434c5e"
muted-foreground = "#d8dee9"
accent = "#434c5e"
accent-foreground = "#eceff4"
destructive = "#bf616a"
destructive-foreground = "#eceff4"
success = "#a3be8c"
success-foreground = "#2e3440"
warning = "#ebcb8b"
warning-foreground = "#2e3440"
border = "#4c566a"
input = "#4c566a"
ring = "#88c0d0"
sidebar = "#272c36"
sidebar-foreground = "#eceff4"
sidebar-primary = "#88c0d0"
sidebar-primary-foreground = "#2e3440"
sidebar-accent = "#3b4252"
sidebar-accent-foreground = "#eceff4"
sidebar-border = "#3b4252"
sidebar-ring = "#88c0d0"
`,
  { id: 'nord', builtin: true },
);

const rosePine = parseThemeFile(
  `
name = "Rose Pine"
description = "Soft rose and iris tones"
radius = "0.75rem"

[light]
background = "#faf4ed"
foreground = "#575279"
card = "#fffaf3"
card-foreground = "#575279"
popover = "#fffaf3"
popover-foreground = "#575279"
primary = "#286983"
primary-foreground = "#faf4ed"
secondary = "#f2e9e1"
secondary-foreground = "#575279"
muted = "#f2e9e1"
muted-foreground = "#797593"
accent = "#f4ede8"
accent-foreground = "#575279"
destructive = "#b4637a"
destructive-foreground = "#fffaf3"
success = "#4d7c5f"
success-foreground = "#fffaf3"
warning = "#a06a1f"
warning-foreground = "#fffaf3"
border = "#dfdad9"
input = "#dfdad9"
ring = "#286983"
sidebar = "#f2e9e1"
sidebar-foreground = "#575279"
sidebar-primary = "#286983"
sidebar-primary-foreground = "#faf4ed"
sidebar-accent = "#e4dfde"
sidebar-accent-foreground = "#575279"
sidebar-border = "#dfdad9"
sidebar-ring = "#286983"

[dark]
background = "#191724"
foreground = "#e0def4"
card = "#1f1d2e"
card-foreground = "#e0def4"
popover = "#26233a"
popover-foreground = "#e0def4"
primary = "#c4a7e7"
primary-foreground = "#191724"
secondary = "#26233a"
secondary-foreground = "#e0def4"
muted = "#26233a"
muted-foreground = "#908caa"
accent = "#26233a"
accent-foreground = "#e0def4"
destructive = "#eb6f92"
destructive-foreground = "#191724"
success = "#9ccfd8"
success-foreground = "#191724"
warning = "#f6c177"
warning-foreground = "#191724"
border = "#403d52"
input = "#403d52"
ring = "#c4a7e7"
sidebar = "#1f1d2e"
sidebar-foreground = "#e0def4"
sidebar-primary = "#c4a7e7"
sidebar-primary-foreground = "#191724"
sidebar-accent = "#26233a"
sidebar-accent-foreground = "#e0def4"
sidebar-border = "#403d52"
sidebar-ring = "#c4a7e7"
`,
  { id: 'rose-pine', builtin: true },
);

export const builtinThemes: AppTheme[] = [knipmes, nord, rosePine];
