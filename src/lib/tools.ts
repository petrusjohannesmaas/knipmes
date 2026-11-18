export type ToolId = 'ping' | 'processes' | 'network' | 'services' | 'toolchains' | 'timers';

export type Tool = {
  id: ToolId;
  title: string;
};

export const tools: Tool[] = [
  { id: 'ping', title: 'Ping & Traceroute' },
  { id: 'processes', title: 'Processes' },
  { id: 'network', title: 'Network Info' },
  { id: 'services', title: 'Services' },
  { id: 'toolchains', title: 'Toolchains' },
  { id: 'timers', title: 'Timers & Cron' },
];
