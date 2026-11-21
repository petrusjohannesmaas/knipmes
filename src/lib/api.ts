import { Channel, invoke } from '@tauri-apps/api/core';

export type MachineIdentity = {
  hostname: string;
  user: string;
};

/** The machine's hostname and the logged-in user's name. */
export async function machineIdentity(): Promise<MachineIdentity> {
  return invoke<MachineIdentity>('machine_identity');
}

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

export type NetInterface = {
  name: string;
  state: string;
  mac: string | null;
};

export type NetAddress = {
  interface: string;
  address: string;
};

export type Tailscale =
  | { state: 'Connected'; ip: string }
  | { state: 'Disconnected' }
  | { state: 'NotInstalled' };

export type NetworkInfo = {
  interfaces: NetInterface[];
  addresses: NetAddress[];
  gateway: string | null;
  dns: string[];
  tailscale: Tailscale;
};

/** The local interfaces, addresses, gateway, DNS servers and Tailscale state. */
export async function networkInfo(): Promise<NetworkInfo> {
  return invoke<NetworkInfo>('network_info');
}

/** The public IP, or null when the machine is offline. */
export async function publicIp(): Promise<string | null> {
  return invoke<string | null>('public_ip');
}

export type Scope = 'system' | 'user';

export type ServiceAction = 'start' | 'stop' | 'enable' | 'disable';

export type ServiceUnit = {
  name: string;
  scope: Scope;
  active: string;
  enabled: string;
};

export type ServiceList = {
  units: ServiceUnit[];
  errors: string[];
};

export type ServiceState = {
  active: string;
  enabled: string;
};

/** The system and user `.service` units. */
export async function listServices(): Promise<ServiceList> {
  return invoke<ServiceList>('list_services');
}

/** Start, stop, enable or disable a unit, and return its new state. */
export async function serviceAction(
  scope: Scope,
  name: string,
  action: ServiceAction,
): Promise<ServiceState> {
  return invoke<ServiceState>('service_action', { scope, name, action });
}

export type Installed = { state: 'Version'; version: string } | { state: 'NotInstalled' };

export type Toolchain = {
  name: string;
  installed: Installed;
  latest: string | null;
  warn: boolean;
};

/** The installed and latest versions of Node, Rust, Python and Go. */
export async function toolchains(): Promise<Toolchain[]> {
  return invoke<Toolchain[]>('toolchains');
}

export type Timer = {
  name: string;
  scope: Scope;
  schedule: string;
  activates: string;
  /** The last run in Unix seconds, or null when it never ran. */
  last_run: number | null;
  /** The next run in Unix seconds, or null when it will not run again. */
  next_run: number | null;
};

export type TimerList = {
  timers: Timer[];
  errors: string[];
};

export type NextRun =
  | { state: 'At'; at: string }
  | { state: 'AtBoot' }
  | { state: 'Unknown' };

export type CronEntry = {
  source: string;
  user: string;
  schedule: string;
  command: string;
  next_run: NextRun;
};

export type CronList = {
  entries: CronEntry[];
  errors: string[];
};

/** Every system and user systemd timer. */
export async function listTimers(): Promise<TimerList> {
  return invoke<TimerList>('list_timers');
}

/** The crontab entries of this user and the system files. */
export async function listCron(): Promise<CronList> {
  return invoke<CronList>('list_cron');
}
