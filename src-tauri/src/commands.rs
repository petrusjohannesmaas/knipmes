//! Thin `#[tauri::command]` wrappers that call the tool modules with the host
//! machine.

use std::sync::{Arc, Mutex, MutexGuard};
use std::thread;

use tauri::State;
use tauri::ipc::Channel;

use crate::identity::{self, Identity};
use crate::machine::Host;
use crate::network::{self, NetworkInfo};
use crate::ping::{self, Kind, RunEvent, RunHandle};
use crate::processes::{self, ProcessDetail, ProcessRow, Sampler};
use crate::services::{self, Action, ServiceList, UnitState};
use crate::systemctl::Scope;
use crate::timers::{self, CronList, TimerList};
use crate::toolchains::{self, Toolchain};

/// The run a window may stop. Only one runs at a time.
#[derive(Clone, Default)]
pub struct NetRuns(Arc<Mutex<Runs>>);

#[derive(Default)]
struct Runs {
    next_id: u32,
    current: Option<(u32, Arc<RunHandle>)>,
}

impl NetRuns {
    fn runs(&self) -> MutexGuard<'_, Runs> {
        self.0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// Register a new run, stopping the one before it.
    fn begin(&self) -> (u32, Arc<RunHandle>) {
        let mut runs = self.runs();
        if let Some((_, previous)) = runs.current.take() {
            previous.stop();
        }
        runs.next_id += 1;
        let id = runs.next_id;
        let handle = Arc::new(RunHandle::new());
        runs.current = Some((id, Arc::clone(&handle)));
        (id, handle)
    }

    fn finish(&self, id: u32) {
        let mut runs = self.runs();
        if runs
            .current
            .as_ref()
            .is_some_and(|(current, _)| *current == id)
        {
            runs.current = None;
        }
    }

    fn stop(&self, id: u32) {
        let runs = self.runs();
        if let Some((current, handle)) = runs.current.as_ref()
            && *current == id
        {
            handle.stop();
        }
    }
}

/// The machine's hostname and the logged-in user's name.
#[tauri::command]
pub fn machine_identity() -> Identity {
    identity::read(&Host)
}

/// Start a ping or traceroute run and stream its events to the page.
#[tauri::command]
pub fn start_net_run(
    kind: Kind,
    host: String,
    on_event: Channel<RunEvent>,
    runs: State<'_, NetRuns>,
) -> Result<u32, String> {
    let host = ping::validate_host(&host)
        .map_err(|error| error.to_string())?
        .to_string();
    let (id, handle) = runs.begin();
    let runs = runs.inner().clone();

    thread::spawn(move || {
        if let Err(error) = ping::run(&Host, kind, &host, &handle, |event| {
            let _ = on_event.send(event);
        }) {
            // Once the run has started, the channel is the only way back to the
            // page, so the error arrives as an output line followed by a done.
            let _ = on_event.send(RunEvent::Line {
                text: error.to_string(),
            });
            let _ = on_event.send(RunEvent::Done { reachable: None });
        }
        runs.finish(id);
    });

    Ok(id)
}

/// Stop the run with this id, if it is still going.
#[tauri::command]
pub fn stop_net_run(id: u32, runs: State<'_, NetRuns>) {
    runs.stop(id);
}

/// The process sampler, kept between reads so CPU is the change since the
/// last one.
pub type ProcessSampler = Mutex<Sampler>;

/// Every process this user can see.
#[tauri::command]
pub fn list_processes(sampler: State<'_, ProcessSampler>) -> Vec<ProcessRow> {
    let mut sampler = sampler
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    processes::list(&Host, &mut sampler)
}

/// Send SIGTERM, or SIGKILL when `force` is set.
#[tauri::command]
pub fn kill_process(pid: u32, force: bool) -> Result<(), String> {
    processes::kill(&Host, pid, force).map_err(|error| error.to_string())
}

/// Change a process's nice value.
#[tauri::command]
pub fn renice_process(pid: u32, nice: i32) -> Result<(), String> {
    processes::renice(&Host, pid, nice).map_err(|error| error.to_string())
}

/// Everything the inspect panel shows for one process.
#[tauri::command]
pub fn inspect_process(
    sampler: State<'_, ProcessSampler>,
    pid: u32,
) -> Result<ProcessDetail, String> {
    let sampler = sampler
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    processes::inspect(&Host, &sampler, pid).map_err(|error| error.to_string())
}

/// The local interfaces, addresses, gateway, DNS servers and Tailscale state.
#[tauri::command]
pub fn network_info() -> NetworkInfo {
    network::info(&Host)
}

/// The public IP, or `None` when the machine is offline.
#[tauri::command]
pub fn public_ip() -> Option<String> {
    network::public_ip(&Host)
}

/// The system and user `.service` units.
#[tauri::command]
pub fn list_services() -> ServiceList {
    services::list(&Host)
}

/// Start, stop, enable or disable a unit, and return its new state.
#[tauri::command]
pub fn service_action(scope: Scope, name: String, action: Action) -> Result<UnitState, String> {
    services::act(&Host, scope, &name, action)
}

/// The installed and latest versions of Node, Rust, Python and Go.
#[tauri::command]
pub fn toolchains() -> Vec<Toolchain> {
    let shell = std::env::var("SHELL").unwrap_or_else(|_| "/bin/bash".to_string());
    toolchains::list(&Host, &shell)
}

/// Every system and user systemd timer.
#[tauri::command]
pub fn list_timers() -> TimerList {
    timers::timers(&Host)
}

/// The crontab entries of this user and the system files.
#[tauri::command]
pub fn list_cron() -> CronList {
    timers::cron(&Host)
}
