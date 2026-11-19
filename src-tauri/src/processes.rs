//! The process list from `/proc`, kill, renice and inspect.
//!
//! It reaches the system only through the machine module, so a test can feed
//! it fixed `/proc` files, a `/etc/passwd` and a clock.

use std::collections::HashMap;

use chrono::{DateTime, FixedOffset};
use serde::Serialize;

use crate::machine::{Machine, Output};

/// Linux counts CPU time in hundredths of a second.
const TICKS_PER_SECOND: f64 = 100.0;

/// One row of the process list.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ProcessRow {
    pub pid: u32,
    pub name: String,
    pub user: String,
    /// Percent of one CPU since the last sample.
    pub cpu: f64,
    pub memory_bytes: u64,
    pub nice: i32,
    pub command_line: String,
}

/// Everything the inspect panel shows.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ProcessDetail {
    #[serde(flatten)]
    pub row: ProcessRow,
    pub ppid: u32,
    pub state: String,
    /// Unix seconds.
    pub start_time: i64,
    pub threads: u32,
}

/// The previous sample, so CPU can be the change since the last read.
#[derive(Debug, Default)]
pub struct Sampler {
    previous: HashMap<u32, u64>,
    taken: Option<DateTime<FixedOffset>>,
}

impl Sampler {
    pub fn new() -> Self {
        Self::default()
    }
}

/// Every process this user can see.
pub fn list(machine: &impl Machine, sampler: &mut Sampler) -> Vec<ProcessRow> {
    let users = read_users(machine);
    let names = machine.read_dir("/proc").unwrap_or_default();
    let now = machine.now();
    let uptime = uptime(machine);
    let mut rows = Vec::new();
    let mut previous = HashMap::new();

    for name in names {
        let Ok(pid) = name.parse::<u32>() else {
            continue;
        };
        // A process that exits between reading the folder and its files is
        // simply not there any more.
        let Some(sample) = read_sample(machine, pid, &users) else {
            continue;
        };
        let cpu = cpu_for(sampler, &sample, now, uptime);
        previous.insert(pid, sample.ticks);
        rows.push(row_from(&sample, cpu));
    }

    sampler.previous = previous;
    sampler.taken = Some(now);
    rows.sort_by_key(|row| row.pid);
    rows
}

/// What can go wrong when acting on a process.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum ProcessError {
    /// The system's own message, as it printed it.
    #[error("{0}")]
    Failed(String),
    #[error("{0}")]
    Machine(String),
    #[error("process {0} is no longer running")]
    Gone(u32),
    #[error("0 is not a process that can be signalled or reniced.")]
    InvalidPid,
    #[error("{0} is not a valid nice value. It must be from -20 to 19.")]
    InvalidNice(i32),
}

/// Send SIGTERM, or SIGKILL when `force` is set.
pub fn kill(machine: &impl Machine, pid: u32, force: bool) -> Result<(), ProcessError> {
    if pid == 0 {
        return Err(ProcessError::InvalidPid);
    }
    let signal = if force { "KILL" } else { "TERM" };
    let output = machine
        .run("kill", &["-s", signal, &pid.to_string()])
        .map_err(|error| ProcessError::Machine(error.to_string()))?;
    check("kill", output)
}

/// Change the process's nice value.
pub fn renice(machine: &impl Machine, pid: u32, nice: i32) -> Result<(), ProcessError> {
    if pid == 0 {
        return Err(ProcessError::InvalidPid);
    }
    if !(-20..=19).contains(&nice) {
        return Err(ProcessError::InvalidNice(nice));
    }
    let output = machine
        .run("renice", &["-n", &nice.to_string(), "-p", &pid.to_string()])
        .map_err(|error| ProcessError::Machine(error.to_string()))?;
    check("renice", output)
}

/// A command that exits non-zero hands back the system's own message.
fn check(program: &str, output: Output) -> Result<(), ProcessError> {
    if output.code == 0 {
        Ok(())
    } else {
        Err(ProcessError::Failed(output.failure(program)))
    }
}

/// Everything the inspect panel shows for one process.
pub fn inspect(
    machine: &impl Machine,
    sampler: &Sampler,
    pid: u32,
) -> Result<ProcessDetail, ProcessError> {
    let users = read_users(machine);
    let sample = read_sample(machine, pid, &users).ok_or(ProcessError::Gone(pid))?;
    let cpu = cpu_for(sampler, &sample, machine.now(), uptime(machine));

    Ok(ProcessDetail {
        row: row_from(&sample, cpu),
        ppid: sample.ppid,
        state: state_name(sample.state),
        start_time: boot_time(machine) + (sample.start_ticks as f64 / TICKS_PER_SECOND) as i64,
        threads: sample.threads,
    })
}

/// CPU for one process: the change since the last sample, or the lifetime
/// average when there is no earlier sample to compare with.
fn cpu_for(
    sampler: &Sampler,
    sample: &Sample,
    now: DateTime<FixedOffset>,
    uptime: Option<f64>,
) -> f64 {
    let elapsed = sampler.taken.map(|taken| {
        now.signed_duration_since(taken).num_milliseconds() as f64 / 1_000.0
    });
    match (sampler.previous.get(&sample.pid), elapsed) {
        (Some(before), Some(seconds)) if seconds > 0.0 => {
            percent(sample.ticks.saturating_sub(*before), seconds)
        }
        _ => lifetime_average(sample, uptime),
    }
}

fn row_from(sample: &Sample, cpu: f64) -> ProcessRow {
    ProcessRow {
        pid: sample.pid,
        name: sample.name.clone(),
        user: sample.user.clone(),
        cpu,
        memory_bytes: sample.memory_bytes,
        nice: sample.nice,
        command_line: sample.command_line.clone(),
    }
}

/// Seconds since the Unix epoch when the machine booted, from `/proc/stat`.
fn boot_time(machine: &impl Machine) -> i64 {
    machine
        .read_file("/proc/stat")
        .ok()
        .and_then(|text| {
            text.lines()
                .find_map(|line| line.strip_prefix("btime "))
                .map(|value| value.trim().to_string())
        })
        .and_then(|value| value.parse().ok())
        .unwrap_or(0)
}

/// A process state letter with the word for it, as `top` shows it.
fn state_name(state: char) -> String {
    let word = match state {
        'R' => "running",
        'S' => "sleeping",
        'D' => "disk sleep",
        'Z' => "zombie",
        'T' => "stopped",
        't' => "tracing stop",
        'X' | 'x' => "dead",
        'I' => "idle",
        'W' => "paging",
        _ => return state.to_string(),
    };
    format!("{state} ({word})")
}

/// CPU time over wall time, as a percentage, to one decimal place.
fn percent(ticks: u64, seconds: f64) -> f64 {
    let value = (ticks as f64 / TICKS_PER_SECOND) / seconds * 100.0;
    (value * 10.0).round() / 10.0
}

/// The first sample has nothing to compare with, so it shows the process's
/// average since it started.
fn lifetime_average(sample: &Sample, uptime: Option<f64>) -> f64 {
    let Some(uptime) = uptime else {
        return 0.0;
    };
    let seconds = uptime - sample.start_ticks as f64 / TICKS_PER_SECOND;
    if seconds > 0.0 {
        percent(sample.ticks, seconds)
    } else {
        0.0
    }
}

/// Seconds since boot, from `/proc/uptime`.
fn uptime(machine: &impl Machine) -> Option<f64> {
    machine
        .read_file("/proc/uptime")
        .ok()?
        .split_whitespace()
        .next()?
        .parse()
        .ok()
}

/// What one process's files in `/proc` say.
struct Sample {
    pid: u32,
    name: String,
    user: String,
    ticks: u64,
    memory_bytes: u64,
    nice: i32,
    command_line: String,
    ppid: u32,
    state: char,
    start_ticks: u64,
    threads: u32,
}

fn read_users(machine: &impl Machine) -> HashMap<u32, String> {
    let mut users = HashMap::new();
    if let Ok(text) = machine.read_file("/etc/passwd") {
        for line in text.lines() {
            let fields: Vec<&str> = line.split(':').collect();
            if fields.len() >= 3
                && let Ok(uid) = fields[2].parse::<u32>()
            {
                users.insert(uid, fields[0].to_string());
            }
        }
    }
    users
}

/// The value after `key:` on its line, if the line is there.
fn first_field<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    text.lines()
        .find_map(|line| line.strip_prefix(key))
        .and_then(|rest| rest.split_whitespace().next())
}

fn command_line(machine: &impl Machine, pid: u32, name: &str) -> String {
    match machine.read_file(&format!("/proc/{pid}/cmdline")) {
        Ok(text) if !text.trim_matches('\0').is_empty() => {
            text.trim_end_matches('\0').replace('\0', " ")
        }
        _ => format!("[{name}]"),
    }
}

fn read_sample(
    machine: &impl Machine,
    pid: u32,
    users: &HashMap<u32, String>,
) -> Option<Sample> {
    let stat = machine.read_file(&format!("/proc/{pid}/stat")).ok()?;
    // The name can hold spaces and brackets, so the fields are counted from
    // the last `)` rather than split off the front. They are numbered from 3
    // in proc(5).
    let open = stat.find('(')?;
    let close = stat.rfind(')')?;
    let name = stat.get(open + 1..close)?.to_string();
    let fields: Vec<&str> = stat.get(close + 1..)?.split_whitespace().collect();
    let state = fields.first()?.chars().next()?;
    let ppid = fields.get(1)?.parse().ok()?;
    let utime: u64 = fields.get(11)?.parse().ok()?;
    let stime: u64 = fields.get(12)?.parse().ok()?;
    let nice: i32 = fields.get(16)?.parse().ok()?;
    let threads: u32 = fields.get(17)?.parse().ok()?;
    let start_ticks: u64 = fields.get(19)?.parse().ok()?;

    let status = machine
        .read_file(&format!("/proc/{pid}/status"))
        .unwrap_or_default();
    let user = match first_field(&status, "Uid:").and_then(|uid| uid.parse::<u32>().ok()) {
        Some(uid) => users.get(&uid).cloned().unwrap_or_else(|| uid.to_string()),
        None => String::new(),
    };
    let memory_bytes = first_field(&status, "VmRSS:")
        .and_then(|value| value.parse::<u64>().ok())
        .unwrap_or(0)
        * 1024;

    Some(Sample {
        pid,
        command_line: command_line(machine, pid, &name),
        name,
        user,
        ticks: utime + stime,
        memory_bytes,
        nice,
        ppid,
        state,
        start_ticks,
        threads,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::machine::Output;
    use crate::machine::fake::{FakeMachine, Ran};
    use chrono::DateTime;

    /// A `/proc/<pid>/stat` line with the fields the tools read filled in.
    #[allow(clippy::too_many_arguments)]
    fn stat_line(
        pid: u32,
        name: &str,
        state: char,
        ppid: u32,
        utime: u64,
        stime: u64,
        nice: i32,
        threads: u32,
        starttime: u64,
    ) -> String {
        format!(
            "{pid} ({name}) {state} {ppid} 1 1 0 -1 4194560 1000 0 0 0 {utime} {stime} 0 0 20 {nice} {threads} 0 {starttime} 1000 100 0 0 0 0 0 0 0 0 0 0 0 0 17 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0"
        )
    }

    fn passwd() -> &'static str {
        "root:x:0:0:root:/root:/bin/bash\nalice:x:1000:1000:Alice:/home/alice:/bin/bash\n"
    }

    #[test]
    fn lists_processes_from_proc() {
        let machine = FakeMachine::new()
            .dir("/proc", &["1", "4242", "self", "stat"])
            .file("/proc/1/stat", &stat_line(1, "systemd", 'S', 0, 10, 5, 0, 1, 100))
            .file("/proc/1/status", "Name:\tsystemd\nUid:\t0\t0\t0\t0\n")
            .file("/proc/1/cmdline", "/sbin/init\0")
            .file(
                "/proc/4242/stat",
                &stat_line(4242, "sleep", 'S', 1, 0, 0, 0, 1, 200),
            )
            .file(
                "/proc/4242/status",
                "Name:\tsleep\nUid:\t1000\t1000\t1000\t1000\nVmRSS:\t    2048 kB\n",
            )
            .file("/proc/4242/cmdline", "sleep\0600\0")
            .file("/etc/passwd", passwd());

        let mut sampler = Sampler::new();
        let rows = list(&machine, &mut sampler);

        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].name, "systemd");
        assert_eq!(rows[0].pid, 1);
        assert_eq!(rows[0].user, "root");
        assert_eq!(rows[1].name, "sleep");
        assert_eq!(rows[1].pid, 4242);
        assert_eq!(rows[1].user, "alice");
        assert_eq!(rows[1].memory_bytes, 2_097_152);
    }

    #[test]
    fn cpu_is_the_change_since_the_last_sample() {
        fn fake(utime: u64, stime: u64, at: &str) -> FakeMachine {
            FakeMachine::new()
                .at(DateTime::parse_from_rfc3339(at).expect("a valid timestamp"))
                .dir("/proc", &["4242"])
                .file(
                    "/proc/4242/stat",
                    &stat_line(4242, "busy", 'R', 1, utime, stime, 0, 1, 100),
                )
                .file(
                    "/proc/4242/status",
                    "Name:\tbusy\nUid:\t1000\t1000\t1000\t1000\n",
                )
                .file("/proc/4242/cmdline", "busy\0")
                .file("/etc/passwd", passwd())
        }

        let first = fake(60, 40, "2026-11-18T10:00:00+02:00");
        let second = fake(90, 60, "2026-11-18T10:00:05+02:00");

        let mut sampler = Sampler::new();
        assert_eq!(list(&first, &mut sampler).len(), 1);
        let rows = list(&second, &mut sampler);

        // 50 ticks is half a second of CPU over 5 seconds.
        assert_eq!(rows[0].cpu, 10.0);
    }

    fn ok() -> Output {
        Output {
            code: 0,
            stdout: String::new(),
            stderr: String::new(),
        }
    }

    #[test]
    fn kill_sends_term_and_force_kill_sends_kill() {
        let machine = FakeMachine::new()
            .command("kill", &["-s", "TERM", "4242"], ok())
            .command("kill", &["-s", "KILL", "4242"], ok());

        kill(&machine, 4242, false).expect("SIGTERM is accepted");
        kill(&machine, 4242, true).expect("SIGKILL is accepted");

        assert_eq!(
            machine.ran(),
            vec![
                Ran {
                    program: "kill".to_string(),
                    args: vec!["-s".into(), "TERM".into(), "4242".into()],
                },
                Ran {
                    program: "kill".to_string(),
                    args: vec!["-s".into(), "KILL".into(), "4242".into()],
                },
            ]
        );
    }

    #[test]
    fn renice_runs_renice() {
        let machine = FakeMachine::new().command("renice", &["-n", "10", "-p", "4242"], ok());

        renice(&machine, 4242, 10).expect("the new nice value is accepted");

        assert_eq!(
            machine.ran(),
            vec![Ran {
                program: "renice".to_string(),
                args: vec!["-n".into(), "10".into(), "-p".into(), "4242".into()],
            }]
        );
    }

    fn refused(stderr: &str) -> Output {
        Output {
            code: 1,
            stdout: String::new(),
            stderr: stderr.to_string(),
        }
    }

    #[test]
    fn pid_zero_runs_nothing() {
        let machine = FakeMachine::new();

        assert_eq!(kill(&machine, 0, false), Err(ProcessError::InvalidPid));
        assert_eq!(kill(&machine, 0, true), Err(ProcessError::InvalidPid));
        assert_eq!(renice(&machine, 0, 10), Err(ProcessError::InvalidPid));
        assert!(machine.ran().is_empty());
    }

    #[test]
    fn refusals_return_the_system_message() {
        let machine = FakeMachine::new()
            .command(
                "kill",
                &["-s", "TERM", "1"],
                refused("kill: (1) - Operation not permitted\n"),
            )
            .command(
                "renice",
                &["-n", "-5", "-p", "1"],
                refused("renice: failed to set priority for 1 (process ID): Permission denied\n"),
            );

        assert_eq!(
            kill(&machine, 1, false),
            Err(ProcessError::Failed(
                "kill: (1) - Operation not permitted".to_string()
            ))
        );
        assert_eq!(
            renice(&machine, 1, -5),
            Err(ProcessError::Failed(
                "renice: failed to set priority for 1 (process ID): Permission denied".to_string()
            ))
        );
    }

    #[test]
    fn inspect_returns_the_details() {
        let machine = FakeMachine::new()
            .dir("/proc", &["4242"])
            .file(
                "/proc/4242/stat",
                &stat_line(4242, "sleep", 'S', 1, 0, 0, 0, 1, 12345),
            )
            .file(
                "/proc/4242/status",
                "Name:\tsleep\nUid:\t1000\t1000\t1000\t1000\nVmRSS:\t    2048 kB\n",
            )
            .file("/proc/4242/cmdline", "/usr/bin/sleep\0600\0")
            .file("/etc/passwd", passwd())
            .file("/proc/uptime", "1000.00 500.00\n")
            .file("/proc/stat", "cpu  1 2 3\nbtime 1795000000\n");

        let detail = inspect(&machine, &Sampler::new(), 4242).expect("the process is there");

        assert_eq!(detail.row.command_line, "/usr/bin/sleep 600");
        assert_eq!(detail.row.user, "alice");
        assert_eq!(detail.row.pid, 4242);
        assert_eq!(detail.ppid, 1);
        assert_eq!(detail.state, "S (sleeping)");
        assert_eq!(detail.row.nice, 0);
        assert_eq!(detail.start_time, 1_795_000_123);
        assert_eq!(detail.threads, 1);
        assert_eq!(detail.row.cpu, 0.0);
        assert_eq!(detail.row.memory_bytes, 2_097_152);
    }

    #[test]
    fn name_with_spaces_and_brackets_parses() {
        let machine = FakeMachine::new()
            .dir("/proc", &["4242"])
            .file(
                "/proc/4242/stat",
                &stat_line(4242, "my (odd) app", 'S', 1, 0, 0, 0, 1, 200),
            )
            .file(
                "/proc/4242/status",
                "Name:\tmy (odd) app\nUid:\t1000\t1000\t1000\t1000\n",
            )
            .file("/proc/4242/cmdline", "odd\0")
            .file("/etc/passwd", passwd())
            .file("/proc/uptime", "1000.00 500.00\n")
            .file("/proc/stat", "btime 1795000000\n");

        let mut sampler = Sampler::new();
        let rows = list(&machine, &mut sampler);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].name, "my (odd) app");

        // The list row carries no parent PID, so the parse is read back
        // through inspect, which reads the same fields.
        let detail = inspect(&machine, &Sampler::new(), 4242).expect("the process is there");
        assert_eq!(detail.ppid, 1);
    }
}
