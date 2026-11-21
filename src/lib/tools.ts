import type { Component } from 'svelte';
import {
  Activity,
  Network,
  PackageCheck,
  Palette,
  RadioTower,
  ServerCog,
  TimerReset,
} from '@lucide/svelte';

export type ToolId =
  | 'ping'
  | 'processes'
  | 'network'
  | 'services'
  | 'toolchains'
  | 'timers'
  | 'appearance';

export type Tool = {
  id: ToolId;
  title: string;
  description: string;
  icon: Component;
};

export const mainTools: Tool[] = [
  {
    id: 'ping',
    title: 'Ping & Traceroute',
    description: 'Check whether a host answers and trace the route to it.',
    icon: RadioTower,
  },
  {
    id: 'processes',
    title: 'Processes',
    description: 'The running processes, with kill, renice and inspect.',
    icon: Activity,
  },
  {
    id: 'network',
    title: 'Network Info',
    description: 'Addresses, interfaces, gateway, DNS and Tailscale.',
    icon: Network,
  },
  {
    id: 'services',
    title: 'Services',
    description: 'Start, stop, enable and disable systemd services.',
    icon: ServerCog,
  },
  {
    id: 'toolchains',
    title: 'Toolchains',
    description: 'Compare installed Node, Rust, Python and Go with their latest releases.',
    icon: PackageCheck,
  },
  {
    id: 'timers',
    title: 'Timers & Cron',
    description: 'systemd timers and cron entries, with their next run.',
    icon: TimerReset,
  },
];

export const appearanceTool: Tool = {
  id: 'appearance',
  title: 'Appearance',
  description: 'Colour mode, built-in themes and uploaded theme files.',
  icon: Palette,
};

export const tools: Tool[] = [...mainTools, appearanceTool];
