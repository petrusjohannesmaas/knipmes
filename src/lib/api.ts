import { Channel, invoke } from '@tauri-apps/api/core';

export type NetKind = 'ping' | 'traceroute';

export type RunEvent =
  | { type: 'Reply'; seq: number; time_ms: number }
  | { type: 'Hop'; n: number; host: string | null; times_ms: number[] }
  | { type: 'Line'; text: string }
  | { type: 'Done'; reachable: boolean | null }
  | { type: 'Stopped' };

/** Start a ping or traceroute run and receive its events as they arrive. */
export async function startNetRun(
  kind: NetKind,
  host: string,
  onEvent: (event: RunEvent) => void,
): Promise<number> {
  const channel = new Channel<RunEvent>();
  channel.onmessage = onEvent;
  return invoke<number>('start_net_run', { kind, host, onEvent: channel });
}

/** Stop a run by the id `startNetRun` returned. */
export async function stopNetRun(id: number): Promise<void> {
  await invoke('stop_net_run', { id });
}
