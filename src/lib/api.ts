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

export type ProcessRow = {
  pid: number;
  name: string;
  user: string;
  cpu: number;
  memory_bytes: number;
  nice: number;
  command_line: string;
};

export type ProcessDetail = ProcessRow & {
  ppid: number;
  state: string;
  start_time: number;
  threads: number;
};

/** Every process this user can see. */
export async function listProcesses(): Promise<ProcessRow[]> {
  return invoke<ProcessRow[]>('list_processes');
}

/** Send SIGTERM, or SIGKILL when `force` is set. */
export async function killProcess(pid: number, force: boolean): Promise<void> {
  await invoke('kill_process', { pid, force });
}

/** Change a process's nice value. */
export async function reniceProcess(pid: number, nice: number): Promise<void> {
  await invoke('renice_process', { pid, nice });
}

/** Everything the inspect panel shows for one process. */
export async function inspectProcess(pid: number): Promise<ProcessDetail> {
  return invoke<ProcessDetail>('inspect_process', { pid });
}
