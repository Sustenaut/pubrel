//! Security checks a release must pass, and the signed record of them.
//!
//! `release.json` declares the checks -- commands such as
//! `cargo deny check` or `cargo vet --locked` -- and facts worth keeping
//! with them, such as the revision of the advisory database the check
//! read. `prepare` runs every check before it releases anything, refuses
//! to release if one fails, and records what ran as a `security` claim in
//! the package publet: the command, the tool's version, the outcome and
//! the tool's own summary line, beside each fact. The claim is signed with
//! the release, so what was checked for a version is as verifiable as the
//! version itself.

use std::path::Path;
use std::process::Command;

use serde_json::Value;

use crate::ready::Failure;

/// A command a release must pass.
#[derive(Debug, Clone)]
pub struct Check {
    /// What the check is called in the record: `advisories`.
    pub name: String,
    /// The shell command that performs it; it passes by exiting zero.
    pub run: String,
    /// A shell command whose first line names the tool and its version.
    pub version: Option<String>,
}

/// A command whose first line of output is recorded beside the checks.
#[derive(Debug, Clone)]
pub struct Fact {
    /// What the fact is called in the record.
    pub name: String,
    /// The shell command whose first non-empty line is the fact's value.
    pub run: String,
}

/// What `release.json`'s `security` section declares.
#[derive(Debug, Clone, Default)]
pub struct Declared {
    /// The checks, run in the order listed.
    pub checks: Vec<Check>,
    /// The facts, read after every check has passed.
    pub facts: Vec<Fact>,
}

impl Declared {
    /// Read a `security` section: `{"checks": [...], "facts": [...]}`.
    /// `None`, or a list that is absent or not a list, declares nothing.
    ///
    /// # Errors
    ///
    /// Returns a message naming what is missing if a check or a fact lacks
    /// a string `name` or `run`.
    pub fn from_json(json: Option<&Value>) -> Result<Self, String> {
        let Some(json) = json else {
            return Ok(Self::default());
        };
        let text = |v: &Value, k: &str| v.get(k).and_then(Value::as_str).map(str::to_owned);
        let list = |k: &str| {
            json.get(k)
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default()
        };
        let checks = list("checks")
            .iter()
            .map(|c| {
                Ok(Check {
                    name: text(c, "name").ok_or("each security check needs a `name`")?,
                    run: text(c, "run").ok_or("each security check needs a `run` command")?,
                    version: text(c, "version"),
                })
            })
            .collect::<Result<Vec<_>, String>>()?;
        let facts = list("facts")
            .iter()
            .map(|f| {
                Ok(Fact {
                    name: text(f, "name").ok_or("each security fact needs a `name`")?,
                    run: text(f, "run").ok_or("each security fact needs a `run` command")?,
                })
            })
            .collect::<Result<Vec<_>, String>>()?;
        Ok(Self { checks, facts })
    }

    /// Whether nothing is declared: no checks and no facts.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.checks.is_empty() && self.facts.is_empty()
    }
}

/// One row of the record: a check that passed, or a fact.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    /// `check` or `fact`.
    pub kind: String,
    /// The check's or fact's name, as declared.
    pub name: String,
    /// The command run.
    pub command: String,
    /// The tool and its version, for a check; empty for a fact.
    pub tool: String,
    /// For a check, the tool's summary: the last line it printed. For a
    /// fact, its value: the first line printed.
    pub result: String,
}

/// Who approved a release cut by CI, where, and what: recorded in the
/// signed security claim as rows of kind `approval` -- `approved_by`,
/// `approval`, `approved_plan`, `approved_sha` and `cut_sha`. A release
/// cut on a laptop has none.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Approval {
    /// What was approved, when it was.
    pub given: Option<Approved>,
}

/// An approval's four parts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Approved {
    /// The approver's GitHub login.
    pub by: String,
    /// Where they approved it: a pull request or comment URL.
    pub url: String,
    /// The SHA-256 of the plan `pubrel ready` printed, which they approved.
    pub plan: String,
    /// The commit `ready` planned it from.
    pub sha: String,
}

/// The flags of an approval, and the variable each falls back to.
const PARTS: [(&str, &str); 4] = [
    ("--approved-by", "PUBREL_APPROVED_BY"),
    ("--approval", "PUBREL_APPROVAL"),
    ("--approved-plan", "PUBREL_APPROVED_PLAN"),
    ("--approved-sha", "PUBREL_APPROVED_SHA"),
];

fn hex_of(text: &str, lengths: &[usize]) -> bool {
    lengths.contains(&text.len()) && text.chars().all(|c| matches!(c, '0'..='9' | 'a'..='f'))
}

impl Approval {
    /// The approval the flags give -- `--approved-by`, `--approval`,
    /// `--approved-plan` and `--approved-sha`, in that order -- each
    /// falling back to its variable in `env` (`PUBREL_APPROVED_BY`,
    /// `PUBREL_APPROVAL`, `PUBREL_APPROVED_PLAN`, `PUBREL_APPROVED_SHA`);
    /// an empty value is no value.
    ///
    /// # Errors
    ///
    /// Returns a message if some but not all four are given, if the login
    /// is not a GitHub login (letters, digits and inner hyphens), if the
    /// approval is not one `https://` URL, if the plan is not a SHA-256 in
    /// lowercase hex, or if the commit is not a full git commit id.
    pub fn from(
        flags: [Option<String>; 4],
        env: impl Fn(&str) -> Option<String>,
    ) -> Result<Self, String> {
        let values: Vec<Option<String>> = flags
            .into_iter()
            .zip(PARTS)
            .map(|(flag, (_, var))| flag.or_else(|| env(var)).filter(|v| !v.trim().is_empty()))
            .collect();
        if values.iter().all(Option::is_none) {
            return Ok(Self::default());
        }
        let missing: Vec<&str> = values
            .iter()
            .zip(PARTS)
            .filter(|(v, _)| v.is_none())
            .map(|(_, (flag, _))| flag)
            .collect();
        if !missing.is_empty() {
            return Err(format!(
                "a release's approval needs all of --approved-by, --approval, --approved-plan \
                 and --approved-sha (or their PUBREL_ variables); missing {}",
                missing.join(", ")
            ));
        }
        let [by, url, plan, sha] = [0, 1, 2, 3].map(|i| values[i].clone().unwrap_or_default());
        let login_ok = by.len() <= 39
            && !by.starts_with('-')
            && !by.ends_with('-')
            && by.chars().all(|c| c.is_ascii_alphanumeric() || c == '-');
        if !login_ok {
            return Err(format!("--approved-by {by:?} is not a GitHub login"));
        }
        if !url.starts_with("https://") || url.chars().any(char::is_whitespace) {
            return Err(format!("--approval {url:?} is not an https:// URL"));
        }
        if !hex_of(&plan, &[64]) {
            return Err(format!(
                "--approved-plan {plan:?} is not a plan's SHA-256 as `pubrel ready` prints it"
            ));
        }
        if !hex_of(&sha, &[40, 64]) {
            return Err(format!("--approved-sha {sha:?} is not a full commit id"));
        }
        Ok(Self {
            given: Some(Approved { by, url, plan, sha }),
        })
    }

    /// The plan's SHA-256 that was approved, if any was.
    #[must_use]
    pub fn plan(&self) -> Option<&str> {
        self.given.as_ref().map(|a| a.plan.as_str())
    }

    /// The rows the security claim records the approval in, with
    /// `cut_sha`, the commit the release was cut from: none without one.
    #[must_use]
    pub fn rows(&self, cut_sha: &str) -> Vec<Row> {
        let Some(a) = &self.given else {
            return Vec::new();
        };
        let row = |name: &str, value: &str| Row {
            kind: "approval".to_owned(),
            name: name.to_owned(),
            command: String::new(),
            tool: String::new(),
            result: value.to_owned(),
        };
        vec![
            row("approved_by", &a.by),
            row("approval", &a.url),
            row("approved_plan", &a.plan),
            row("approved_sha", &a.sha),
            row("cut_sha", cut_sha),
        ]
    }
}

/// The release being cut, which every check and fact is told through its
/// environment: `PUBREL_PACKAGE` (the package's name) and
/// `PUBREL_VERSION`. A check can then judge that release, such as `pubrules
/// audit --check` finding its audit report. `PUB_SIGNER` and the
/// `RELEASE_TOKEN` it uses are taken out: signing is not theirs to do.
#[derive(Debug, Clone, Copy)]
struct Release<'a> {
    /// The package's name, as `release.json` gives it.
    package: &'a str,
    /// The version being released.
    version: &'a str,
}

fn shell(command: &str, dir: &Path, release: Release<'_>) -> Result<Output, String> {
    let out = Command::new("sh")
        .args(["-c", command])
        .current_dir(dir)
        .env("PUBREL_PACKAGE", release.package)
        .env("PUBREL_VERSION", release.version)
        .env_remove("PUB_SIGNER")
        .env_remove("RELEASE_TOKEN")
        .output()
        .map_err(|e| format!("cannot run `{command}`: {e}"))?;
    Ok(Output {
        ok: out.status.success(),
        stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
    })
}

/// What a command printed, with its two streams kept apart: tools print
/// their result to stdout and their warnings to stderr, so joining them
/// would let a warning stand in for the result.
struct Output {
    ok: bool,
    stdout: String,
    stderr: String,
}

impl Output {
    /// The stream a result is read from: stdout, unless it printed nothing.
    fn result(&self) -> &str {
        if self.stdout.trim().is_empty() {
            &self.stderr
        } else {
            &self.stdout
        }
    }

    /// Both streams, for a failure's message.
    fn both(&self) -> String {
        format!("{}{}", self.stdout, self.stderr)
    }
}

fn first_line(text: &str) -> String {
    text.lines()
        .map(str::trim)
        .find(|l| !l.is_empty())
        .unwrap_or_default()
        .to_owned()
}

fn last_line(text: &str) -> String {
    let line = text
        .lines()
        .map(str::trim)
        .rfind(|l| !l.is_empty())
        .unwrap_or_default();
    line.chars().take(200).collect()
}

/// The pubrules release that added `pubrules audit prepare`.
const AUDIT_PREPARE: (u64, u64, u64) = (0, 15, 0);

/// What to do next when a check fails for want of something a person
/// makes: the quality audit `pubrules audit --check` looks for, which
/// `./pubrules audit prepare` starts. When the repository pins a pubrules
/// older than that command, the pin moves first. Empty for any other
/// failure.
fn next_step(check: &Check, output: &str, package: &str, dir: &Path) -> String {
    if !(check.run.contains("pubrules audit --check") && output.contains("no audit/")) {
        return String::new();
    }
    let prepare = format!(
        "`./pubrules audit prepare --package {package}` writes the report with what a machine \
         can check; complete the rules it marks for review, then prepare again"
    );
    match pinned(dir, "pubrules") {
        Some(pin) if triple(&pin).is_some_and(|v| v < AUDIT_PREPARE) => format!(
            "\nnext: this repository pins pubrules {pin}, older than `pubrules audit prepare` \
             (0.15.0): move the pin to a current pubrules and run `make venv`, then {prepare}"
        ),
        _ => format!("\nnext: {prepare}"),
    }
}

/// `major.minor.patch` of a version, ignoring any pre-release or build.
fn triple(version: &str) -> Option<(u64, u64, u64)> {
    let core = version.split(['-', '+']).next()?;
    let mut parts = core.split('.').map(|p| p.parse::<u64>().ok());
    let v = (parts.next()??, parts.next()??, parts.next()??);
    parts.next().is_none().then_some(v)
}

/// The version of the Python package `name` that `tests/requirements.lock`
/// pins, as `name==1.2.3` or as `name @ <url>/name-1.2.3-<tags>.whl`.
fn pinned(dir: &Path, name: &str) -> Option<String> {
    let lock = std::fs::read_to_string(dir.join("tests/requirements.lock")).ok()?;
    lock.lines().find_map(|line| {
        let line = line.trim().trim_end_matches('\\').trim();
        if let Some(v) = line.strip_prefix(&format!("{name}==")) {
            return Some(v.trim().to_owned());
        }
        let url = line.strip_prefix(&format!("{name} @ "))?;
        let file = url.trim().rsplit('/').next()?;
        let rest = file.strip_prefix(&format!("{name}-"))?;
        rest.split('-').next().map(str::to_owned)
    })
}

/// The version of the Python package `name` installed in `.venv`: the
/// version its `name-1.2.3.dist-info` directory names.
fn installed(dir: &Path, name: &str) -> Option<String> {
    let lib = dir.join(".venv/lib");
    let prefix = format!("{name}-");
    std::fs::read_dir(lib).ok()?.flatten().find_map(|python| {
        std::fs::read_dir(python.path().join("site-packages"))
            .ok()?
            .flatten()
            .find_map(|entry| {
                let file = entry.file_name().to_string_lossy().into_owned();
                let version = file.strip_prefix(&prefix)?.strip_suffix(".dist-info")?;
                Some(version.to_owned())
            })
    })
}

/// Refuse to run checks and read facts with a stale `.venv`: one that runs
/// `.venv/bin/TOOL` runs whichever TOOL `make venv` last installed, which
/// is not the one `tests/requirements.lock` pins once the pin has moved.
/// It would judge the release with an old tool, and record that tool's
/// version as if it were the pinned one.
fn venv_current(declared: &Declared, dir: &Path) -> Result<(), String> {
    let commands = declared
        .checks
        .iter()
        .flat_map(|c| std::iter::once(&c.run).chain(&c.version))
        .chain(declared.facts.iter().map(|f| &f.run));
    let mut tools: Vec<&str> = commands
        .flat_map(|c| c.split(".venv/bin/").skip(1))
        .filter_map(|rest| rest.split(|ch: char| ch.is_whitespace()).next())
        .collect();
    tools.sort_unstable();
    tools.dedup();
    for tool in tools {
        let Some(pin) = pinned(dir, tool) else {
            continue;
        };
        match installed(dir, tool) {
            Some(have) if have == pin => {}
            Some(have) => {
                return Err(format!(
                    ".venv has {tool} {have}, but tests/requirements.lock pins {pin}: run \
                     `make venv`, then prepare again"
                ));
            }
            None => {
                return Err(format!(
                    "the security checks and facts run .venv/bin/{tool}, which is not installed: run \
                     `make venv`, then prepare again"
                ));
            }
        }
    }
    Ok(())
}

/// Run every declared check and fact in `dir`, saying each check as it
/// starts through `say`.
///
/// A check's result is the last line it printed to stdout, and a fact's
/// value or a tool's version is the first. Each falls back to stderr only
/// when stdout is empty. Every command sees the release being cut in
/// `PUBREL_PACKAGE` and `PUBREL_VERSION`. Every check runs, even after one
/// fails, so a failure lists each check that failed; facts are read only
/// once every check has passed.
///
/// # Errors
///
/// Returns a failure naming `make venv` if a check or fact runs a tool from `.venv`
/// whose installed version is not the one `tests/requirements.lock` pins,
/// and runs nothing. Returns a failure for each check that exits non-zero,
/// with the end of its output; one if a fact's command exits non-zero; and
/// one if `sh` cannot be started for a command. A check's `version`
/// command that exits non-zero is not an error: its first line is recorded
/// as it is. A release is cut only when this succeeds.
pub fn run(
    declared: &Declared,
    dir: &Path,
    package: &str,
    version: &str,
    say: &dyn Fn(&str),
) -> Result<Vec<Row>, Vec<Failure>> {
    let release = Release { package, version };
    let one = |message: String| vec![Failure::from_message(&message)];
    venv_current(declared, dir).map_err(one)?;
    let mut rows = Vec::new();
    let mut failures = Vec::new();
    for check in &declared.checks {
        say(&format!("security check {}: {}", check.name, check.run));
        let output = shell(&check.run, dir, release).map_err(one)?;
        if !output.ok {
            let both = output.both();
            let tail: Vec<&str> = both.lines().rev().take(12).collect();
            let tail: Vec<&str> = tail.into_iter().rev().collect();
            let next = next_step(check, &both, package, dir);
            failures.push(Failure {
                reason: format!(
                    "security check `{}` failed, so nothing is released: {}",
                    check.name,
                    last_line(&both)
                ),
                detail: format!("{}{next}", tail.join("\n")),
            });
            continue;
        }
        let tool = match &check.version {
            Some(command) => first_line(shell(command, dir, release).map_err(one)?.result()),
            None => String::new(),
        };
        rows.push(Row {
            kind: "check".to_owned(),
            name: check.name.clone(),
            command: check.run.clone(),
            tool,
            result: last_line(output.result()),
        });
    }
    if !failures.is_empty() {
        return Err(failures);
    }
    for fact in &declared.facts {
        let output = shell(&fact.run, dir, release).map_err(one)?;
        if !output.ok {
            return Err(one(format!(
                "security fact `{}` could not be read: `{}` failed",
                fact.name, fact.run
            )));
        }
        rows.push(Row {
            kind: "fact".to_owned(),
            name: fact.name.clone(),
            command: fact.run.clone(),
            tool: String::new(),
            result: first_line(output.result()),
        });
    }
    Ok(rows)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    const RELEASE: Release<'static> = Release {
        package: "demo",
        version: "1.2.3",
    };

    // covers: security::run
    // A check is told which release it is checking.
    #[test]
    fn checks_see_the_release_being_cut() {
        let dir = std::env::temp_dir();
        let out = shell("echo \"$PUBREL_PACKAGE $PUBREL_VERSION\"", &dir, RELEASE).unwrap();
        assert_eq!(out.stdout.trim(), "demo 1.2.3");
    }

    // covers: security::first_line, security::last_line
    #[test]
    fn summaries_are_the_first_and_last_lines_printed() {
        assert_eq!(first_line("\n  tool 1.2\nmore\n"), "tool 1.2");
        assert_eq!(last_line("checking\n\nadvisories ok\n\n"), "advisories ok");
        assert_eq!(last_line(""), "");
    }

    // covers: security::shell, security::last_line
    #[test]
    fn a_result_is_read_from_stdout_and_warnings_on_stderr_are_ignored() {
        // As cargo deny prints them: the summary on stdout, warnings after
        // it on stderr. Joined, a warning stood in for the summary.
        let dir = std::env::temp_dir();
        let out = shell(
            "printf 'advisories ok\\n'; printf 'duplicate syn\\n' >&2",
            &dir,
            RELEASE,
        )
        .unwrap();
        assert_eq!(last_line(out.result()), "advisories ok");
        let quiet = shell("printf 'only on stderr\\n' >&2", &dir, RELEASE).unwrap();
        assert_eq!(last_line(quiet.result()), "only on stderr");
        assert!(
            shell("echo a; echo b >&2; exit 1", &dir, RELEASE)
                .unwrap()
                .both()
                .contains('b')
        );
    }

    /// A repository directory removed when dropped.
    struct Repo(std::path::PathBuf);

    impl Repo {
        /// A repository whose lock pins pubrules `pin`, with `have` installed
        /// in its `.venv` when given.
        fn new(pin: &str, have: Option<&str>) -> Self {
            use std::sync::atomic::{AtomicU64, Ordering};
            static N: AtomicU64 = AtomicU64::new(0);
            let path = std::env::temp_dir().join(format!(
                "pubrel-security-{}-{}",
                std::process::id(),
                N.fetch_add(1, Ordering::Relaxed)
            ));
            std::fs::create_dir_all(path.join("tests")).unwrap();
            std::fs::write(
                path.join("tests/requirements.lock"),
                format!(
                    "execnet==2.1.2 \\\n    --hash=sha256:00\n\
                     pubrules @ https://github.com/schryer/pubrules/releases/download/v{pin}/\
                     pubrules-{pin}-py3-none-any.whl \\\n    --hash=sha256:00\n"
                ),
            )
            .unwrap();
            if let Some(have) = have {
                let site = path.join(".venv/lib/python3.14/site-packages");
                std::fs::create_dir_all(site.join(format!("pubrules-{have}.dist-info"))).unwrap();
                std::fs::create_dir_all(site.join("execnet-2.1.2.dist-info")).unwrap();
            }
            Self(path)
        }
    }

    impl Drop for Repo {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn audit() -> Check {
        Check {
            name: "quality audit current".to_owned(),
            run: ".venv/bin/pubrules audit --check".to_owned(),
            version: Some(".venv/bin/pubrules --version".to_owned()),
        }
    }

    // covers: security::next_step
    #[test]
    fn a_missing_audit_report_names_the_command_that_starts_one() {
        let repo = Repo::new("0.15.2", Some("0.15.2"));
        let missing = "pubrules: no audit/demo-1.2.3.md: run the rust-crate-quality agent";
        let next = next_step(&audit(), missing, "demo", &repo.0);
        assert!(next.contains("`./pubrules audit prepare --package demo`"));
        assert!(!next.contains("move the pin"));
        assert_eq!(
            next_step(
                &audit(),
                "pubrules: 2 finding(s) block a release",
                "demo",
                &repo.0
            ),
            ""
        );
        let other = Check {
            name: "advisories".to_owned(),
            run: "cargo deny check".to_owned(),
            version: None,
        };
        assert_eq!(next_step(&other, missing, "demo", &repo.0), "");
    }

    // covers: security::next_step, security::triple
    // `audit prepare` arrived in pubrules 0.15.0; an older pin cannot run it.
    #[test]
    fn a_pin_older_than_audit_prepare_is_moved_first() {
        let repo = Repo::new("0.14.6", Some("0.14.6"));
        let missing = "pubrules: no audit/demo-1.2.3.md: run the rust-crate-quality agent";
        let next = next_step(&audit(), missing, "demo", &repo.0);
        assert!(next.contains("pins pubrules 0.14.6, older than `pubrules audit prepare`"));
        assert!(next.contains("`./pubrules audit prepare --package demo`"));
        assert_eq!(triple("0.15.0"), Some(AUDIT_PREPARE));
        assert_eq!(triple("1.2.3-rc.1"), Some((1, 2, 3)));
        assert_eq!(triple("1.2"), None);
    }

    // covers: security::pinned, security::installed
    #[test]
    fn the_pin_and_the_installed_version_are_read_from_the_lock_and_the_venv() {
        let repo = Repo::new("0.15.2", Some("0.9.1"));
        assert_eq!(pinned(&repo.0, "pubrules").as_deref(), Some("0.15.2"));
        assert_eq!(pinned(&repo.0, "execnet").as_deref(), Some("2.1.2"));
        assert_eq!(pinned(&repo.0, "absent"), None);
        assert_eq!(installed(&repo.0, "pubrules").as_deref(), Some("0.9.1"));
        assert_eq!(installed(&repo.0, "absent"), None);
    }

    // covers: security::venv_current, security::run
    // A stale .venv ran pubrules 0.9.x for releases while the repositories
    // pinned 0.14.6, and the records named 0.9.x as the tool.
    #[test]
    fn checks_do_not_run_with_a_stale_venv() {
        let declared = Declared {
            checks: vec![audit()],
            facts: Vec::new(),
        };
        let stale = Repo::new("0.15.2", Some("0.9.1"));
        let err = crate::ready::messages(
            &run(&declared, &stale.0, "demo", "1.2.3", &|_| {}).unwrap_err(),
        );
        assert!(err.contains(".venv has pubrules 0.9.1, but tests/requirements.lock pins 0.15.2"));
        assert!(err.contains("make venv"));
        let missing = Repo::new("0.15.2", None);
        assert!(
            venv_current(&declared, &missing.0)
                .unwrap_err()
                .contains("not installed")
        );
        let current = Repo::new("0.15.2", Some("0.15.2"));
        assert_eq!(venv_current(&declared, &current.0), Ok(()));
        // A tool the lock does not pin is not judged.
        let other = Declared {
            checks: vec![Check {
                name: "other".to_owned(),
                run: ".venv/bin/other --check".to_owned(),
                version: None,
            }],
            facts: Vec::new(),
        };
        assert_eq!(venv_current(&other, &stale.0), Ok(()));
    }

    // covers: security::Approval::from, security::Approval::rows, security::Approval::plan
    #[test]
    fn an_approval_needs_all_four_parts() {
        let none = |_: &str| None;
        let plan = "a".repeat(64);
        let sha = "b".repeat(40);
        let four = |by: &str, url: &str, plan: &str, sha: &str| {
            [by, url, plan, sha].map(|v| Some(v.to_owned()))
        };
        assert!(
            Approval::from([None, None, None, None], none)
                .unwrap()
                .rows("c")
                .is_empty()
        );
        let ok = Approval::from(four("schryer", "https://x/1", &plan, &sha), none).unwrap();
        assert_eq!(ok.plan(), Some(plan.as_str()));
        let rows = ok.rows("cafe");
        let names: Vec<&str> = rows.iter().map(|r| r.name.as_str()).collect();
        assert_eq!(
            names,
            [
                "approved_by",
                "approval",
                "approved_plan",
                "approved_sha",
                "cut_sha"
            ]
        );
        assert!(rows.iter().all(|r| r.kind == "approval"));
        assert_eq!(rows[4].result, "cafe");
        // The environment stands in for a flag not given; empty is absent.
        let env = |var: &str| match var {
            "PUBREL_APPROVED_BY" => Some("a-b".to_owned()),
            "PUBREL_APPROVAL" => Some("https://x.example/1".to_owned()),
            "PUBREL_APPROVED_PLAN" => Some("c".repeat(64)),
            "PUBREL_APPROVED_SHA" => Some("d".repeat(40)),
            _ => None,
        };
        assert!(
            Approval::from([None, None, None, None], env)
                .unwrap()
                .given
                .is_some()
        );
        let empty = |_: &str| Some(String::new());
        assert!(
            Approval::from([None, None, None, None], empty)
                .unwrap()
                .given
                .is_none()
        );
        let partial = Approval::from([Some("a".to_owned()), None, None, None], none).unwrap_err();
        assert!(partial.contains("missing --approval, --approved-plan, --approved-sha"));
        for bad in [
            four("-a", "https://x/1", &plan, &sha),
            four("a b", "https://x/1", &plan, &sha),
            four("a", "http://x/1", &plan, &sha),
            four("a", "https://x/1", "abc", &sha),
            four("a", "https://x/1", &plan.to_uppercase(), &sha),
            four("a", "https://x/1", &plan, "main"),
        ] {
            assert!(Approval::from(bad, none).is_err());
        }
    }

    // covers: security::run
    // Every check runs, so a failure lists each check that failed.
    #[test]
    fn every_failing_check_is_reported() {
        let failing = |name: &str| Check {
            name: name.to_owned(),
            run: format!("echo '{name} broke' >&2; exit 1"),
            version: None,
        };
        let declared = Declared {
            checks: vec![failing("one"), failing("two")],
            facts: Vec::new(),
        };
        let said = std::cell::RefCell::new(Vec::new());
        let failures = run(&declared, &std::env::temp_dir(), "demo", "1.2.3", &|l| {
            said.borrow_mut().push(l.to_owned());
        })
        .unwrap_err();
        assert_eq!(said.borrow().len(), 2);
        assert_eq!(failures.len(), 2);
        assert_eq!(
            failures[1].reason,
            "security check `two` failed, so nothing is released: two broke"
        );
    }

    // covers: security::Declared::from_json, security::Declared::is_empty
    #[test]
    fn a_declaration_needs_names_and_commands() {
        let ok = serde_json::json!({"checks": [{"name": "a", "run": "true"}]});
        assert_eq!(Declared::from_json(Some(&ok)).unwrap().checks.len(), 1);
        let bad = serde_json::json!({"checks": [{"run": "true"}]});
        assert!(Declared::from_json(Some(&bad)).is_err());
        assert!(Declared::from_json(None).unwrap().is_empty());
    }
}
