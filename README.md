<p align="center">
  <img src="src-tauri/icons/128x128@2x.png" alt="Knipmes logo" width="96" height="96">
</p>

<h1 align="center">Knipmes</h1>

<p align="center">A desktop toolkit of everyday system tools for people who run Linux as their main operating system.</p>

<p align="center">
  <img src="docs/screenshot-network-info.webp" alt="The Network Info page, showing the route from this machine through the gateway to the public IP">
</p>

## What it does

Knipmes puts the tools you would otherwise open a terminal for in one window. It runs as the logged-in user and acts on the machine it runs on.

- Ping & Traceroute checks whether a host answers and traces the route to it, with output as it arrives.
- Processes lists running processes, sorted by CPU, memory or PID, with a usage bar for each. You can kill, force kill, renice and inspect a process.
- Network Info shows the route from this machine through the gateway to the public IP, the Tailscale state, each interface with its addresses, and the DNS servers in the order they are used.
- Services starts, stops, enables and disables systemd services for the system and your user. You can filter by name, state and scope, and failed units stand out.
- Toolchains compares the installed Node, Rust, Python and Go with their latest releases, and says how far behind an outdated one is.
- Timers & Cron lists systemd timers soonest first and cron entries, with each next run as a date and as time from now.
- Appearance switches between light, dark and system mode, and between the Knipmes, Nord and Rose Pine themes. You can also load your own theme from a TOML file.

## Install

Download the latest `.deb` from [Releases](https://github.com/petrusjohannesmaas/knipmes/releases/latest) and install it:

```bash
sudo apt install ./Knipmes_*_amd64.deb
```

Knipmes is built and tested on Debian 13.

## Your data

Knipmes keeps one file, `~/.local/share/com.petrusjohannesmaas.knipmes/settings.json`, with your appearance choice and any themes you loaded.

## Build from source

You need Node.js, Rust and the Tauri build dependencies. On Debian or Ubuntu:

```bash
sudo apt install build-essential curl file libwebkit2gtk-4.1-dev libxdo-dev libssl-dev librsvg2-dev patchelf
```

Then:

```bash
npm install
npm run tauri dev                      # run the app with hot reload
npm run tauri build -- --bundles deb   # build a .deb in src-tauri/target/release/bundle/deb/
```

## Tests

```bash
npm test                                         # frontend unit and component tests (Vitest)
npm run test:e2e                                 # the scenarios in features/, against a debug build
cargo test --manifest-path src-tauri/Cargo.toml  # Rust tests
```

The end-to-end tests open real windows and need `xvfb` when no display is available.

## Built with

- Tauri 2 and Rust
- Svelte 5 and TypeScript
- Tailwind CSS 4
- Vitest, WebdriverIO and Cucumber

`DESIGN.md` describes the architecture and the theme file format.
