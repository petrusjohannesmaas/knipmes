import '@fontsource-variable/geist';
import '@fontsource-variable/geist-mono';
import './app.css';
import { mount } from 'svelte';
import App from './App.svelte';

// Only the end-to-end build sets VITE_E2E, so a release build never loads the
// WebDriver plugin.
if (import.meta.env.VITE_E2E) {
  await import('@wdio/tauri-plugin');
}

const target = document.getElementById('app');
if (!target) {
  throw new Error('Missing #app element');
}

export default mount(App, { target });
