# Knipmes design

Knipmes is a Tauri 2 desktop app for Debian 13 that holds small system tools in one window. It runs as the logged-in user and stores nothing.

## Stack

Tauri 2 (Rust) with Svelte 5 (runes) on Vite, Tailwind 4 and `@lucide/svelte`. The stack rules are the Desktop section of `the project's stack guide`. The app does not use `the shared app shell`, because its sidebar is a flat list of titles rather than icons.

## Window

A sidebar on the left lists the tools by title, with no section headings, in this order: Ping & Traceroute, Processes, Network Info, Services, Toolchains, Timers & Cron. The open tool's title is highlighted (`aria-current="page"`). The app opens on Ping & Traceroute. The tool list lives in `src/lib/tools.ts`, and each tool is a page in `src/pages/`.

## Backend

`src-tauri/src/` holds one module per tool plus the machine module:

| Module | Owns |
|---|---|
| `machine.rs` | All access to the outside world: running commands, streaming a command's output lines, reading files and folders, HTTP GET and the clock |
| `ping.rs` | Host validation, ping and traceroute runs, parsing their output, Stop |
| `processes.rs` | The process list from `/proc`, CPU between samples, kill, renice, inspect |
| `network.rs` | Addresses, interfaces, gateway, DNS, Tailscale, the public IP |
| `services.rs` | System and user `.service` units, start, stop, enable, disable |
| `toolchains.rs` | Installed and latest versions of Node, Rust, Python and Go |
| `timers.rs` | System and user systemd timers, crontab entries and their next runs |
| `commands.rs` | Thin `#[tauri::command]` wrappers that call the modules above with the host machine |

### The machine seam

`machine.rs` defines the `Machine` trait with two adapters: `Host`, the real system, and `FakeMachine`, which tests fill with fixed command output, file contents, HTTP replies and a fixed time. Tool modules take `&impl Machine` and never call `std::process`, `std::fs`, an HTTP client or the system clock themselves.

- `Host` refuses to run `sudo`, `pkexec`, `su`, `doas` and `run0`. The app never runs anything as another user.
- A program that is not installed comes back as a distinct "not found" error, so a tool can say which package to install.
- A command that exits non-zero returns its trimmed stderr, which the page shows as the system's refusal.
- HTTP uses `ureq`. The app makes exactly two kinds of request: Cloudflare's trace (`https://1.1.1.1/cdn-cgi/trace`) when Network Info opens or refreshes, and endoflife.date (`https://endoflife.date/api/<product>.json`) when Toolchains opens. Nothing is fetched at start.

### Rules the tools follow

- Arguments that come from the page (a host, a unit name, a PID, a nice value) are validated in Rust before any command runs, and are passed as single arguments, never through a shell.
- Ping runs `ping -c 4 HOST` and traceroute runs `traceroute HOST`. Each output line goes to the page through a Tauri `Channel` as it arrives, and Stop kills the child process.
- Processes are read from `/proc`. CPU is the change in `utime + stime` between two samples divided by the wall time between them, with 100 clock ticks per second. Users come from `/etc/passwd`. Kill runs `kill -s TERM|KILL PID` and renice runs `renice -n N -p PID`.
- Services and timers ask `systemctl` for system and `--user` scopes separately. A scope that fails does not hide the other.
- Toolchains reads installed versions through the user's login shell as `$SHELL -lic '<tool> --version'`, because an app opened from the launcher does not get the terminal's PATH and nvm loads only in an interactive shell. Latest is the newest release on endoflife.date, and for Node the newest cycle whose LTS date has passed. An installed version lower than latest warns, and a newer one does not.
- Cron entries come from `crontab -l`, `/etc/crontab` and `/etc/cron.d/*`. The next run is calculated with `croner` in local time. Cron keeps no run record, so the last run is "not recorded".

## Tests

| Layer | Command | Covers |
|---|---|---|
| Rust unit | `cargo test --manifest-path src-tauri/Cargo.toml` | Each tool module against `FakeMachine` |
| Frontend unit and component | `npx vitest run` | Pages in jsdom with `@testing-library/svelte`, with `mockIPC` faking the backend |
| End-to-end | `npm run test:e2e` | Gherkin scenarios in `features/` run by WebdriverIO and Cucumber against a debug build |

- Run one Vitest test with `npx vitest run src/path/file.test.ts -t "name"`. Run the Rust tests with `cargo test --manifest-path src-tauri/Cargo.toml` and the end-to-end suite with `npm run test:e2e`, after `npm ci`.
- Run all three suites with `npx vitest run`, `npm run build && cargo test --manifest-path src-tauri/Cargo.toml` and `npm run test:e2e`.
- `npm run test:e2e` builds with `tauri build --debug --no-bundle --features wdio --config src-tauri/tauri.wdio.json`, then runs `GDK_BACKEND=x11 xvfb-run -a wdio run wdio.conf.ts`. The WebdriverIO plugins sit behind the `wdio` Cargo feature, so a release binary carries none of them. Every `@wdio/*` package stays on 9.x.
- The embedded WebDriver port is 4661, so runs do not clash with other Tauri projects.
- The service launches the app once for the whole run, and every spec's session drives that same window. Before each spec, the harness reloads the webview so the frontend starts on Ping & Traceroute, the page a launch shows, without relaunching the app.
- End-to-end scenarios only read the machine, apart from killing a `sleep` process the scenario started itself. They never change units, crontabs or other processes.
- `npm run desktop:bundle` builds a release binary with `scripts/bundle-desktop.sh` and stages it in `~/bundles/knipmes/`, ready to install on a machine.
