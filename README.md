<p align="center">
  <img src="src-tauri/icons/128x128@2x.png" alt="Knipmes logo" width="96" height="96">
</p>

<h1 align="center">Knipmes</h1>

<p align="center">A desktop toolkit of everyday system tools for people who run Linux as their main operating system.</p>

## What it does

Knipmes puts the tools you would otherwise open a terminal for in one window. It runs as the logged-in user and acts on the machine it runs on.

- Ping & Traceroute checks whether a host answers and traces the route to it.
- Processes lists running processes, with kill, renice and inspect.
- Network Info shows addresses, interfaces, the gateway, DNS and Tailscale.
- Services starts, stops, enables and disables systemd services.
- Toolchains compares the installed Node, Rust, Python and Go with their latest releases.
- Timers & Cron lists systemd timers and cron entries with their next run.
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
