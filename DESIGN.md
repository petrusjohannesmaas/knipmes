# Knipmes design

Knipmes is a Tauri 2 desktop app for Debian 13 that holds small system tools in one window. It runs as the logged-in user and stores one settings file with the chosen appearance.

## Stack

Tauri 2 (Rust) with Svelte 5 (runes) on Vite, Tailwind 4 and `@lucide/svelte`. The app has its own shell, with a wider sidebar and a theme picker, because the tools are a flat list with an Appearance page.

The interface follows shadcn's conventions without the CLI or `bits-ui`:

- `src/app.css` holds the colour tokens, light and dark palettes, radius scale and the Tailwind `@theme inline` mapping. Every page uses the token classes, such as `bg-card` and `text-muted-foreground`, and no hard-coded colours.
- `src/lib/components/ui/` holds the small primitives: Button, Card with its header and content parts, Badge, Input, Select, Alert, Stat, EmptyState and the Table parts. `cn` in `src/lib/utils.ts` joins classes with `clsx` and `tailwind-merge`.
- `src/lib/components/PageHeader.svelte` gives every page its `h1`, description and action slot. The tool list in `src/lib/tools.ts` carries each tool's title, description and Lucide icon.
- The store plugin keeps the appearance choice. `smol-toml` reads theme files, `clsx` and `tailwind-merge` back `cn`, and Geist plus Geist Mono are bundled fonts.

## Window

A sidebar on the left has three parts, from top to bottom:

- The tools, each with its icon and title, in this order: Ping & Traceroute, Processes, Network Info, Services, Toolchains, Timers & Cron, then Appearance below a divider. The open tool has `aria-current="page"` and a highlighted row. The app opens on Ping & Traceroute.
- A machine box at the bottom, with the hostname, the logged-in user, and the hostname's first letter in a primary-coloured square, with switch chevrons on the right. It names the machine the tools act on. Only this machine exists for now, so the chevrons do nothing.
- A Colour mode control with Light, Dark and System, below the machine box. It is the same choice the Appearance page offers.

The pages sit in a scrolling content panel with a `max-w-6xl` column. Each one opens with a PageHeader, then uses cards for its controls, tables and output. Table headers are sentence case.

- Processes sorts by CPU, memory or PID (CPU first). Each row shows the command line under the name and a `Meter` bar under CPU and memory. CPU is out of 100%, and memory is relative to the largest process. A line above the table sums CPU and memory. Renice, Inspect, Kill and Force kill sit on one line, and Enter in the nice field applies it. Inspect opens a sheet from the right edge, which slides in unless the desktop asks for reduced motion.
- Network Info opens with the route to the internet: the first non-loopback IPv4 address, the gateway and the public IP on one line, with Tailscale beside them. Interfaces list their own addresses, and DNS servers are numbered in the order the resolver uses them.
- Services shows each unit's state as a coloured dot (green active, red failed, amber while changing state). Failed rows are tinted, and the header counts running and failed units. Filters are name, state (running, stopped, failed) and scope.
- Toolchains shows installed and latest versions side by side. When an update exists, the parts of the latest version that changed are amber, with a line such as "2 major versions behind".
- Timers & Cron lists timers soonest first, marks the next one, and names it in a line above the table. Run times show the date and how far away it is ("in 4 min", "11 min ago"). Cron has no last-run column, because cron keeps no run record. The card's description says so.

The app icon is Lucide's `pocket-knife` in white on a blue rounded square. Its source is `src-tauri/icons/source/knipmes.svg`. Render it to a 1024px PNG and run `npx tauri icon src-tauri/icons/source/knipmes.png` to regenerate the icon set. The tool list lives in `src/lib/tools.ts`, and each tool is a page in `src/pages/`. Dates show as "18 November 2026, 10:15", in 24-hour time, through the one formatter in `src/lib/dates.ts`.

## Appearance and themes

`src/lib/theme/` owns the feature:

| File | Owns |
|---|---|
| `tokens.ts` | The 31 colour names a theme may set, without the leading `--` |
| `types.ts` | The theme, palette, preview and saved settings types |
| `toml.ts` | Reading and validating a picked file, plus the example shown in the page |
| `builtin.ts` | The Knipmes, Nord and Rose Pine palettes |
| `storage.ts` | Reading and saving through `tauri-plugin-store`, with localStorage as the fallback outside a Tauri window |
| `appearance.svelte.ts` | The reactive choice: mode, active theme, uploaded themes, applying the palette and saving it |

### The theme file

A theme is a TOML file. `name` is required. `description` and `radius` are optional. Colours go under `[light]`, `[dark]` or both, and a theme that has only one palette uses it in both modes.

```toml
name = "Midnight"
description = "Deep blue with a warm accent"
radius = "0.75rem"

[dark]
background = "#0b1120"
foreground = "#e2e8f0"
card = "#111b2e"
primary = "#f59e0b"
primary-foreground = "#1c1917"
muted = "#1e293b"
muted-foreground = "#94a3b8"
border = "#26334d"
```

- The colour names are `background`, `foreground`, `card`, `card-foreground`, `popover`, `popover-foreground`, `primary`, `primary-foreground`, `secondary`, `secondary-foreground`, `muted`, `muted-foreground`, `accent`, `accent-foreground`, `destructive`, `destructive-foreground`, `success`, `success-foreground`, `warning`, `warning-foreground`, `border`, `input`, `ring`, and the same sidebar set (`sidebar`, `sidebar-foreground`, `sidebar-primary`, `sidebar-primary-foreground`, `sidebar-accent`, `sidebar-accent-foreground`, `sidebar-border`, `sidebar-ring`).
- A name with a dash may be written with an underscore instead. An unknown name or setting fails with a message that names it. Colours take hex values or `rgb()`, `hsl()`, `oklch()` and the other CSS colour functions.
- A colour left out keeps the default. Uploading a theme with the same name replaces the earlier upload, and the app keeps at most 24 uploaded themes.
- An uploaded theme's id is `custom:` plus a slug of its name. Built-ins use `knipmes`, `nord` and `rose-pine`.

### How it applies

The controller removes the previous inline custom properties from `<html>`, writes the active palette, and toggles the `dark` class from the mode (`light`, `dark` or the desktop's preference). `index.html` sets the class from `prefers-color-scheme` before the first paint, and the controller applies the saved mode and palette once the settings load. `data-theme` on `<html>` names the active theme. The Appearance page lists built-in and uploaded themes, switches the mode, imports a `.toml` file and removes uploaded themes. The upload card spans the row and has three actions in its header: choose a file, show the example, and copy a ready-made prompt for an AI agent that has to write the theme. The file input is a normal web file input, so the app needs no dialog or filesystem permission.

## Backend

`src-tauri/src/` holds one module per tool plus the machine and identity modules:

| Module | Owns |
|---|---|
| `machine.rs` | All access to the outside world: running commands, streaming a command's output lines, reading files and folders, HTTP GET and the clock |
| `identity.rs` | The machine's hostname and the logged-in user's name, for the sidebar's machine box |
| `ping.rs` | Host validation, ping and traceroute runs, parsing their output, Stop |
| `processes.rs` | The process list from `/proc`, CPU between samples, kill, renice, inspect |
| `network.rs` | Addresses, interfaces, gateway, DNS, Tailscale, the public IP |
| `systemctl.rs` | The system and user `Scope`, running `systemctl` in a scope, and the error list a failing scope adds to |
| `services.rs` | System and user `.service` units, start, stop, enable, disable |
| `toolchains.rs` | Installed and latest versions of Node, Rust, Python and Go |
| `timers.rs` | System and user systemd timers, crontab entries and their next runs |
| `commands.rs` | Thin `#[tauri::command]` wrappers that call the modules above with the host machine |

### The machine seam

`machine.rs` defines the `Machine` trait with two adapters: `Host`, the real system, and `FakeMachine`, which tests fill with fixed command output, file contents, HTTP replies and a fixed time. Tool modules take `&impl Machine` and never call `std::process`, `std::fs`, an HTTP client or the system clock themselves.

- `Host` refuses to run `sudo`, `pkexec`, `su`, `doas` and `run0`. The app never runs anything as another user.
- A program that is not installed comes back as a distinct "not found" error, so a tool can say which package to install.
- A streamed command yields its stderr lines as well as its stdout lines, so error text such as ping's "Name or service not known" reaches the page.
- A command that exits non-zero returns its trimmed stderr, or `<program> exited with code N` when stderr is empty, through `Output::failure`. The page shows it as the system's refusal.
- HTTP uses `ureq`. The app makes exactly two kinds of request: Cloudflare's trace (`https://1.1.1.1/cdn-cgi/trace`) when Network Info opens or refreshes, and endoflife.date (`https://endoflife.date/api/<product>.json`) when Toolchains opens. Nothing is fetched at start.

### Rules the tools follow

- Arguments that come from the page (a host, a unit name, a PID, a nice value) are validated in Rust before any command runs, and are passed as single arguments, never through a shell.
- Ping runs `ping -c 4 HOST` and traceroute runs `traceroute HOST`. Each output line goes to the page through a Tauri `Channel` as it arrives, and Stop kills the child process.
- Processes are read from `/proc`. CPU is the change in `utime + stime` between two samples divided by the wall time between them, with 100 clock ticks per second. Users come from `/etc/passwd`. Kill runs `kill -s TERM|KILL PID` and renice runs `renice -n N -p PID`.
- Services and timers ask `systemctl` for system and `--user` scopes separately, through `systemctl.rs`. A scope that fails, or prints output that is not valid JSON, adds a note to the list's errors and does not hide the other scope.
- Toolchains reads installed versions through the user's login shell as `$SHELL -lic '<command>'` (`node --version`, `rustc --version`, `python3 --version`, `go version`), because an app opened from the launcher does not get the terminal's PATH and nvm loads only in an interactive shell. Latest is the newest release on endoflife.date, and for Node the newest cycle whose LTS date has passed. An installed version lower than latest warns, and a newer one does not.
- Cron entries come from `crontab -l`, `/etc/crontab` and the files in `/etc/cron.d` whose names cron reads (letters, digits, `_` and `-` only, so `.placeholder` and `*.dpkg-old` are skipped). The next run is calculated with `croner` in local time. Cron keeps no run record, so the last run is "not recorded".

## Tests

| Layer | Command | Covers |
|---|---|---|
| Rust unit | `cargo test --manifest-path src-tauri/Cargo.toml` | Each tool module against `FakeMachine` |
| Frontend unit and component | `npx vitest run` | Pages in jsdom with `@testing-library/svelte`, with `mockIPC` faking the backend. Theme parsing is in `src/lib/theme/toml.test.ts` and the Appearance page in `src/pages/Appearance.test.ts`. Tests run in the `Africa/Johannesburg` time zone, so date checks give the same answer on every machine |
| End-to-end | `npm run test:e2e` | Gherkin scenarios in `features/` run by WebdriverIO and Cucumber against a debug build, including an uploaded theme in `features/appearance.feature` |

- Run one Vitest test with `npx vitest run src/path/file.test.ts -t "name"`. Run the Rust tests with `cargo test --manifest-path src-tauri/Cargo.toml` and the end-to-end suite with `npm run test:e2e`, after `npm ci`.
- Run all three suites with `npx vitest run`, `npm run build && cargo test --manifest-path src-tauri/Cargo.toml` and `npm run test:e2e`.
- `npm run test:e2e` builds with `tauri build --debug --no-bundle --features wdio --config src-tauri/tauri.wdio.json`, then runs `GDK_BACKEND=x11 xvfb-run -a wdio run wdio.conf.ts`. The WebdriverIO plugins sit behind the `wdio` Cargo feature, so a release binary carries none of them. Every `@wdio/*` package stays on 9.x.
- The embedded WebDriver port is 4661, so runs do not clash with other Tauri projects.
- The service launches the app once for the whole run, and every spec's session drives that same window. Before each spec, the harness reloads the webview so the frontend starts on Ping & Traceroute, the page a launch shows, without relaunching the app.
- End-to-end scenarios only read the machine, apart from killing a `sleep` process the scenario started itself. They never change units, crontabs or other processes.
- Scenarios whose result depends on what the machine is doing fake the backend with `fakeBackend` in `features/step-definitions/fakes.ts`, which answers Tauri's IPC requests from the test. `browser.tauri.mock()` does not reach commands the app calls through `@tauri-apps/api`.
- `wdio.conf.ts` points `HTTPS_PROXY` at a closed port, so the app under test reaches no outside service. In a run, the public IP reads unavailable and the latest versions unknown unless a scenario fakes them.
- `npm run desktop:bundle` builds a release binary with `scripts/bundle-desktop.sh` and stages it in `~/bundles/knipmes/`, ready to install on a machine.
