//! What the services and timers modules share about `systemctl`: the scope,
//! the `--user` argument, one way to run a command and one error text for a
//! failure.

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::machine::{Machine, Output};

/// Which manager a unit belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Scope {
    System,
    User,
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
pub fn failure(program: &str, output: &Output) -> String {
    let text = output.stderr.trim();
    if text.is_empty() {
        format!("{program} exited with code {}", output.code)
    } else {
        text.to_string()
    }
}

/// Run one `systemctl` command for a scope.
pub fn run(machine: &impl Machine, scope: Scope, words: &[&str]) -> Result<Output, String> {
    let mut args = scope_args(scope);
    args.extend_from_slice(words);
    let output = machine
        .run("systemctl", &args)
        .map_err(|error| error.to_string())?;
    if output.code == 0 {
        Ok(output)
    } else {
        Err(failure("systemctl", &output))
    }
}

/// Run a `systemctl ... --output=json` command and read its list. Output that
/// is not valid JSON is an error, not an empty list.
pub fn run_json<T: DeserializeOwned>(
    machine: &impl Machine,
    scope: Scope,
    words: &[&str],
) -> Result<Vec<T>, String> {
    let output = run(machine, scope, words)?;
    serde_json::from_str(&output.stdout)
        .map_err(|error| format!("systemctl printed output that is not valid JSON: {error}"))
}

/// Add an error unless the same one is already there.
pub fn note(errors: &mut Vec<String>, error: String) {
    if !errors.contains(&error) {
        errors.push(error);
    }
}
