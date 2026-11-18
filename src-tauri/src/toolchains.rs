//! Installed and latest versions of Node, Rust, Python and Go.
//!
//! It reaches the system only through the machine module, so a test can feed
//! it fixed login-shell output, endoflife.date replies and a clock.

use serde::{Deserialize, Serialize};

use chrono::NaiveDate;

use crate::machine::Machine;

/// endoflife.date's API root.
const API: &str = "https://endoflife.date/api";

/// The version a language reports, or nothing when it is not installed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "state")]
pub enum Installed {
    Version { version: String },
    NotInstalled,
}

/// One language as the page lists it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Toolchain {
    pub name: String,
    pub installed: Installed,
    /// The newest stable release, or `None` when it could not be checked.
    pub latest: Option<String>,
    /// True when the installed version is lower than the latest.
    pub warn: bool,
}

/// One row of the fixed order the page shows.
struct Language {
    name: &'static str,
    /// The command its `--version` output comes from.
    command: &'static str,
    /// Its product name on endoflife.date.
    product: &'static str,
    /// True when latest is the newest cycle whose LTS date has passed.
    newest_lts: bool,
}

/// The fixed order the page shows.
const LANGUAGES: [Language; 4] = [
    Language {
        name: "Node",
        command: "node --version",
        product: "nodejs",
        newest_lts: true,
    },
    Language {
        name: "Rust",
        command: "rustc --version",
        product: "rust",
        newest_lts: false,
    },
    Language {
        name: "Python",
        command: "python3 --version",
        product: "python",
        newest_lts: false,
    },
    Language {
        name: "Go",
        command: "go version",
        product: "go",
        newest_lts: false,
    },
];

/// An LTS field, which is a release date for an LTS cycle and `false` for one
/// that is not.
#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
enum Lts {
    Date(String),
    /// `false` in the API's JSON, where the value carries nothing.
    NotLts(#[allow(dead_code)] bool),
}

/// One cycle as endoflife.date reports it.
#[derive(Debug, Deserialize)]
struct Cycle {
    #[serde(default)]
    lts: Option<Lts>,
    latest: String,
}

/// Every language in the fixed order.
///
/// Each one is read on its own thread, so one slow login shell does not hold
/// up the others.
pub fn list(machine: &impl Machine, shell: &str) -> Vec<Toolchain> {
    std::thread::scope(|scope| {
        let handles: Vec<_> = LANGUAGES
            .iter()
            .map(|language| scope.spawn(move || read(machine, shell, language)))
            .collect();
        handles
            .into_iter()
            .map(|handle| handle.join().expect("a language read panicked"))
            .collect()
    })
}

/// One language's installed version and its latest.
///
/// A latest that could not be read leaves the version showing without a
/// warning.
fn read(machine: &impl Machine, shell: &str, language: &Language) -> Toolchain {
    let installed = installed(machine, shell, language.command);
    let latest = latest(machine, language);
    let warn = match (&installed, &latest) {
        (Installed::Version { version }, Some(latest)) => lower(version, latest),
        _ => false,
    };
    Toolchain {
        name: language.name.to_string(),
        installed,
        latest,
        warn,
    }
}

/// The version the login shell prints for this command.
///
/// A command the shell cannot run, exit 127, or output with no version in it
/// all mean the language is not installed.
fn installed(machine: &impl Machine, shell: &str, command: &str) -> Installed {
    let Ok(output) = machine.run(shell, &["-lic", command]) else {
        return Installed::NotInstalled;
    };
    if output.code == 127 {
        return Installed::NotInstalled;
    }
    match first_version(&output.stdout) {
        Some(version) => Installed::Version { version },
        None => Installed::NotInstalled,
    }
}

/// The first `\d+.\d+(.\d+)?` in the text, without the leading `v`.
fn first_version(text: &str) -> Option<String> {
    let bytes = text.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        if !bytes[index].is_ascii_digit() {
            index += 1;
            continue;
        }
        let start = index;
        let mut end = digits_end(bytes, index);
        if end < bytes.len() && bytes[end] == b'.' {
            let minor_end = digits_end(bytes, end + 1);
            if minor_end > end + 1 {
                let mut end = minor_end;
                if end < bytes.len() && bytes[end] == b'.' {
                    let patch_end = digits_end(bytes, end + 1);
                    if patch_end > end + 1 {
                        end = patch_end;
                    }
                }
                return Some(text[start..end].to_string());
            }
        }
        index += 1;
    }
    None
}

/// Where the run of digits at `start` ends.
fn digits_end(bytes: &[u8], start: usize) -> usize {
    let mut end = start;
    while end < bytes.len() && bytes[end].is_ascii_digit() {
        end += 1;
    }
    end
}

/// True when the installed version is lower than the latest, part by part.
///
/// A missing part counts as 0, and a newer version is never lower.
fn lower(installed: &str, latest: &str) -> bool {
    let installed = parts(installed);
    let latest = parts(latest);
    for index in 0..installed.len().max(latest.len()) {
        let left = installed.get(index).copied().unwrap_or(0);
        let right = latest.get(index).copied().unwrap_or(0);
        if left != right {
            return left < right;
        }
    }
    false
}

/// The version's parts as numbers.
fn parts(version: &str) -> Vec<u64> {
    version
        .split('.')
        .map(|part| part.parse().unwrap_or(0))
        .collect()
}

/// The latest stable release of this language.
fn latest(machine: &impl Machine, language: &Language) -> Option<String> {
    let body = machine
        .http_get(&format!("{API}/{}.json", language.product))
        .ok()?;
    let cycles: Vec<Cycle> = serde_json::from_str(&body).ok()?;
    if language.newest_lts {
        let today = machine.now().date_naive();
        return cycles
            .into_iter()
            .find(|cycle| match &cycle.lts {
                Some(Lts::Date(date)) => date
                    .parse::<NaiveDate>()
                    .is_ok_and(|date| date <= today),
                _ => false,
            })
            .map(|cycle| cycle.latest);
    }
    cycles.into_iter().next().map(|cycle| cycle.latest)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::machine::Output;
    use crate::machine::fake::FakeMachine;
    use chrono::DateTime;

    fn ok(stdout: &str) -> Output {
        Output {
            code: 0,
            stdout: stdout.to_string(),
            stderr: String::new(),
        }
    }

    fn at() -> DateTime<chrono::FixedOffset> {
        DateTime::parse_from_rfc3339("2026-11-18T12:00:00+02:00").expect("the fixed date is valid")
    }

    fn row_named(machine: &FakeMachine, name: &str) -> Toolchain {
        list(machine, "/bin/bash")
            .into_iter()
            .find(|row| row.name == name)
            .unwrap_or_else(|| panic!("{name} is listed"))
    }

    #[test]
    fn installed_and_latest_with_warnings() {
        let machine = FakeMachine::new()
            .at(at())
            .command("/bin/bash", &["-lic", "node --version"], ok("v24.11.1\n"))
            .command(
                "/bin/bash",
                &["-lic", "rustc --version"],
                ok("rustc 1.99.1 (a1b2c3d4e 2026-10-15)\n"),
            )
            .command("/bin/bash", &["-lic", "python3 --version"], ok("Python 3.14.10\n"))
            .command(
                "/bin/bash",
                &["-lic", "go version"],
                ok("go version go1.27.4 linux/amd64\n"),
            )
            .http(
                "https://endoflife.date/api/nodejs.json",
                Ok("[{\"cycle\":\"26\",\"lts\":\"2026-10-28\",\"latest\":\"26.13.1\"}]"),
            )
            .http(
                "https://endoflife.date/api/rust.json",
                Ok("[{\"cycle\":\"1.100\",\"latest\":\"1.100.0\"}]"),
            )
            .http(
                "https://endoflife.date/api/python.json",
                Ok("[{\"cycle\":\"3.15\",\"latest\":\"3.15.2\"}]"),
            )
            .http(
                "https://endoflife.date/api/go.json",
                Ok("[{\"cycle\":\"1.27\",\"latest\":\"1.27.4\"}]"),
            );

        assert_eq!(
            list(&machine, "/bin/bash"),
            vec![
                Toolchain {
                    name: "Node".to_string(),
                    installed: Installed::Version {
                        version: "24.11.1".to_string(),
                    },
                    latest: Some("26.13.1".to_string()),
                    warn: true,
                },
                Toolchain {
                    name: "Rust".to_string(),
                    installed: Installed::Version {
                        version: "1.99.1".to_string(),
                    },
                    latest: Some("1.100.0".to_string()),
                    warn: true,
                },
                Toolchain {
                    name: "Python".to_string(),
                    installed: Installed::Version {
                        version: "3.14.10".to_string(),
                    },
                    latest: Some("3.15.2".to_string()),
                    warn: true,
                },
                Toolchain {
                    name: "Go".to_string(),
                    installed: Installed::Version {
                        version: "1.27.4".to_string(),
                    },
                    latest: Some("1.27.4".to_string()),
                    warn: false,
                },
            ]
        );
    }

    #[test]
    fn node_latest_is_the_newest_lts() {
        let machine = FakeMachine::new().at(at()).http(
            "https://endoflife.date/api/nodejs.json",
            Ok("[{\"cycle\":\"27\",\"lts\":false,\"latest\":\"27.2.0\"},\
                {\"cycle\":\"26\",\"lts\":\"2026-12-01\",\"latest\":\"26.13.1\"},\
                {\"cycle\":\"24\",\"lts\":\"2025-10-28\",\"latest\":\"24.12.0\"}]"),
        );

        let node = list(&machine, "/bin/bash")
            .into_iter()
            .find(|row| row.name == "Node")
            .expect("Node is listed");

        assert_eq!(node.latest, Some("24.12.0".to_string()));
    }

    #[test]
    fn newer_than_latest_does_not_warn() {
        let node = FakeMachine::new()
            .at(at())
            .command("/bin/bash", &["-lic", "node --version"], ok("v27.0.0\n"))
            .http(
                "https://endoflife.date/api/nodejs.json",
                Ok("[{\"cycle\":\"26\",\"lts\":\"2025-10-28\",\"latest\":\"26.13.1\"}]"),
            );
        assert!(!row_named(&node, "Node").warn);

        let python = FakeMachine::new()
            .at(at())
            .command(
                "/bin/bash",
                &["-lic", "python3 --version"],
                ok("Python 3.14.10\n"),
            )
            .http(
                "https://endoflife.date/api/python.json",
                Ok("[{\"cycle\":\"3.14\",\"latest\":\"3.14.9\"}]"),
            );
        assert!(!row_named(&python, "Python").warn);

        let rust = FakeMachine::new()
            .at(at())
            .command(
                "/bin/bash",
                &["-lic", "rustc --version"],
                ok("rustc 1.99.1 (a1b2c3d4e 2026-10-15)\n"),
            )
            .http(
                "https://endoflife.date/api/rust.json",
                Ok("[{\"cycle\":\"1.99\",\"latest\":\"1.99.2\"}]"),
            );
        assert!(row_named(&rust, "Rust").warn);
    }

    #[test]
    fn missing_language_is_not_installed() {
        let machine = FakeMachine::new()
            .at(at())
            .command(
                "/bin/bash",
                &["-lic", "go version"],
                Output {
                    code: 127,
                    stdout: String::new(),
                    stderr: "bash: line 1: go: command not found\n".to_string(),
                },
            )
            .http(
                "https://endoflife.date/api/go.json",
                Ok("[{\"cycle\":\"1.27\",\"latest\":\"1.27.4\"}]"),
            );

        let go = row_named(&machine, "Go");

        assert_eq!(go.installed, Installed::NotInstalled);
        assert_eq!(go.latest, Some("1.27.4".to_string()));
        assert!(!go.warn);
    }

    #[test]
    fn offline_keeps_installed_versions() {
        let machine = FakeMachine::new()
            .at(at())
            .command("/bin/bash", &["-lic", "node --version"], ok("v24.11.1\n"))
            .command(
                "/bin/bash",
                &["-lic", "rustc --version"],
                ok("rustc 1.99.1 (a1b2c3d4e 2026-10-15)\n"),
            )
            .command(
                "/bin/bash",
                &["-lic", "python3 --version"],
                ok("Python 3.14.10\n"),
            )
            .command(
                "/bin/bash",
                &["-lic", "go version"],
                ok("go version go1.27.4 linux/amd64\n"),
            )
            .http(
                "https://endoflife.date/api/nodejs.json",
                Err("dns error: no such host"),
            )
            .http(
                "https://endoflife.date/api/rust.json",
                Err("dns error: no such host"),
            )
            .http(
                "https://endoflife.date/api/python.json",
                Err("dns error: no such host"),
            )
            .http(
                "https://endoflife.date/api/go.json",
                Err("dns error: no such host"),
            );

        let rows = list(&machine, "/bin/bash");

        let shown: Vec<(String, Installed, bool)> = rows
            .into_iter()
            .map(|row| (row.name, row.installed, row.warn))
            .collect();
        assert_eq!(
            shown,
            vec![
                (
                    "Node".to_string(),
                    Installed::Version {
                        version: "24.11.1".to_string(),
                    },
                    false,
                ),
                (
                    "Rust".to_string(),
                    Installed::Version {
                        version: "1.99.1".to_string(),
                    },
                    false,
                ),
                (
                    "Python".to_string(),
                    Installed::Version {
                        version: "3.14.10".to_string(),
                    },
                    false,
                ),
                (
                    "Go".to_string(),
                    Installed::Version {
                        version: "1.27.4".to_string(),
                    },
                    false,
                ),
            ]
        );
    }
}
