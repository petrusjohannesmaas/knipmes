//! The machine this window runs on and the user signed in to it.
//!
//! The sidebar shows both, so the window says which machine its tools act on.

use serde::Serialize;

use crate::machine::Machine;

/// The live hostname. `hostnamectl` writes this file too, so it is the one the
/// machine answers to, not only the name it booted with.
pub const HOSTNAME_FILE: &str = "/proc/sys/kernel/hostname";

/// Who the window belongs to: the machine's hostname and the login name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Identity {
    pub hostname: String,
    pub user: String,
}

/// Read the hostname and the login name. A value the machine cannot provide
/// comes back empty, so the box still renders.
pub fn read(machine: &impl Machine) -> Identity {
    Identity {
        hostname: machine
            .read_file(HOSTNAME_FILE)
            .map(|text| text.trim().to_string())
            .unwrap_or_default(),
        user: machine
            .run("id", &["-un"])
            .map(|output| output.stdout.trim().to_string())
            .unwrap_or_default(),
    }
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

    #[test]
    fn reads_the_live_hostname_and_the_login_name() {
        let machine = FakeMachine::new()
            .file(HOSTNAME_FILE, "workstation\n")
            .command("id", &["-un"], ok("alice\n"));

        assert_eq!(
            read(&machine),
            Identity {
                hostname: "workstation".to_string(),
                user: "alice".to_string(),
            }
        );
    }

    #[test]
    fn an_unreadable_value_comes_back_empty() {
        let machine = FakeMachine::new();

        assert_eq!(
            read(&machine),
            Identity {
                hostname: String::new(),
                user: String::new(),
            }
        );
    }
}
