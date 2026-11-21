import { LazyStore } from '@tauri-apps/plugin-store';
import type { AppearanceSettings } from './types';

const STORE_FILE = 'settings.json';
const STORE_KEY = 'appearance';
const FALLBACK_KEY = 'knipmes:appearance';

let store: LazyStore | null = null;

function settingsStore(): LazyStore {
  store ??= new LazyStore(STORE_FILE, { autoSave: 100 });
  return store;
}

/**
 * The store plugin keeps the choice in the app data folder. A plain browser
 * build, such as `npm run dev` opened outside Tauri, has no plugin, so the
 * same object falls back to localStorage.
 */
export async function loadSettings(): Promise<AppearanceSettings | null> {
  try {
    const saved = await settingsStore().get<AppearanceSettings>(STORE_KEY);
    if (saved) return saved;
  } catch {
    // The plugin is not available outside a Tauri window.
  }

  try {
    const saved = localStorage.getItem(FALLBACK_KEY);
    return saved ? (JSON.parse(saved) as AppearanceSettings) : null;
  } catch {
    return null;
  }
}

export async function saveSettings(settings: AppearanceSettings): Promise<void> {
  try {
    const saved = settingsStore();
    await saved.set(STORE_KEY, settings);
    await saved.save();
    return;
  } catch {
    // The plugin is not available outside a Tauri window.
  }

  try {
    localStorage.setItem(FALLBACK_KEY, JSON.stringify(settings));
  } catch {
    // Storage is full or disabled; the theme still applies for this session.
  }
}
