import { describe, expect, it } from 'vitest';
import { tools } from './tools';

// The parent issue fixes the order and the titles (outcome 1). The Vitest suite
// needs one test file to run at all, so the list is pinned here as well as in
// the window's browser scenario.
describe('the tool list', () => {
  it('lists the six tools in sidebar order', () => {
    expect(tools.map((tool) => tool.title)).toEqual([
      'Ping & Traceroute',
      'Processes',
      'Network Info',
      'Services',
      'Toolchains',
      'Timers & Cron',
    ]);
    expect(tools.map((tool) => tool.id)).toEqual([
      'ping',
      'processes',
      'network',
      'services',
      'toolchains',
      'timers',
    ]);
  });
});
