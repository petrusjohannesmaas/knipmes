//! Host validation and the ping and traceroute runs.
//!
//! The runs reach the system only through the machine module, so a test can
//! feed them fixed output and watch the events they send.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use serde::{Deserialize, Serialize};

use crate::machine::{Machine, MachineError, Process};

/// Which command a run starts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Ping,
    Traceroute,
}

/// One event of a ping or traceroute run, sent to the page as it happens.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "type")]
pub enum RunEvent {
    Reply {
        seq: u32,
        time_ms: f64,
    },
    Hop {
        n: u32,
        host: Option<String>,
        times_ms: Vec<f64>,
    },
    Line {
        text: String,
    },
    Done {
        reachable: Option<bool>,
    },
    Stopped,
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum PingError {
    #[error("\"{0}\" is not a valid host")]
    InvalidHost(String),
    #[error("ping is not installed. Install the iputils-ping package.")]
    MissingPing,
    #[error("traceroute is not installed. Install the traceroute package.")]
    MissingTraceroute,
    #[error("{0}")]
    Machine(String),
}

/// A run that is still going, so the page can stop it.
pub struct RunHandle {
    process: Mutex<Option<Arc<dyn Process>>>,
    stopped: AtomicBool,
}

impl Default for RunHandle {
    fn default() -> Self {
        Self::new()
    }
}

impl RunHandle {
    pub fn new() -> Self {
        Self {
            process: Mutex::new(None),
            stopped: AtomicBool::new(false),
        }
    }

    /// Stop the run. The process is killed, so a blocked reader returns.
    pub fn stop(&self) {
        self.stopped.store(true, Ordering::SeqCst);
        let process = self
            .process
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .clone();
        if let Some(process) = process {
            process.kill();
        }
    }

    fn attach(&self, process: Arc<dyn Process>) {
        *self
            .process
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(process.clone());
        // A stop that arrives before the command starts still ends the run.
        if self.is_stopped() {
            process.kill();
        }
    }

    fn is_stopped(&self) -> bool {
        self.stopped.load(Ordering::SeqCst)
    }
}

/// Check a host from the page before any command runs.
pub fn validate_host(host: &str) -> Result<&str, PingError> {
    let host = host.trim();
    let fits = !host.is_empty() && host.chars().count() <= 253;
    let safe_start = !host.starts_with('-');
    // Only what a host name or address uses, so nothing can read as an option
    // or reach a shell.
    let plain = host.chars().all(|letter| {
        letter.is_ascii_alphanumeric() || matches!(letter, '.' | '-' | '_' | ':' | '%')
    });

    if fits && safe_start && plain {
        Ok(host)
    } else {
        Err(PingError::InvalidHost(host.to_string()))
    }
}

/// Run ping or traceroute on the machine, sending each event to the sink.
pub fn run(
    machine: &impl Machine,
    kind: Kind,
    host: &str,
    handle: &RunHandle,
    mut sink: impl FnMut(RunEvent),
) -> Result<(), PingError> {
    let host = validate_host(host)?;
    let (program, args) = match kind {
        Kind::Ping => ("ping", vec!["-c", "4", host]),
        Kind::Traceroute => ("traceroute", vec![host]),
    };
    let stream = machine.stream(program, &args).map_err(not_installed)?;
    handle.attach(stream.process.clone());

    let mut replies = 0;
    let mut received = None;
    for line in stream.lines {
        if handle.is_stopped() {
            break;
        }
        match kind {
            Kind::Ping => match ping_reply(&line) {
                Some(reply) => {
                    replies += 1;
                    sink(reply);
                }
                None => {
                    if let Some(amount) = packets_received(&line) {
                        received = Some(amount);
                    }
                    sink(RunEvent::Line { text: line });
                }
            },
            Kind::Traceroute => match traceroute_hop(&line) {
                Some(hop) => sink(hop),
                None => sink(RunEvent::Line { text: line }),
            },
        }
    }

    let reachable = match kind {
        Kind::Ping => Some(received.map(|amount| amount > 0).unwrap_or(replies > 0)),
        Kind::Traceroute => None,
    };

    // A killed process returns from the reader, so this also reaps it.
    stream.process.wait();
    if handle.is_stopped() {
        sink(RunEvent::Stopped);
        return Ok(());
    }

    sink(RunEvent::Done { reachable });
    Ok(())
}

/// Turn a missing program into the package the user should install.
fn not_installed(error: MachineError) -> PingError {
    match &error {
        MachineError::NotFound(program) if program == "ping" => PingError::MissingPing,
        MachineError::NotFound(program) if program == "traceroute" => PingError::MissingTraceroute,
        _ => PingError::Machine(error.to_string()),
    }
}

/// Read one reply line, such as `64 bytes from 127.0.0.1: icmp_seq=1 ttl=64 time=0.045 ms`.
fn ping_reply(line: &str) -> Option<RunEvent> {
    if !line.contains("bytes from") {
        return None;
    }
    let seq = value_after(line, "icmp_seq=")?.parse().ok()?;
    let time_ms = value_after(line, "time=")?.parse().ok()?;
    Some(RunEvent::Reply { seq, time_ms })
}

/// The text after a key, up to the next space.
fn value_after<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    let start = line.find(key)? + key.len();
    let rest = &line[start..];
    let end = rest.find(char::is_whitespace).unwrap_or(rest.len());
    Some(&rest[..end])
}

/// The received count from a summary line, such as `2 packets transmitted, 2 received, 0% packet loss`.
fn packets_received(line: &str) -> Option<u32> {
    let before = line.split(" received").next()?;
    if before.len() == line.len() {
        return None;
    }
    before
        .split_whitespace()
        .last()?
        .trim_end_matches(',')
        .parse()
        .ok()
}

/// Read one hop line, such as ` 1  localhost (127.0.0.1)  0.032 ms  0.009 ms  0.008 ms`.
fn traceroute_hop(line: &str) -> Option<RunEvent> {
    let (number, rest) = line.trim_start().split_once(char::is_whitespace)?;
    let n: u32 = number.parse().ok()?;

    let tokens: Vec<&str> = rest.split_whitespace().collect();
    let mut host: Vec<&str> = Vec::new();
    let mut times_ms = Vec::new();
    let mut index = 0;
    while index < tokens.len() {
        let time = tokens[index].parse::<f64>().ok();
        let unit = tokens.get(index + 1).copied();
        if let (Some(time), Some("ms")) = (time, unit) {
            times_ms.push(time);
            index += 2;
            continue;
        }
        if times_ms.is_empty() {
            host.push(tokens[index]);
        }
        index += 1;
    }

    let host = if host.is_empty() || host.iter().all(|token| *token == "*") {
        None
    } else {
        Some(host.join(" "))
    };
    Some(RunEvent::Hop { n, host, times_ms })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::machine::fake::FakeMachine;

    #[test]
    fn ping_reports_each_reply_then_reachable() {
        let fake = FakeMachine::new().stream(
            "ping",
            &["-c", "4", "127.0.0.1"],
            &[
                "PING 127.0.0.1 (127.0.0.1) 56(84) bytes of data.",
                "64 bytes from 127.0.0.1: icmp_seq=1 ttl=64 time=0.045 ms",
                "64 bytes from 127.0.0.1: icmp_seq=2 ttl=64 time=0.051 ms",
                "",
                "--- 127.0.0.1 ping statistics ---",
                "2 packets transmitted, 2 received, 0% packet loss, time 1001ms",
            ],
            0,
        );
        let handle = RunHandle::new();
        let mut events = Vec::new();

        run(&fake, Kind::Ping, "127.0.0.1", &handle, |event| {
            events.push(event)
        })
        .unwrap();

        let seen: Vec<_> = events
            .into_iter()
            .filter(|event| !matches!(event, RunEvent::Line { .. }))
            .collect();
        assert_eq!(
            seen,
            vec![
                RunEvent::Reply {
                    seq: 1,
                    time_ms: 0.045
                },
                RunEvent::Reply {
                    seq: 2,
                    time_ms: 0.051
                },
                RunEvent::Done {
                    reachable: Some(true)
                },
            ]
        );
    }

    #[test]
    fn ping_with_no_replies_is_not_reachable() {
        let fake = FakeMachine::new().stream(
            "ping",
            &["-c", "4", "10.255.255.1"],
            &["3 packets transmitted, 0 received, 100% packet loss, time 2050ms"],
            1,
        );
        let handle = RunHandle::new();
        let mut events = Vec::new();

        run(&fake, Kind::Ping, "10.255.255.1", &handle, |event| {
            events.push(event)
        })
        .unwrap();

        assert_eq!(
            events.last(),
            Some(&RunEvent::Done {
                reachable: Some(false)
            })
        );
    }

    #[test]
    fn traceroute_reports_each_hop() {
        let fake = FakeMachine::new().stream(
            "traceroute",
            &["127.0.0.1"],
            &[
                "traceroute to 127.0.0.1 (127.0.0.1), 30 hops max, 60 byte packets",
                " 1  localhost (127.0.0.1)  0.032 ms  0.009 ms  0.008 ms",
                " 2  * * *",
            ],
            0,
        );
        let handle = RunHandle::new();
        let mut events = Vec::new();

        run(&fake, Kind::Traceroute, "127.0.0.1", &handle, |event| {
            events.push(event)
        })
        .unwrap();

        let seen: Vec<_> = events
            .into_iter()
            .filter(|event| !matches!(event, RunEvent::Line { .. }))
            .collect();
        assert_eq!(
            seen,
            vec![
                RunEvent::Hop {
                    n: 1,
                    host: Some("localhost (127.0.0.1)".to_string()),
                    times_ms: vec![0.032, 0.009, 0.008],
                },
                RunEvent::Hop {
                    n: 2,
                    host: None,
                    times_ms: vec![],
                },
                RunEvent::Done { reachable: None },
            ]
        );
    }

    #[test]
    fn stop_ends_a_run() {
        use std::sync::mpsc;
        use std::time::Duration;

        let fake = FakeMachine::new().stream_until_killed(
            "traceroute",
            &["127.0.0.1"],
            &[
                "traceroute to 127.0.0.1 (127.0.0.1), 30 hops max, 60 byte packets",
                " 1  localhost (127.0.0.1)  0.032 ms  0.009 ms  0.008 ms",
            ],
        );
        let handle = Arc::new(RunHandle::new());
        let running = Arc::clone(&handle);
        let (event_tx, event_rx) = mpsc::channel();
        let (done_tx, done_rx) = mpsc::channel();

        let worker = std::thread::spawn(move || {
            let result = run(&fake, Kind::Traceroute, "127.0.0.1", &running, |event| {
                event_tx.send(event).unwrap();
            });
            done_tx.send(result).unwrap();
        });

        // Wait for hop 1, so the run has started and holds its process.
        let mut events = Vec::new();
        loop {
            let event = event_rx
                .recv_timeout(Duration::from_secs(2))
                .expect("the run sent no hop");
            let is_hop = matches!(event, RunEvent::Hop { .. });
            events.push(event);
            if is_hop {
                break;
            }
        }

        handle.stop();

        done_rx
            .recv_timeout(Duration::from_secs(2))
            .expect("the run did not return after stop")
            .expect("the run reported an error after stop");
        events.extend(event_rx.try_iter());

        assert_eq!(events.last(), Some(&RunEvent::Stopped));
        worker.join().unwrap();
    }

    #[test]
    fn invalid_hosts_run_nothing() {
        for host in ["-f", "--help", "", "   ", "a b", "host;rm"] {
            let fake = FakeMachine::new();
            for kind in [Kind::Ping, Kind::Traceroute] {
                let handle = RunHandle::new();
                let error = run(&fake, kind, host, &handle, |_| {}).unwrap_err();

                let shown = host.trim();
                assert_eq!(error, PingError::InvalidHost(shown.to_string()));
                assert_eq!(
                    error.to_string(),
                    format!("\"{shown}\" is not a valid host")
                );
            }
            assert!(fake.ran().is_empty());
        }
    }

    #[test]
    fn missing_traceroute_names_the_package() {
        let fake = FakeMachine::new().missing("traceroute");
        let handle = RunHandle::new();

        let error = run(&fake, Kind::Traceroute, "example.com", &handle, |_| {}).unwrap_err();

        assert_eq!(
            error.to_string(),
            "traceroute is not installed. Install the traceroute package."
        );
    }
}
