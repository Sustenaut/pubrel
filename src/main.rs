//! `pubrel`: version a package by what changed, and record each release as
//! a version of its package publet.
//!
//! A release of a package is a version of a publet -- `pkg.<name>` in the
//! package's own corpus -- whose `identity` claim states the version, tag,
//! and commit, and whose `release` claim lists what changed. The publet's
//! lineage is the release history; `CHANGELOG.md` is generated from it.
//! Changes not yet released accumulate in an `unreleased/` directory beside
//! the package publet's source, one file per change, so pull requests that
//! each record a change never conflict: workshop data, never published.
//!
//! The version follows from the categories of what changed, never from
//! judgement at release time (see [`version`]).

mod api;
mod jsdelivr;
mod manifest;
mod order;
mod proposal;
mod propose;
mod published;
mod ready;
mod record;
mod security;
mod unfinished;
#[cfg(test)]
mod vectors;
mod version;
mod withdraw;

use std::fmt::Write as _;
use std::path::Path;
use std::process::{Command, ExitCode};

use manifest::Kind;
use record::{Change, Config, Origin};
use version::Version;

const USAGE: &str = "\
usage: pubrel <command> [--package NAME]

  init                    write release.json
  add CATEGORY CHANGE...  record a change, in a file of its own: changed,
                          removed, added, fixed, security, or internal
                          (no bump)
  add --answers NAME[,NAME] CATEGORY CHANGE...
                          the same, answering questions `propose` asks
  propose BASE [--links] [--write] [--json]
                          the changes that can be calculated from what this
                          branch moved, and a question for each that can't.
                          --write records the calculated ones; --links
                          names the recorded answers a rule was tested on,
                          from coverage/links.json. Cargo packages only;
                          needs pubdep
  summary [TEXT...]       set the next release's summary, a paragraph shown
                          above its changes; with no text, print it
  next                    the version the unreleased changes imply
  check BASE              CI: a code change records what it changes; a release
                          is the bump its changes require, and published
  prepare [--no-pr]       cut a release in a worktree from origin/main: claim
                          its branch, publish the package publet, commit,
                          and open a release PR
  prepare --all [--no-pr] cut one release PR for every package with
                          unreleased changes, in dependency order
  prepare ... --approved-by LOGIN --approval URL --approved-plan SHA256
              --approved-sha COMMIT
                          cut only the plan `ready` printed and was
                          approved, and record who approved it, where, and
                          what in its signed security claim (or the
                          PUBREL_APPROVED_BY, _APPROVAL, _APPROVED_PLAN and
                          _APPROVED_SHA variables)
  signer LOGIN            the one ML-DSA-87 key release.json enrols for a
                          GitHub login under `keys`: what an approved
                          release is signed with
  ready [--all] [--json]  what prepare would release from this commit, and
                          every check it runs before signing; no key, no
                          branch, no push. Fails with a line per reason
  publish [--dry-run]     cargo publish a cargo-package release, only from
                          its tag: a clean checkout whose HEAD is the commit
                          the manifest version's tag names, a version the
                          package publet records as released
  withdraw PR|BRANCH      after closing a release's pull request unmerged:
                          keep pub from publishing its objects again
  withdraw --unfinished [BRANCH]
                          clear a prepare that was killed: worktree, branch, claim
  changelog               regenerate each package's changelog from its publet
  tag [--due]             CI on main: tag and release what was published.
                          --due only prints the tags it would make, one a
                          line, and fails where it would
  --version, version      this pubrel's version
  --help, -h, help        this text

A repository whose release.json lists several `packages` names the one
add, summary and prepare act on with --package NAME (or --package=NAME),
or releases every package that has changes with prepare --all. add takes
several, as --package NAME,NAME, and records the change for each. next
reports every package unless one is named; check, changelog and tag act
on every package.";

fn main() -> ExitCode {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let package = take_package(&mut args);
    let package = package.as_deref();
    let result = match args.first().map(String::as_str) {
        Some("--version" | "version") => {
            println!("pubrel {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        Some("--help" | "-h" | "help") => {
            println!("{USAGE}");
            Ok(())
        }
        Some("init") => init(),
        Some("add") => {
            let answers = take_value(&mut args, "--answers");
            add(&args[1..], package, answers.as_deref())
        }
        Some("propose") => {
            let mut flag = |name: &str| {
                let before = args.len();
                args.retain(|a| a != name);
                args.len() < before
            };
            let show = proposal::Flags {
                write: flag("--write"),
                json: flag("--json"),
                links: flag("--links"),
            };
            args.get(1).map_or_else(
                || Err("usage: pubrel propose BASE [--links] [--write] [--json]".to_owned()),
                |base| proposal::command(base, package, &show),
            )
        }
        Some("summary") => summary(&args[1..], package),
        Some("next") => next(package),
        Some("check") => args.get(1).map_or_else(
            || Err("usage: pubrel check BASE".to_owned()),
            |base| check(base),
        ),
        Some("prepare") => {
            let flags = [
                "--approved-by",
                "--approval",
                "--approved-plan",
                "--approved-sha",
            ]
            .map(|flag| take_value(&mut args, flag));
            security::Approval::from(flags, |var| std::env::var(var).ok()).and_then(|approval| {
                prepare(
                    !args.iter().any(|a| a == "--no-pr"),
                    package,
                    args.iter().any(|a| a == "--all"),
                    &approval,
                )
            })
        }
        Some("ready") => ready(
            package,
            args.iter().any(|a| a == "--all"),
            args.iter().any(|a| a == "--json"),
        ),
        Some("withdraw") if args.get(1).is_some_and(|a| a == "--unfinished") => {
            withdraw_unfinished(args.get(2).map(String::as_str))
        }
        Some("withdraw") => args.get(1).map_or_else(
            || Err("usage: pubrel withdraw PR|BRANCH|--unfinished".to_owned()),
            |which| {
                let cfg = packages()?
                    .into_iter()
                    .next()
                    .ok_or("release.json lists no package")?;
                withdraw::withdraw(&cfg, which).map(|line| println!("{line}"))
            },
        ),
        Some("signer") => args.get(1).map_or_else(
            || Err("usage: pubrel signer LOGIN".to_owned()),
            |login| {
                let cfg = config(package)?;
                published::signer(&cfg, login).map(|key| println!("{key}"))
            },
        ),
        Some("changelog") => changelog(),
        Some("tag") => tag(args.iter().any(|a| a == "--due")),
        Some("publish") => publish(package, args.iter().any(|a| a == "--dry-run")),
        _ => Err(USAGE.to_owned()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::from(1)
        }
    }
}

fn root() -> Result<std::path::PathBuf, String> {
    let here = std::env::current_dir().map_err(|e| e.to_string())?;
    let top = run("git", &["rev-parse", "--show-toplevel"], &here)?;
    Ok(std::path::PathBuf::from(top.trim()))
}

/// `--package NAME` or `--package=NAME`, taken out of the arguments.
fn take_package(args: &mut Vec<String>) -> Option<String> {
    take_value(args, "--package")
}

/// `FLAG VALUE` or `FLAG=VALUE`, taken out of the arguments.
fn take_value(args: &mut Vec<String>, flag: &str) -> Option<String> {
    if let Some(i) = args.iter().position(|a| a == flag) {
        let value = args.get(i + 1).cloned();
        args.drain(i..(i + 2).min(args.len()));
        return value;
    }
    let joined = format!("{flag}=");
    let i = args.iter().position(|a| a.starts_with(&joined))?;
    let arg = args.remove(i);
    arg.strip_prefix(&joined).map(str::to_owned)
}

/// Print a line of progress to stdout, as `prepare` does.
fn say_out(line: &str) {
    println!("{line}");
}

/// Print a line of progress to stderr, keeping stdout for JSON.
fn say_err(line: &str) {
    eprintln!("{line}");
}

fn packages() -> Result<Vec<Config>, String> {
    Config::read_all(&root()?)
}

/// The package a command acts on: the one named, or the repository's only one.
fn config(package: Option<&str>) -> Result<Config, String> {
    pick(packages()?, package)
}

/// The packages of `all` that `packages` names, split at commas, each once;
/// or the only one. One unknown name refuses them all, before anything is
/// written.
fn each(all: &[Config], packages: Option<&str>) -> Result<Vec<Config>, String> {
    let Some(packages) = packages else {
        return Ok(vec![pick(all.to_vec(), None)?]);
    };
    let mut chosen: Vec<Config> = Vec::new();
    for name in packages.split(',').map(str::trim) {
        if !chosen.iter().any(|cfg| cfg.name == name) {
            chosen.push(pick(all.to_vec(), Some(name))?);
        }
    }
    Ok(chosen)
}

/// The package of `all` that `package` names, or the only one.
fn pick(mut all: Vec<Config>, package: Option<&str>) -> Result<Config, String> {
    let names = all
        .iter()
        .map(|c| c.name.as_str())
        .collect::<Vec<_>>()
        .join(", ");
    match package {
        Some(name) => {
            let i = all.iter().position(|c| c.name == name).ok_or_else(|| {
                format!("release.json lists no package {name} (it lists {names})")
            })?;
            Ok(all.swap_remove(i))
        }
        None if all.len() == 1 => all
            .pop()
            .ok_or_else(|| "release.json lists no package".to_owned()),
        None => Err(format!(
            "this repository releases several packages ({names}); name one with --package NAME"
        )),
    }
}

fn run(program: &str, args: &[&str], dir: &Path) -> Result<String, String> {
    let out = Command::new(program)
        .args(args)
        .current_dir(dir)
        .output()
        .map_err(|e| format!("cannot run {program}: {e}"))?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    } else {
        let said = String::from_utf8_lossy(&out.stderr).trim().to_owned();
        let said = if said.is_empty() {
            String::from_utf8_lossy(&out.stdout).trim().to_owned()
        } else {
            said
        };
        Err(format!("{program} {} failed: {said}", args.join(" ")))
    }
}

/// A file's content at a git ref, if it exists there.
fn at(cfg: &Config, rev: &str, path: &str) -> Option<String> {
    run("git", &["show", &format!("{rev}:{path}")], &cfg.root).ok()
}

/// The files of `cfg`'s unreleased directory that each record a change,
/// in name order: the order they were recorded in.
fn fragment_names(cfg: &Config) -> Result<Vec<String>, String> {
    let dir = cfg.root.join(cfg.unreleased_rel());
    let Ok(entries) = std::fs::read_dir(&dir) else {
        return Ok(Vec::new());
    };
    let mut names = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|e| format!("{}: {e}", dir.display()))?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if Path::new(&name).extension().is_some_and(|e| e == "json") {
            names.push(name);
        }
    }
    names.sort();
    Ok(names)
}

/// Every change not yet released: those the pubrel 0.5 `unreleased.json`
/// still lists, then one per file of the unreleased directory, in name
/// order.
fn unreleased(cfg: &Config) -> Result<Vec<Change>, String> {
    let legacy = cfg.root.join(cfg.legacy_rel());
    let mut rows = record::changes(std::fs::read_to_string(legacy).ok().as_deref())?;
    let dir = cfg.root.join(cfg.unreleased_rel());
    for name in fragment_names(cfg)? {
        let text = std::fs::read_to_string(dir.join(&name)).map_err(|e| format!("{name}: {e}"))?;
        rows.push(record::change(
            &text,
            &format!("{}/{name}", cfg.unreleased_rel()),
        )?);
    }
    Ok(rows)
}

/// The next release's summary: its own file's, or what the pubrel 0.5
/// `unreleased.json` gives.
fn unreleased_summary(cfg: &Config) -> Option<String> {
    std::fs::read_to_string(cfg.root.join(cfg.summary_rel()))
        .ok()
        .as_deref()
        .and_then(record::brief)
        .or_else(|| {
            let legacy = std::fs::read_to_string(cfg.root.join(cfg.legacy_rel())).ok();
            record::summary(legacy.as_deref())
        })
}

fn categories(rows: &[Change]) -> Vec<&str> {
    rows.iter().map(|r| r.category.as_str()).collect()
}

fn lock_text(cfg: &Config) -> Option<String> {
    std::fs::read_to_string(cfg.root.join(cfg.lock_rel())).ok()
}

// --- commands -----------------------------------------------------------------

fn init() -> Result<(), String> {
    let root = root()?;
    let path = root.join("release.json");
    if path.exists() {
        return Err("release.json already exists".to_owned());
    }
    let name = root
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("package")
        .to_owned();
    let (kind, manifest) = if root.join("pyproject.toml").exists() {
        ("pyproject", "pyproject.toml")
    } else if root.join("package.json").exists() {
        ("npm", "package.json")
    } else {
        ("cargo-package", "Cargo.toml")
    };
    let mut json = serde_json::json!({
        "name": name,
        "package": format!("pkg.{name}"),
        "tag": "PKG-CHANGE-01-2026",
        "corpus": "corpus",
        "manifest": {"kind": kind, "path": manifest},
        "code": ["src/", manifest],
    });
    // The key releases must be signed by: the corpus's author, if it has one.
    let author = std::fs::read_to_string(root.join("corpus/.publet/config"))
        .ok()
        .and_then(|c| {
            c.lines()
                .find_map(|l| l.strip_prefix("author=").map(str::to_owned))
        });
    if let Some(author) = author {
        json["key"] = serde_json::Value::String(author);
    }
    std::fs::write(
        &path,
        serde_json::to_string_pretty(&json).map_err(|e| e.to_string())? + "\n",
    )
    .map_err(|e| e.to_string())?;
    let cfg = config(None)?;
    println!(
        "release.json written; `pubrel add` records each change in {}/.",
        cfg.unreleased_rel()
    );
    println!(
        "Set `tag` to a Section 9.1 tag (PKG-XXXXXX-MM-YYYY) and `code` to the paths users run."
    );
    if !cfg.corpus_dir().join("corpus.json").exists() {
        println!("No corpus yet: in {}, run", cfg.corpus_dir().display());
        println!("  pub corpus init --parent=base=<path to publet-corpus>");
        println!("  pub sign --generate-key --principal=human --label=<you>");
        println!("  pub policy --root=<the key it printed>");
    }
    Ok(())
}

fn add(args: &[String], package: Option<&str>, answers: Option<&str>) -> Result<(), String> {
    let (Some(category), text) = (args.first(), args.get(1..).unwrap_or_default().join(" ")) else {
        return Err("usage: pubrel add CATEGORY CHANGE...".to_owned());
    };
    if !version::known(category) {
        return Err(format!(
            "unknown category `{category}` (known: {})",
            version::CATEGORIES.join(", ")
        ));
    }
    if text.trim().is_empty() {
        return Err("say what changed: pubrel add CATEGORY CHANGE...".to_owned());
    }
    let chosen = each(&packages()?, package)?;
    let row = Change {
        category: category.clone(),
        change: text.trim().to_owned(),
    };
    let origin = Origin {
        answers: answers
            .into_iter()
            .flat_map(|names| names.split(','))
            .map(|name| name.trim().to_owned())
            .filter(|name| !name.is_empty())
            .collect(),
        calculated: None,
    };
    for cfg in &chosen {
        let name = record_change(cfg, &row, &origin)?;
        println!("{}/{name} written", cfg.unreleased_rel());
        println!("{} change(s) unreleased", unreleased(cfg)?.len());
    }
    Ok(())
}

/// Write a change to a new file of the unreleased directory; the file's name.
fn record_change(cfg: &Config, row: &Change, origin: &Origin) -> Result<String, String> {
    let stamp = run("date", &["-u", "+%Y%m%dT%H%M%SZ"], Path::new("."))?;
    let dir = cfg.root.join(cfg.unreleased_rel());
    let name = record::fragment_name(stamp.trim(), &row.change, |n| dir.join(n).exists());
    record::write_change(&dir.join(&name), row, origin)?;
    Ok(name)
}

fn summary(args: &[String], package: Option<&str>) -> Result<(), String> {
    let cfg = config(package)?;
    let text = args.join(" ");
    if text.trim().is_empty() {
        match unreleased_summary(&cfg) {
            Some(summary) => println!("{summary}"),
            None => println!("no summary yet: pubrel summary TEXT..."),
        }
        return Ok(());
    }
    record::write_text(
        &cfg.root.join(cfg.summary_rel()),
        &format!("{}\n", text.trim()),
    )?;
    println!("summary set for the next release of {}", cfg.name);
    Ok(())
}

fn next(package: Option<&str>) -> Result<(), String> {
    let chosen = match package {
        Some(_) => vec![config(package)?],
        None => packages()?,
    };
    let several = chosen.len() > 1;
    for cfg in &chosen {
        let previous = record::published_version(cfg, lock_text(cfg).as_deref())?;
        let rows = unreleased(cfg)?;
        let next = version::next(previous, cfg.manifest_version()?, &categories(&rows));
        // With several packages, one with nothing to release is reported,
        // not an error that hides the others.
        match (next, several) {
            (Ok(next), true) => println!("{} {next}", cfg.name),
            (Ok(next), false) => println!("{next}"),
            (Err(why), true) => println!("{}: {why}", cfg.name),
            (Err(why), false) => return Err(why),
        }
    }
    Ok(())
}

fn check(base: &str) -> Result<(), String> {
    let all = packages()?;
    let root = all
        .first()
        .map(|c| c.root.clone())
        .ok_or("release.json lists no package")?;
    // What this branch changes is told from where it left the base, which a
    // release may have moved since. A release is held to the base as it is.
    let start = run("git", &["merge-base", base, "HEAD"], &root)?;
    let start = start.trim();
    let changed = run("git", &["diff", "--name-only", start, "HEAD"], &root)?;
    let several = all.len() > 1;
    let who = |cfg: &Config| {
        if several {
            format!("{}: ", cfg.name)
        } else {
            String::new()
        }
    };

    // A release pull request releases one or more packages and changes
    // nothing else, so each release is checked and nothing more. Who may
    // sign it, whose approval it needs and which checks it records come
    // from release.json, so it must be the base's: a release cannot loosen
    // the rules it is checked by.
    let releasing: Vec<&Config> = all.iter().filter(|c| releases_here(c, start)).collect();
    if !releasing.is_empty() {
        same_release_json(&root, base)?;
    }
    let mut released = Vec::new();
    for cfg in releasing {
        if let Some(published) = check_release(cfg, base)? {
            released.push(format!(
                "{}release {published}: the bump its changes require, and published",
                who(cfg)
            ));
        }
    }
    if !released.is_empty() {
        for line in released {
            println!("{line}");
        }
        return Ok(());
    }

    // Otherwise every package whose code the change touches records what
    // changed in its own list. A path can belong to more than one: a crate
    // released on its own is also compiled into the workspace's binaries.
    let mut missing = Vec::new();
    for cfg in &all {
        let code: Vec<&str> = changed.lines().filter(|p| cfg.owns(p)).collect();
        let rel = cfg.unreleased_rel();
        let after = unreleased(cfg)?;
        let added = recorded_since(cfg, start)?;
        if !code.is_empty() && added == 0 {
            let flag = if several {
                format!(" --package {}", cfg.name)
            } else {
                String::new()
            };
            missing.push(format!(
                "{}this change touches {} but records no change in {rel}/; \
                 run `pubrel add{flag} CATEGORY \"what changed\"`",
                who(cfg),
                code.join(", ")
            ));
        } else if code.is_empty() {
            println!("{}ok: no code changed", who(cfg));
        } else {
            println!("{}ok: {added} change(s) recorded", who(cfg));
            if let Some(line) = check_api(cfg, &categories(&after))? {
                println!("{}ok: {line}", who(cfg));
            }
        }
    }
    if missing.is_empty() {
        Ok(())
    } else {
        Err(missing.join("\n"))
    }
}

/// Whether this branch changes `cfg`'s published identity from the one at
/// `start`, where it left its base: whether it is a release of `cfg`.
fn releases_here(cfg: &Config, start: &str) -> bool {
    let slug = format!("{}#identity", cfg.package);
    record::locked(at(cfg, start, &cfg.lock_rel()).as_deref(), &slug)
        != record::locked(lock_text(cfg).as_deref(), &slug)
}

/// Refuse a release whose `release.json` is not the base's, byte for byte.
fn same_release_json(root: &Path, base: &str) -> Result<(), String> {
    let now = std::fs::read_to_string(root.join("release.json"))
        .map_err(|e| format!("release.json: {e}"))?;
    let then = run("git", &["show", &format!("{base}:release.json")], root).ok();
    if then.as_deref() == Some(now.as_str()) {
        Ok(())
    } else {
        Err(format!(
            "a release pull request may not change release.json: the keys, the approver \
             it needs and the checks it records are read from {base}'s release.json. Change \
             release.json in a pull request of its own, then prepare the release again"
        ))
    }
}

/// The files of `cfg`'s unreleased directory at a git ref.
fn fragment_names_at(cfg: &Config, rev: &str) -> Result<Vec<String>, String> {
    let dir = format!("{}/", cfg.unreleased_rel());
    let listed = run(
        "git",
        &["ls-tree", "--name-only", rev, "--", &dir],
        &cfg.root,
    )?;
    Ok(listed
        .lines()
        .filter_map(|p| Some(Path::new(p).file_name()?.to_str()?.to_owned()))
        .collect())
}

/// How many changes this branch records that `start`, where it left its
/// base, does not: a file of the unreleased directory `start` lacks, or a
/// row of the pubrel 0.5 `unreleased.json` it lacks.
fn recorded_since(cfg: &Config, start: &str) -> Result<usize, String> {
    let before = fragment_names_at(cfg, start)?;
    let files = fragment_names(cfg)?
        .iter()
        .filter(|n| !before.contains(n))
        .count();
    let rel = cfg.legacy_rel();
    let old = record::changes(at(cfg, start, &rel).as_deref())?;
    let legacy = cfg.root.join(&rel);
    let rows = record::changes(std::fs::read_to_string(legacy).ok().as_deref())?
        .iter()
        .filter(|r| !old.contains(r))
        .count();
    Ok(files + rows)
}

/// Check `cfg`'s public API against its last release, if release.json asks
/// for that and there is a release to check against.
fn check_api(cfg: &Config, categories: &[&str]) -> Result<Option<String>, String> {
    if !cfg.semver_checks {
        return Ok(None);
    }
    match record::published_version(cfg, lock_text(cfg).as_deref())? {
        Some(baseline) => api::check(cfg, &baseline, categories).map(Some),
        None => Ok(Some(
            "API: not checked, as there is no earlier release to check it against".to_owned(),
        )),
    }
}

/// The claims a release of `cfg` must carry, signed: its identity, its
/// changes, and its security claim -- required when release.json declares
/// security checks, and checked whenever the lock records one for this
/// release. Its summary must be signed too, when it has one: the lock keeps
/// the last summary after a release without one, and that summary belongs
/// to an earlier release, signed when that one was.
fn record_parts(cfg: &Config, lock: Option<&str>) -> Vec<&'static str> {
    let mut parts = vec!["identity", "release"];
    // A release records its security claim when release.json declares
    // checks or someone approved it; whichever it is, the release's own is
    // checked like the rest, as it names the approver whose keys must have
    // signed.
    if !cfg.security.is_empty() || record::current_security(cfg, lock).is_some() {
        parts.push("security");
    }
    let summary = record::locked(lock, &format!("{}#summary", cfg.package));
    let version = record::published_version(cfg, lock).ok().flatten();
    if let (Some(cid), Some(version)) = (summary, version)
        && published::content_of(cfg, &cid)
            .is_some_and(|content| record::summarizes(cfg, &content, &version))
    {
        parts.push("summary");
    }
    parts
}

/// The claim the lock records as `cfg`'s `part` of the release it
/// publishes. A security claim must be that release's own: the lock keeps
/// an earlier release's after a release cut without one, and that claim
/// says nothing of this release.
fn part_cid(cfg: &Config, lock: Option<&str>, part: &str) -> Result<String, String> {
    if part == "security" {
        record::current_security(cfg, lock)
    } else {
        record::locked(lock, &format!("{}#{part}", cfg.package))
    }
    .ok_or_else(|| missing_part(cfg, part))
}

fn missing_part(cfg: &Config, part: &str) -> String {
    if part == "security" {
        format!(
            "release.json declares security checks, but the release of {} records none; \
             cut it with `pubrel prepare`, which runs them",
            cfg.name
        )
    } else {
        format!("the lock records no {}#{part}", cfg.package)
    }
}

/// Who approved the release the lock records: its security claim's one
/// `approved_by`. Refused when it names several, or none while
/// `release.json` sets `require-approver`.
fn approver_of(cfg: &Config, lock: Option<&str>) -> Result<Option<String>, String> {
    let approver = record::approved_by(cfg, lock)?;
    if cfg.require_approver && approver.is_none() {
        return Err(format!(
            "release.json sets `require-approver`, but the release of {} records no \
             approver; cut it with `pubrel prepare --approved-by LOGIN`",
            cfg.name
        ));
    }
    Ok(approver)
}

/// If this branch releases `cfg`, check the release and return its version:
/// signed by the package's key, exactly the bump its changes require, with
/// the manifest saying so and nothing left unreleased.
fn check_release(cfg: &Config, base: &str) -> Result<Option<Version>, String> {
    let rel = cfg.unreleased_rel();
    let base_lock = at(cfg, base, &cfg.lock_rel());
    let base_identity = record::locked(base_lock.as_deref(), &format!("{}#identity", cfg.package));
    let now_lock = lock_text(cfg);
    let now_identity = record::locked(now_lock.as_deref(), &format!("{}#identity", cfg.package));
    if now_identity == base_identity {
        return Ok(None);
    }
    let approver = approver_of(cfg, now_lock.as_deref())?;
    let signing = published::Signing {
        approved_by: approver.as_deref(),
    };
    for part in record_parts(cfg, now_lock.as_deref()) {
        let cid = part_cid(cfg, now_lock.as_deref(), part)?;
        published::require_signed(cfg, &cid, &signing)?;
    }
    // The release's own records name the commit it was cut from; any other
    // record it adds belongs to another attempt at a release.
    let identity = now_identity.as_deref().unwrap_or_default();
    if let Some(commit) = published::content_of(cfg, identity)
        .as_deref()
        .and_then(withdraw::commit_named)
    {
        let objects = cfg.corpus.join("objects");
        let added = run(
            "git",
            &[
                "diff",
                "--name-only",
                "--diff-filter=A",
                &format!("{base}...HEAD"),
                "--",
                &objects.to_string_lossy(),
            ],
            &cfg.root,
        )?;
        let cids: Vec<String> = added
            .lines()
            .filter_map(|p| Path::new(p).file_name()?.to_str()?.strip_suffix(".cbor"))
            .map(|stem| stem.replace('_', ":"))
            .collect();
        let strays = withdraw::strays(cids.iter().map(String::as_str), commit, |cid| {
            published::content_of(cfg, cid)
        });
        if !strays.is_empty() {
            return Err(format!(
                "this release also adds records of another attempt at a release:\n  {}\n\
                 Close it, run `pubrel withdraw PR` for that attempt's pull request, and \
                 prepare again",
                strays.join("\n  ")
            ));
        }
    }
    let previous = record::published_version(cfg, base_lock.as_deref())?;
    let published = record::published_version(cfg, now_lock.as_deref())?
        .ok_or("the package identity is recorded but states no version")?;
    let base_manifest = at(cfg, base, &cfg.manifest_rel())
        .ok_or("the manifest does not exist at the base")
        .and_then(|t| {
            manifest::read(&t, cfg.kind).map_err(|_| "the base manifest has no version")
        })?;
    let release = record::current_release(cfg, &published)?;
    let cats: Vec<&str> = release.rows.iter().map(|(c, _)| c.as_str()).collect();
    let expected = version::next(previous.clone(), base_manifest, &cats)?;
    if published != expected {
        return Err(format!(
            "the release states {published}, but its changes after {} make it {expected}",
            previous.map_or_else(|| "nothing".to_owned(), |p| p.to_string())
        ));
    }
    if cfg.semver_checks
        && let Some(previous) = &previous
    {
        println!("{}: {}", cfg.name, api::check(cfg, previous, &cats)?);
    }
    let manifest_now = cfg.manifest_version()?;
    if manifest_now != published {
        return Err(format!(
            "the release is {published}, but {} states {manifest_now}",
            cfg.manifest_rel()
        ));
    }
    if !unreleased(cfg)?.is_empty() {
        return Err(format!(
            "a release moves every unreleased change into the package publet, but {rel}/ \
             still records some: main gained changes after the release was cut. Close the \
             release, run `pubrel withdraw PR`, and prepare again from the current main"
        ));
    }
    // What a release recorded is read from its changelog, by people and by
    // the workflows that build it, so the file is held to the signed record.
    let held = std::fs::read_to_string(cfg.root.join(&cfg.changelog)).unwrap_or_default();
    if held != changelog_text(cfg)? {
        return Err(format!(
            "{} is not what the package publet gives: a changelog is a view of the signed \
             record. Run `pubrel changelog` and commit the file",
            cfg.changelog.display()
        ));
    }
    Ok(Some(published))
}

fn today() -> Result<String, String> {
    let out = run("date", &["-u", "+%Y-%m-%d"], Path::new("."))?;
    Ok(out.trim().to_owned())
}

/// A package `prepare` is releasing: its unreleased changes, the version
/// it was last released at, and the version they make.
struct Cut {
    cfg: Config,
    rows: Vec<Change>,
    previous: Option<Version>,
    release: Version,
}

/// The packages `prepare` releases: the one named (or the only one), or
/// with `every`, each package that has changes to release, in the order
/// that releases each after the packages it depends on.
fn to_release(
    all: &[Config],
    package: Option<&str>,
    every: bool,
    say: &dyn Fn(&str),
) -> Result<Vec<Cut>, String> {
    let chosen = if every {
        if package.is_some() {
            return Err(
                "prepare --all releases every package with changes; it takes no --package"
                    .to_owned(),
            );
        }
        all.to_vec()
    } else {
        vec![pick(all.to_vec(), package)?]
    };
    let mut cuts = Vec::new();
    let mut idle = Vec::new();
    for cfg in chosen {
        let rows = unreleased(&cfg)?;
        let previous = record::published_version(&cfg, lock_text(&cfg).as_deref())?;
        match version::next(
            previous.clone(),
            cfg.manifest_version()?,
            &categories(&rows),
        ) {
            Ok(release) => cuts.push(Cut {
                cfg,
                rows,
                previous,
                release,
            }),
            Err(why) if every => idle.push(format!("{}: {why}", cfg.name)),
            Err(why) => return Err(why),
        }
    }
    if cuts.is_empty() {
        return Err(format!(
            "no package has changes to release:\n  {}",
            idle.join("\n  ")
        ));
    }
    for line in &idle {
        say(line);
    }
    if cuts.len() < 2 {
        return Ok(cuts);
    }
    let root = cuts.first().map(|c| c.cfg.root.clone()).unwrap_or_default();
    let members = if all
        .iter()
        .any(|c| c.kind == Kind::CargoWorkspace || c.kind == Kind::CargoPackage)
    {
        order::members(&run(
            "cargo",
            &[
                "metadata",
                "--no-deps",
                "--format-version",
                "1",
                "--offline",
            ],
            &root,
        )?)?
    } else {
        Vec::new()
    };
    let names: Vec<String> = order::by_dependency(
        &cuts.iter().map(|c| &c.cfg).collect::<Vec<_>>(),
        all,
        &members,
    )?
    .into_iter()
    .map(|c| c.name.clone())
    .collect();
    let mut ordered = Vec::with_capacity(cuts.len());
    for name in names {
        if let Some(i) = cuts.iter().position(|c| c.cfg.name == name) {
            ordered.push(cuts.swap_remove(i));
        }
    }
    Ok(ordered)
}

/// What the checks found for one package's release: the API check's line,
/// if it ran, and the security record.
struct Checked {
    api: Option<String>,
    security: Vec<security::Row>,
}

/// The checks `prepare` runs on the tree it releases before it changes or
/// signs anything, and `ready` runs on its own: each package's API against
/// its last release, and the security checks `release.json` declares,
/// which `tree` sees as the release of that version. Every check runs, so
/// the failures list each one that failed.
fn run_checks(
    cuts: &[Cut],
    tree: &Path,
    say: &dyn Fn(&str),
) -> Result<Vec<Checked>, Vec<ready::Failure>> {
    let mut checked = Vec::with_capacity(cuts.len());
    let mut failures = Vec::new();
    for cut in cuts {
        let api = match check_api(&cut.cfg, &categories(&cut.rows)) {
            Ok(line) => line,
            Err(message) => {
                failures.push(ready::Failure::from_message(&message));
                None
            }
        };
        let security = security::run(
            &cut.cfg.security,
            tree,
            &cut.cfg.name,
            &cut.release.to_string(),
            say,
        )
        .unwrap_or_else(|failed| {
            failures.extend(failed);
            Vec::new()
        });
        checked.push(Checked { api, security });
    }
    if failures.is_empty() {
        Ok(checked)
    } else {
        Err(failures)
    }
}

/// `pubrel ready`: plan the release `prepare` would cut from the commit
/// checked out, and run every check it runs before it signs, with no key,
/// branch, push or publish. Prints the plan and its SHA-256, as JSON with
/// `json`, and fails with a line per reason it may not be cut.
fn ready(package: Option<&str>, every: bool, json: bool) -> Result<(), String> {
    let root = root()?;
    let say: &dyn Fn(&str) = if json { &say_err } else { &say_out };
    let mut failures = Vec::new();
    // The plan names a commit, so the checks must see that commit: what
    // git does not hold could change both, unseen.
    let changed = run("git", &["status", "--porcelain"], &root)?;
    if !changed.trim().is_empty() {
        let paths: Vec<&str> = changed.lines().filter_map(|l| l.get(3..)).collect();
        failures.push(ready::Failure {
            reason: format!(
                "the checkout has changes git does not hold ({}): ready checks a commit, so \
                 commit or stash them",
                paths.join(", ")
            ),
            detail: String::new(),
        });
    }
    let commit = run("git", &["rev-parse", "HEAD"], &root)?.trim().to_owned();
    let all = Config::read_all(&root)?;
    let cuts = match to_release(&all, package, every, say) {
        Ok(cuts) => cuts,
        Err(message) => {
            failures.push(ready::Failure::from_message(&message));
            Vec::new()
        }
    };
    // A release already cut, or being prepared, and not merged: another
    // would be refused by its claim, or release what it releases again.
    for cut in &cuts {
        match unfinished::open_releases(&root, &cut.cfg.tag_prefix) {
            Ok(open) => failures.extend(open.iter().map(|branch| ready::Failure {
                reason: format!(
                    "{} has a release open on origin, {branch}: merge its pull request, or \
                     close it and `pubrel withdraw PR`, first",
                    cut.cfg.name
                ),
                detail: String::new(),
            })),
            Err(e) => failures.push(ready::Failure {
                reason: format!("cannot ask origin for open releases of {}", cut.cfg.name),
                detail: e,
            }),
        }
    }
    let checked = run_checks(&cuts, &root, say).unwrap_or_else(|failed| {
        failures.extend(failed);
        Vec::new()
    });
    let plan = (!cuts.is_empty()).then(|| ready_plan(&cuts));
    let mut results = Vec::new();
    for (cut, checked) in cuts.iter().zip(&checked) {
        if let Some(line) = &checked.api {
            results.push(serde_json::json!({
                "package": cut.cfg.name, "kind": "api", "name": "API", "result": line,
            }));
        }
        for row in &checked.security {
            results.push(serde_json::json!({
                "package": cut.cfg.name, "kind": row.kind, "name": row.name,
                "command": row.command, "tool": row.tool, "result": row.result,
            }));
        }
    }
    if json {
        println!(
            "{}",
            serde_json::to_string_pretty(&ready::report(
                &commit,
                plan.as_ref(),
                &results,
                &failures
            ))
            .map_err(|e| e.to_string())?
        );
    } else if let Some(plan) = &plan {
        print!("{}", ready_text(&cuts, &commit, &results, plan));
    }
    if failures.is_empty() {
        return Ok(());
    }
    let mut lines = String::new();
    for failure in &failures {
        let _ = writeln!(lines, "not ready: {}", failure.reason);
        for line in failure.detail.lines() {
            let _ = writeln!(lines, "    {line}");
        }
    }
    Err(lines.trim_end().to_owned())
}

/// The plan of a release: for each package, in the order `prepare`
/// releases them, its versions, tag, summary, changes and the checks it
/// must pass. It holds neither the commit it is planned from nor anything
/// a check prints, so a commit that changes none of that, or running the
/// checks again, names the same plan. `ready` prints its SHA-256, and
/// `prepare --approved-plan` compares it with its own.
fn ready_plan(cuts: &[Cut]) -> serde_json::Value {
    let packages: Vec<serde_json::Value> = cuts
        .iter()
        .map(|cut| {
            let cfg = &cut.cfg;
            let mut checks: Vec<serde_json::Value> = Vec::new();
            if cfg.semver_checks {
                checks.push(serde_json::json!({"name": "API", "run": "cargo semver-checks"}));
            }
            for check in &cfg.security.checks {
                checks.push(serde_json::json!({"name": check.name, "run": check.run}));
            }
            serde_json::json!({
                "name": cfg.name,
                "package": cfg.package,
                "from": cut.previous.as_ref().map(ToString::to_string),
                "to": cut.release.to_string(),
                "tag": cfg.git_tag(&cut.release),
                "summary": unreleased_summary(cfg),
                "rows": cut.rows.iter()
                    .map(|r| serde_json::json!({"category": r.category, "change": r.change}))
                    .collect::<Vec<_>>(),
                "checks": checks,
            })
        })
        .collect();
    serde_json::Value::Array(packages)
}

/// The plan, what each check found, and the plan's SHA-256, as text.
fn ready_text(
    cuts: &[Cut],
    commit: &str,
    results: &[serde_json::Value],
    plan: &serde_json::Value,
) -> String {
    let mut text = String::new();
    for cut in cuts {
        let _ = writeln!(
            text,
            "{} {} -> {} ({}) from {}",
            cut.cfg.name,
            cut.previous
                .as_ref()
                .map_or_else(|| "(first release)".to_owned(), ToString::to_string),
            cut.release,
            cut.cfg.git_tag(&cut.release),
            commit.chars().take(12).collect::<String>()
        );
        for row in &cut.rows {
            let _ = writeln!(text, "  {}: {}", row.category, row.change);
        }
    }
    for r in results {
        let field = |k: &str| {
            r.get(k)
                .and_then(serde_json::Value::as_str)
                .unwrap_or_default()
        };
        let _ = writeln!(
            text,
            "{} {}: {}: {}",
            field("package"),
            field("kind"),
            field("name"),
            field("result")
        );
    }
    let _ = writeln!(text, "plan sha256: {}", ready::plan_sha256(plan));
    let _ = writeln!(text, "commit: {commit}");
    text
}

fn prepare(
    open_pr: bool,
    package: Option<&str>,
    every: bool,
    approval: &security::Approval,
) -> Result<(), String> {
    let mine = packages()?;
    let root = mine
        .first()
        .map(|c| c.root.clone())
        .ok_or("release.json lists no package")?;
    record::require_pub()?;
    run("git", &["fetch", "origin", "main"], &root)?;
    let base = run("git", &["rev-parse", "origin/main"], &root)?
        .trim()
        .to_owned();
    // The corpora main's release.json names, to link before anything is
    // planned: the plan is made in the worktree, from main, not here.
    let corpora = corpora_of(
        Config::parse_all(
            &root,
            &run("git", &["show", "origin/main:release.json"], &root)?,
            "origin/main:release.json",
        )?
        .iter(),
    );
    let token = unfinished::token();
    let mut made = unfinished::make(&root, &corpora, &base, &token)?;
    let outcome = cut_in(&root, package, every, &base, open_pr, approval, &mut made);
    let failed = outcome.is_err();
    let ended = unfinished::end(&root, &made, failed);
    match (outcome, ended) {
        (Ok(()), Ok(_)) => Ok(()),
        (Ok(()), Err(e)) => Err(format!("released, but its worktree was not removed: {e}")),
        (Err(failed), Ok(undone)) => Err(format!("{failed}\n{undone}")),
        (Err(failed), Err(e)) => Err(format!(
            "{failed}\nand undoing it failed too ({e}): `pubrel withdraw --unfinished`"
        )),
    }
}

/// An approved release is signed by the approver's own enrolled key: when
/// `release.json` enrols keys, the corpus's author -- the key `pub` signs
/// with -- must be one enrolled for `login`. A repository that enrols none
/// keeps signing with its one `key`.
fn approver_signs(cfg: &Config, login: &str) -> Result<(), String> {
    if cfg.keys.is_empty() {
        return Ok(());
    }
    let config = cfg.corpus_dir().join(".publet").join("config");
    let author = std::fs::read_to_string(&config)
        .ok()
        .and_then(|t| {
            t.lines()
                .find_map(|l| l.trim().strip_prefix("author=").map(str::to_owned))
        })
        .ok_or_else(|| {
            format!(
                "{} sets no `author=`, the key to sign with",
                config.display()
            )
        })?;
    if cfg.keys_of(login).contains(&author) {
        Ok(())
    } else {
        Err(format!(
            "{login} approved this release, but the corpus signs as {author}, which \
             release.json does not enrol for {login}"
        ))
    }
}

/// Whether `approval` may cut each of `cuts`: an approver's key must be the
/// corpus's author (see `approver_signs`), and a package that sets
/// `require-approver` needs an approver.
fn approval_fits(cuts: &[Cut], approval: &security::Approval) -> Result<(), String> {
    if let Some(given) = &approval.given {
        return cuts
            .iter()
            .try_for_each(|cut| approver_signs(&cut.cfg, &given.by));
    }
    match cuts.iter().find(|c| c.cfg.require_approver) {
        Some(cut) => Err(format!(
            "release.json sets `require-approver` for {}, so a release needs \
             `--approved-by LOGIN`",
            cut.cfg.name
        )),
        None => Ok(()),
    }
}

/// Cut the release in the prepare's worktree `tree`, detached at `base`:
/// the plan from main's tree, the release branch (refused if this clone
/// already has it), with `open_pr` its claim on `origin`, the checks, each
/// package's publet, the commit, and the push that replaces the claim and
/// the pull request. `progress` says what it made, for undoing it.
fn cut_in(
    root: &Path,
    package: Option<&str>,
    every: bool,
    base: &str,
    open_pr: bool,
    approval: &security::Approval,
    made: &mut unfinished::Prepared,
) -> Result<(), String> {
    let tree = &made.record.tree.clone();
    let all = Config::read_all(tree)?;
    let cuts = to_release(&all, package, every, &say_out)?;
    // An approved release is the plan approved, or none: a change that
    // landed on main after the approval would be released unapproved.
    if let Some(approved) = approval.plan() {
        let planned = ready::plan_sha256(&ready_plan(&cuts));
        if planned != approved {
            return Err(format!(
                "new changes landed after approval: the plan approved is {approved}, but \
                 origin/main ({}) plans {planned}. Run `pubrel ready` on main and approve \
                 the plan it prints",
                base.chars().take(12).collect::<String>()
            ));
        }
        println!("cutting the plan approved, {approved}");
    }
    approval_fits(&cuts, approval)?;
    let tags: Vec<String> = cuts.iter().map(|c| c.cfg.git_tag(&c.release)).collect();
    let branch = unfinished::release_branch(&tags);
    unfinished::refuse_existing(root, &branch)?;
    if open_pr {
        // The claim is pushed to origin, which may be public: it names no
        // host, only a token that tells one claim from another.
        let who = format!(
            "pubrel {}, token {}, pid {}, at {}",
            env!("CARGO_PKG_VERSION"),
            made.record.token,
            std::process::id(),
            run("date", &["-u", "+%Y-%m-%dT%H:%M:%SZ"], root)?.trim()
        );
        // Recorded before the push: a prepare killed during it still names
        // the branch and token its claim carries.
        made.record.branch = Some(branch.clone());
        made.save()?;
        made.record.claim = Some(unfinished::claim(root, &branch, &tags, base, &who)?);
        made.save()?;
    }
    made.record.branch = Some(branch.clone());
    run("git", &["switch", "-q", "-c", &branch], tree)?;
    made.record.created = true;
    made.save()?;
    // The checks run on the tree being released, before anything changes:
    // a release is cut only when every package's pass. A non-release pull
    // request has already checked the API, but main may have moved since.
    let checked = run_checks(&cuts, tree, &say_out).map_err(|f| ready::messages(&f))?;
    let mut security = Vec::with_capacity(cuts.len());
    for checked in checked {
        if let Some(line) = checked.api {
            println!("{line}");
        }
        let mut rows = checked.security;
        rows.extend(approval.rows(base));
        security.push(rows);
    }
    let date = today()?;
    for cut in &cuts {
        println!(
            "releasing {} {} -> {} from {}",
            cut.cfg.name,
            cut.previous
                .as_ref()
                .map_or_else(|| "(first release)".to_owned(), ToString::to_string),
            cut.release,
            base.chars().take(12).collect::<String>()
        );
    }
    println!("on {branch}, in a worktree of its own; a step that fails undoes this prepare");
    for (cut, security) in cuts.iter().zip(&security) {
        cut_one(cut, &all, &date, base, security)?;
    }
    run("git", &["add", "-A"], tree)?;
    // A release commits files, never a link: the worktree's links are
    // excluded by their exact paths, and this stops one that is not.
    let links = unfinished::staged_links(tree)?;
    if !links.is_empty() {
        return Err(format!(
            "the release would commit a link ({}): keep it out of git and prepare again",
            links.join(", ")
        ));
    }
    let what: Vec<String> = cuts
        .iter()
        .map(|c| format!("{} with {} {}", c.cfg.package, c.cfg.name, c.release))
        .collect();
    let message = format!(
        "Release {}\n\nPublishes {}.\n\n{}",
        tags.join(", "),
        what.join("; "),
        unfinished::tags_line(&tags)
    );
    run("git", &["commit", "-m", &message], tree)?;
    let Some(claim) = made.record.claim.clone() else {
        println!("committed on {branch}; push it and open a PR to release");
        return Ok(());
    };
    let lease = format!("--force-with-lease=refs/heads/{branch}:{claim}");
    run("git", &["push", "-u", &lease, "origin", &branch], tree)?;
    open_release_pr(&cuts, &tags, tree)
}

/// `pubrel withdraw --unfinished [BRANCH]`: what stopped prepares left,
/// cleared: of `branch`, or of every release branch one left.
fn withdraw_unfinished(branch: Option<&str>) -> Result<(), String> {
    let root = root()?;
    unfinished::withdraw(&root, branch).map(|line| println!("{line}"))
}

/// The corpus directories of `cfgs`, each once.
fn corpora_of<'a>(cfgs: impl Iterator<Item = &'a Config>) -> Vec<String> {
    let mut dirs: Vec<String> = cfgs.map(|c| c.corpus.display().to_string()).collect();
    dirs.sort();
    dirs.dedup();
    dirs
}

/// Open the pull request whose merge is the release: one package's notes,
/// or each package's under its name.
fn open_release_pr(cuts: &[Cut], tags: &[String], root: &Path) -> Result<(), String> {
    let body = match cuts {
        [cut] => notes(&cut.cfg, &cut.release)?,
        several => {
            let mut text = String::new();
            for cut in several {
                let _ = write!(
                    text,
                    "# {} {}\n\n{}\n",
                    cut.cfg.name,
                    cut.release,
                    notes(&cut.cfg, &cut.release)?
                );
            }
            text
        }
    };
    let pr = run(
        "gh",
        &[
            "pr",
            "create",
            "--base",
            "main",
            "--title",
            &unfinished::release_title(tags),
            "--body",
            &body,
        ],
        root,
    )?;
    print!("{pr}");
    Ok(())
}

/// Publish one package's release on the release branch: its package
/// publet's new version, its manifest and lockfile, and its changelog.
fn cut_one(
    cut: &Cut,
    all: &[Config],
    date: &str,
    head: &str,
    security: &[security::Row],
) -> Result<(), String> {
    let cfg = &cut.cfg;
    let brief = unreleased_summary(cfg);
    let source = record::package_source(
        cfg,
        &cut.release,
        date,
        head,
        &cut.rows,
        brief.as_deref(),
        security,
    );
    std::fs::create_dir_all(cfg.package_dir()).map_err(|e| e.to_string())?;
    std::fs::write(
        cfg.package_dir().join("publet.json"),
        serde_json::to_string_pretty(&source).map_err(|e| e.to_string())? + "\n",
    )
    .map_err(|e| e.to_string())?;
    clear_unreleased(cfg)?;
    set_versions(cfg, all, &cut.release)?;
    manifest::refresh_lock(&cfg.root, cfg.kind, &cfg.name, &cfg.manifest, &cut.release)?;
    record::run_pub(&cfg.corpus_dir(), &["build"])?;
    print!(
        "{}",
        record::run_pub(&cfg.corpus_dir(), &["publish", &cfg.package])?
    );
    exported_cleanly(cfg, head)?;
    write_changelog(cfg)
}

/// Delete what `cut` has moved into the package publet: each change's
/// file, the summary, and a pubrel 0.5 `unreleased.json`. A release pull
/// request only deletes them, so it conflicts with no pull request that
/// records a change.
fn clear_unreleased(cfg: &Config) -> Result<(), String> {
    let dir = cfg.root.join(cfg.unreleased_rel());
    let mut gone: Vec<std::path::PathBuf> = fragment_names(cfg)?
        .into_iter()
        .map(|n| dir.join(n))
        .collect();
    gone.push(cfg.root.join(cfg.summary_rel()));
    gone.push(cfg.root.join(cfg.legacy_rel()));
    for path in gone.iter().filter(|p| p.exists()) {
        std::fs::remove_file(path).map_err(|e| format!("{}: {e}", path.display()))?;
    }
    // Empty once its changes are released, unless it holds files of its own.
    let _ = std::fs::remove_dir(&dir);
    Ok(())
}

/// After `pub publish`: every claim this release records is in `objects/`,
/// and nothing exported records another attempt at a release. `pub`'s
/// store keeps the objects of a release that was cut but never merged,
/// and before 0.9 it exports them again unless they are withdrawn.
fn exported_cleanly(cfg: &Config, head: &str) -> Result<(), String> {
    let lock = lock_text(cfg);
    let mut own = Vec::new();
    for part in record_parts(cfg, lock.as_deref()) {
        let slug = format!("{}#{part}", cfg.package);
        let cid = part_cid(cfg, lock.as_deref(), part)?;
        own.push(cid.clone());
        if !published::held(cfg, &cid) {
            return Err(format!(
                "{slug} was published as {cid}, but it is not in objects/. It reproduces an \
                 object listed in {}/.draft-discards; remove that line and prepare again",
                cfg.corpus.display()
            ));
        }
    }
    let objects = cfg.corpus.join("objects");
    let new = run(
        "git",
        &[
            "ls-files",
            "--others",
            "--exclude-standard",
            "--",
            &objects.to_string_lossy(),
        ],
        &cfg.root,
    )?;
    let cids: Vec<String> = new
        .lines()
        .filter_map(|p| Path::new(p).file_name()?.to_str()?.strip_suffix(".cbor"))
        .map(|stem| stem.replace('_', ":"))
        .collect();
    // Records of this package and commit that this release did not make
    // are another attempt's at it, one that stopped: listed in .draft-discards, so pub
    // never exports them again, and the prepare (undone) is run again.
    let unfinished: Vec<String> = cids
        .iter()
        .filter(|cid| !own.contains(cid))
        .filter(|cid| {
            // This package's own: `prepare --all` cuts the others from the same commit.
            published::content_of(cfg, cid).is_some_and(|c| {
                c.starts_with(&format!("{} ", cfg.name)) && withdraw::commit_named(&c) == Some(head)
            })
        })
        .cloned()
        .collect();
    // Their signatures too: they sign those records, not this release's.
    let signatures: Vec<String> = cids
        .iter()
        .filter(|cid| {
            published::signature_target(cfg, cid).is_some_and(|t| unfinished.contains(&t))
        })
        .cloned()
        .collect();
    if !unfinished.is_empty() {
        let records = unfinished.len();
        let unfinished = [unfinished, signatures].concat();
        let listed = withdraw::discard(
            cfg,
            &format!("unfinished {}", &head[..12.min(head.len())]),
            &unfinished,
        )?;
        return Err(format!(
            "pub exported {records} record(s), with their signatures, of an unfinished attempt at \
             this release, from this commit; {listed}: prepare again"
        ));
    }
    let strays = withdraw::strays(cids.iter().map(String::as_str), head, |cid| {
        published::content_of(cfg, cid)
    });
    if strays.is_empty() {
        return Ok(());
    }
    Err(format!(
        "pub exported records of another attempt at a release, which its store still holds:\n  \
         {}\nUndo this attempt as shown above, then run `pubrel withdraw PR` for the release's \
         closed pull request (or its branch), and prepare again",
        strays.join("\n  ")
    ))
}

/// Set `cfg`'s manifest to `release`. Crates released with versions of
/// their own keep their pins through a workspace bump; releasing one of
/// them pins its new version in the workspace that depends on it: every
/// `cargo-workspace` package's manifest, and the repository's root
/// `Cargo.toml` too, which is the workspace where every package is a
/// `cargo-package` and none is the workspace itself.
fn set_versions(cfg: &Config, all: &[Config], release: &Version) -> Result<(), String> {
    let own: Vec<String> = all
        .iter()
        .filter(|o| o.name != cfg.name && o.kind == Kind::CargoPackage)
        .map(Config::manifest_dir)
        .collect();
    let manifest_path = cfg.root.join(&cfg.manifest);
    let text = std::fs::read_to_string(&manifest_path).map_err(|e| e.to_string())?;
    std::fs::write(
        &manifest_path,
        manifest::write(&text, cfg.kind, release, &own)?,
    )
    .map_err(|e| e.to_string())?;
    if cfg.kind == Kind::CargoPackage {
        let mut workspaces: Vec<std::path::PathBuf> = all
            .iter()
            .filter(|o| o.kind == Kind::CargoWorkspace)
            .map(|w| w.root.join(&w.manifest))
            .collect();
        let root = cfg.root.join("Cargo.toml");
        if root.is_file() && !workspaces.contains(&root) {
            workspaces.push(root);
        }
        for path in workspaces {
            let text = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
            if let Some(pinned) = manifest::pin(&text, &cfg.manifest_dir(), release)? {
                std::fs::write(&path, pinned).map_err(|e| e.to_string())?;
            }
        }
    }
    Ok(())
}

fn notes(cfg: &Config, release: &Version) -> Result<String, String> {
    let found = record::current_release(cfg, release)?;
    let mut text = record::section(&found);
    if let Some(install) = &cfg.install {
        let _ = write!(
            text,
            "Install:\n\n```\n{}\n```\n",
            install
                .replace("{tag}", &cfg.git_tag(release))
                .replace("{version}", &release.to_string())
        );
    }
    Ok(text)
}

fn changelog() -> Result<(), String> {
    for cfg in packages()? {
        write_changelog(&cfg)?;
    }
    Ok(())
}

/// A package's changelog as its package publet gives it.
fn changelog_text(cfg: &Config) -> Result<String, String> {
    let body: String = record::releases(cfg)?.iter().map(record::section).collect();
    Ok(format!(
        "# Changelog\n\nGenerated by `pubrel changelog` from the package publet `{}` [{}] in \
         `{}/`. Do not edit: each release is a published version of that publet, and this \
         file is a view of it.\n\n{body}",
        cfg.package,
        cfg.tag,
        cfg.corpus.display()
    ))
}

fn write_changelog(cfg: &Config) -> Result<(), String> {
    let text = changelog_text(cfg)?;
    let path = cfg.root.join(&cfg.changelog);
    std::fs::write(&path, text).map_err(|e| format!("{}: {e}", path.display()))?;
    println!("{} written", cfg.changelog.display());
    Ok(())
}

/// Tag every package whose release main now holds, or with `due` only print
/// the tags that would be made. One release pull request may release several
/// packages, so one failing does not stop the others: each is tried, and
/// every failure is reported.
fn tag(due: bool) -> Result<(), String> {
    let all = packages()?;
    let several = all.len() > 1;
    let one = |cfg: &Config| match untagged(cfg)? {
        Untagged::Due(release) if due => {
            println!("{}", release.tag);
            Ok(())
        }
        Untagged::Due(release) => tag_one(cfg, &release),
        Untagged::Nothing(_) if due => Ok(()),
        Untagged::Nothing(why) => {
            println!("{why}");
            Ok(())
        }
    };
    let failed: Vec<String> = all
        .iter()
        .filter_map(|cfg| {
            one(cfg).err().map(|e| {
                if several {
                    format!("{}: {e}", cfg.name)
                } else {
                    e
                }
            })
        })
        .collect();
    if failed.is_empty() {
        Ok(())
    } else {
        Err(failed.join("\n"))
    }
}

/// A release main holds that has no tag yet, with all its tag and GitHub
/// release say.
struct Release {
    version: Version,
    tag: String,
    annotation: String,
    commit: String,
    notes: String,
}

/// What `tag` has to do for one package.
enum Untagged {
    Due(Release),
    Nothing(String),
}

/// `cfg`'s manifest version, if it is published and untagged. Everything
/// that can keep it from being tagged is looked at here, before anything is
/// written, so `tag --due` fails wherever `tag` would.
fn untagged(cfg: &Config) -> Result<Untagged, String> {
    let version = cfg.manifest_version()?;
    let tag = cfg.git_tag(&version);
    if !run("git", &["tag", "-l", &tag], &cfg.root)?
        .trim()
        .is_empty()
    {
        return Ok(Untagged::Nothing(format!(
            "{tag} already exists; nothing to do"
        )));
    }
    let lock = lock_text(cfg);
    if record::published_version(cfg, lock.as_deref())?.as_ref() != Some(&version) {
        return Ok(Untagged::Nothing(format!(
            "{version} is not a published release of {}; nothing to tag",
            cfg.package
        )));
    }
    let identity =
        record::locked(lock.as_deref(), &format!("{}#identity", cfg.package)).unwrap_or_default();
    let release =
        record::locked(lock.as_deref(), &format!("{}#release", cfg.package)).unwrap_or_default();
    let approver = approver_of(cfg, lock.as_deref())?;
    let signing = published::Signing {
        approved_by: approver.as_deref(),
    };
    for part in record_parts(cfg, lock.as_deref()) {
        let cid = part_cid(cfg, lock.as_deref(), part)?;
        published::require_signed(cfg, &cid, &signing)?;
    }
    let annotation = format!(
        "{} {version}\n\npackage {} [{}]\nidentity {identity}\nrelease  {release}",
        cfg.name, cfg.package, cfg.tag
    );
    let commit = release_commit(cfg, &release)?;
    let notes = notes(cfg, &version)?;
    Ok(Untagged::Due(Release {
        version,
        tag,
        annotation,
        commit,
        notes,
    }))
}

/// Tag and release what `untagged` found.
fn tag_one(cfg: &Config, release: &Release) -> Result<(), String> {
    let Release {
        version,
        tag,
        annotation,
        commit,
        notes,
    } = release;
    match std::env::var("GITHUB_REPOSITORY") {
        Ok(repository) if !repository.is_empty() => {
            tag_through_api(cfg, &repository, tag, annotation, commit)?;
        }
        _ => {
            run(
                "git",
                &["tag", "-a", tag, "-m", annotation, commit],
                &cfg.root,
            )?;
            run("git", &["push", "origin", tag], &cfg.root)?;
        }
    }
    run(
        "gh",
        &[
            "release",
            "create",
            tag,
            "--title",
            &format!("{} {version}", cfg.name),
            "--notes",
            notes,
        ],
        &cfg.root,
    )?;
    println!("tagged and released {tag}");
    jsdelivr::refresh(&cfg.root, tag, version, &cfg.jsdelivr);
    Ok(())
}

/// The commit that released `release`: the oldest first-parent commit of HEAD
/// whose corpus lock first names that release record, which is the release
/// pull request's merge. Every later run of main, and a re-run of an old
/// one, tags the same commit, whatever HEAD the run checked out.
fn release_commit(cfg: &Config, release: &str) -> Result<String, String> {
    if release.is_empty() {
        return Err(format!(
            "not tagged: {} records no release of {}, so the commit that released it is unknown",
            cfg.lock_rel(),
            cfg.package
        ));
    }
    // A shallow checkout's oldest commit seems to add every file, the lock too.
    if run("git", &["rev-parse", "--is-shallow-repository"], &cfg.root)?.trim() == "true" {
        return Err(
            "not tagged: this checkout is shallow, so the commit that released it may be \
             missing; check out with fetch-depth: 0"
                .to_owned(),
        );
    }
    let found = run(
        "git",
        &[
            "log",
            "--first-parent",
            "--diff-merges=first-parent",
            "--no-patch",
            "--format=%H",
            &format!("-S{release}"),
            "--",
            &cfg.lock_rel(),
        ],
        &cfg.root,
    )?;
    // Oldest first-parent match: the commit that added it (a later one could only remove it).
    found.lines().last().map(str::to_owned).ok_or_else(|| {
        format!(
            "not tagged: no commit on main's first-parent history adds release {release} to {}; \
             a shallow checkout lacks it (check out with fetch-depth: 0)",
            cfg.lock_rel()
        )
    })
}

/// The annotated tag made with GitHub's REST API, at `commit`: the tag
/// object, then its ref. A ref made this way is no push, so a re-run at a
/// commit whose workflow files main has since changed still tags with a
/// token that may write contents alone.
fn tag_through_api(
    cfg: &Config,
    repository: &str,
    tag: &str,
    annotation: &str,
    commit: &str,
) -> Result<(), String> {
    let object = run(
        "gh",
        &[
            "api",
            &format!("repos/{repository}/git/tags"),
            "-f",
            &format!("tag={tag}"),
            "-f",
            &format!("message={annotation}"),
            "-f",
            &format!("object={commit}"),
            "-f",
            "type=commit",
            "--jq",
            ".sha",
        ],
        &cfg.root,
    )?;
    let object = object.trim();
    if object.len() != 40 || !object.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(format!(
            "not tagged: GitHub answered no tag object for {tag}: {object}"
        ));
    }
    run(
        "gh",
        &[
            "api",
            &format!("repos/{repository}/git/refs"),
            "-f",
            &format!("ref=refs/tags/{tag}"),
            "-f",
            &format!("sha={object}"),
            "--silent",
        ],
        &cfg.root,
    )?;
    Ok(())
}

/// `cargo publish` one crate's release, and only that: from a checkout with
/// nothing git does not hold, whose `HEAD` is the commit the manifest
/// version's tag names, of a version the package publet records as
/// released. A registry such as crates.io takes a version once, so a
/// publish from any other commit would put bytes under the version that
/// no signed release record describes.
fn publish(package: Option<&str>, dry_run: bool) -> Result<(), String> {
    let cfg = config(package)?;
    if cfg.kind != Kind::CargoPackage {
        return Err(format!(
            "pubrel publish publishes one crate, a `cargo-package` in release.json; {} is not one",
            cfg.name
        ));
    }
    let status = run("git", &["status", "--porcelain"], &cfg.root)?;
    if !status.trim().is_empty() {
        return Err(format!(
            "not published: this checkout has changes git does not hold, which cargo would \
             package too:\n{}",
            status.trim_end()
        ));
    }
    let version = cfg.manifest_version()?;
    let tag = cfg.git_tag(&version);
    let lock = lock_text(&cfg);
    if record::published_version(&cfg, lock.as_deref())?.as_ref() != Some(&version) {
        return Err(format!(
            "not published: {version}, the version {} states, is not a published release of {}",
            cfg.manifest.display(),
            cfg.package
        ));
    }
    let tagged = run(
        "git",
        &[
            "rev-parse",
            "--verify",
            "--quiet",
            &format!("refs/tags/{tag}^{{commit}}"),
        ],
        &cfg.root,
    )
    .map_err(|_| {
        format!(
            "not published: there is no tag {tag} here; `git fetch --tags origin`, \
             or wait for CI's `pubrel tag` to make it"
        )
    })?;
    let head = run("git", &["rev-parse", "HEAD"], &cfg.root)?;
    if tagged.trim() != head.trim() {
        return Err(format!(
            "not published: HEAD is {}, and {tag} is {}; `git switch --detach {tag}` and run \
             it again",
            head.trim(),
            tagged.trim()
        ));
    }
    // The tag CI made is the one on origin: a local tag of the same name
    // that names another commit is not the release.
    let remote = run(
        "git",
        &[
            "ls-remote",
            "--tags",
            "origin",
            &format!("refs/tags/{tag}^{{}}"),
            &format!("refs/tags/{tag}"),
        ],
        &cfg.root,
    )?;
    let on_origin =
        remote
            .lines()
            .filter_map(|l| l.split_once('\t'))
            .fold(None, |found, (sha, name)| {
                if name.ends_with("^{}") || found.is_none() {
                    Some(sha.to_owned())
                } else {
                    found
                }
            });
    match on_origin {
        Some(sha) if sha == head.trim() => {}
        Some(sha) => {
            return Err(format!(
                "not published: {tag} on origin is {sha}, and here it is {}; \
                 `git fetch --tags --force origin` and run it again",
                head.trim()
            ));
        }
        None => {
            return Err(format!(
                "not published: origin has no tag {tag}; wait for CI's `pubrel tag` to make it"
            ));
        }
    }
    let manifest = cfg.manifest.to_string_lossy().into_owned();
    let mut args = vec!["publish", "--locked", "--manifest-path", manifest.as_str()];
    if dry_run {
        args.push("--dry-run");
    }
    println!("{} {version} from {tag} ({})", cfg.name, head.trim());
    print!("{}", run("cargo", &args, &cfg.root)?);
    println!(
        "{} {version}: cargo publish{} succeeded",
        cfg.name,
        if dry_run { " --dry-run" } else { "" }
    );
    Ok(())
}
