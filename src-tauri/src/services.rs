//! System and user `.service` units, and starting, stopping, enabling and
//! disabling them.
//!
//! It reaches the system only through the machine module, so a test can feed
//! it fixed `systemctl` output and watch the commands it asks for.

use serde::{Deserialize, Serialize};

use crate::machine::{Machine, Output};

/// Which manager a unit belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Scope {
    System,
    User,
}

/// What to do to a unit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Action {
    Start,
    Stop,
    Enable,
    Disable,
}

/// One `.service` unit as the page lists it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Unit {
    pub name: String,
    pub scope: Scope,
    pub active: String,
    pub enabled: String,
}

/// Every unit the manager would list, and what could not be read.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ServiceList {
    pub units: Vec<Unit>,
    pub errors: Vec<String>,
}

/// A unit's state after an action.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct UnitState {
    pub active: String,
    pub enabled: String,
}

/// One entry of `systemctl list-units --output=json`.
#[derive(Debug, Deserialize)]
struct LoadedUnit {
    unit: String,
    #[serde(default)]
    active: String,
}

/// One entry of `systemctl list-unit-files --output=json`.
#[derive(Debug, Deserialize)]
struct UnitFile {
    unit_file: String,
    #[serde(default)]
    state: String,
}

/// A template file such as `getty@.service` names no unit on its own.
fn is_template(name: &str) -> bool {
    name.ends_with("@.service")
}

/// The `systemctl` words that pick a scope, with `--user` first for the user
/// manager.
fn scope_args(scope: Scope) -> Vec<&'static str> {
    match scope {
        Scope::System => Vec::new(),
        Scope::User => vec!["--user"],
    }
}

/// What to show when a command fails: its stderr, or the code if it said
/// nothing.
fn refusal(output: &Output) -> String {
    let text = output.stderr.trim();
    if text.is_empty() {
        format!("systemctl exited with code {}", output.code)
    } else {
        text.to_string()
    }
}

/// Run one `systemctl` command for a scope.
fn run(machine: &impl Machine, scope: Scope, words: &[&str]) -> Result<Output, String> {
    let mut args = scope_args(scope);
    args.extend_from_slice(words);
    let output = machine.run("systemctl", &args).map_err(|error| error.to_string())?;
    if output.code == 0 {
        Ok(output)
    } else {
        Err(refusal(&output))
    }
}

/// A unit name the page may act on: a `.service` name, no leading dash, and
/// only the characters systemd uses, so it can never read as an option.
fn valid_name(name: &str) -> bool {
    let Some(stem) = name.strip_suffix(".service") else {
        return false;
    };
    if stem.is_empty() || name.starts_with('-') {
        return false;
    }
    let allowed = name.chars().all(|letter| {
        letter.is_ascii_alphanumeric() || matches!(letter, ':' | '_' | '.' | '@' | '-' | '\\')
    });
    if !allowed {
        return false;
    }
    match stem.split_once('@') {
        Some((prefix, instance)) => !prefix.is_empty() && !instance.is_empty(),
        None => true,
    }
}

/// Do one action to a unit, then read its new state.
pub fn act(
    machine: &impl Machine,
    scope: Scope,
    name: &str,
    action: Action,
) -> Result<UnitState, String> {
    if !valid_name(name) {
        return Err(format!("\"{name}\" is not a valid unit name"));
    }

    let verb = match action {
        Action::Start => "start",
        Action::Stop => "stop",
        Action::Enable => "enable",
        Action::Disable => "disable",
    };

    let mut args = scope_args(scope);
    args.push(verb);
    args.push(name);
    let output = machine
        .run("systemctl", &args)
        .map_err(|error| error.to_string())?;
    if output.code != 0 {
        return Err(refusal(&output));
    }

    let mut show_args = scope_args(scope);
    show_args.extend_from_slice(&["show", name, "-p", "ActiveState", "-p", "UnitFileState"]);
    let show = machine
        .run("systemctl", &show_args)
        .map_err(|error| error.to_string())?;
    if show.code != 0 {
        return Err(refusal(&show));
    }
    Ok(state_from(&show.stdout))
}

/// Read `ActiveState` and `UnitFileState` from `systemctl show` output.
fn state_from(stdout: &str) -> UnitState {
    let mut state = UnitState {
        active: String::new(),
        enabled: String::new(),
    };
    for line in stdout.lines() {
        if let Some(active) = line.strip_prefix("ActiveState=") {
            state.active = active.to_string();
        }
        if let Some(enabled) = line.strip_prefix("UnitFileState=") {
            state.enabled = enabled.to_string();
        }
    }
    state
}

/// The system and user `.service` units.
///
/// A scope that fails does not hide the other one; its error goes into
/// `errors` instead.
pub fn list(machine: &impl Machine) -> ServiceList {
    let mut units: Vec<Unit> = Vec::new();
    let mut errors: Vec<String> = Vec::new();

    for scope in [Scope::System, Scope::User] {
        let loaded: Vec<LoadedUnit> = match run(
            machine,
            scope,
            &["list-units", "--type=service", "--all", "--output=json"],
        ) {
            Ok(output) => serde_json::from_str(&output.stdout).unwrap_or_default(),
            Err(error) => {
                if !errors.contains(&error) {
                    errors.push(error);
                }
                Vec::new()
            }
        };
        let files: Vec<UnitFile> = match run(
            machine,
            scope,
            &["list-unit-files", "--type=service", "--output=json"],
        ) {
            Ok(output) => serde_json::from_str(&output.stdout).unwrap_or_default(),
            Err(error) => {
                if !errors.contains(&error) {
                    errors.push(error);
                }
                Vec::new()
            }
        };

        let mut rows: Vec<Unit> = Vec::new();
        for file in &files {
            if is_template(&file.unit_file) {
                continue;
            }
            let active = loaded
                .iter()
                .find(|unit| unit.unit == file.unit_file)
                .map(|unit| unit.active.clone())
                .unwrap_or_else(|| "inactive".to_string());
            rows.push(Unit {
                name: file.unit_file.clone(),
                scope,
                active,
                enabled: file.state.clone(),
            });
        }
        for unit in &loaded {
            if is_template(&unit.unit) || rows.iter().any(|row| row.name == unit.unit) {
                continue;
            }
            rows.push(Unit {
                name: unit.unit.clone(),
                scope,
                active: unit.active.clone(),
                enabled: "-".to_string(),
            });
        }
        units.extend(rows);
    }

    units.sort_by(|left, right| {
        left.name
            .cmp(&right.name)
            .then_with(|| (left.scope as u8).cmp(&(right.scope as u8)))
    });

    ServiceList { units, errors }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::machine::Output;
    use crate::machine::fake::FakeMachine;

    fn ok(stdout: &str) -> Output {
        Output {
            code: 0,
            stdout: stdout.to_string(),
            stderr: String::new(),
        }
    }

    fn failed(stderr: &str) -> Output {
        Output {
            code: 1,
            stdout: String::new(),
            stderr: stderr.to_string(),
        }
    }

    #[test]
    fn lists_system_and_user_service_units() {
        let machine = FakeMachine::new()
            .command(
                "systemctl",
                &["list-units", "--type=service", "--all", "--output=json"],
                ok(
                    "[{\"unit\":\"ssh.service\",\"load\":\"loaded\",\"active\":\"active\",\
                     \"sub\":\"running\",\"description\":\"OpenBSD Secure Shell server\"},\
                     {\"unit\":\"getty@tty1.service\",\"load\":\"loaded\",\"active\":\"active\",\
                     \"sub\":\"running\",\"description\":\"Getty on tty1\"}]",
                ),
            )
            .command(
                "systemctl",
                &["list-unit-files", "--type=service", "--output=json"],
                ok(
                    "[{\"unit_file\":\"ssh.service\",\"state\":\"enabled\",\"preset\":\"enabled\"},\
                     {\"unit_file\":\"getty@.service\",\"state\":\"enabled\",\"preset\":\"enabled\"},\
                     {\"unit_file\":\"rsync.service\",\"state\":\"disabled\",\"preset\":\"enabled\"}]",
                ),
            )
            .command(
                "systemctl",
                &[
                    "--user",
                    "list-units",
                    "--type=service",
                    "--all",
                    "--output=json",
                ],
                ok(
                    "[{\"unit\":\"syncthing.service\",\"load\":\"loaded\",\
                     \"active\":\"inactive\",\"sub\":\"dead\",\"description\":\"Syncthing\"}]",
                ),
            )
            .command(
                "systemctl",
                &["--user", "list-unit-files", "--type=service", "--output=json"],
                ok(
                    "[{\"unit_file\":\"syncthing.service\",\"state\":\"disabled\",\
                     \"preset\":\"disabled\"}]",
                ),
            );

        let read = list(&machine);

        assert_eq!(read.errors, Vec::<String>::new());
        assert_eq!(
            read.units,
            vec![
                Unit {
                    name: "getty@tty1.service".to_string(),
                    scope: Scope::System,
                    active: "active".to_string(),
                    enabled: "-".to_string(),
                },
                Unit {
                    name: "rsync.service".to_string(),
                    scope: Scope::System,
                    active: "inactive".to_string(),
                    enabled: "disabled".to_string(),
                },
                Unit {
                    name: "ssh.service".to_string(),
                    scope: Scope::System,
                    active: "active".to_string(),
                    enabled: "enabled".to_string(),
                },
                Unit {
                    name: "syncthing.service".to_string(),
                    scope: Scope::User,
                    active: "inactive".to_string(),
                    enabled: "disabled".to_string(),
                },
            ]
        );
    }

    #[test]
    fn start_runs_systemctl_and_returns_the_new_state() {
        let machine = FakeMachine::new()
            .command("systemctl", &["--user", "start", "syncthing.service"], ok(""))
            .command(
                "systemctl",
                &[
                    "--user",
                    "show",
                    "syncthing.service",
                    "-p",
                    "ActiveState",
                    "-p",
                    "UnitFileState",
                ],
                ok("ActiveState=active\nUnitFileState=disabled\n"),
            );

        let state = act(&machine, Scope::User, "syncthing.service", Action::Start)
            .expect("the action should succeed");

        assert_eq!(
            state,
            UnitState {
                active: "active".to_string(),
                enabled: "disabled".to_string(),
            }
        );
        let ran: Vec<Vec<String>> = machine
            .ran()
            .into_iter()
            .map(|ran| {
                let mut words = vec![ran.program];
                words.extend(ran.args);
                words
            })
            .collect();
        assert_eq!(
            ran,
            vec![
                vec!["systemctl", "--user", "start", "syncthing.service"],
                vec![
                    "systemctl",
                    "--user",
                    "show",
                    "syncthing.service",
                    "-p",
                    "ActiveState",
                    "-p",
                    "UnitFileState",
                ],
            ]
        );
    }

    #[test]
    fn enable_and_disable_return_the_enabled_state() {
        let enabling = FakeMachine::new()
            .command("systemctl", &["enable", "rsync.service"], ok(""))
            .command(
                "systemctl",
                &[
                    "show",
                    "rsync.service",
                    "-p",
                    "ActiveState",
                    "-p",
                    "UnitFileState",
                ],
                ok("ActiveState=inactive\nUnitFileState=enabled\n"),
            );

        let state = act(&enabling, Scope::System, "rsync.service", Action::Enable)
            .expect("enable should succeed");
        assert_eq!(state.enabled, "enabled");

        let disabling = FakeMachine::new()
            .command("systemctl", &["disable", "rsync.service"], ok(""))
            .command(
                "systemctl",
                &[
                    "show",
                    "rsync.service",
                    "-p",
                    "ActiveState",
                    "-p",
                    "UnitFileState",
                ],
                ok("ActiveState=inactive\nUnitFileState=disabled\n"),
            );

        let state = act(&disabling, Scope::System, "rsync.service", Action::Disable)
            .expect("disable should succeed");
        assert_eq!(state.enabled, "disabled");
    }

    #[test]
    fn refusal_returns_the_system_error() {
        let machine = FakeMachine::new().command(
            "systemctl",
            &["start", "ssh.service"],
            failed("Failed to start ssh.service: Access denied\n"),
        );

        let result = act(&machine, Scope::System, "ssh.service", Action::Start);

        assert_eq!(
            result,
            Err("Failed to start ssh.service: Access denied".to_string())
        );
        let ran: Vec<Vec<String>> = machine
            .ran()
            .into_iter()
            .map(|ran| {
                let mut words = vec![ran.program];
                words.extend(ran.args);
                words
            })
            .collect();
        assert_eq!(ran, vec![vec!["systemctl", "start", "ssh.service"]]);
    }

    #[test]
    fn bad_unit_names_run_nothing() {
        let machine = FakeMachine::new();

        for name in ["-H host", "--now", "foo.timer", "getty@.service", ""] {
            assert!(
                act(&machine, Scope::System, name, Action::Start).is_err(),
                "{name:?} was accepted"
            );
        }

        assert!(
            machine.ran().is_empty(),
            "a command ran: {:?}",
            machine.ran()
        );
    }
}
