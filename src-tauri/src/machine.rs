//! The one way the tools reach the machine.
//!
//! Every tool takes a `&impl Machine`, so a test can feed it fixed command
//! output, file contents, HTTP replies and a clock instead of the real system.

use std::fs;
use std::io::{self, BufRead, BufReader};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use chrono::{DateTime, FixedOffset};

/// A finished command's exit code and text output.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Output {
    pub code: i32,
    pub stdout: String,
    pub stderr: String,
}

impl Output {
    /// What to show when a command fails: its trimmed stderr, or the exit
    /// code if it said nothing.
    pub fn failure(&self, program: &str) -> String {
        let text = self.stderr.trim();
        if text.is_empty() {
            format!("{program} exited with code {}", self.code)
        } else {
            text.to_string()
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum MachineError {
    #[error("refused to run {0}")]
    Refused(String),
    #[error("{0} is not installed")]
    NotFound(String),
    #[error("{0}")]
    Io(String),
    #[error("{0}")]
    Http(String),
}

/// A command that is still running.
///
/// It is kept apart from the output lines so another thread can kill it while
/// a reader waits for the next line.
pub trait Process: Send + Sync {
    fn kill(&self);
    fn wait(&self) -> i32;
}

/// A running command's output lines and a handle that can stop it.
pub struct Stream {
    pub lines: Box<dyn Iterator<Item = String> + Send>,
    pub process: Arc<dyn Process>,
}

pub trait Machine: Send + Sync {
    fn run(&self, program: &str, args: &[&str]) -> Result<Output, MachineError>;
    fn stream(&self, program: &str, args: &[&str]) -> Result<Stream, MachineError>;
    fn read_file(&self, path: &str) -> io::Result<String>;
    fn read_dir(&self, path: &str) -> io::Result<Vec<String>>;
    fn http_get(&self, url: &str) -> Result<String, MachineError>;
    fn now(&self) -> DateTime<FixedOffset>;
}

/// The real machine.
pub struct Host;

struct HostProcess {
    child: Mutex<Child>,
}

impl HostProcess {
    fn child(&self) -> std::sync::MutexGuard<'_, Child> {
        self.child
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

impl Process for HostProcess {
    fn kill(&self) {
        let _ = self.child().kill();
    }

    fn wait(&self) -> i32 {
        self.child()
            .wait()
            .ok()
            .and_then(|status| status.code())
            .unwrap_or(-1)
    }
}

fn spawn_error(program: &str, error: io::Error) -> MachineError {
    match error.kind() {
        io::ErrorKind::NotFound => MachineError::NotFound(program.to_string()),
        _ => MachineError::Io(error.to_string()),
    }
}

/// A program the app refuses to run. It never acts as another user, so no
/// privilege escalation program is allowed through, under any path.
fn refusal(program: &str) -> Option<&'static str> {
    const REFUSED: [&str; 5] = ["sudo", "pkexec", "su", "doas", "run0"];
    let name = program.rsplit('/').next().unwrap_or(program);
    REFUSED.iter().copied().find(|refused| *refused == name)
}

fn http_agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(10)))
        .build()
        .into()
}

impl Machine for Host {
    fn run(&self, program: &str, args: &[&str]) -> Result<Output, MachineError> {
        if let Some(refused) = refusal(program) {
            return Err(MachineError::Refused(refused.to_string()));
        }
        let output = Command::new(program)
            .args(args)
            .output()
            .map_err(|error| spawn_error(program, error))?;
        Ok(Output {
            code: output.status.code().unwrap_or(-1),
            stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        })
    }

    fn stream(&self, program: &str, args: &[&str]) -> Result<Stream, MachineError> {
        if let Some(refused) = refusal(program) {
            return Err(MachineError::Refused(refused.to_string()));
        }
        let mut child = Command::new(program)
            .args(args)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|error| spawn_error(program, error))?;
        // Taking stdout out before the child goes into the mutex keeps `kill`
        // off the reader's path.
        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| MachineError::Io(format!("{program} has no stdout")))?;
        let stderr = child
            .stderr
            .take()
            .ok_or_else(|| MachineError::Io(format!("{program} has no stderr")))?;
        let process = Arc::new(HostProcess {
            child: Mutex::new(child),
        });
        // A thread drains stderr as it is written, so a full pipe never blocks
        // the child. Its lines follow stdout's once stdout closes.
        let stderr_lines = std::thread::spawn(move || {
            BufReader::new(stderr)
                .lines()
                .map_while(Result::ok)
                .collect::<Vec<String>>()
        });
        let stdout_lines = BufReader::new(stdout).lines().map_while(Result::ok);
        let lines = stdout_lines.chain(
            std::iter::once(stderr_lines)
                .flat_map(|reader| reader.join().unwrap_or_default()),
        );
        Ok(Stream {
            lines: Box::new(lines),
            process,
        })
    }

    fn read_file(&self, path: &str) -> io::Result<String> {
        fs::read_to_string(path)
    }

    fn read_dir(&self, path: &str) -> io::Result<Vec<String>> {
        let mut names = Vec::new();
        for entry in fs::read_dir(path)? {
            names.push(entry?.file_name().to_string_lossy().into_owned());
        }
        names.sort();
        Ok(names)
    }

    fn http_get(&self, url: &str) -> Result<String, MachineError> {
        let mut response = http_agent()
            .get(url)
            .call()
            .map_err(|error| MachineError::Http(error.to_string()))?;
        response
            .body_mut()
            .read_to_string()
            .map_err(|error| MachineError::Http(error.to_string()))
    }

    fn now(&self) -> DateTime<FixedOffset> {
        chrono::Local::now().fixed_offset()
    }
}

#[cfg(test)]
pub mod fake {
    use super::{Machine, MachineError, Output, Process, Stream};
    use chrono::{DateTime, FixedOffset};
    use std::collections::{HashMap, HashSet};
    use std::io;
    use std::sync::{Arc, Condvar, Mutex};

    type Key = (String, Vec<String>);

    /// One command a tool asked to run.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct Ran {
        pub program: String,
        pub args: Vec<String>,
    }

    struct FakeStream {
        lines: Vec<String>,
        code: i32,
        until_killed: bool,
    }

    /// A machine a test fills with fixed answers.
    pub struct FakeMachine {
        commands: HashMap<Key, Output>,
        missing: HashSet<String>,
        streams: HashMap<Key, FakeStream>,
        files: HashMap<String, String>,
        dirs: HashMap<String, Vec<String>>,
        http: HashMap<String, Result<String, String>>,
        time: DateTime<FixedOffset>,
        ran: Mutex<Vec<Ran>>,
    }

    /// A process that has already finished.
    struct DoneProcess {
        code: i32,
    }

    impl Process for DoneProcess {
        fn kill(&self) {}

        fn wait(&self) -> i32 {
            self.code
        }
    }

    /// A process that keeps running until something kills it.
    struct KillProcess {
        killed: Arc<(Mutex<bool>, Condvar)>,
        code: i32,
    }

    impl KillProcess {
        fn block_until_killed(&self) {
            let (lock, condvar) = &*self.killed;
            let mut killed = lock.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
            while !*killed {
                killed = condvar
                    .wait(killed)
                    .unwrap_or_else(|poisoned| poisoned.into_inner());
            }
        }
    }

    impl Process for KillProcess {
        fn kill(&self) {
            let (lock, condvar) = &*self.killed;
            *lock.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = true;
            condvar.notify_all();
        }

        fn wait(&self) -> i32 {
            self.block_until_killed();
            self.code
        }
    }

    fn key(program: &str, args: &[&str]) -> Key {
        (
            program.to_string(),
            args.iter().map(|arg| arg.to_string()).collect(),
        )
    }

    fn words(items: &[&str]) -> Vec<String> {
        items.iter().map(|item| item.to_string()).collect()
    }

    impl Default for FakeMachine {
        fn default() -> Self {
            Self {
                commands: HashMap::new(),
                missing: HashSet::new(),
                streams: HashMap::new(),
                files: HashMap::new(),
                dirs: HashMap::new(),
                http: HashMap::new(),
                time: DateTime::parse_from_rfc3339("2026-01-01T00:00:00+02:00")
                    .expect("the default fake time is a valid timestamp"),
                ran: Mutex::new(Vec::new()),
            }
        }
    }

    impl FakeMachine {
        pub fn new() -> Self {
            Self::default()
        }

        /// The answer `run` gives for this command.
        pub fn command(mut self, program: &str, args: &[&str], output: Output) -> Self {
            self.commands.insert(key(program, args), output);
            self
        }

        /// A program that is not installed.
        pub fn missing(mut self, program: &str) -> Self {
            self.missing.insert(program.to_string());
            self
        }

        /// The lines `stream` yields, and the code the process exits with.
        pub fn stream(mut self, program: &str, args: &[&str], lines: &[&str], code: i32) -> Self {
            self.streams.insert(
                key(program, args),
                FakeStream {
                    lines: words(lines),
                    code,
                    until_killed: false,
                },
            );
            self
        }

        /// A stream that yields its lines and then blocks until `kill`.
        pub fn stream_until_killed(
            mut self,
            program: &str,
            args: &[&str],
            lines: &[&str],
        ) -> Self {
            self.streams.insert(
                key(program, args),
                FakeStream {
                    lines: words(lines),
                    code: -1,
                    until_killed: true,
                },
            );
            self
        }

        pub fn file(mut self, path: &str, text: &str) -> Self {
            self.files.insert(path.to_string(), text.to_string());
            self
        }

        pub fn dir(mut self, path: &str, names: &[&str]) -> Self {
            self.dirs.insert(path.to_string(), words(names));
            self
        }

        pub fn http(mut self, url: &str, reply: Result<&str, &str>) -> Self {
            let reply = reply
                .map(|body| body.to_string())
                .map_err(|message| message.to_string());
            self.http.insert(url.to_string(), reply);
            self
        }

        pub fn at(mut self, time: DateTime<FixedOffset>) -> Self {
            self.time = time;
            self
        }

        /// Every command the tools asked to run, in order.
        pub fn ran(&self) -> Vec<Ran> {
            self.ran
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner())
                .clone()
        }

        fn record(&self, program: &str, args: &[&str]) {
            self.ran
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner())
                .push(Ran {
                    program: program.to_string(),
                    args: args.iter().map(|arg| arg.to_string()).collect(),
                });
        }

        fn not_found(&self, program: &str) -> MachineError {
            MachineError::NotFound(program.to_string())
        }
    }

    impl Machine for FakeMachine {
        fn run(&self, program: &str, args: &[&str]) -> Result<Output, MachineError> {
            self.record(program, args);
            if self.missing.contains(program) {
                return Err(self.not_found(program));
            }
            match self.commands.get(&key(program, args)) {
                Some(output) => Ok(output.clone()),
                None => Err(self.not_found(program)),
            }
        }

        fn stream(&self, program: &str, args: &[&str]) -> Result<Stream, MachineError> {
            self.record(program, args);
            if self.missing.contains(program) {
                return Err(self.not_found(program));
            }
            let Some(stream) = self.streams.get(&key(program, args)) else {
                return Err(self.not_found(program));
            };
            if stream.until_killed {
                let killed = Arc::new((Mutex::new(false), Condvar::new()));
                let process = KillProcess {
                    killed: killed.clone(),
                    code: stream.code,
                };
                let waiter = KillProcess {
                    killed,
                    code: stream.code,
                };
                let lines = stream
                    .lines
                    .clone()
                    .into_iter()
                    .chain(std::iter::from_fn(move || {
                        waiter.block_until_killed();
                        None
                    }));
                return Ok(Stream {
                    lines: Box::new(lines),
                    process: Arc::new(process),
                });
            }
            Ok(Stream {
                lines: Box::new(stream.lines.clone().into_iter()),
                process: Arc::new(DoneProcess { code: stream.code }),
            })
        }

        fn read_file(&self, path: &str) -> io::Result<String> {
            match self.files.get(path) {
                Some(text) => Ok(text.clone()),
                None => Err(io::Error::new(
                    io::ErrorKind::NotFound,
                    format!("{path} is not in the fake"),
                )),
            }
        }

        fn read_dir(&self, path: &str) -> io::Result<Vec<String>> {
            match self.dirs.get(path) {
                Some(names) => Ok(names.clone()),
                None => Err(io::Error::new(
                    io::ErrorKind::NotFound,
                    format!("{path} is not in the fake"),
                )),
            }
        }

        fn http_get(&self, url: &str) -> Result<String, MachineError> {
            match self.http.get(url) {
                Some(Ok(body)) => Ok(body.clone()),
                Some(Err(message)) => Err(MachineError::Http(message.clone())),
                None => Err(MachineError::Http(format!("{url} is not in the fake"))),
            }
        }

        fn now(&self) -> DateTime<FixedOffset> {
            self.time
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn host_refuses_privilege_programs() {
        let host = Host;
        for program in ["sudo", "pkexec", "su", "doas", "run0"] {
            match host.run(program, &["true"]) {
                Err(MachineError::Refused(name)) => assert_eq!(name, program),
                other => panic!("{program} was not refused: {other:?}"),
            }
        }
    }

    #[test]
    fn host_stream_includes_stderr() {
        let stream = Host
            .stream("ls", &["/knipmes-no-such-path"])
            .expect("ls starts");
        let lines: Vec<String> = stream.lines.collect();
        assert!(
            lines
                .iter()
                .any(|line| line.contains("No such file or directory")),
            "no stderr line in {lines:?}"
        );
    }
}
