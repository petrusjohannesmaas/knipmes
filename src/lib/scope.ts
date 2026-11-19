import type { Scope } from '$lib/api';

export function scopeLabel(scope: Scope): string {
  return scope === 'system' ? 'System' : 'User';
}
