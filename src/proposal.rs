//! `pubrel propose`: what a branch moved, read from git, pubdep and cargo,
//! given to [`crate::propose`], and what that says printed or written.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::manifest::Kind;
use crate::order::{self, Member};
use crate::propose::{self, Lower, Moved, Note, Other, Package, Proposal, Question, Waiting};
use crate::record::{self, Calculated, Change, Config, Origin};
use crate::withdraw::git;
use crate::{api, at, fragment_names, fragment_names_at, lock_text, packages, record_change, run};

/// How `propose` was asked.
pub struct Flags {
    /// Record the calculated notes.
    pub write: bool,
    /// Print JSON.
    pub json: bool,
    /// Name the answers a rule was shown with, from a traced run's links.
    pub links: bool,
}

/// What the branch changed, the same for every package.
struct Branch {
    /// The commit HEAD left the base at.
    base: String,
    /// Every changed file, committed or not, from the root.
    changed: Vec<String>,
    /// The workspace's crates.
    members: Vec<Member>,
    /// What moved in each crate since the base.
    moved: Vec<Moved>,
    /// `Cargo.lock` at the base, and now.
    locks: Option<(String, String)>,
    /// What moved since a release's tag, by tag: a run each, when asked for.
    since: RefCell<BTreeMap<String, Result<Vec<Moved>, String>>>,
}

/// What was worked out for one package.
struct Done<'a> {
    cfg: &'a Config,
    waiting: Vec<Waiting>,
    proposal: Proposal,
}

/// `pubrel propose BASE`: the packages this branch moves something in, or
/// the one named, each with its calculated notes and its questions.
pub fn command(base: &str, package: Option<&str>, show: &Flags) -> Result<(), String> {
    let all = packages()?;
    if let Some(name) = package
        && !all.iter().any(|cfg| cfg.name == name)
    {
        return Err(format!("release.json lists no package {name}"));
    }
    let root = &all.first().ok_or("release.json lists no package")?.root;
    let (known, unknown): (Vec<&Config>, Vec<&Config>) =
        all.iter().partition(|cfg| cfg.kind == Kind::CargoPackage);
    let mut done: Vec<Done> = Vec::new();
    let changed = changed(root, base)?;
    if !known.is_empty() {
        let branch = Branch::read(root, changed.clone(), show.links)?;
        // Lower crates first: what they come to is part of what's above them.
        for cfg in order::by_dependency(&known, &all, &branch.members)? {
            let found = branch.package(cfg, &done)?;
            done.push(found);
        }
    }
    let wanted = |cfg: &Config| package.is_none_or(|name| cfg.name == name);
    done.retain(|one| {
        let none = one.proposal == Proposal::default() && kept(one).next().is_none();
        wanted(one.cfg) && !none
    });
    let unknown: Vec<&str> = unknown
        .into_iter()
        .filter(|cfg| wanted(cfg) && changed.1.iter().any(|p| cfg.owns(p)))
        .map(|cfg| cfg.name.as_str())
        .collect();
    if show.write {
        for one in &done {
            settle(one)?;
        }
    }
    if show.json {
        println!("{:#}", as_json(&done, &unknown));
    } else {
        print(&done, &unknown, show.write, all.len() > 1);
    }
    Ok(())
}

/// The commit HEAD left `base` at, and every file changed since, committed
/// or not.
fn changed(root: &Path, base: &str) -> Result<(String, Vec<String>), String> {
    let git = |args: &[&str]| run("git", args, root);
    let base = git(&["merge-base", base, "HEAD"])?.trim().to_owned();
    // Unquoted and one to a NUL, so that a name is read as it is.
    let mut paths = git(&["diff", "--name-only", "--no-renames", "-z", &base])?;
    paths += &git(&["ls-files", "--others", "--exclude-standard", "-z"])?;
    let paths: BTreeSet<&str> = paths.split('\0').filter(|p| !p.is_empty()).collect();
    Ok((base, paths.into_iter().map(str::to_owned).collect()))
}

/// What `pubdep classify` says moved since a commit or a tag, and with `links`,
/// which answers the scenarios of each rule that moved ran on.
fn classify(root: &Path, since: &str, links: bool) -> Result<Vec<Moved>, String> {
    let own = root.join(".venv/bin/pubdep");
    let pubdep = if own.exists() {
        own.to_string_lossy().into_owned()
    } else {
        "pubdep".to_owned()
    };
    let mut args = vec!["classify", since, "--json"];
    if links {
        args.push("--links");
    }
    propose::read(&run(&pubdep, &args, root)?)
}

impl Branch {
    fn read(
        root: &Path,
        (base, changed): (String, Vec<String>),
        links: bool,
    ) -> Result<Self, String> {
        let metadata = run(
            "cargo",
            &[
                "metadata",
                "--no-deps",
                "--format-version",
                "1",
                "--offline",
            ],
            root,
        )?;
        let locks = changed
            .iter()
            .any(|p| p == "Cargo.lock")
            .then(|| {
                let before = run("git", &["show", &format!("{base}:Cargo.lock")], root).ok()?;
                Some((
                    before,
                    std::fs::read_to_string(root.join("Cargo.lock")).ok()?,
                ))
            })
            .flatten();
        Ok(Self {
            members: order::members(&metadata)?,
            moved: classify(root, &base, links)?,
            base,
            changed,
            locks,
            since: RefCell::default(),
        })
    }

    fn package<'a>(&self, cfg: &'a Config, lower: &[Done]) -> Result<Done<'a>, String> {
        let name = cfg.crate_name()?;
        let row = |of: &[Moved]| of.iter().find(|m| m.cublet == name).cloned();
        let since_base = row(&self.moved);
        let named = since_base
            .as_ref()
            .is_some_and(|m| !(m.lost.is_empty() && m.gained.is_empty()));
        let since_release = if named {
            self.since_release(cfg).map(|all| {
                // Nothing moved since the release: this branch put it back.
                row(&all).unwrap_or_default()
            })
        } else {
            Ok(Moved::default())
        };
        let waiting = self.waiting(cfg)?;
        let dir = cfg.root.join(cfg.manifest_dir());
        let (library, program) = builds(&dir)?;
        let package = Package {
            library,
            program,
            others: self.others(cfg)?,
            lower: self.lower(&name, lower)?,
            since_base,
            since_release,
            outside: self.outside(cfg, &name, library, program)?,
            waiting,
        };
        let proposal = propose::propose(&package, |categories| {
            if !cfg.semver_checks {
                return Err(
                    "release.json doesn't set `semver-checks` for it, and pubdep can't see \
                     every break"
                        .to_owned(),
                );
            }
            let baseline = record::published_version(cfg, lock_text(cfg).as_deref())?
                .ok_or("it has no release yet")?;
            api::check(cfg, &baseline, categories).map(|_| ())
        });
        Ok(Done {
            cfg,
            waiting: package.waiting,
            proposal,
        })
    }

    fn since_release(&self, cfg: &Config) -> Result<Vec<Moved>, String> {
        let last = record::published_version(cfg, lock_text(cfg).as_deref())?
            .ok_or("it has no release yet")?;
        let tag = cfg.git_tag(&last);
        self.since
            .borrow_mut()
            .entry(tag.clone())
            .or_insert_with(|| classify(&cfg.root, &tag, false))
            .clone()
    }

    /// The notes waiting, and which of them this branch adds.
    fn waiting(&self, cfg: &Config) -> Result<Vec<Waiting>, String> {
        let before = fragment_names_at(cfg, &self.base)?;
        let dir = cfg.unreleased_rel();
        fragment_names(cfg)?
            .into_iter()
            .map(|file| {
                let path = format!("{dir}/{file}");
                let text = std::fs::read_to_string(cfg.root.join(&path))
                    .map_err(|e| format!("{path}: {e}"))?;
                Ok(Waiting {
                    change: record::change(&text, &path)?,
                    origin: record::origin(&text),
                    mine: !before.contains(&file),
                    file,
                })
            })
            .collect()
    }

    /// The changed files of a crate, but for its SPEC.
    fn others(&self, cfg: &Config) -> Result<Vec<Other>, String> {
        let dir = PathBuf::from(cfg.manifest_dir());
        let manifest = dir.join("Cargo.toml");
        let read = |path: &Path| {
            std::fs::read_to_string(cfg.root.join(path))
                .map_err(|e| format!("{}: {e}", path.display()))
        };
        let now = read(&manifest)?;
        let spec = propose::spec(&now);
        let workspace = Path::new("Cargo.toml");
        // pubdep says nothing of a crate that the workspace leaves out, nor of
        // any beside a Python package: that is no word on whether one moved.
        let name = cfg.crate_name()?;
        let compared = self.members.iter().any(|m| m.name == name)
            && !cfg.root.join("pyproject.toml").exists();
        let mut out = Vec::new();
        for changed in &self.changed {
            let path = Path::new(changed);
            let own = cfg.owns(changed);
            if path == manifest || path == workspace {
                // One that came has no keys to compare: pubdep calls the crate new.
                let Some(before) = at(cfg, &self.base, changed) else {
                    continue;
                };
                let mut keys = propose::manifest_keys(&before, &read(path)?)?;
                if path != manifest && !own {
                    keys = propose::inherited(keys, &now);
                }
                if own || !keys.is_empty() {
                    out.push(Other {
                        path: changed.clone(),
                        quiet: keys.is_empty(),
                        what: keys.join(", "),
                    });
                }
                continue;
            }
            // Of what is outside the crate's folder, `include` says nothing.
            let inside = path.strip_prefix(&dir).ok();
            let is_spec = inside.is_some() && inside == spec.as_deref().map(Path::new);
            // What pubdep reads. It leaves out comments, so it may find nothing in one that changed.
            let source = inside.is_some_and(|inside| {
                inside == Path::new("build.rs")
                    || (inside.starts_with("src") && inside.extension().is_some_and(|e| e == "rs"))
            });
            // Written from what is asked about already.
            let made =
                path.file_name().is_some_and(|n| n == "cublets.json") || path == cfg.changelog;
            if !own || is_spec || made || changed == "Cargo.lock" {
                continue;
            }
            let quiet = (source && compared)
                || propose::quiet_path(inside.unwrap_or(path))
                || inside.is_some_and(|inside| propose::left_out(&now, inside))
                || (inside.is_some_and(|inside| propose::only_read(inside, []))
                    && self.reworded(cfg, changed)?);
            out.push(Other {
                path: changed.clone(),
                what: String::new(),
                quiet,
            });
        }
        Ok(out)
    }

    /// Whether a page of a crate was there before and still is, and no code of
    /// the repository takes it in. One that came or went is for a person to
    /// name: a crate that ships its docs at last is a fix to who reads them.
    fn reworded(&self, cfg: &Config, page: &str) -> Result<bool, String> {
        if at(cfg, &self.base, page).is_none() || !cfg.root.join(page).is_file() {
            return Ok(false);
        }
        let listed = git(&cfg.root, &["ls-files", "-z", "--", "*.rs"])?;
        let mut sources = Vec::new();
        for path in listed.split_terminator('\0').map(Path::new) {
            let file = cfg.root.join(path);
            // git lists a file until its removal is staged.
            if !propose::quiet_path(path) && file.exists() {
                let read = std::fs::read_to_string(file);
                sources.push(read.map_err(|e| format!("{}: {e}", path.display()))?);
            }
        }
        let dir = cfg.manifest_dir();
        let page = Path::new(page);
        let page = page.strip_prefix(dir).unwrap_or(page);
        Ok(propose::only_read(page, sources.iter().map(String::as_str)))
    }

    /// The dependencies from outside that moved for a crate's users. A lock
    /// is a program's: a library's users have one of their own.
    fn outside(
        &self,
        cfg: &Config,
        name: &str,
        library: bool,
        program: bool,
    ) -> Result<Vec<String>, String> {
        let mut out = match &self.locks {
            Some((before, now)) if program => {
                propose::outside(before, now, &self.built_with(name))?
            }
            _ => Vec::new(),
        };
        if !library {
            return Ok(out);
        }
        let manifest = Path::new(&cfg.manifest_dir()).join("Cargo.toml");
        let paths = [
            manifest.to_string_lossy().into_owned(),
            "Cargo.toml".to_owned(),
        ];
        if !paths.iter().any(|p| self.changed.contains(p)) {
            return Ok(out);
        }
        let before = paths
            .each_ref()
            .map(|p| at(cfg, &self.base, p).unwrap_or_default());
        let now = paths
            .each_ref()
            .map(|p| std::fs::read_to_string(cfg.root.join(p)).unwrap_or_default());
        out.extend(propose::asked(
            before.each_ref().map(String::as_str),
            now.each_ref().map(String::as_str),
        )?);
        Ok(out)
    }

    /// The workspace's crates that `name` is built with, near or far, itself
    /// too, and what each uses to build.
    fn built_with(&self, name: &str) -> BTreeMap<&str, &BTreeSet<String>> {
        let mut out = BTreeMap::new();
        let mut next = vec![name];
        while let Some(one) = next.pop() {
            for member in self.members.iter().filter(|m| m.name == one) {
                if out
                    .insert(member.name.as_str(), &member.depends_on)
                    .is_none()
                {
                    next.extend(member.depends_on.iter().map(String::as_str));
                }
            }
        }
        out
    }

    /// The crates `name` is built on, near or far, whose own code moved.
    fn lower(&self, name: &str, done: &[Done]) -> Result<Vec<Lower>, String> {
        let built = self.built_with(name);
        let mut out = Vec::new();
        for moved in &self.moved {
            let one = moved.cublet.as_str();
            if moved.code != "own" || one == name || !built.contains_key(one) {
                continue;
            }
            let mut lower = Lower {
                name: moved.cublet.clone(),
                notes: Vec::new(),
                open: true, // a crate no package releases on its own has no notes to go by
            };
            for one in done {
                if one.cfg.crate_name()? == moved.cublet {
                    lower.open = !one.proposal.questions.is_empty();
                    lower.notes = one
                        .proposal
                        .notes
                        .iter()
                        .map(|n| n.change.clone())
                        .collect();
                    lower.notes.extend(kept(one).map(|w| w.change.clone()));
                }
            }
            out.push(lower);
        }
        Ok(out)
    }
}

/// The notes this branch adds that a person wrote.
fn kept<'a>(one: &'a Done) -> impl Iterator<Item = &'a Waiting> {
    one.waiting
        .iter()
        .filter(|w| w.mine && w.calculated().is_none())
}

/// Whether other crates can use the crate in `dir`, and whether it builds a
/// program.
fn builds(dir: &Path) -> Result<(bool, bool), String> {
    let path = dir.join("Cargo.toml");
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let library = dir.join("src/lib.rs").exists() || propose::names_library(&text);
    Ok((library, propose::builds_program(dir, &text)))
}

/// Write the settled notes: a calculated one this branch added is replaced
/// or removed where something else is calculated now, and one a person wrote
/// or rewrote is left alone.
fn settle(one: &Done) -> Result<(), String> {
    let mut new: Vec<&Note> = one.proposal.notes.iter().collect();
    let dir = one.cfg.root.join(one.cfg.unreleased_rel());
    for waiting in &one.waiting {
        let Some(from) = waiting.calculated() else {
            continue;
        };
        let path = dir.join(&waiting.file);
        let Some(at) = new.iter().position(|n| n.from == from) else {
            std::fs::remove_file(&path).map_err(|e| format!("{}: {e}", path.display()))?;
            continue;
        };
        let note = new.remove(at);
        if note.change != waiting.change {
            record::write_change(&path, &note.change, &origin(note))?;
        }
    }
    for note in new {
        record_change(one.cfg, &note.change, &origin(note))?;
    }
    Ok(())
}

fn origin(note: &Note) -> Origin {
    Origin {
        answers: Vec::new(),
        calculated: Some(Calculated {
            from: note.from.clone(),
            change: note.change.clone(),
        }),
    }
}

fn as_json(done: &[Done], unknown: &[&str]) -> Value {
    let said = |change: &Change| json!({"category": change.category, "change": change.change});
    let packages: Vec<Value> = done
        .iter()
        .map(|one| {
            let notes = one.proposal.notes.iter();
            let questions = one.proposal.questions.iter();
            json!({
                "package": one.cfg.name,
                "notes": notes.map(|n| {
                    json!({"from": n.from, "category": n.change.category, "change": n.change.change})
                }).collect::<Vec<_>>(),
                "questions": questions.map(|q| {
                    json!({
                        "name": q.name, "ask": q.ask, "suggest": q.suggest.as_ref().map(said),
                        "tested": q.tested.iter()
                            .map(|t| json!({"scenario": t.scenario, "on": t.on}))
                            .collect::<Vec<_>>(),
                    })
                }).collect::<Vec<_>>(),
                "written": kept(one).map(|w| {
                    let mut row = said(&w.change);
                    row["answers"] = json!(w.origin.answers);
                    row
                }).collect::<Vec<_>>(),
            })
        })
        .collect();
    json!({"packages": packages, "not_calculated": unknown})
}

fn print(done: &[Done], unknown: &[&str], write: bool, several: bool) {
    if done.is_empty() && unknown.is_empty() {
        println!("nothing to record");
    }
    for one in done {
        let only_shared = one.proposal.notes.is_empty()
            && kept(one).next().is_none()
            && own(one).next().is_none();
        if only_shared {
            continue;
        }
        println!("{}:", one.cfg.name);
        let verb = if write { "recorded" } else { "calculated" };
        for note in &one.proposal.notes {
            println!("  {verb} {}: {}", note.change.category, note.change.change);
        }
        for waiting in kept(one) {
            println!(
                "  written {}: {}",
                waiting.change.category, waiting.change.change
            );
        }
        for question in own(one) {
            ask(question, &one.cfg.name, several);
        }
    }
    for (question, names) in shared(done) {
        println!("{}:", names.join(", "));
        ask(question, &names.join(","), several);
        if names.len() > 1 && question.suggest.is_some() {
            println!("    a package with another answer gets it alone, with its own --package");
        }
    }
    for name in unknown {
        println!("{name}: not calculated, as it is no cargo package of its own");
    }
}

/// The questions about the package's own code, files and exports. Two packages may be
/// asked the same words, and still each needs an answer of its own.
fn own<'a>(one: &'a Done) -> impl Iterator<Item = &'a Question> {
    one.proposal.questions.iter().filter(|q| !q.shared)
}

/// The questions about what lies below a package, each once, with every
/// package it is asked of: one move below is one thing to find out.
fn shared<'a>(done: &'a [Done]) -> Vec<(&'a Question, Vec<&'a str>)> {
    let mut all: Vec<(&Question, Vec<&str>)> = Vec::new();
    for one in done {
        for question in one.proposal.questions.iter().filter(|q| q.shared) {
            match all.iter_mut().find(|(q, _)| *q == question) {
                Some((_, names)) => names.push(&one.cfg.name),
                None => all.push((question, vec![&one.cfg.name])),
            }
        }
    }
    all
}

/// Print a question, and the command that answers it for `packages`.
fn ask(question: &Question, packages: &str, several: bool) {
    println!("  asks {}: {}", question.name, question.ask);
    for one in &question.tested {
        println!("    tested on: {} ({})", one.scenario, one.on.join("; "));
    }
    if let Some(suggest) = &question.suggest {
        let add = answer(packages, &question.name, suggest, several);
        println!("    for example: {add}");
    } else if question.name == "code" {
        let blank = Change {
            category: "CATEGORY".to_owned(),
            change: "WHAT IT DOES NOW".to_owned(),
        };
        let add = answer(packages, &question.name, &blank, several);
        println!("    answer with: {add}");
        println!("    the category is internal only if it does all that it did, and no more");
    }
}

/// The command that answers a question with what it suggests.
fn answer(packages: &str, name: &str, suggest: &Change, several: bool) -> String {
    let package = if several {
        format!(" --package {packages}")
    } else {
        String::new()
    };
    format!(
        "pubrel add{package} --answers {} {} {}",
        shell(name),
        suggest.category,
        shell(&suggest.change)
    )
}

/// One word of a shell's command, whatever is in it.
fn shell(text: &str) -> String {
    let plain = |c: char| c.is_ascii_alphanumeric() || "-_./:".contains(c);
    if !text.is_empty() && text.chars().all(plain) {
        text.to_owned()
    } else {
        format!("'{}'", text.replace('\'', "'\\''"))
    }
}
