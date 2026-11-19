//! System and user systemd timers, and crontab entries with their next run.
//!
//! It reaches the system only through the machine module, so a test can feed
//! it fixed `systemctl` output, file contents and a clock.

use std::collections::HashMap;
use std::str::FromStr;

use chrono::{DateTime, FixedOffset};
use croner::Cron;
use serde::{Deserialize, Serialize};

use crate::machine::{Machine, Output};
use crate::systemctl::{Scope, failure, note, run, run_json};

/// One timer as the page lists it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Timer {
    pub name: String,
    pub scope: Scope,
    pub schedule: String,
    pub activates: String,
    /// The last run in Unix seconds, or `None` when it never ran.
    pub last_run: Option<i64>,
    /// The next run in Unix seconds, or `None` when it will not run again.
    pub next_run: Option<i64>,
}

/// Every timer the managers would list, and what could not be read.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TimerList {
    pub timers: Vec<Timer>,
    pub errors: Vec<String>,
}

/// When a cron entry runs next.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "state")]
pub enum NextRun {
    At { at: DateTime<FixedOffset> },
    AtBoot,
    Unknown,
}

/// One crontab entry as the page lists it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CronEntry {
    pub source: String,
    pub user: String,
    pub schedule: String,
    pub command: String,
    pub next_run: NextRun,
}

/// Every cron entry the sources hold, and what could not be read.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CronList {
    pub entries: Vec<CronEntry>,
    pub errors: Vec<String>,
}

/// One entry of `systemctl list-timers --output=json`.
#[derive(Debug, Deserialize)]
struct ListedTimer {
    unit: String,
    #[serde(default)]
    activates: String,
    #[serde(default)]
    last: Option<i64>,
    #[serde(default)]
    next: Option<i64>,
}

/// The system and user systemd timers.
///
/// A scope that fails does not hide the other one; its error goes into
/// `errors` instead.
pub fn timers(machine: &impl Machine) -> TimerList {
    let mut timers: Vec<Timer> = Vec::new();
    let mut errors: Vec<String> = Vec::new();

    for scope in [Scope::System, Scope::User] {
        let listed: Vec<ListedTimer> =
            match run_json(machine, scope, &["list-timers", "--all", "--output=json"]) {
                Ok(listed) => listed,
                Err(error) => {
                    note(&mut errors, error);
                    continue;
                }
            };
        if listed.is_empty() {
            continue;
        }

        let mut show: Vec<String> = vec!["show".to_string()];
        show.extend(listed.iter().map(|timer| timer.unit.clone()));
        show.extend(
            ["-p", "Id", "-p", "TimersCalendar", "-p", "TimersMonotonic"].map(String::from),
        );
        let words: Vec<&str> = show.iter().map(String::as_str).collect();
        let schedules = match run(machine, scope, &words) {
            Ok(output) => schedules_from(&output.stdout),
            Err(error) => {
                note(&mut errors, error);
                HashMap::new()
            }
        };

        for listed in listed {
            timers.push(Timer {
                schedule: schedules.get(&listed.unit).cloned().unwrap_or_default(),
                name: listed.unit,
                scope,
                activates: listed.activates,
                last_run: seconds(listed.last),
                next_run: seconds(listed.next),
            });
        }
    }

    timers.sort_by(|left, right| {
        left.scope
            .cmp(&right.scope)
            .then_with(|| left.name.cmp(&right.name))
    });

    TimerList { timers, errors }
}

/// The part of `{ OnCalendar=… ; next_elapse=… }` before the semicolon.
fn schedule_part(value: &str) -> Option<String> {
    let start = value.find('{')? + 1;
    let end = value[start..].find('}')? + start;
    let part = value[start..end].split(';').next()?.trim();
    if part.is_empty() {
        None
    } else {
        Some(part.to_string())
    }
}

/// The schedules by unit from `systemctl show`, whose blocks are split by
/// blank lines and may hold its properties in any order.
fn schedules_from(stdout: &str) -> HashMap<String, String> {
    let mut schedules = HashMap::new();
    for block in stdout.split("\n\n") {
        let mut id: Option<String> = None;
        let mut parts: Vec<String> = Vec::new();
        for line in block.lines() {
            if let Some(value) = line.strip_prefix("Id=") {
                id = Some(value.trim().to_string());
            }
            let property = line
                .strip_prefix("TimersCalendar=")
                .or_else(|| line.strip_prefix("TimersMonotonic="));
            if let Some(part) = property.and_then(schedule_part) {
                parts.push(part);
            }
        }
        if let Some(id) = id {
            schedules.insert(id, parts.join(", "));
        }
    }
    schedules
}

/// Microseconds to Unix seconds, with a missing or zero value read as never.
fn seconds(usecs: Option<i64>) -> Option<i64> {
    usecs
        .filter(|value| *value != 0)
        .map(|value| value / 1_000_000)
}

/// The label the page gives this user's own crontab.
const MY_CRON: &str = "crontab";

/// The system-wide crontab.
const SYSTEM_CRON: &str = "/etc/crontab";

/// The folder whose files hold more system entries.
const CRON_D: &str = "/etc/cron.d";

/// The crontab entries of this user and the system files.
pub fn cron(machine: &impl Machine) -> CronList {
    let mut entries: Vec<CronEntry> = Vec::new();
    let mut errors: Vec<String> = Vec::new();
    let now = machine.now();

    let user = match machine.run("id", &["-un"]) {
        Ok(output) if output.code == 0 => output.stdout.trim().to_string(),
        Ok(output) => {
            note(&mut errors, failure("id", &output));
            String::new()
        }
        Err(error) => {
            note(&mut errors, error.to_string());
            String::new()
        }
    };

    match machine.run("crontab", &["-l"]) {
        Ok(output) if output.code == 0 => {
            for line in output.stdout.lines() {
                if let Some((schedule, command)) = user_line(line) {
                    entries.push(entry(MY_CRON, &user, schedule, command, now));
                }
            }
        }
        Ok(output) => {
            if !no_crontab(&output) {
                note(&mut errors, failure("crontab", &output));
            }
        }
        Err(error) => note(&mut errors, error.to_string()),
    }

    read_system_cron(machine, SYSTEM_CRON, now, &mut entries, &mut errors);

    match machine.read_dir(CRON_D) {
        Ok(names) => {
            for name in names.iter().filter(|name| runs_from_cron_d(name)) {
                let path = format!("{CRON_D}/{name}");
                read_system_cron(machine, &path, now, &mut entries, &mut errors);
            }
        }
        Err(error) => note(&mut errors, format!("{CRON_D}: {error}")),
    }

    CronList { entries, errors }
}

/// Reads one system cron file, whose lines carry a user field, into
/// `entries`. A file that cannot be read goes into `errors`.
fn read_system_cron(
    machine: &impl Machine,
    path: &str,
    now: DateTime<FixedOffset>,
    entries: &mut Vec<CronEntry>,
    errors: &mut Vec<String>,
) {
    match machine.read_file(path) {
        Ok(text) => {
            for line in text.lines() {
                if let Some((schedule, user, command)) = system_line(line) {
                    entries.push(entry(path, &user, schedule, command, now));
                }
            }
        }
        Err(error) => note(errors, format!("{path}: {error}")),
    }
}

/// Cron runs only the `/etc/cron.d` files whose names are letters, digits,
/// `_` and `-`, so `.placeholder` and `e2scrub_all.dpkg-old` are skipped.
fn runs_from_cron_d(name: &str) -> bool {
    !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

/// True when `crontab -l` said this user has no crontab, which is not an
/// error.
fn no_crontab(output: &Output) -> bool {
    output.code == 1 && output.stderr.trim_start().starts_with("no crontab for")
}

/// One entry, with the next run its schedule gives from `now`.
fn entry(
    source: &str,
    user: &str,
    schedule: String,
    command: String,
    now: DateTime<FixedOffset>,
) -> CronEntry {
    CronEntry {
        source: source.to_string(),
        user: user.to_string(),
        next_run: next_run_of(&schedule, now),
        schedule,
        command,
    }
}

/// When this schedule runs next, with `@` aliases read as their five-field
/// expression and `@reboot` read as a boot-time run.
fn next_run_of(schedule: &str, now: DateTime<FixedOffset>) -> NextRun {
    if schedule == "@reboot" {
        return NextRun::AtBoot;
    }
    match Cron::from_str(alias(schedule)) {
        Ok(cron) => match cron.find_next_occurrence(&now, false) {
            Ok(at) => NextRun::At { at },
            Err(_) => NextRun::Unknown,
        },
        Err(_) => NextRun::Unknown,
    }
}

/// The five-field expression an `@` alias stands for.
fn alias(schedule: &str) -> &str {
    match schedule {
        "@yearly" => "0 0 1 1 *",
        "@monthly" => "0 0 1 * *",
        "@weekly" => "0 0 * * 0",
        "@daily" => "0 0 * * *",
        "@hourly" => "0 * * * *",
        other => other,
    }
}

/// A line that holds an entry: not blank, not a comment and not a variable.
fn entry_line(line: &str) -> Option<&str> {
    let text = line.trim();
    if text.is_empty() || text.starts_with('#') {
        return None;
    }
    let first = text.split_whitespace().next()?;
    if first.contains('=') {
        return None;
    }
    Some(text)
}

/// The first `count` whitespace-separated words of `text`, and what follows
/// them with its own spacing kept.
fn take_fields(text: &str, count: usize) -> Option<(Vec<&str>, &str)> {
    let mut fields = Vec::new();
    let mut rest = text;
    for _ in 0..count {
        rest = rest.trim_start();
        if rest.is_empty() {
            return None;
        }
        let end = rest.find(char::is_whitespace).unwrap_or(rest.len());
        fields.push(&rest[..end]);
        rest = &rest[end..];
    }
    let rest = rest.trim_start();
    if rest.is_empty() {
        return None;
    }
    Some((fields, rest))
}

/// The schedule and command of one of this user's crontab lines.
fn user_line(line: &str) -> Option<(String, String)> {
    let text = entry_line(line)?;
    let count = if text.starts_with('@') { 1 } else { 5 };
    let (fields, command) = take_fields(text, count)?;
    Some((fields.join(" "), command.to_string()))
}

/// The schedule, user and command of one system crontab line.
fn system_line(line: &str) -> Option<(String, String, String)> {
    let text = entry_line(line)?;
    let count = if text.starts_with('@') { 2 } else { 6 };
    let (fields, command) = take_fields(text, count)?;
    let user = fields.last()?.to_string();
    let schedule = fields[..fields.len() - 1].join(" ");
    Some((schedule, user, command.to_string()))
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

    fn at() -> DateTime<FixedOffset> {
        DateTime::parse_from_rfc3339("2026-11-18T10:07:00+02:00").expect("the fixed date is valid")
    }

    fn timer_named<'a>(read: &'a TimerList, name: &str) -> &'a Timer {
        read.timers
            .iter()
            .find(|timer| timer.name == name)
            .unwrap_or_else(|| panic!("{name} is listed"))
    }

    #[test]
    fn lists_system_and_user_timers() {
        let machine = FakeMachine::new()
            .command(
                "systemctl",
                &["list-timers", "--all", "--output=json"],
                ok(
                    "[{\"unit\":\"apt-daily.timer\",\"activates\":\"apt-daily.service\",\
                     \"last\":1795015848163224,\"next\":1795019586908721},\
                     {\"unit\":\"systemd-tmpfiles-clean.timer\",\
                     \"activates\":\"systemd-tmpfiles-clean.service\",\"last\":null,\"next\":null}]",
                ),
            )
            .command(
                "systemctl",
                &[
                    "show",
                    "apt-daily.timer",
                    "systemd-tmpfiles-clean.timer",
                    "-p",
                    "Id",
                    "-p",
                    "TimersCalendar",
                    "-p",
                    "TimersMonotonic",
                ],
                ok("TimersCalendar={ OnCalendar=*-*-* 06,18:00:00 ; next_elapse=Wed 2026-11-18 18:00:00 SAST }\n\
                    Id=apt-daily.timer\n\n\
                    TimersMonotonic={ OnUnitActiveUSec=1d ; next_elapse=Thu 2026-11-19 00:06:24 SAST }\n\
                    TimersMonotonic={ OnBootUSec=15min ; next_elapse=15min }\n\
                    Id=systemd-tmpfiles-clean.timer\n"),
            )
            .command(
                "systemctl",
                &["--user", "list-timers", "--all", "--output=json"],
                ok(
                    "[{\"unit\":\"backup.timer\",\"activates\":\"backup.service\",\
                     \"last\":1795000000000000,\"next\":1795020000000000}]",
                ),
            )
            .command(
                "systemctl",
                &[
                    "--user",
                    "show",
                    "backup.timer",
                    "-p",
                    "Id",
                    "-p",
                    "TimersCalendar",
                    "-p",
                    "TimersMonotonic",
                ],
                ok("TimersCalendar={ OnCalendar=*-*-* 03:00:00 ; next_elapse=Thu 2026-11-19 03:00:00 SAST }\n\
                    Id=backup.timer\n"),
            );

        let read = timers(&machine);

        assert_eq!(read.errors, Vec::<String>::new());

        let apt = timer_named(&read, "apt-daily.timer");
        assert_eq!(apt.scope, Scope::System);
        assert_eq!(apt.schedule, "OnCalendar=*-*-* 06,18:00:00");
        assert_eq!(apt.activates, "apt-daily.service");
        assert_eq!(apt.last_run, Some(1795015848));
        assert_eq!(apt.next_run, Some(1795019586));

        let tmpfiles = timer_named(&read, "systemd-tmpfiles-clean.timer");
        assert_eq!(tmpfiles.schedule, "OnUnitActiveUSec=1d, OnBootUSec=15min");
        assert_eq!(tmpfiles.last_run, None);

        let backup = timer_named(&read, "backup.timer");
        assert_eq!(backup.scope, Scope::User);
    }

    fn entry_at(schedule: &str, command: &str, user: &str, source: &str, rfc3339: &str) -> CronEntry {
        CronEntry {
            source: source.to_string(),
            user: user.to_string(),
            schedule: schedule.to_string(),
            command: command.to_string(),
            next_run: NextRun::At {
                at: DateTime::parse_from_rfc3339(rfc3339).expect("the expected time is valid"),
            },
        }
    }

    #[test]
    fn cron_entries_with_next_run_and_no_last_run() {
        let machine = FakeMachine::new()
            .at(at())
            .command("id", &["-un"], ok("alice\n"))
            .command(
                "crontab",
                &["-l"],
                ok("# m h dom mon dow command\nMAILTO=\"\"\n\
                    */15 * * * * /home/alice/bin/sync\n"),
            )
            .file(
                "/etc/crontab",
                "SHELL=/bin/sh\n\
                 17 * * * * root cd / && run-parts --report /etc/cron.hourly\n",
            )
            .dir("/etc/cron.d", &["e2scrub_all"])
            .file(
                "/etc/cron.d/e2scrub_all",
                "30 3 * * 0 root test -e /run/systemd/system || \
                 /usr/lib/x86_64-linux-gnu/e2fsprogs/e2scrub_all_cron\n",
            );

        let read = cron(&machine);

        assert_eq!(read.errors, Vec::<String>::new());
        assert_eq!(
            read.entries,
            vec![
                entry_at(
                    "*/15 * * * *",
                    "/home/alice/bin/sync",
                    "alice",
                    "crontab",
                    "2026-11-18T10:15:00+02:00",
                ),
                entry_at(
                    "17 * * * *",
                    "cd / && run-parts --report /etc/cron.hourly",
                    "root",
                    "/etc/crontab",
                    "2026-11-18T10:17:00+02:00",
                ),
                entry_at(
                    "30 3 * * 0",
                    "test -e /run/systemd/system || \
                     /usr/lib/x86_64-linux-gnu/e2fsprogs/e2scrub_all_cron",
                    "root",
                    "/etc/cron.d/e2scrub_all",
                    "2026-11-22T03:30:00+02:00",
                ),
            ]
        );
    }

    #[test]
    fn no_crontab_is_not_an_error() {
        let machine = FakeMachine::new()
            .at(at())
            .command("id", &["-un"], ok("alice\n"))
            .command(
                "crontab",
                &["-l"],
                Output {
                    code: 1,
                    stdout: String::new(),
                    stderr: "no crontab for alice\n".to_string(),
                },
            )
            .file("/etc/crontab", "SHELL=/bin/sh\n")
            .dir("/etc/cron.d", &[]);

        let read = cron(&machine);

        assert_eq!(read.entries, Vec::<CronEntry>::new());
        assert_eq!(read.errors, Vec::<String>::new());
    }

    #[test]
    fn special_schedules() {
        let machine = FakeMachine::new()
            .at(at())
            .command("id", &["-un"], ok("alice\n"))
            .command(
                "crontab",
                &["-l"],
                ok("@reboot /home/alice/bin/start\n@daily /home/alice/bin/clean\n"),
            )
            .file("/etc/crontab", "SHELL=/bin/sh\n")
            .dir("/etc/cron.d", &[]);

        let read = cron(&machine);

        assert_eq!(read.errors, Vec::<String>::new());
        assert_eq!(read.entries.len(), 2);

        let reboot = read
            .entries
            .iter()
            .find(|entry| entry.schedule == "@reboot")
            .expect("@reboot is listed");
        assert_eq!(reboot.command, "/home/alice/bin/start");
        assert_eq!(reboot.next_run, NextRun::AtBoot);

        let daily = read
            .entries
            .iter()
            .find(|entry| entry.schedule == "@daily")
            .expect("@daily is listed");
        assert_eq!(daily.command, "/home/alice/bin/clean");
        assert_eq!(
            daily.next_run,
            NextRun::At {
                at: DateTime::parse_from_rfc3339("2026-11-19T00:00:00+02:00")
                    .expect("the expected time is valid"),
            }
        );
    }

    #[test]
    fn cron_d_skips_files_cron_ignores() {
        let machine = FakeMachine::new()
            .at(at())
            .command("id", &["-un"], ok("alice\n"))
            .command(
                "crontab",
                &["-l"],
                Output {
                    code: 1,
                    stdout: String::new(),
                    stderr: "no crontab for alice\n".to_string(),
                },
            )
            .file("/etc/crontab", "SHELL=/bin/sh\n")
            .dir(
                "/etc/cron.d",
                &["e2scrub_all", ".placeholder", "e2scrub_all.dpkg-old"],
            )
            .file(
                "/etc/cron.d/e2scrub_all",
                "30 3 * * 0 root test -e /run/systemd/system || \
                 /usr/lib/x86_64-linux-gnu/e2fsprogs/e2scrub_all_cron\n",
            )
            .file("/etc/cron.d/.placeholder", "0 1 * * * root /usr/bin/false\n")
            .file(
                "/etc/cron.d/e2scrub_all.dpkg-old",
                "0 1 * * * root /usr/bin/false\n",
            );

        let read = cron(&machine);

        assert_eq!(read.errors, Vec::<String>::new());
        assert_eq!(read.entries.len(), 1);
        assert_eq!(read.entries[0].schedule, "30 3 * * 0");
        assert_eq!(read.entries[0].source, "/etc/cron.d/e2scrub_all");
    }
}
