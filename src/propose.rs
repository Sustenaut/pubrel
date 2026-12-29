//! The change notes that can be calculated, and the questions that can't.
//!
//! `pubdep classify` says what moved in a crate. This turns that into notes
//! for the crate's unreleased directory, by two principles:
//!
//! - A settled note never claims less than what happened, and never more.
//!   Where the code can't say which of two things happened, it is a question.
//! - What a change is called is measured against the crate's last release.
//!   What moved is measured against the base of the pull request. A name
//!   counts as gained or lost only when both comparisons say so.
//!
//! So a name that came or went gives a note, and code that moved beside it
//! still gives a question. Each question has a name, and stays open until a
//! note this branch adds answers it by that name.
//!
//! Everything here is a function of what it is given: running pubdep, git
//! and cargo is `main.rs`'s.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::Path;

use serde_json::Value;

use crate::record::{Change, Origin};

/// What `pubdep classify --json` says moved in one crate.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Moved {
    /// The crate.
    pub cublet: String,
    /// `own`, `below` (only what it uses) or `same`.
    pub code: String,
    /// Whether its SPEC or its tier moved.
    pub contract: bool,
    /// The lines its interface lost, and `new: LINE` for a new one that breaks.
    pub lost: Vec<String>,
    /// The lines its interface gained.
    pub gained: Vec<String>,
    /// The rules that moved.
    pub rules: Vec<Rule>,
}

/// A rule that moved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rule {
    /// Its id.
    pub id: String,
    /// Its sentence.
    pub says: String,
    /// `added`, `changed` or `gone`.
    pub moved: String,
    /// Its scenarios that ran on a server's answers: none when pubdep was not
    /// asked, or named none, or when a proof holds the rule for every case.
    pub tested: Vec<Tested>,
    /// What holds it further than its scenarios do, in words: the theorems
    /// that prove it or the properties that check it, each of a model and not
    /// of the code, and what it takes for granted.
    pub held: Option<String>,
    /// Those of them that state something else than they did.
    pub restated: Vec<String>,
    /// The theorems and properties that held it and no longer do.
    pub dropped: Vec<String>,
}

/// A scenario that ran on an answer kept of a server, or on a fault.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tested {
    /// The scenario.
    pub scenario: String,
    /// When its answers were recorded, and the faults its calls met.
    pub on: Vec<String>,
}

/// Read what `pubdep classify --json` printed.
///
/// # Errors
///
/// Returns a message if the text is not the JSON pubdep writes from the
/// release that names what an interface gained.
pub fn read(text: &str) -> Result<Vec<Moved>, String> {
    let bad = |what: &str| format!("pubdep classify: {what}");
    let json: Value = serde_json::from_str(text).map_err(|e| bad(&e.to_string()))?;
    json.as_array()
        .ok_or_else(|| bad("not a list"))?
        .iter()
        .map(|one| {
            let text = |of: &Value, key: &str| {
                of.get(key)
                    .and_then(Value::as_str)
                    .map(str::to_owned)
                    .ok_or_else(|| bad(&format!("no `{key}`; is pubdep too old?")))
            };
            let lines = |key: &str| -> Result<Vec<String>, String> {
                Ok(list(one, key)?
                    .iter()
                    .filter_map(|line| line.as_str().map(str::to_owned))
                    .collect())
            };
            Ok(Moved {
                cublet: text(one, "cublet")?,
                code: text(one, "code")?,
                contract: one.get("contract").and_then(Value::as_bool) == Some(true),
                lost: lines("lost")?,
                gained: lines("gained")?,
                rules: list(one, "promises")?
                    .iter()
                    .map(|rule| {
                        Ok(Rule {
                            id: text(rule, "rule")?,
                            says: text(rule, "says")?,
                            moved: text(rule, "moved")?,
                            tested: tested(rule),
                            held: held(rule),
                            restated: words(rule, "restated"),
                            dropped: words(rule, "dropped"),
                        })
                    })
                    .collect::<Result<_, String>>()?,
            })
        })
        .collect()
}

/// The scenarios of a rule that ran on an answer kept of a server, or on a
/// fault, each as often as it differs. One that names neither may have run on
/// a fake service, so nothing is said of it, nor of a rule with none that does.
fn tested(rule: &Value) -> Vec<Tested> {
    let mut found: Vec<Tested> = Vec::new();
    if word(rule, "known") != "shown" {
        return found;
    }
    for one in rule["answers"].as_array().into_iter().flatten() {
        let mut on = Vec::new();
        if let Some(replays) = one.get("replays") {
            on.push(if word(replays, "source") == "written" {
                "written by hand".to_owned()
            } else {
                let day = word(replays, "at").split('T').next().unwrap_or_default();
                format!("recorded {day}")
            });
        }
        on.extend(one["faults"].as_array().into_iter().flatten().map(fault));
        let row = Tested {
            scenario: word(one, "scenario").to_owned(),
            on,
        };
        if !row.on.is_empty() && !found.contains(&row) {
            found.push(row);
        }
    }
    found
}

/// What holds a rule for more than the cases its scenarios name.
fn held(rule: &Value) -> Option<String> {
    let how = match word(rule, "known") {
        "proved" => "Proved of a model in Lean",
        "checked" => "Checked in a Quint model",
        _ => return None,
    };
    let by = words(rule, "by");
    if by.is_empty() {
        return None;
    }
    let mut held = format!("{how}: {}", quoted(by.iter().map(String::as_str)));
    let assumes = word(rule, "assumes").trim_end_matches('.');
    if !assumes.is_empty() {
        let _ = write!(held, ", assuming that {assumes}");
    }
    Some(held)
}

fn words(of: &Value, key: &str) -> Vec<String> {
    let all = of[key].as_array().into_iter().flatten();
    all.filter_map(Value::as_str).map(str::to_owned).collect()
}

fn word<'a>(of: &'a Value, key: &str) -> &'a str {
    of[key].as_str().unwrap_or_default()
}

/// A fault that a call met, in words. The effects are those of integrations'
/// `Faulty`.
fn fault(of: &Value) -> String {
    let on = word(of, "on");
    let effect = word(of, "effect");
    let said = match effect.split(' ').next().unwrap_or_default() {
        "no-answer" => format!("no answer from {on}"),
        "slow" => format!("a slow answer from {on}"),
        "malformed" => format!("an answer from {on} that can't be read"),
        "timeout" => format!("{on} did not finish in time"),
        "not-installed" => format!("{on} not installed"),
        _ => format!("{effect} from {on}"),
    };
    let nth = word(of, "nth");
    match nth.split_once(' ') {
        Some((_, count)) => format!("{said}, after call {count}"),
        None if nth.is_empty() => said,
        None if nth == "first" => format!("{said}, on the first call"),
        None => format!("{said}, on call {nth}"),
    }
}

fn list<'a>(of: &'a Value, key: &str) -> Result<&'a Vec<Value>, String> {
    of.get(key)
        .and_then(Value::as_array)
        .ok_or_else(|| format!("pubdep classify: no `{key}`; is pubdep too old?"))
}

/// A changed file of the package that says nothing of what moved in its code:
/// pubdep doesn't read it, or read nothing else in it than before.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Other {
    /// Its path from the root.
    pub path: String,
    /// What moved in it, where that is known: the keys of a manifest.
    pub what: String,
    /// Whether nothing in it can change what a user runs: a test, a workflow,
    /// a page to read, a comment in a manifest, or a source of a crate that
    /// pubdep compares, as it says itself whether that moved.
    pub quiet: bool,
}

/// A crate of the workspace this one is built on, whose own code moved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lower {
    /// The crate.
    pub name: String,
    /// The notes this branch has for it, written or settled.
    pub notes: Vec<Change>,
    /// Whether a question about it is open, so its notes may not be all.
    pub open: bool,
}

/// A note already in the unreleased directory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Waiting {
    /// Its file's name.
    pub file: String,
    /// The note.
    pub change: Change,
    /// What it answers, or was calculated from.
    pub origin: Origin,
    /// Whether this branch adds it.
    pub mine: bool,
}

impl Waiting {
    /// Whether this branch wrote it with `--write`, and nobody edited it since.
    #[must_use]
    pub fn calculated(&self) -> Option<&str> {
        let made = self.origin.calculated.as_ref()?;
        (self.mine && made.change == self.change).then_some(made.from.as_str())
    }

    /// Whether it answers the question of this name, or stands for the note
    /// made from it. A calculated note that a person rewrote does so for as
    /// long as what they rewrote is still what is calculated.
    fn answers(&self, name: &str, calculated: Option<&Change>) -> bool {
        let rewritten = self.origin.calculated.as_ref().is_some_and(|made| {
            made.from == name && made.change != self.change && Some(&made.change) == calculated
        });
        self.mine && (rewritten || self.origin.answers.iter().any(|a| a == name))
    }

    /// Whether a person rewrote what was calculated from `from`.
    fn rewrote(&self, from: &str) -> bool {
        let made = self.origin.calculated.as_ref();
        self.mine && made.is_some_and(|m| m.from == from && m.change != self.change)
    }
}

/// All that is known of one package on this branch.
#[derive(Debug, Clone)]
pub struct Package {
    /// Whether other crates can use it.
    pub library: bool,
    /// Whether it builds a program. A crate can be both.
    pub program: bool,
    /// What moved since the base, or nothing.
    pub since_base: Option<Moved>,
    /// What moved since the last release, or why that isn't known.
    pub since_release: Result<Moved, String>,
    /// Its changed files, but for its SPEC, which pubdep answers for.
    pub others: Vec<Other>,
    /// The crates it is built on whose own code moved.
    pub lower: Vec<Lower>,
    /// The dependencies from outside the workspace that moved for its users:
    /// the versions a program is built with, or those a library asks for.
    pub outside: Vec<String>,
    /// The notes in its unreleased directory.
    pub waiting: Vec<Waiting>,
}

/// A note that is settled.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Note {
    /// What it was calculated from.
    pub from: String,
    /// The note.
    pub change: Change,
}

/// Something the code can't say.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Question {
    /// Its name, one in the package.
    pub name: String,
    /// What is asked.
    pub ask: String,
    /// A note that may answer it, never written for the author. None for one
    /// that waits for another crate's questions, and for `code`: what other
    /// code does now is seldom nothing, and nothing here hints at it.
    pub suggest: Option<Change>,
    /// Whether every package asked it is asked about the same thing, which
    /// lies outside them, and not about its own code, files or exports.
    pub shared: bool,
    /// For a rule, the scenarios that ran on a server's answers.
    pub tested: Vec<Tested>,
}

/// What a branch's changes to a package come to.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Proposal {
    /// The settled notes.
    pub notes: Vec<Note>,
    /// The questions no note of this branch answers.
    pub questions: Vec<Question>,
}

fn change(category: &str, text: impl Into<String>) -> Change {
    Change {
        category: category.to_owned(),
        change: text.into(),
    }
}

/// The notes and questions for one package. `api` checks its public API at
/// the level the categories given allow, and says why it can't be relied on.
pub fn propose(package: &Package, api: impl Fn(&[&str]) -> Result<(), String>) -> Proposal {
    let mut out = Proposal::default();
    files(package, &mut out);
    let mut moved = false;
    if let Some(base) = &package.since_base {
        names(package, base, &mut out);
        promises(base, &mut out);
        moved = base.code != "same";
        if base.code == "own" {
            code(base, &mut out);
        }
        contradicted(package, base, &mut out);
    }
    below(package, &mut out);
    if !moved && out == Proposal::default() {
        quiet(package, &mut out);
    }
    if package.library {
        hold_unless(package, api, &mut out);
    }
    settle_with(&package.waiting, &mut out);
    out
}

/// Leave out what the waiting notes answer. A note a person rewrote, of
/// something that has moved again since, is asked about.
fn settle_with(waiting: &[Waiting], out: &mut Proposal) {
    let answered =
        |name: &str, change: Option<&Change>| waiting.iter().any(|w| w.answers(name, change));
    out.questions
        .retain(|q| !answered(&q.name, q.suggest.as_ref()));
    out.notes.retain(|n| !answered(&n.from, Some(&n.change)));
    let (stale, kept): (Vec<Note>, Vec<Note>) = out
        .notes
        .drain(..)
        .partition(|n| waiting.iter().any(|w| w.rewrote(&n.from)));
    out.notes = kept;
    out.questions.extend(stale.into_iter().map(|note| Question {
        name: note.from,
        ask: format!(
            "{}: more moved since the calculated note was rewritten",
            note.change.change
        ),
        suggest: Some(note.change),
        shared: false,
        tested: Vec::new(),
    }));
}

/// The note for a change to files that change nothing a user runs.
fn quiet(package: &Package, out: &mut Proposal) {
    if package.others.is_empty() {
        return;
    }
    let files = package.others.iter().map(|o| o.path.as_str());
    out.notes.push(Note {
        from: "files".to_owned(),
        change: change("internal", format!("Changes no code: {}", quoted(files))),
    });
}

fn files(package: &Package, out: &mut Proposal) {
    for other in package.others.iter().filter(|o| !o.quiet) {
        let what = if other.what.is_empty() {
            String::new()
        } else {
            format!(" ({})", other.what)
        };
        out.questions.push(Question {
            name: format!("file:{}", other.path),
            ask: format!(
                "{}{what} changed, and pubdep doesn't read it: does it change anything for users?",
                other.path
            ),
            suggest: Some(change(
                "internal",
                format!("`{}` changed{what}", other.path),
            )),
            shared: false,
            tested: Vec::new(),
        });
    }
}

/// The path of a public item, without its crate or what its types are given:
/// `Refusal::LeftOut` for `pub demo::Refusal::LeftOut`, `Shut::len` for
/// `pub fn demo::Shut<u8>::len(&self)`. `None` for an `impl`, or a line not
/// known.
fn item(line: &str) -> Option<String> {
    let mut rest = line;
    while rest.starts_with("#[") {
        rest = rest.split_once("] ")?.1;
    }
    rest = rest.strip_prefix("pub ")?;
    loop {
        let (path, after) = path(rest);
        if let Some((_, inside)) = path.split_once("::") {
            return Some(inside.to_owned());
        }
        rest = after.strip_prefix(' ')?;
    }
}

/// The path that `text` starts with, without its `<...>`, and what follows.
fn path(text: &str) -> (String, &str) {
    let mut path = String::new();
    let mut rest = text;
    loop {
        let end = rest
            .find(|c: char| !(c.is_alphanumeric() || c == '_'))
            .unwrap_or(rest.len());
        let (name, after) = rest.split_at(end);
        path.push_str(name);
        rest = after;
        if !path.is_empty() && rest.starts_with('<') {
            rest = past_generics(rest);
        }
        match rest.strip_prefix("::") {
            Some(after) if !path.is_empty() => {
                path.push_str("::");
                rest = after;
            }
            _ => return (path, rest),
        }
    }
}

/// What follows the balanced `<...>` that `text` starts with. The `>` of a
/// `->` closes nothing.
fn past_generics(text: &str) -> &str {
    let mut depth = 0_usize;
    let mut before = ' ';
    for (at, c) in text.char_indices() {
        match c {
            '<' => depth += 1,
            '>' if before != '-' => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    return text.get(at + 1..).unwrap_or_default();
                }
            }
            _ => {}
        }
        before = c;
    }
    ""
}

/// An interface's change by the paths of its items.
struct Names {
    lost: BTreeMap<String, String>,
    breaking: BTreeMap<String, String>,
    gained: BTreeMap<String, String>,
    lost_impls: BTreeSet<String>,
    gained_impls: BTreeSet<String>,
}

impl Names {
    fn of(moved: &Moved) -> Self {
        let mut names = Self {
            lost: BTreeMap::new(),
            breaking: BTreeMap::new(),
            gained: BTreeMap::new(),
            lost_impls: BTreeSet::new(),
            gained_impls: BTreeSet::new(),
        };
        for line in &moved.lost {
            if let Some(line) = line.strip_prefix("new: ") {
                if let Some(path) = item(line) {
                    names.breaking.insert(path, line.to_owned());
                }
            } else if let Some(path) = item(line) {
                names.lost.insert(path, line.clone());
            } else {
                names.lost_impls.insert(line.clone());
            }
        }
        for line in &moved.gained {
            match item(line) {
                Some(path) => {
                    names.gained.insert(path, line.clone());
                }
                None => {
                    names.gained_impls.insert(line.clone());
                }
            }
        }
        names
    }
}

/// Whether an `impl` line has the item `name` in it, whole.
fn speaks_of(line: &str, name: &str) -> bool {
    line.match_indices(&format!("::{name}")).any(|(at, found)| {
        !line
            .get(at + found.len()..)
            .and_then(|rest| rest.chars().next())
            .is_some_and(|c| c.is_alphanumeric() || c == '_')
    })
}

fn parent(path: &str) -> &str {
    path.rsplit_once("::").map_or("", |(parent, _)| parent)
}

/// The paths, but for those inside another of them.
fn outermost<'a>(paths: &BTreeSet<&'a str>) -> Vec<&'a str> {
    paths
        .iter()
        .filter(|path| {
            let mut above = parent(path);
            while !above.is_empty() {
                if paths.contains(above) {
                    return false;
                }
                above = parent(above);
            }
            true
        })
        .copied()
        .collect()
}

fn quoted<'a>(names: impl Iterator<Item = &'a str>) -> String {
    let names: Vec<String> = names.map(|n| format!("`{n}`")).collect();
    match names.as_slice() {
        [] => String::new(),
        [one] => one.clone(),
        [first @ .., last] => format!("{} and {last}", first.join(", ")),
    }
}

fn names(package: &Package, base: &Moved, out: &mut Proposal) {
    if base.lost.is_empty() && base.gained.is_empty() {
        return;
    }
    let here = Names::of(base);
    let release = match &package.since_release {
        Ok(release) => Names::of(release),
        Err(why) => {
            let all: BTreeSet<&str> = [&here.lost, &here.breaking, &here.gained]
                .into_iter()
                .flat_map(BTreeMap::keys)
                .map(String::as_str)
                .collect();
            let mut all = outermost(&all);
            all.extend(here.lost_impls.iter().map(String::as_str));
            all.extend(here.gained_impls.iter().map(String::as_str));
            out.questions.push(Question {
                name: "names".to_owned(),
                ask: format!(
                    "its interface moved, and that can't be compared with its last release ({why}): {}",
                    quoted(all.into_iter())
                ),
                suggest: Some(change("changed", "what its interface lost or gained")),
                shared: false,
                tested: Vec::new(),
            });
            return;
        }
    };
    let both =
        |a: &'_ BTreeMap<String, String>, b: &BTreeMap<String, String>| -> BTreeSet<String> {
            a.keys().filter(|k| b.contains_key(*k)).cloned().collect()
        };
    let lost = both(&here.lost, &release.lost);
    let removed: BTreeSet<&str> = lost
        .iter()
        .filter(|p| !release.gained.contains_key(*p))
        .map(String::as_str)
        .collect();
    let mut removed: Vec<&str> = outermost(&removed);
    // An impl of or for a type that went, went with it.
    let went = removed.clone();
    removed.extend(
        here.lost_impls
            .intersection(&release.lost_impls)
            .map(String::as_str)
            .filter(|line| !went.iter().any(|name| speaks_of(line, name))),
    );
    if !removed.is_empty() {
        out.notes.push(Note {
            from: "names:removed".to_owned(),
            change: change(
                "removed",
                format!("Removes {}", quoted(removed.into_iter())),
            ),
        });
    }
    let mut changed: Vec<String> = lost
        .iter()
        .filter_map(|p| {
            let (was, is) = (release.lost.get(p)?, release.gained.get(p)?);
            Some(format!("`{p}` was `{was}` and is `{is}`"))
        })
        .collect();
    changed.extend(
        both(&here.breaking, &release.breaking)
            .iter()
            .filter_map(|p| {
                let line = release.breaking.get(p)?;
                Some(format!("`{}` has a new item, `{line}`", parent(p)))
            }),
    );
    if !changed.is_empty() {
        out.notes.push(Note {
            from: "names:changed".to_owned(),
            change: change("changed", changed.join("; ")),
        });
    }
    let added = both(&here.gained, &release.gained);
    let added: BTreeSet<&str> = added
        .iter()
        .filter(|p| !release.lost.contains_key(*p) && !release.breaking.contains_key(*p))
        // What the base had already was changed here, not added.
        .filter(|p| !here.lost.contains_key(*p))
        .map(String::as_str)
        .collect();
    if !added.is_empty() {
        out.notes.push(Note {
            from: "names:added".to_owned(),
            change: change(
                "added",
                format!("Adds {}", quoted(outermost(&added).into_iter())),
            ),
        });
    }
}

/// A rule's sentence, and how far it is known where that is more, or less,
/// than its scenarios say: by a proof or a model, or only for the answers a
/// server gave, as it may answer otherwise than it did.
fn promised(rule: &Rule) -> String {
    let mut names: Vec<&str> = Vec::new();
    for one in &rule.tested {
        if !names.contains(&one.scenario.as_str()) {
            names.push(&one.scenario);
        }
    }
    let known = match &rule.held {
        _ if rule.moved == "gone" => None,
        Some(held) => Some(held.clone()),
        None if names.is_empty() => None,
        None => Some(format!(
            "Partly proved, for these answers: {}",
            names.join("; ")
        )),
    };
    known.map_or_else(
        || rule.says.clone(),
        |known| format!("{}. {known}", rule.says.trim_end_matches('.')),
    )
}

/// Where a rule may be held less firmly than it was: a proof of it that states
/// something else, or one that is gone.
fn weaker(rule: &Rule) -> Vec<String> {
    let names = |of: &[String]| quoted(of.iter().map(String::as_str));
    let mut less = Vec::new();
    if !rule.restated.is_empty() {
        let (state, they) = if rule.restated.len() == 1 {
            ("states", "it")
        } else {
            ("state", "they")
        };
        less.push(format!(
            "{} {state} something else than {they} did: read whether that is less",
            names(&rule.restated)
        ));
    }
    if !rule.dropped.is_empty() {
        let (prove, check) = if rule.dropped.len() == 1 {
            ("proves", "checks")
        } else {
            ("prove", "check")
        };
        less.push(format!(
            "{} no longer {prove} or {check} it: read whether anything else does",
            names(&rule.dropped)
        ));
    }
    less
}

fn promises(base: &Moved, out: &mut Proposal) {
    let moved = base.code != "same";
    for rule in &base.rules {
        let (says, category) = match (rule.moved.as_str(), moved) {
            ("added", true) => ("a new rule came with the code", "added"),
            ("gone", true) => ("a rule went with the code", "changed"),
            (_, true) => ("a rule changed with the code", "changed"),
            ("added", false) => ("a new rule describes code that did not move", "internal"),
            ("gone", false) => ("a rule went, and no code moved", "internal"),
            (_, false) => ("a rule changed, and no code moved", "internal"),
        };
        let mut ask = format!("{says}: {}", rule.says);
        let less = weaker(rule);
        if !less.is_empty() {
            let _ = write!(ask, " ({})", less.join("; "));
        }
        out.questions.push(Question {
            name: format!("rule:{}", rule.id),
            ask,
            suggest: Some(change(category, promised(rule))),
            shared: false,
            tested: if rule.moved == "gone" {
                Vec::new()
            } else {
                rule.tested.clone()
            },
        });
    }
    if base.contract {
        out.questions.push(Question {
            name: "spec".to_owned(),
            ask: "its SPEC or its tier moved: does it promise anything else now?".to_owned(),
            suggest: Some(change("internal", "The SPEC says the same in other words")),
            shared: false,
            tested: Vec::new(),
        });
    }
}

fn below(package: &Package, out: &mut Proposal) {
    for lower in &package.lower {
        let breaks = lower
            .notes
            .iter()
            .any(|n| matches!(n.category.as_str(), "changed" | "removed"));
        let plain = lower
            .notes
            .iter()
            .all(|n| matches!(n.category.as_str(), "fixed" | "security" | "internal"));
        let only_library = package.library && !package.program;
        if only_library && !breaks && !lower.open {
            continue; // its users get the other crate by its own version
        }
        if only_library || lower.open || !plain {
            // Each library re-exports what it does of it, so each has its own answer.
            let own = package.library && breaks;
            let why = if own {
                format!(
                    "{} broke, and what this crate re-exports of it broke too",
                    lower.name
                )
            } else if lower.open {
                format!(
                    "{} moved, and a question about it is open: answer that one first, as this \
                     one may close with it",
                    lower.name
                )
            } else {
                format!(
                    "{} moved: does a program built with it do anything else now?",
                    lower.name
                )
            };
            out.questions.push(Question {
                name: format!("below:{}", lower.name),
                ask: why,
                suggest: (!lower.open)
                    .then(|| change("internal", format!("Uses the new {}", lower.name))),
                shared: !own,
                tested: Vec::new(),
            });
            continue;
        }
        // A program is linked with it, so what was put right there is put right here.
        for (at, note) in lower
            .notes
            .iter()
            .filter(|n| n.category != "internal")
            .enumerate()
        {
            out.notes.push(Note {
                from: format!("below:{}:{}", lower.name, at + 1),
                change: change(
                    &note.category,
                    format!("From {}: {}", lower.name, note.change),
                ),
            });
        }
    }
    if !package.outside.is_empty() {
        out.questions.push(Question {
            name: "below:dependencies".to_owned(),
            ask: format!(
                "dependencies from outside moved: {}",
                package.outside.join(", ")
            ),
            suggest: Some(change(
                "internal",
                format!("Uses {}", package.outside.join(", ")),
            )),
            shared: true,
            tested: Vec::new(),
        });
    }
}

fn code(base: &Moved, out: &mut Proposal) {
    let impls: Vec<&str> = base
        .gained
        .iter()
        .filter(|line| item(line).is_none())
        .map(String::as_str)
        .collect();
    let mut ask = if base.lost.is_empty() && base.gained.is_empty() && base.rules.is_empty() {
        "its own code moved, and no rule describes what it does otherwise".to_owned()
    } else {
        "its other code may have moved too, and nothing above says so".to_owned()
    };
    if !impls.is_empty() {
        let _ = write!(ask, "; it has a new {}", quoted(impls.into_iter()));
    }
    out.questions.push(Question {
        name: "code".to_owned(),
        ask,
        suggest: None,
        shared: false,
        tested: Vec::new(),
    });
}

/// A waiting note, from before this branch, that this branch makes untrue: it
/// says something was added that goes, or was removed that comes back.
fn contradicted(package: &Package, base: &Moved, out: &mut Proposal) {
    let here = Names::of(base);
    for waiting in package.waiting.iter().filter(|w| !w.mine) {
        let (gone, kept, said, now) = match waiting.change.category.as_str() {
            "added" => (&here.lost, &here.gained, "added", "takes away"),
            "removed" => (&here.gained, &here.lost, "removed", "brings back"),
            _ => continue,
        };
        let gone = gone.keys().filter(|p| !kept.contains_key(*p)).find(|p| {
            let last = p.rsplit("::").next().unwrap_or(p);
            [p.as_str(), last]
                .iter()
                .any(|n| waiting.change.change.contains(&format!("`{n}`")))
        });
        if let Some(gone) = gone {
            out.questions.push(Question {
                name: format!("note:{}", waiting.file),
                ask: format!(
                    "it says `{gone}` was {said}, which this branch {now} before any release: \
                     correct or delete it"
                ),
                suggest: Some(change(
                    "internal",
                    format!("`{gone}` is as it was at the last release"),
                )),
                shared: false,
                tested: Vec::new(),
            });
        }
    }
}

/// A library's notes are settled only when its public API was checked at the
/// level they claim, since pubdep can't see every break.
fn hold_unless(package: &Package, api: impl Fn(&[&str]) -> Result<(), String>, out: &mut Proposal) {
    let (held, kept): (Vec<Note>, Vec<Note>) = out
        .notes
        .drain(..)
        .partition(|note| note.from.starts_with("names:"));
    out.notes = kept;
    if held.is_empty() {
        return;
    }
    let categories: Vec<&str> = package
        .waiting
        .iter()
        .filter(|w| w.calculated().is_none())
        .map(|w| w.change.category.as_str())
        .chain(held.iter().map(|n| n.change.category.as_str()))
        .collect();
    match api(&categories) {
        Ok(()) => out.notes.extend(held),
        Err(why) => out.questions.extend(held.into_iter().map(|note| Question {
            name: note.from,
            ask: format!("{}: not settled, since {why}", note.change.change),
            suggest: Some(note.change),
            shared: false,
            tested: Vec::new(),
        })),
    }
}

/// The packages from outside the workspace that a program is built with whose
/// version differs between two `Cargo.lock`s: `serde 1.0.1 → 1.0.2`. `built`
/// names the workspace's crates it is built with, itself too, and what each
/// uses to build: a lock doesn't tell those from what only tests use.
///
/// # Errors
///
/// Returns a message if a lock is not TOML.
pub fn outside(
    before: &str,
    now: &str,
    built: &BTreeMap<&str, &BTreeSet<String>>,
) -> Result<Vec<String>, String> {
    let (old, new) = (lock(before)?, lock(now)?);
    let mut reached = BTreeSet::new();
    let mut next: Vec<String> = built
        .values()
        .flat_map(|uses| uses.iter().cloned())
        .filter(|one| !built.contains_key(one.as_str()))
        .collect();
    while let Some(one) = next.pop() {
        if !reached.insert(one.clone()) {
            continue;
        }
        for lock in [&old, &new] {
            next.extend(
                lock.get(&one)
                    .into_iter()
                    .flat_map(|p| p.uses.iter().cloned()),
            );
        }
    }
    let empty = BTreeSet::new();
    Ok(reached
        .iter()
        .filter_map(|one| {
            let was = old.get(one).map_or(&empty, |p| &p.versions);
            let is = new.get(one).map_or(&empty, |p| &p.versions);
            let said = |versions: &BTreeSet<String>| match versions.len() {
                0 => "none".to_owned(),
                _ => versions.iter().cloned().collect::<Vec<_>>().join(" and "),
            };
            (was != is).then(|| format!("{one} {} → {}", said(was), said(is)))
        })
        .collect())
}

/// The dependencies a crate asks for in another version than it did, by its
/// manifest and the workspace's: `serde "1" → "1.0.200"`. Those the workspace
/// gives a path are its own crates.
///
/// # Errors
///
/// Returns a message if a manifest is not TOML.
pub fn asked(before: [&str; 2], now: [&str; 2]) -> Result<Vec<String>, String> {
    let (old, new) = (requirements(before)?, requirements(now)?);
    Ok(new
        .iter()
        .filter_map(|(name, is)| {
            let was = old.get(name)?; // one that came is the crate's own code to pubdep
            (was != is).then(|| format!("{name} \"{was}\" → \"{is}\""))
        })
        .collect())
}

fn requirements([own, workspace]: [&str; 2]) -> Result<BTreeMap<String, String>, String> {
    let read = |text: &str| {
        text.parse::<toml_edit::DocumentMut>()
            .map_err(|e| format!("Cargo.toml: {e}"))
    };
    let (own, workspace) = (read(own)?, read(workspace)?);
    let given = workspace
        .get("workspace")
        .and_then(|w| w.get("dependencies"));
    let targets = own.get("target").and_then(toml_edit::Item::as_table_like);
    let tables = targets
        .into_iter()
        .flat_map(|t| t.iter().map(|(_, one)| one))
        .chain([own.as_item()])
        .filter_map(|one| one.get("dependencies")?.as_table_like());
    let mut out = BTreeMap::new();
    for (name, asks) in tables.flat_map(toml_edit::TableLike::iter) {
        let shared = asks.get("workspace").and_then(toml_edit::Item::as_bool) == Some(true);
        let Some(asks) = (if shared {
            given.and_then(|g| g.get(name))
        } else {
            Some(asks)
        }) else {
            continue;
        };
        let version = asks.as_str().or_else(|| asks.get("version")?.as_str());
        if let (Some(version), None) = (version, asks.get("path")) {
            out.insert(name.to_owned(), version.to_owned());
        }
    }
    Ok(out)
}

#[derive(Default)]
struct Locked {
    versions: BTreeSet<String>, // of those from outside
    uses: BTreeSet<String>,
}

fn lock(text: &str) -> Result<BTreeMap<String, Locked>, String> {
    let doc: toml_edit::DocumentMut = text.parse().map_err(|e| format!("Cargo.lock: {e}"))?;
    let mut out: BTreeMap<String, Locked> = BTreeMap::new();
    for package in doc
        .get("package")
        .and_then(toml_edit::Item::as_array_of_tables)
        .into_iter()
        .flatten()
    {
        let text = |key: &str| package.get(key).and_then(toml_edit::Item::as_str);
        let Some(name) = text("name") else { continue };
        let entry = out.entry(name.to_owned()).or_default();
        if let (Some(source), Some(version)) = (text("source"), text("version")) {
            // Two commits of one git repository can have one version.
            let commit = source.split_once('#').map(|(_, c)| format!(" ({c})"));
            entry
                .versions
                .insert(format!("{version}{}", commit.unwrap_or_default()));
        }
        entry.uses.extend(
            package
                .get("dependencies")
                .and_then(toml_edit::Item::as_array)
                .into_iter()
                .flatten()
                .filter_map(|d| d.as_str()?.split(' ').next().map(str::to_owned)),
        );
    }
    Ok(out)
}

/// The keys of a manifest that differ, but for the dependencies pubdep reads
/// and those only tests use. None differ when only comments and layout do.
///
/// # Errors
///
/// Returns a message if either is not TOML.
pub fn manifest_keys(before: &str, now: &str) -> Result<Vec<String>, String> {
    let read = |text: &str| -> Result<BTreeMap<String, String>, String> {
        let doc: toml_edit::DocumentMut = text.parse().map_err(|e| format!("Cargo.toml: {e}"))?;
        let mut out = BTreeMap::new();
        for (key, item) in doc.iter() {
            if !matches!(key, "dependencies" | "dev-dependencies") {
                flat(key, item, &mut out);
            }
        }
        Ok(out)
    };
    let (old, new) = (read(before)?, read(now)?);
    let keys: BTreeSet<&String> = old.keys().chain(new.keys()).collect();
    Ok(keys
        .into_iter()
        .filter(|k| old.get(*k) != new.get(*k))
        .filter(|k| {
            // [target.X.dependencies], and the versions a workspace gives: see `asked`.
            let target = k.starts_with("target.") && k.contains(".dependencies.");
            let version = k.starts_with("workspace.dependencies.") && k.ends_with(".version");
            // What only pubdep and the compiler's own warnings read.
            let ours = ["package.metadata.cublet.", "workspace.metadata.pubdep."]
                .iter()
                .any(|table| k.starts_with(table));
            let lints = k.starts_with("lints.") || k.starts_with("workspace.lints.");
            // Which crates are in the workspace is nothing to a crate's users.
            let shape = [
                "workspace.members",
                "workspace.exclude",
                "workspace.default-members",
            ]
            .contains(&k.as_str());
            // A release moves it, and says so itself.
            let own = matches!(k.as_str(), "package.version" | "workspace.package.version");
            !target && !version && !ours && !lints && !shape && !own
        })
        .cloned()
        .collect())
}

/// Of the keys of a workspace's manifest, those that a crate's own manifest
/// takes from it.
#[must_use]
pub fn inherited(keys: Vec<String>, manifest: &str) -> Vec<String> {
    let Ok(doc) = manifest.parse::<toml_edit::DocumentMut>() else {
        return keys;
    };
    let mut takes = BTreeMap::new();
    for (key, item) in doc.iter() {
        flat(key, item, &mut takes);
    }
    keys.into_iter()
        .filter(|key| {
            let Some(shared) = key.strip_prefix("workspace.") else {
                return false;
            };
            takes.keys().any(|own| {
                own.strip_suffix(".workspace").is_some_and(|own| {
                    // [target.X.dependencies] takes from [workspace.dependencies] too.
                    let own = own
                        .find("dependencies.")
                        .map_or(own, |at| own.get(at..).unwrap_or(own));
                    shared == own || shared.starts_with(&format!("{own}."))
                })
            })
        })
        .collect()
}

fn flat(key: &str, item: &toml_edit::Item, out: &mut BTreeMap<String, String>) {
    if let Some(table) = item.as_table_like() {
        for (inner, item) in table.iter() {
            flat(&format!("{key}.{inner}"), item, out);
        }
    } else if let Some(tables) = item.as_array_of_tables() {
        for (at, table) in tables.iter().enumerate() {
            for (inner, item) in table {
                flat(&format!("{key}.{at}.{inner}"), item, out);
            }
        }
    } else if let Some(value) = item.as_value() {
        // `serde = "1"` under [workspace.dependencies] is its version.
        let key = if parent_is(key, "workspace.dependencies") && value.is_str() {
            format!("{key}.version")
        } else {
            key.to_owned()
        };
        out.insert(key, plain(value));
    }
}

fn parent_is(key: &str, table: &str) -> bool {
    key.rsplit_once('.')
        .is_some_and(|(parent, _)| parent == table)
}

/// A value without its comments and layout.
fn plain(value: &toml_edit::Value) -> String {
    match value {
        toml_edit::Value::Array(all) => {
            format!("[{}]", all.iter().map(plain).collect::<Vec<_>>().join(", "))
        }
        toml_edit::Value::InlineTable(table) => {
            let mut all: Vec<String> = table
                .iter()
                .map(|(k, v)| format!("{k} = {}", plain(v)))
                .collect();
            all.sort();
            format!("{{{}}}", all.join(", "))
        }
        one => {
            let mut one = one.clone();
            one.decor_mut().clear();
            one.to_string()
        }
    }
}

/// The file a manifest names as its crate's contract for pubdep.
#[must_use]
pub fn spec(manifest: &str) -> Option<String> {
    let doc: toml_edit::DocumentMut = manifest.parse().ok()?;
    let cublet = doc.get("package")?.get("metadata")?.get("cublet")?;
    cublet.get("spec")?.as_str().map(str::to_owned)
}

/// Whether a manifest's `include` leaves a file of its crate out, so that the
/// crate is published without it. Where a pattern isn't plain, it is taken to
/// let the file in.
#[must_use]
pub fn left_out(manifest: &str, path: &Path) -> bool {
    let include = manifest
        .parse::<toml_edit::DocumentMut>()
        .ok()
        .and_then(|doc| Some(doc.get("package")?.get("include")?.as_array()?.clone()));
    let Some(include) = include else {
        return false;
    };
    let path = path.to_string_lossy();
    include.iter().all(|pattern| {
        let Some(anchored) = pattern.as_str().and_then(|p| p.strip_prefix('/')) else {
            return false;
        };
        let literal = anchored.split(['*', '?', '[', '{', '\\', '!']).next();
        !literal.is_some_and(|l| path.starts_with(l))
    })
}

/// Whether a manifest names a library of its own.
#[must_use]
pub fn names_library(manifest: &str) -> bool {
    manifest
        .parse::<toml_edit::DocumentMut>()
        .is_ok_and(|doc| doc.contains_key("lib"))
}

/// Whether a crate builds a program: `dir` holds its sources.
#[must_use]
pub fn builds_program(dir: &Path, manifest: &str) -> bool {
    let named = manifest
        .parse::<toml_edit::DocumentMut>()
        .is_ok_and(|doc| doc.contains_key("bin"));
    named || dir.join("src/main.rs").exists() || dir.join("src/bin").exists()
}

/// Whether a file by its path alone can reach no user: a test, a benchmark,
/// an example, a workflow or a feature. One under `src` can: the crate may
/// build it in, whatever its folder is called.
#[must_use]
pub fn quiet_path(path: &Path) -> bool {
    let folders = path.parent().into_iter().flat_map(Path::components);
    for folder in folders.filter_map(|one| one.as_os_str().to_str()) {
        match folder {
            "src" => return false,
            "tests" | "benches" | "examples" | ".github" => return true,
            _ => {}
        }
    }
    path.extension().is_some_and(|e| e == "feature")
}

/// Whether a file of a crate, by its path in it, is a page to read and no part
/// of the program: a Markdown file beside the manifest, no licence, that no
/// line of `sources` names, but for a comment or one that only makes it docs.
#[must_use]
pub fn only_read<'a>(path: &Path, sources: impl IntoIterator<Item = &'a str>) -> bool {
    let Some(name) = path.to_str().filter(|p| !p.contains(['/', '\\'])) else {
        return false;
    };
    let terms = ["LICENSE", "LICENCE", "COPYING", "NOTICE"];
    path.extension().is_some_and(|e| e == "md")
        && !terms.iter().any(|t| name.to_uppercase().starts_with(t))
        && !sources.into_iter().any(|source| takes_in(source, name))
}

/// Whether a source names a page anywhere but in a comment or where it is docs
/// and nothing else. What documents a type is read by its derives, so only a
/// crate, a module, or an item that is there for its examples has such docs.
fn takes_in(source: &str, page: &str) -> bool {
    let lines: Vec<&str> = source.lines().map(str::trim).collect();
    lines.iter().enumerate().any(|(at, line)| {
        if !line.contains(page) || line.starts_with("//") {
            return false;
        }
        let docs = |open: &str| line.starts_with(open) && line.ends_with(")]");
        if docs("#![doc = include_str!(") {
            return false;
        }
        let before = at.checked_sub(1).map_or("", |i| lines[i]);
        let after = lines.get(at + 1).copied().unwrap_or_default();
        let module =
            !before.starts_with("#[") && ["mod ", "pub mod "].iter().any(|m| after.starts_with(m));
        !(docs("#[doc = include_str!(") && (module || before == "#[cfg(doctest)]"))
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    // covers: propose::item, propose::path, propose::past_generics
    #[test]
    fn an_item_is_named_without_its_crate() {
        for (line, wanted) in [
            ("pub fn demo::f(u8) -> u8", Some("f")),
            ("pub async unsafe fn demo::m::f<T>(T)", Some("m::f")),
            ("#[non_exhaustive] pub enum demo::E<T>", Some("E")),
            ("pub demo::E::A::x: u8", Some("E::A::x")),
            ("pub const demo::C: u8", Some("C")),
            ("pub type demo::A = u8", Some("A")),
            ("pub macro demo::mac!", Some("mac")),
            ("pub unsafe c fn demo::T::k(&self)", Some("T::k")),
            ("pub fn demo::S<demo::O>::len(&self)", Some("S::len")),
            (
                "pub fn demo::S<fn() -> u8, V<T>>::m::g<T>(T)",
                Some("S::m::g"),
            ),
            ("pub demo::S<T>::x: u8", Some("S::x")),
            ("pub fn <demo::S as demo::T>::f()", None),
            ("impl demo::T for demo::S", None),
            ("pub mod demo", None),
        ] {
            assert_eq!(item(line).as_deref(), wanted, "{line}");
        }
    }

    // covers: propose::manifest_keys
    #[test]
    fn a_manifest_differs_by_its_keys_and_not_by_its_layout() {
        let old = "# a\n[package]\nname = \"d\"\ninclude = [\"/src\", \"/x\"]\n[features]\nf = []\n[dependencies]\ns = \"1\"\n";
        let same = "[package]\ninclude = [\n  \"/src\", # why\n  \"/x\",\n]\nname = \"d\" # b\n[features]\nf = []\n[dependencies]\ns = \"2\"\n[dev-dependencies]\nt = \"1\"\n";
        assert_eq!(manifest_keys(old, same).unwrap(), Vec::<String>::new());
        let less = old.replace("f = []\n", "");
        assert_eq!(manifest_keys(old, &less).unwrap(), ["features.f"]);
        let spec = |s: &str| format!("[workspace.dependencies]\ns = {s}\n");
        assert_eq!(
            manifest_keys(&spec("\"1\""), &spec("{ version = \"2\" }")).unwrap(),
            Vec::<String>::new()
        );
        assert_eq!(
            manifest_keys(
                &spec("\"1\""),
                &spec("{ version = \"1\", features = [\"x\"] }")
            )
            .unwrap(),
            ["workspace.dependencies.s.features"]
        );
    }

    // covers: propose::inherited
    #[test]
    fn a_crate_takes_only_the_keys_it_names_from_its_workspace() {
        let keys = [
            "profile.release.lto",
            "workspace.package.edition",
            "workspace.package.rust-version",
            "workspace.dependencies.s.features",
            "workspace.dependencies.t.features",
        ];
        let own = "[package]\nrust-version.workspace = true\nedition = \"2024\"\n\
                   [target.'cfg(unix)'.dependencies]\ns = { workspace = true }\n";
        assert_eq!(
            inherited(keys.map(str::to_owned).to_vec(), own),
            [
                "workspace.package.rust-version",
                "workspace.dependencies.s.features"
            ]
        );
    }

    // covers: propose::quiet_path
    #[test]
    fn a_file_under_src_is_never_quiet() {
        for (path, quiet) in [
            ("tests/src/a.json", true),
            ("examples/a.rs", true),
            ("reach.feature", true),
            ("src/examples/default.json", false),
            ("src/reach.feature", false),
            ("data.json", false),
        ] {
            assert_eq!(quiet_path(Path::new(path)), quiet, "{path}");
        }
    }

    // covers: propose::only_read, propose::takes_in
    #[test]
    fn a_page_the_code_takes_in_is_part_of_the_program() {
        for (path, source, read) in [
            ("README.md", "", true),
            (
                "README.md",
                "#![doc = include_str!(\"../README.md\")]",
                true,
            ),
            (
                "README.md",
                "#[cfg(doctest)]\n#[doc = include_str!(\"../README.md\")]\nstruct R;",
                true,
            ),
            (
                "TESTING.md",
                "/// How.\n  #[doc = include_str!(\"../TESTING.md\")]\n  pub mod testing {}",
                true,
            ),
            (
                "TESTING.md",
                "#[shown]\n#[doc = include_str!(\"../TESTING.md\")]\nmod testing {}",
                false,
            ),
            (
                "USAGE.md",
                "#[derive(JsonSchema)]\n#[doc = include_str!(\"../USAGE.md\")]\nstruct U;",
                false,
            ),
            ("README.md", "  // as README.md says", true),
            (
                "USAGE.md",
                "const HELP: &str = include_str!(\"../USAGE.md\");",
                false,
            ),
            (
                "USAGE.md",
                "#![doc = include_str!(\"../USAGE.md\")] const A: &str = \"USAGE.md\";",
                false,
            ),
            ("docs/USAGE.md", "", false),
            ("LICENSE", "", false),
            ("LICENSE.md", "", false),
            ("Licence-MIT.md", "", false),
            ("NOTICE.md", "", false),
            ("names.txt", "", false),
        ] {
            assert_eq!(
                only_read(Path::new(path), [source]),
                read,
                "{path}: {source}"
            );
        }
    }

    // covers: propose::left_out
    #[test]
    fn a_file_is_left_out_only_where_every_pattern_is_plain() {
        let include = |list: &str| format!("[package]\nname = \"d\"\n{list}\n");
        let plain = include("include = [\"/src/**/*.rs\", \"/README.md\"]");
        assert!(left_out(&plain, Path::new("TESTING.md")));
        assert!(!left_out(&plain, Path::new("README.md")));
        assert!(!left_out(&plain, Path::new("src/data.bin")));
        let any = include("include = [\"*.md\"]");
        assert!(!left_out(&any, Path::new("TESTING.md")));
        assert!(!left_out(&include(""), Path::new("TESTING.md")));
    }

    // covers: propose::outside
    #[test]
    fn only_what_a_crate_is_built_with_counts_as_moved_below_it() {
        let lock = |serde: &str, other: &str| {
            format!(
                "[[package]]\nname = \"demo\"\nversion = \"0.1.0\"\ndependencies = [\"mid\"]\n\
                 [[package]]\nname = \"mid\"\nversion = \"0.1.0\"\ndependencies = [\"serde\", \"other\"]\n\
                 [[package]]\nname = \"serde\"\nversion = \"{serde}\"\nsource = \"registry+x\"\n\
                 [[package]]\nname = \"other\"\nversion = \"{other}\"\nsource = \"registry+x\"\n"
            )
        };
        // mid's tests use `other`, which its lock entry lists all the same.
        let (demo, mid) = (["mid".to_owned()].into(), ["serde".to_owned()].into());
        let built = [("demo", &demo), ("mid", &mid)].into();
        assert_eq!(
            outside(&lock("1.0.1", "1.0.0"), &lock("1.0.2", "2.0.0"), &built).unwrap(),
            ["serde 1.0.1 → 1.0.2"]
        );
    }

    // covers: propose::asked
    #[test]
    fn a_library_asks_for_another_version_by_its_own_manifest_or_the_workspaces() {
        let own = |tokio: &str| {
            format!(
                "[dependencies]\nserde.workspace = true\nalgo.workspace = true\n\
                 [target.'cfg(unix)'.dependencies]\ntokio = {{ version = \"{tokio}\" }}\n\
                 [dev-dependencies]\nproptest = \"{tokio}\"\n"
            )
        };
        let shared = |serde: &str| {
            format!(
                "[workspace.dependencies]\nserde = \"{serde}\"\n\
                 algo = {{ path = \"algo\", version = \"{serde}\" }}\n"
            )
        };
        assert_eq!(
            asked([&own("1"), &shared("1")], [&own("1.2"), &shared("1.0.9")]).unwrap(),
            ["serde \"1\" → \"1.0.9\"", "tokio \"1\" → \"1.2\""]
        );
    }
}
