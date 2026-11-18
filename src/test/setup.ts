import { afterEach, vi } from 'vitest';
import { clearMocks } from '@tauri-apps/api/mocks';

afterEach(() => {
  clearMocks();
  vi.restoreAllMocks();
});
