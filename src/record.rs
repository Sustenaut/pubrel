//! The release record: a package's `release.json`, its unreleased changes,
//! and the package publet its releases are versions of.
//!
//! Building and publishing the package publet -- which signs it -- go
//! through the installed `pub`, a release from 0.1 to 0.10 (`>=0.1.0, <0.11.0`). Reading it back is
//! done here, with `publet-core` (see `published`).

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::{Value, json};

use crate::manifest::Kind;
use crate::version::{self, Version};

/// One package a repository releases, as `release.json` describes it.
///
/// A repository releases one package -- `release.json` is then that
/// package's description -- or several, listed under `packages`, each with
/// its own manifest, code paths, package publet and tag prefix. The corpus
/// and the signing key are the repository's, shared unless a package names
/// its own.
#[derive(Clone)]
pub struct Config {
    /// The repository's root: the directory holding `release.json`.
    pub root: PathBuf,
    /// The package's name, as releases are titled: `publet-cli`.
    pub name: String,
    /// The package publet's slug: `pkg.publet-cli`.
    pub package: String,
    /// Its Section 9.1 citation tag.
    pub tag: String,
    /// What a release's git tag starts with: `v`, or `publet-core-v`.
    pub tag_prefix: String,
    /// The corpus directory, relative to the root.
    pub corpus: PathBuf,
    /// The kind of manifest the version is kept in.
    pub kind: Kind,
    /// The manifest, relative to the root: `Cargo.toml`.
    pub manifest: PathBuf,
    /// Path prefixes whose change is a change to what users run.
    pub code: Vec<String>,
    /// The command the package provides, and how to ask its version.
    pub command: Option<(String, String)>,
    /// How to install a release; `{tag}` is substituted.
    pub install: Option<String>,
    /// The key object a release must be signed by: the corpus's author.
    /// Read only while `keys` is empty, or beside it: a repository that
    /// enrols keys by login lists its laptop key there too.
    pub key: Option<String>,
    /// The keys enrolled to sign releases, by the GitHub login of the
    /// person each belongs to: `{"schryer": ["pub:...", "pub:..."]}`. A
    /// release counts if any of them, or a key one rotates from, signed it.
    /// A login is lowercase; its list names one key per algorithm it signs
    /// with while a package moves between them.
    pub keys: BTreeMap<String, Vec<String>>,
    /// The generated changelog, relative to the root.
    pub changelog: PathBuf,
    /// The security checks a release must pass, recorded in it.
    pub security: crate::security::Declared,
    /// Whether the crate's public API is checked against its last release.
    pub semver_checks: bool,
    /// Whether every release must record who approved it
    /// (`"require-approver": true`): `prepare` refuses to cut one without
    /// `--approved-by`, and `check` and `tag` refuse one whose security
    /// claim names no approver. Needs `keys`, which says whose keys an
    /// approver signs with.
    pub require_approver: bool,
    /// Files served from the git tag through jsDelivr, relative to the
    /// root: `tag` warms them at the new tag and purges the version ranges
    /// that resolve to it. Empty for a package not served that way.
    pub jsdelivr: Vec<String>,
}

/// A package's enrolled `keys`, and whether it sets `require-approver`.
type Enrolment = (BTreeMap<String, Vec<String>>, bool);

/// A package's enrolled `keys` (see `enrolled`), and whether it requires an
/// approver: `"require-approver": true` at the top applies to every
/// package, and a package's entry may set it true under a top that leaves
/// it unset or false. Refused: a value that is not `true` or `false`; a
/// package's `false` under the top's `true`; and the setting without
/// `keys`, since it binds a release to the keys its approver enrols.
fn keys_and_approver(
    name: &str,
    json: &Value,
    top: &Value,
    key: Option<String>,
) -> Result<Enrolment, String> {
    let keys = enrolled(json.get("keys").or_else(|| top.get("keys")), key)?;
    let flag = |value: Option<&Value>, whose: &str| match value {
        None => Ok(None),
        Some(Value::Bool(b)) => Ok(Some(*b)),
        Some(other) => Err(format!(
            "{name}: `require-approver` {whose} must be true or false, not {other}"
        )),
    };
    let at_top = flag(top.get("require-approver"), "at the top of release.json")?;
    // A repository's only package is the top itself.
    let own = if std::ptr::eq(json, top) {
        None
    } else {
        flag(json.get("require-approver"), "in its entry")?
    };
    let on = match (at_top, own) {
        (Some(true), Some(false)) => {
            return Err(format!(
                "{name}: release.json requires an approver for every package at the top, \
                 so its entry may not set `require-approver` false"
            ));
        }
        (_, Some(own)) => own,
        (top, None) => top == Some(true),
    };
    if on && keys.is_empty() {
        return Err(format!(
            "{name}: `require-approver` binds a release to its approver's keys, so it \
             needs `keys`, the keys enrolled by GitHub login"
        ));
    }
    Ok((keys, on))
}

impl Config {
    /// Every package `release.json` at `root` describes.
    ///
    /// # Errors
    ///
    /// Returns a message if `release.json` cannot be read or is not JSON;
    /// if `packages` is present but is not a non-empty list; if an entry
    /// lacks `name`, `package`, `tag`, `manifest.kind` or `manifest.path`,
    /// or names an unknown manifest kind; if an entry sets `semver-checks`
    /// without a `cargo-package` manifest; if `require-approver`, at the
    /// top or in an entry, is not `true` or `false`, is `false` in an entry
    /// under the top's `true`, or is set without enrolling `keys`; if a
    /// `security` section is
    /// malformed (see [`crate::security::Declared::from_json`]); or if two
    /// packages share a name or a tag prefix.
    pub fn read_all(root: &Path) -> Result<Vec<Self>, String> {
        let path = root.join("release.json");
        let text = std::fs::read_to_string(&path).map_err(|_| {
            format!(
                "no release.json in {}; `pubrel init` writes one",
                root.display()
            )
        })?;
        Self::parse_all(root, &text, &path.display().to_string())
    }

    /// Every package a `release.json`'s text describes, for a repository
    /// at `root`; `source` names the text in a syntax error. [`Config::read_all`]
    /// reads the file and calls this, and the fuzz targets call it directly.
    ///
    /// # Errors
    ///
    /// Returns a message in the cases [`Config::read_all`] lists, other than
    /// a file that cannot be read.
    pub fn parse_all(root: &Path, text: &str, source: &str) -> Result<Vec<Self>, String> {
        let json: Value = serde_json::from_str(text).map_err(|e| format!("{source}: {e}"))?;
        let Some(packages) = json.get("packages") else {
            return Ok(vec![Self::from_json(root, &json, &json, false)?]);
        };
        let packages = packages
            .as_array()
            .filter(|p| !p.is_empty())
            .ok_or("release.json's `packages` must list at least one package")?;
        let all = packages
            .iter()
            .map(|p| Self::from_json(root, p, &json, true))
            .collect::<Result<Vec<_>, _>>()?;
        for (i, a) in all.iter().enumerate() {
            if all
                .iter()
                .skip(i + 1)
                .any(|b| b.name == a.name || b.tag_prefix == a.tag_prefix)
            {
                return Err(format!(
                    "release.json lists two packages with the name or tag prefix of {}",
                    a.name
                ));
            }
        }
        Ok(all)
    }

    /// One package, from its entry; `top` supplies what packages share.
    fn from_json(root: &Path, json: &Value, top: &Value, listed: bool) -> Result<Self, String> {
        let text = |k: &str| json.get(k).and_then(Value::as_str).map(str::to_owned);
        let shared =
            |k: &str| text(k).or_else(|| top.get(k).and_then(Value::as_str).map(str::to_owned));
        let need = |k: &str| text(k).ok_or_else(|| format!("release.json needs `{k}`"));
        let manifest = json
            .get("manifest")
            .ok_or("release.json needs `manifest`: {kind, path}")?;
        let kind = Kind::parse(
            manifest
                .get("kind")
                .and_then(Value::as_str)
                .ok_or("manifest.kind is required")?,
        )?;
        let command = json.get("command").and_then(|c| {
            Some((
                c.get("name")?.as_str()?.to_owned(),
                c.get("check")?.as_str()?.to_owned(),
            ))
        });
        let manifest = PathBuf::from(
            manifest
                .get("path")
                .and_then(Value::as_str)
                .ok_or("manifest.path is required")?,
        );
        let name = need("name")?;
        // A listed package's tags and changelog sit beside its own manifest
        // unless it says otherwise; a repository's only package keeps `v`
        // and the root CHANGELOG.md, as it always has.
        let tag_prefix = text("tag-prefix").unwrap_or_else(|| {
            if listed && manifest.parent().is_some_and(|d| !d.as_os_str().is_empty()) {
                format!("{name}-v")
            } else {
                "v".to_owned()
            }
        });
        let changelog = text("changelog").map_or_else(
            || {
                manifest
                    .parent()
                    .map_or_else(PathBuf::new, Path::to_path_buf)
                    .join("CHANGELOG.md")
            },
            PathBuf::from,
        );
        let semver_checks = json.get("semver-checks").and_then(Value::as_bool) == Some(true);
        if semver_checks && kind != Kind::CargoPackage {
            return Err(format!(
                "{name}: `semver-checks` checks a crate's public API, so it needs a \
                 cargo-package manifest"
            ));
        }
        let (keys, require_approver) = keys_and_approver(&name, json, top, shared("key"))?;
        let jsdelivr = match json.get("jsdelivr") {
            None => Vec::new(),
            Some(j) => j
                .get("files")
                .and_then(Value::as_array)
                .and_then(|files| {
                    files
                        .iter()
                        .map(|f| f.as_str().filter(|f| plain_path(f)).map(str::to_owned))
                        .collect::<Option<Vec<_>>>()
                })
                .filter(|files| !files.is_empty())
                .ok_or_else(|| {
                    format!(
                        "{name}: `jsdelivr` needs `files`, a list of paths in the repository \
                         such as \"dist/app.js\""
                    )
                })?,
        };
        Ok(Self {
            root: root.to_path_buf(),
            name,
            package: need("package")?,
            tag: section_tag(&need("tag")?)?,
            tag_prefix,
            corpus: PathBuf::from(shared("corpus").unwrap_or_else(|| "corpus".to_owned())),
            kind,
            manifest,
            code: json
                .get("code")
                .and_then(Value::as_array)
                .map(|a| {
                    a.iter()
                        .filter_map(Value::as_str)
                        .map(str::to_owned)
                        .collect()
                })
                .unwrap_or_default(),
            command,
            install: text("install"),
            key: shared("key"),
            keys,
            changelog,
            security: crate::security::Declared::from_json(
                json.get("security").or_else(|| top.get("security")),
            )?,
            semver_checks,
            require_approver,
            jsdelivr,
        })
    }

    /// The git tag a release of this package is: `v0.2.0`, `publet-core-v0.2.0`.
    #[must_use]
    pub fn git_tag(&self, version: &Version) -> String {
        format!("{}{version}", self.tag_prefix)
    }

    /// The directory holding the manifest, relative to the root: `crates/core`.
    #[must_use]
    pub fn manifest_dir(&self) -> String {
        self.manifest
            .parent()
            .map(|d| d.to_string_lossy().into_owned())
            .unwrap_or_default()
    }

    /// Whether a changed path is part of what this package ships.
    #[must_use]
    pub fn owns(&self, path: &str) -> bool {
        self.code.iter().any(|c| path.starts_with(c.as_str()))
    }

    /// Every key a release may be signed by, each once: the keys enrolled
    /// by login, or, when none are, `key`. Once `keys` exists, a key with no
    /// login behind it is not trusted; parsing refuses a `key` none enrols.
    #[must_use]
    pub fn trusted_keys(&self) -> Vec<String> {
        if self.keys.is_empty() {
            return self.key.iter().cloned().collect();
        }
        let mut all: Vec<String> = Vec::new();
        for key in self.keys.values().flatten() {
            if !all.contains(key) {
                all.push(key.clone());
            }
        }
        all
    }

    /// The keys enrolled for a GitHub login, which is compared lowercase,
    /// as GitHub compares logins.
    #[must_use]
    pub fn keys_of(&self, login: &str) -> &[String] {
        self.keys
            .get(&login.to_lowercase())
            .map_or(&[], Vec::as_slice)
    }

    /// The corpus directory, as an absolute path under the root.
    pub fn corpus_dir(&self) -> PathBuf {
        self.root.join(&self.corpus)
    }

    /// The package publet's source directory: `<corpus>/publets/<package>`.
    pub fn package_dir(&self) -> PathBuf {
        self.corpus_dir().join("publets").join(&self.package)
    }

    /// The directory of unreleased changes, relative to the root, as git
    /// names it: one file per change, so pull requests that each record one
    /// never touch the same file.
    pub fn unreleased_rel(&self) -> String {
        self.publet_rel("unreleased")
    }

    /// The next release's summary, relative to the root, as git names it.
    pub fn summary_rel(&self) -> String {
        format!("{}/{SUMMARY}", self.unreleased_rel())
    }

    /// The single list of unreleased changes pubrel 0.5 kept, relative to
    /// the root. It is still read, and the next release removes it.
    pub fn legacy_rel(&self) -> String {
        self.publet_rel("unreleased.json")
    }

    fn publet_rel(&self, name: &str) -> String {
        self.corpus
            .join("publets")
            .join(&self.package)
            .join(name)
            .to_string_lossy()
            .into_owned()
    }

    /// The corpus's lock, relative to the root, as git names it.
    pub fn lock_rel(&self) -> String {
        self.corpus
            .join("corpus.lock")
            .to_string_lossy()
            .into_owned()
    }

    /// The manifest, relative to the root, as git names it.
    pub fn manifest_rel(&self) -> String {
        self.manifest.to_string_lossy().into_owned()
    }

    /// The manifest's current version.
    ///
    /// # Errors
    ///
    /// Returns a message if the manifest cannot be read, or if
    /// [`crate::manifest::read`] fails on its text.
    pub fn manifest_version(&self) -> Result<Version, String> {
        let text = std::fs::read_to_string(self.root.join(&self.manifest))
            .map_err(|e| format!("{}: {e}", self.manifest.display()))?;
        crate::manifest::read(&text, self.kind)
    }

    /// The crate's name, as its manifest states it: `[package].name`.
    ///
    /// # Errors
    ///
    /// Returns a message if the manifest cannot be read or names no package.
    pub fn crate_name(&self) -> Result<String, String> {
        let text = std::fs::read_to_string(self.root.join(&self.manifest))
            .map_err(|e| format!("{}: {e}", self.manifest.display()))?;
        let doc: toml_edit::DocumentMut = text
            .parse()
            .map_err(|e| format!("{}: not TOML: {e}", self.manifest.display()))?;
        doc.get("package")
            .and_then(|p| p.get("name"))
            .and_then(toml_edit::Item::as_str)
            .map(str::to_owned)
            .ok_or_else(|| format!("{} names no [package]", self.manifest.display()))
    }
}

/// One recorded change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    /// One of [`version::CATEGORIES`].
    pub category: String,
    /// What changed, in a sentence.
    pub change: String,
}

/// Where a recorded change comes from, for `pubrel propose`. A release
/// carries none of it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Origin {
    /// The questions it answers, by name.
    pub answers: Vec<String>,
    /// What `pubrel propose --write` calculated it from.
    pub calculated: Option<Calculated>,
}

/// A calculated change: what from, and the change as it was written, which
/// tells whether a person has edited it since.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Calculated {
    /// What it was calculated from.
    pub from: String,
    /// The change as calculated.
    pub change: Change,
}

/// Where the change in a file's text comes from; nothing for one that
/// doesn't say.
#[must_use]
pub fn origin(text: &str) -> Origin {
    let json: Value = serde_json::from_str(text).unwrap_or_default();
    let made = json.get("calculated");
    let field = |key: &str| Some(made?.get(key)?.as_str()?.to_owned());
    Origin {
        answers: json
            .get("answers")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|a| a.as_str().map(str::to_owned))
            .collect(),
        calculated: field("from")
            .zip(field("category").zip(field("change")))
            .map(|(from, (category, change))| Calculated {
                from,
                change: Change { category, change },
            }),
    }
}

/// The file in the unreleased directory that holds the next release's
/// summary; every other `.json` file there is one change.
pub const SUMMARY: &str = "summary.md";

/// One change, checked: a known category and a description.
fn checked(row: &Value) -> Result<Change, String> {
    let field = |k: &str| {
        row.get(k)
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned()
    };
    let (category, change) = (field("category"), field("change"));
    if !version::known(&category) || change.trim().is_empty() {
        return Err(format!(
            "each change needs a known category ({}) and a description: {row}",
            version::CATEGORIES.join(", ")
        ));
    }
    Ok(Change { category, change })
}

/// The change one file of the unreleased directory records.
///
/// # Errors
///
/// Returns a message naming `name` if the text is not JSON, or if it has a
/// category not in [`version::CATEGORIES`] or a blank `change`.
pub fn change(text: &str, name: &str) -> Result<Change, String> {
    let json: Value = serde_json::from_str(text).map_err(|e| format!("{name}: {e}"))?;
    checked(&json).map_err(|e| format!("{name}: {e}"))
}

/// The changes a pubrel 0.5 `unreleased.json` lists. `None`, for a file
/// that does not exist, lists none.
///
/// # Errors
///
/// Returns a message if the text is not JSON, or if a row of `changes` has
/// a category not in [`version::CATEGORIES`] or a blank `change`.
pub fn changes(text: Option<&str>) -> Result<Vec<Change>, String> {
    let Some(text) = text else {
        return Ok(Vec::new());
    };
    let json: Value = serde_json::from_str(text).map_err(|e| format!("unreleased.json: {e}"))?;
    json.get("changes")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .map(checked)
        .collect()
}

/// The summary a pubrel 0.5 `unreleased.json` gives the next release, if
/// any.
#[must_use]
pub fn summary(text: Option<&str>) -> Option<String> {
    let json: Value = serde_json::from_str(text?).ok()?;
    json.get("summary").and_then(Value::as_str).and_then(brief)
}

/// A summary's text, trimmed; `None` if it is blank.
#[must_use]
pub fn brief(text: &str) -> Option<String> {
    Some(text.trim())
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
}

/// The file name a change recorded at `stamp` (`20261029T090622Z`) takes:
/// the stamp, then the change's first words. Names sort in the order the
/// changes were recorded, and two branches recording changes never pick
/// the same one unless they record the same words in the same second. One
/// `taken` says exists already gets a number.
#[must_use]
pub fn fragment_name(stamp: &str, change: &str, taken: impl Fn(&str) -> bool) -> String {
    let mut slug = String::new();
    for word in change
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| !w.is_empty())
    {
        if !slug.is_empty() && slug.len() + word.len() >= 40 {
            break;
        }
        if !slug.is_empty() {
            slug.push('-');
        }
        slug.push_str(&word.to_ascii_lowercase());
    }
    slug.truncate(40);
    if slug.is_empty() {
        slug.push_str("change");
    }
    let base = format!("{stamp}-{slug}");
    let mut name = format!("{base}.json");
    let mut n = 2;
    while taken(&name) {
        name = format!("{base}-{n}.json");
        n += 1;
    }
    name
}

/// Write one change to `path`, with where it comes from if that is known,
/// creating its directory if need be.
///
/// # Errors
///
/// Returns a message if the directory cannot be created or the file cannot
/// be written.
pub fn write_change(path: &Path, row: &Change, origin: &Origin) -> Result<(), String> {
    let mut json = json!({"category": row.category, "change": row.change});
    if !origin.answers.is_empty() {
        json["answers"] = json!(origin.answers);
    }
    if let Some(made) = &origin.calculated {
        json["calculated"] = json!({
            "from": made.from,
            "category": made.change.category,
            "change": made.change.change,
        });
    }
    write_text(
        path,
        &(serde_json::to_string_pretty(&json).map_err(|e| e.to_string())? + "\n"),
    )
}

/// Write `text` to `path`, creating its directory if need be.
///
/// # Errors
///
/// Returns a message if the directory cannot be created or the file cannot
/// be written.
pub fn write_text(path: &Path, text: &str) -> Result<(), String> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    std::fs::write(path, text).map_err(|e| format!("{}: {e}", path.display()))
}

/// What a summary claim's content puts between the version and the summary:
/// "pubrel 0.5.0 in brief: ...".
const BRIEF: &str = " in brief: ";

/// Whether the summary claim `content` is the summary of `version` of
/// `cfg`: its content reads "`<name> <version> in brief: ...`".
#[must_use]
pub fn summarizes(cfg: &Config, content: &str, version: &Version) -> bool {
    content.starts_with(&format!("{}{version}{BRIEF}", prefix(cfg)))
}

/// The security claim the lock records for the release it publishes, if
/// it is that release's: its content reads "`<name> <version> passed`".
/// A lock keeps an earlier release's security claim after a release that
/// records none, and that claim speaks for the earlier release only.
#[must_use]
pub fn current_security(cfg: &Config, lock_text: Option<&str>) -> Option<String> {
    let cid = locked(lock_text, &format!("{}#security", cfg.package))?;
    let version = published_version(cfg, lock_text).ok()??;
    let content = read_object(cfg, &cid).ok()?;
    content
        .pointer("/body/content")
        .and_then(Value::as_str)?
        .starts_with(&format!("{}{version} passed", prefix(cfg)))
        .then_some(cid)
}

/// What every claim's content about a release of `cfg` starts with.
fn prefix(cfg: &Config) -> String {
    format!("{} ", cfg.name)
}

/// The package publet's source for a release.
#[must_use]
pub fn package_source(
    cfg: &Config,
    version: &Version,
    date: &str,
    commit: &str,
    rows: &[Change],
    summary: Option<&str>,
    security: &[crate::security::Row],
) -> Value {
    let tag = cfg.git_tag(version);
    let (name, check, expect) = match &cfg.command {
        Some((name, check)) => (name.clone(), check.clone(), format!("{name} {version}")),
        None => (cfg.name.clone(), String::new(), String::new()),
    };
    let scope = format!("the published release {tag} of {}", cfg.name);
    let columns =
        |names: &[&str]| -> Vec<Value> { names.iter().map(|n| json!({"name": n})).collect() };
    let mut source = json!({
        "slug": cfg.package, "tag": cfg.tag, "created": format!("{date}T00:00:00Z"),
        "title": cfg.name,
        "claims": {
            "identity": {
                "class": "archival", "scope": scope,
                "content": format!("{} {version} is released as {tag} from commit {commit}.", cfg.name),
                "data": {"columns": columns(&["name", "version", "check", "expect", "tag", "commit"]),
                         "rows": [[name, version.to_string(), check, expect, tag, commit]]},
                "sources": [{"ref": cfg.name, "revision": commit}],
            },
            "release": {
                "class": "archival", "scope": scope,
                "content": format!("{} {version} was released on {date} from commit {commit} with these changes.", cfg.name),
                "depends": ["#identity"],
                "data": {"columns": columns(&["category", "change"]),
                         "rows": rows.iter().map(|r| json!([r.category, r.change])).collect::<Vec<_>>()},
                "sources": [{"ref": cfg.name, "revision": commit}],
            },
        },
        "sections": [
            {"heading": "Identity", "items": [{"ref": "#identity"}]},
            {"heading": "Release", "items": [{"ref": "#release"}]},
        ],
    });
    if let Some(summary) = summary {
        source["claims"]["summary"] = json!({
            "class": "archival", "scope": scope,
            "content": format!("{}{version}{BRIEF}{summary}", prefix(cfg)),
            "depends": ["#release"],
            "sources": [{"ref": cfg.name, "revision": commit}],
        });
        if let Some(sections) = source["sections"].as_array_mut() {
            sections.insert(
                0,
                json!({"heading": "Summary", "items": [{"ref": "#summary"}]}),
            );
        }
    }
    if !security.is_empty() {
        source["claims"]["security"] = json!({
            "class": "archival", "scope": scope,
            "content": format!(
                "{} {version} passed these security checks before release on {date}.",
                cfg.name
            ),
            "depends": ["#identity"],
            "data": {"columns": columns(&["kind", "name", "command", "tool", "result"]),
                     "rows": security.iter()
                        .map(|r| json!([r.kind, r.name, r.command, r.tool, r.result]))
                        .collect::<Vec<_>>()},
            "sources": [{"ref": cfg.name, "revision": commit}],
        });
        if let Some(sections) = source["sections"].as_array_mut() {
            sections.push(json!({"heading": "Security", "items": [{"ref": "#security"}]}));
        }
    }
    source
}

// --- pub --------------------------------------------------------------------

/// The `pub` releases this pubrel works with.
static PUB_REQUIRED: std::sync::LazyLock<semver::VersionReq> = std::sync::LazyLock::new(|| {
    semver::VersionReq::parse(">=0.1.0, <0.11.0").unwrap_or(semver::VersionReq::STAR)
});

/// The `pub` to drive: `$PUB`, or `pub` on the PATH.
pub fn pub_program() -> String {
    std::env::var("PUB").unwrap_or_else(|_| "pub".to_owned())
}

/// Confirm the `pub` this will drive is one pubrel is tested with: at
/// least 0.1.0 and below 0.11.0. pub 0.2.0 changed only render pipelines'
/// tool requirements, pub 0.3.0 only what it accepts of definitions and
/// generation records, and the object size limit, and pub 0.4.0 only that readers
/// refuse unsigned generation records and count only signed evidence, and pub 0.5.0 only
/// that keys and signatures are dated when they are made, and pub 0.6.0 that
/// new keys are ML-DSA-87 and new objects sha2-384, Ed25519 staying for legacy
/// keys (pub 0.6.1 adds the `PUB_SIGNER` hook), and pub 0.7, not yet released,
/// only its command line (the pub* exit codes, a one-line `pub --version`),
/// and pub 0.8.0 adds `pub key succeed` and `pub corpus attest` (a corpus's
/// move to a KMS-held key, and the attestation of its legacy objects),
/// and pub 0.9.0 that `pub publish` exports only what it publishes and what that
/// names, no longer all its store holds, and `pub build` refuses undated sources,
/// and pub 0.10.0 that a parent corpus's records count only as far as its
/// manifest covers them or its publisher signed them;
/// pubrel reads either, and relies on nothing else of these, as its suite
/// passing against each released one confirms. 0.7 was admitted ahead of
/// its release, on pubrel#160's run against publet main's `pub`. CI runs the
/// suite against pub 0.10.0 (its tools pin, publet tag v0.10.0). A later minor
/// version is admitted once the suite passes against it.
///
/// # Errors
///
/// Returns a message if it cannot run or is not such a release.
pub fn require_pub() -> Result<(), String> {
    let program = pub_program();
    let out = Command::new(&program)
        .arg("--version")
        .output()
        .map_err(|e| format!("cannot run `{program} --version` ({e}); install a released pub"))?;
    let first = String::from_utf8_lossy(&out.stdout)
        .lines()
        .next()
        .unwrap_or_default()
        .to_owned();
    let version = first
        .strip_prefix("pub ")
        .and_then(|v| version::parse(v).ok())
        .filter(|v| PUB_REQUIRED.matches(v));
    if version.is_none() {
        return Err(format!(
            "pubrel drives a released pub from 0.1 to 0.10, and `{program} --version` says \
             {first:?}; install one: cargo install --locked --git \
             https://github.com/Sustenaut/publet --tag v0.10.0 publet-cli"
        ));
    }
    Ok(())
}

/// Run `pub` in `dir`, and return what it printed to stdout.
///
/// # Errors
///
/// Returns a message if `pub` cannot be started, or, with its stdout and
/// stderr, if it exits non-zero.
pub fn run_pub(dir: &Path, args: &[&str]) -> Result<String, String> {
    let out = Command::new(pub_program())
        .args(args)
        .current_dir(dir)
        .output()
        .map_err(|e| format!("cannot run pub: {e}"))?;
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    if out.status.success() {
        Ok(text)
    } else {
        Err(format!(
            "pub {} failed:\n{text}{}",
            args.join(" "),
            String::from_utf8_lossy(&out.stderr)
        ))
    }
}

pub use crate::published::read_object;

/// The identifier a lock records for `slug`.
#[must_use]
pub fn locked(lock_text: Option<&str>, slug: &str) -> Option<String> {
    let json: Value = serde_json::from_str(lock_text?).ok()?;
    json.get("publets")?
        .as_array()?
        .iter()
        .find(|r| r.get("slug").and_then(Value::as_str) == Some(slug))?
        .get("cid")?
        .as_str()
        .map(str::to_owned)
}

/// The version a lock's published package identity states. `None` if the
/// lock records no identity for the package.
///
/// # Errors
///
/// Returns a message if the identity is recorded but
/// [`read_object`] fails on it, or it states no version, or the version is
/// not plain `MAJOR.MINOR.PATCH`.
pub fn published_version(cfg: &Config, lock_text: Option<&str>) -> Result<Option<Version>, String> {
    let Some(cid) = locked(lock_text, &format!("{}#identity", cfg.package)) else {
        return Ok(None);
    };
    let object = read_object(cfg, &cid)?;
    let stated = object
        .pointer("/body/data/rows/0/1")
        .and_then(Value::as_str)
        .ok_or_else(|| format!("{cid} states no version"))?;
    version::parse(stated).map(Some)
}

/// A published release, read back from its `release` claim.
pub struct Release {
    /// The version released.
    pub version: Version,
    /// The release date, `YYYY-MM-DD`, as the claim states it.
    pub date: String,
    /// The commit released from, as the claim states it.
    pub commit: String,
    /// The `release` claim's identifier.
    pub cid: String,
    /// The changes released, as (category, change) pairs.
    pub rows: Vec<(String, String)>,
    /// The release's summary, if it has one.
    pub summary: Option<String>,
    /// The security record, if the release has one.
    pub security: Vec<crate::security::Row>,
}

/// A `release` claim's changes, as (category, change) pairs.
fn change_rows(object: &Value) -> Vec<(String, String)> {
    object
        .pointer("/body/data/rows")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|r| {
            Some((
                r.get(0)?.as_str()?.to_owned(),
                r.get(1)?.as_str()?.to_owned(),
            ))
        })
        .collect()
}

/// The `from` and `to` of a `supersedes` relation, if `object` is one.
fn superseded(object: &Value) -> Option<(String, String)> {
    if object.get("type").and_then(Value::as_str) != Some("claim.relation")
        || object.pointer("/body/kind").and_then(Value::as_str) != Some("supersedes")
    {
        return None;
    }
    let end = |at: &str| {
        object
            .pointer(at)
            .and_then(Value::as_str)
            .map(str::to_owned)
    };
    Some((end("/body/from")?, end("/body/to")?))
}

/// The `release` claims of the package's lineage: the one the corpus lock
/// records and each it supersedes, back to the first. `None` if the lock
/// records no `release` claim. The edges are read from the corpus of the
/// branch at hand, so a claim on the walk that supersedes more than one
/// claim is refused: a branch could otherwise add an edge that leads the
/// walk to a claim of its own.
fn lineage(
    cfg: &Config,
    lock: Option<&str>,
    supersedes: &HashMap<String, Vec<String>>,
) -> Result<Option<HashSet<String>>, String> {
    let Some(current) = locked(lock, &format!("{}#release", cfg.package)) else {
        return Ok(None);
    };
    let mut lineage = HashSet::new();
    let mut at = Some(current);
    while let Some(cid) = at.filter(|c| lineage.insert(c.clone())) {
        at = match supersedes.get(&cid).map(Vec::as_slice) {
            None | Some([]) => None,
            Some([one]) => Some(one.clone()),
            Some(several) => {
                return Err(format!(
                    "the release claim {cid} supersedes {} claims ({}). A release supersedes one",
                    several.len(),
                    several.join(", ")
                ));
            }
        };
    }
    Ok(Some(lineage))
}

/// The releases of a lineage, one per version: two claims of the lineage
/// that state one version are refused, unless one of them is `locked`, the
/// `release` claim the corpus lock records, which is then the one kept.
fn one_per_version<T>(
    found: Vec<(Release, T)>,
    locked: Option<&str>,
) -> Result<Vec<(Release, T)>, String> {
    let mut out: Vec<(Release, T)> = Vec::with_capacity(found.len());
    for (release, extra) in found {
        let Some(at) = out.iter().position(|(r, _)| r.version == release.version) else {
            out.push((release, extra));
            continue;
        };
        if Some(release.cid.as_str()) == locked {
            out[at] = (release, extra);
        } else if Some(out[at].0.cid.as_str()) != locked {
            return Err(format!(
                "the release {} has two release records ({}, {}). A release records one",
                release.version, out[at].0.cid, release.cid
            ));
        }
    }
    Ok(out)
}

/// A security claim read from the corpus: its identifier, the version it
/// states, the claims it depends on, and its rows.
struct SecurityClaim {
    /// The claim's identifier.
    cid: String,
    /// The version the claim says passed its checks.
    version: Version,
    /// The claims it depends on: the release's identity claim among them.
    depends: Vec<String>,
    /// The checks that ran, one row each.
    rows: Vec<crate::security::Row>,
}

/// The identifiers a claim's `depends` names.
fn depends(object: &Value) -> Vec<String> {
    object
        .pointer("/body/depends")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|d| d.as_str().map(str::to_owned))
        .collect()
}

/// The one security claim that belongs to the release of `version` whose
/// identity claim is `identity`: a security claim states the version it
/// passed and depends on that release's identity. A corpus may also hold
/// another attempt's security claim for the same version, which depends on
/// that attempt's identity, so it never stands in for this release's. Two
/// claims for one identity are refused, unless one of them is `locked`,
/// the security claim the corpus lock records: a release cut again on the
/// same day from the same commit after a refused attempt has the same
/// identity, and the lock names the one this release carries.
fn security_of<'a>(
    identity: Option<&str>,
    version: &Version,
    claims: &'a [SecurityClaim],
    locked: Option<&str>,
) -> Result<Option<&'a SecurityClaim>, String> {
    let Some(identity) = identity else {
        return Ok(None);
    };
    let found: Vec<&SecurityClaim> = claims
        .iter()
        .filter(|c| c.version == *version && c.depends.iter().any(|d| d == identity))
        .collect();
    match found.as_slice() {
        [] => Ok(None),
        [one] => Ok(Some(*one)),
        several if locked.is_some_and(|l| several.iter().any(|c| c.cid == l)) => Ok(several
            .iter()
            .copied()
            .find(|c| Some(c.cid.as_str()) == locked)),
        several => Err(format!(
            "the release {version} has {} security records ({}). A release records one",
            several.len(),
            several
                .iter()
                .map(|c| c.cid.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        )),
    }
}

/// Every published release of the package, newest first: the `release`
/// claim's lineage, read from the corpus's objects. The lineage runs from
/// the `release` claim the corpus lock records back along its `supersedes`
/// edges, so another attempt's records the corpus also holds are not read
/// as releases. Each release carries the security record that depends on
/// its own identity claim.
///
/// # Errors
///
/// Returns a message if one release has more than one security record, a
/// claim of the lineage supersedes more than one claim, or two claims of
/// the lineage state one version.
pub fn releases(cfg: &Config) -> Result<Vec<Release>, String> {
    let prefix = prefix(cfg);
    let mut out = Vec::new();
    let mut identities: Vec<Option<String>> = Vec::new();
    let mut security: Vec<SecurityClaim> = Vec::new();
    let mut summaries: Vec<(Version, String)> = Vec::new();
    let mut supersedes: HashMap<String, Vec<String>> = HashMap::new();
    let dir = cfg.corpus_dir().join("objects");
    let Ok(entries) = std::fs::read_dir(&dir) else {
        return Ok(out);
    };
    for entry in entries.filter_map(Result::ok) {
        let name = entry.file_name().to_string_lossy().into_owned();
        let Some(stem) = name.strip_suffix(".cbor") else {
            continue;
        };
        let cid = stem.replace('_', ":");
        let Ok(object) = read_object(cfg, &cid) else {
            continue;
        };
        if let Some((from, to)) = superseded(&object) {
            let edges = supersedes.entry(from).or_default();
            if !edges.contains(&to) {
                edges.push(to);
            }
            continue;
        }
        if object.get("type").and_then(Value::as_str) != Some("claim.prose") {
            continue;
        }
        let content = object
            .pointer("/body/content")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let Some(rest) = content.strip_prefix(&prefix) else {
            continue;
        };
        // "<version> in brief: <summary>"
        if let Some((v, summary)) = rest.split_once(BRIEF) {
            if let Ok(version) = version::parse(v) {
                summaries.push((version, summary.to_owned()));
            }
            continue;
        }
        let words: Vec<&str> = rest.split_whitespace().collect();
        // "<version> passed these security checks before release on <date>."
        if let (Some(v), Some(&"passed")) = (words.first(), words.get(1)) {
            if let Ok(version) = version::parse(v) {
                security.push(SecurityClaim {
                    depends: depends(&object),
                    rows: security_rows(&object),
                    cid,
                    version,
                });
            }
            continue;
        }
        // "<version> was released on <date> from commit <sha> with these changes."
        let (Some(v), Some(&"was"), Some(date), Some(commit)) =
            (words.first(), words.get(1), words.get(4), words.get(7))
        else {
            continue;
        };
        let Ok(version) = version::parse(v) else {
            continue;
        };
        let rows = change_rows(&object);
        identities.push(depends(&object).into_iter().next());
        out.push(Release {
            version,
            date: (*date).to_owned(),
            commit: (*commit).to_owned(),
            cid,
            rows,
            summary: None,
            security: Vec::new(),
        });
    }
    let mut found: Vec<(Release, Option<String>)> = out.into_iter().zip(identities).collect();
    let lock = std::fs::read_to_string(cfg.root.join(cfg.lock_rel())).ok();
    let locked_security = locked(lock.as_deref(), &format!("{}#security", cfg.package));
    if let Some(lineage) = lineage(cfg, lock.as_deref(), &supersedes)? {
        found.retain(|(release, _)| lineage.contains(&release.cid));
        let current = locked(lock.as_deref(), &format!("{}#release", cfg.package));
        found = one_per_version(found, current.as_deref())?;
    }
    let mut out = Vec::with_capacity(found.len());
    for (mut release, identity) in found {
        if let Some(claim) = security_of(
            identity.as_deref(),
            &release.version,
            &security,
            locked_security.as_deref(),
        )? {
            release.security.clone_from(&claim.rows);
        }
        if let Some((_, text)) = summaries.iter().find(|(v, _)| *v == release.version) {
            release.summary = Some(text.clone());
        }
        out.push(release);
    }
    out.sort_by(|a, b| b.version.cmp(&a.version));
    Ok(out)
}

/// The release the corpus lock records, which must state `version`: the
/// `release` claim the lock names, whose signature check and tag read, not
/// whichever claim of the corpus states that version.
///
/// # Errors
///
/// Returns a message if the lock records no `release` claim, the claim is
/// not one of the package's releases, or it states another version.
pub fn current_release(cfg: &Config, version: &Version) -> Result<Release, String> {
    let lock = std::fs::read_to_string(cfg.root.join(cfg.lock_rel())).ok();
    let cid = locked(lock.as_deref(), &format!("{}#release", cfg.package))
        .ok_or_else(|| format!("the corpus lock records no release of {}", cfg.package))?;
    let release = releases(cfg)?
        .into_iter()
        .find(|r| r.cid == cid)
        .ok_or_else(|| format!("the release record {cid} the corpus lock names is not readable"))?;
    if release.version != *version {
        return Err(format!(
            "the release record {cid} the corpus lock names states {}, not {version}",
            release.version
        ));
    }
    Ok(release)
}

/// Who approved the release a lock records: the `approved_by` row of that
/// release's own security claim (see [`current_security`]), which a
/// release cut in CI carries and one cut on a laptop does not. `None` if there is no such claim or row.
///
/// # Errors
///
/// Returns a message if the claim names more than one approver: a release
/// is approved by one person, whose keys must have signed it.
pub fn approved_by(cfg: &Config, lock_text: Option<&str>) -> Result<Option<String>, String> {
    let Some(cid) = current_security(cfg, lock_text) else {
        return Ok(None);
    };
    let Ok(object) = read_object(cfg, &cid) else {
        return Ok(None);
    };
    approver_in(&cid, &security_rows(&object))
}

/// The one `approved_by` row among a security claim's `rows`, if any.
fn approver_in(cid: &str, rows: &[crate::security::Row]) -> Result<Option<String>, String> {
    let named: Vec<&str> = rows
        .iter()
        .filter(|r| r.kind == "approval" && r.name == "approved_by")
        .map(|r| r.result.as_str())
        .collect();
    match named.as_slice() {
        [] => Ok(None),
        [one] => Ok(Some((*one).to_owned())),
        several => Err(format!(
            "{cid} names {} approvers ({}). A release records one `approved_by`",
            several.len(),
            several.join(", ")
        )),
    }
}

/// A security claim's rows: kind, name, command, tool, result.
fn security_rows(object: &Value) -> Vec<crate::security::Row> {
    object
        .pointer("/body/data/rows")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|r| {
            let cell = |i: usize| r.get(i).and_then(Value::as_str).map(str::to_owned);
            Some(crate::security::Row {
                kind: cell(0)?,
                name: cell(1)?,
                command: cell(2)?,
                tool: cell(3)?,
                result: cell(4)?,
            })
        })
        .collect()
}

/// One release as a changelog section.
#[must_use]
pub fn section(r: &Release) -> String {
    use std::fmt::Write as _;
    let mut out = format!(
        "## {} - {}\n\nCommit `{}`; release record `{}`.\n\n",
        r.version,
        r.date,
        r.commit.chars().take(12).collect::<String>(),
        r.cid
    );
    if let Some(summary) = &r.summary {
        let _ = write!(out, "{summary}\n\n");
    }
    for category in version::CATEGORIES {
        let entries: Vec<&String> = r
            .rows
            .iter()
            .filter(|(c, _)| c == category)
            .map(|(_, e)| e)
            .collect();
        if entries.is_empty() {
            continue;
        }
        let mut title = category.to_owned();
        if let Some(first) = title.get_mut(0..1) {
            first.make_ascii_uppercase();
        }
        let _ = writeln!(out, "### {title}");
        for e in entries {
            let _ = writeln!(out, "- {e}");
        }
        out.push('\n');
    }
    if !r.security.is_empty() {
        let _ = writeln!(out, "### Security checks");
        for row in &r.security {
            if row.kind == "fact" {
                let _ = writeln!(out, "- {}: `{}`", row.name, row.result);
            } else if row.kind == "approval" {
                let _ = writeln!(out, "- {}: {}", row.name, row.result);
            } else if row.tool.is_empty() {
                let _ = writeln!(out, "- {}: `{}` -- {}", row.name, row.command, row.result);
            } else {
                let _ = writeln!(
                    out,
                    "- {}: `{}` ({}) -- {}",
                    row.name, row.command, row.tool, row.result
                );
            }
        }
        out.push('\n');
    }
    out
}

/// A path inside the repository, as a URL path takes it: relative, with
/// no `..`, empty or `.` segment, and nothing a URL would read differently.
fn plain_path(path: &str) -> bool {
    !path.is_empty()
        && path
            .split('/')
            .all(|seg| !seg.is_empty() && seg != "." && seg != "..")
        && path
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "-._~/@+".contains(c))
}

/// `tag`, when it has the shape of a Section 9.1 tag, `<domain>-<name>-MM-YYYY`:
/// 3 to 6 letters, six letters, a month 01 to 12 and a four-digit year. `pub`
/// refuses any other when `prepare` publishes the package publet, so a
/// `release.json` with one is refused here, before anything else runs: by
/// `check` on the pull request that brings it, not by the first `prepare`.
fn section_tag(tag: &str) -> Result<String, String> {
    let bad = || {
        format!(
            "release.json's tag {tag} does not match <domain>-<name>-MM-YYYY: 3-6 letters, \
             six letters, a two-digit month (01-12) and a four-digit year, such as PKG-STHEME-11-2026"
        )
    };
    let letters = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphabetic());
    let digits = |s: &str, n: usize| s.len() == n && s.bytes().all(|b| b.is_ascii_digit());
    let parts: Vec<&str> = tag.split('-').collect();
    let [domain, name, month, year] = parts.as_slice() else {
        return Err(bad());
    };
    let month_ok = digits(month, 2) && matches!(month.parse::<u32>(), Ok(1..=12));
    let domain_ok = letters(domain) && (3..=6).contains(&domain.len());
    let name_ok = letters(name) && name.len() == 6;
    if domain_ok && name_ok && month_ok && digits(year, 4) {
        Ok(tag.to_owned())
    } else {
        Err(bad())
    }
}

/// `release.json`'s `keys`: an object from GitHub login to a non-empty
/// list of key identifiers. Absent is empty. A `key` beside it must be one
/// a login enrols: every key that signs releases has a person behind it.
fn enrolled(
    json: Option<&Value>,
    key: Option<String>,
) -> Result<BTreeMap<String, Vec<String>>, String> {
    const SHAPE: &str = "release.json's `keys` maps a GitHub login, in lowercase, to the \
                         list of its key identifiers: {\"octo-cat\": [\"pub:sha2-384:...\"]}";
    let Some(json) = json else {
        return Ok(BTreeMap::new());
    };
    let map = json.as_object().ok_or(SHAPE)?;
    let mut keys = BTreeMap::new();
    for (login, list) in map {
        let login_ok = !login.is_empty()
            && login
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
        if !login_ok {
            return Err(format!("{SHAPE}; {login:?} is not a lowercase login"));
        }
        let list = list
            .as_array()
            .filter(|l| !l.is_empty())
            .and_then(|l| {
                l.iter()
                    .map(|k| {
                        k.as_str()
                            .filter(|k| k.starts_with("pub:"))
                            .map(str::to_owned)
                    })
                    .collect::<Option<Vec<_>>>()
            })
            .ok_or_else(|| format!("{SHAPE}; {login}'s entry is not a list of key identifiers"))?;
        keys.insert(login.clone(), list);
    }
    if let Some(key) = key.filter(|k| !keys.values().flatten().any(|e| e == k)) {
        return Err(format!(
            "release.json names `key` {key}, but no login's `keys` enrols it; list it under \
             the login of the person it belongs to"
        ));
    }
    Ok(keys)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    // covers: record::section_tag
    #[test]
    fn a_tag_has_the_shape_of_a_section_9_1_tag() {
        for good in [
            "PKG-STHEME-11-2026",
            "PKG-PUBPRL-10-2026",
            "ABCDEF-SUSTUI-01-2027",
        ] {
            assert_eq!(section_tag(good).unwrap(), good);
        }
        for bad in [
            "PKG-SUI-11-2026",
            "PKG-SUSTUI-13-2026",
            "PKG-SUSTUI-00-2026",
            "PK-SUSTUI-11-2026",
            "PKG-SUSTUI-11-26",
            "PKG-SUST1I-11-2026",
            "PKG-SUSTUI-11",
            "PKG-SUSTUI-11-2026-X",
            "",
        ] {
            assert!(
                section_tag(bad)
                    .unwrap_err()
                    .contains("<domain>-<name>-MM-YYYY"),
                "{bad}"
            );
        }
    }

    fn release_of(cid: &str, version: &str) -> Release {
        Release {
            version: version::parse(version).unwrap(),
            date: "2026-12-18".to_owned(),
            commit: "0".repeat(40),
            cid: cid.to_owned(),
            rows: Vec::new(),
            summary: None,
            security: Vec::new(),
        }
    }

    // covers: record::one_per_version
    #[test]
    fn a_lineage_keeps_one_release_per_version() {
        let found = || {
            vec![
                (release_of("pub:planted", "0.2.0"), ()),
                (release_of("pub:locked", "0.2.0"), ()),
                (release_of("pub:older", "0.1.0"), ()),
            ]
        };
        let kept = one_per_version(found(), Some("pub:locked")).unwrap();
        let cids: Vec<&str> = kept.iter().map(|(r, ())| r.cid.as_str()).collect();
        assert_eq!(cids, ["pub:locked", "pub:older"]);
        let refused = one_per_version(found(), Some("pub:other")).err().unwrap();
        assert!(
            refused.contains("0.2.0 has two release records (pub:planted, pub:locked)"),
            "{refused}"
        );
        assert!(one_per_version(found(), None).is_err());
    }

    // covers: record::security_of
    #[test]
    fn a_release_carries_the_security_record_of_its_own_identity() {
        let v = version::parse("0.2.0").unwrap();
        let claim = |cid: &str, version: &str, identity: &str| SecurityClaim {
            cid: cid.to_owned(),
            version: version::parse(version).unwrap(),
            depends: vec![identity.to_owned()],
            rows: Vec::new(),
        };
        let ours = claim("pub:ours", "0.2.0", "pub:id");
        let other_attempt = claim("pub:other", "0.2.0", "pub:id-of-another-attempt");
        let older = claim("pub:older", "0.1.0", "pub:id");
        let claims = [other_attempt, ours, older];
        let found = security_of(Some("pub:id"), &v, &claims, None)
            .unwrap()
            .unwrap();
        assert_eq!(found.cid, "pub:ours");
        assert!(security_of(None, &v, &claims, None).unwrap().is_none());
        assert!(
            security_of(Some("pub:none"), &v, &claims, None)
                .unwrap()
                .is_none()
        );
        let twice = [
            claim("pub:a", "0.2.0", "pub:id"),
            claim("pub:b", "0.2.0", "pub:id"),
        ];
        let refused = security_of(Some("pub:id"), &v, &twice, None).err().unwrap();
        assert!(
            refused.contains("has 2 security records (pub:a, pub:b)"),
            "{refused}"
        );
        let locked = security_of(Some("pub:id"), &v, &twice, Some("pub:b"))
            .unwrap()
            .unwrap();
        assert_eq!(locked.cid, "pub:b");
        assert!(security_of(Some("pub:id"), &v, &twice, Some("pub:c")).is_err());
    }

    // covers: record::PUB_REQUIRED
    #[test]
    fn the_releases_of_pub_it_drives_are_from_0_1_up_to_0_10() {
        let admits = |v: &str| PUB_REQUIRED.matches(&version::parse(v).unwrap());
        for good in [
            "0.1.0", "0.2.3", "0.3.0", "0.3.9", "0.4.0", "0.4.9", "0.5.0", "0.5.9", "0.6.0",
            "0.6.1", "0.7.0", "0.7.9", "0.8.0", "0.8.9", "0.9.0", "0.9.9", "0.10.0", "0.10.9",
        ] {
            assert!(admits(good), "{good}");
        }
        for bad in ["0.0.9", "0.11.0", "1.0.0"] {
            assert!(!admits(bad), "{bad}");
        }
    }

    // covers: record::plain_path
    #[test]
    fn a_jsdelivr_file_is_a_plain_path_in_the_repository() {
        for ok in ["app/app.js", "dist/x.min.css", "a/b-c_d~e@1+2"] {
            assert!(plain_path(ok), "{ok}");
        }
        for bad in [
            "", "/abs", "a//b", "../up", "a/./b", "a b", "a?b", "a#b", "a/",
        ] {
            assert!(!plain_path(bad), "{bad}");
        }
    }

    // covers: record::changes
    #[test]
    fn unreleased_rows_are_validated() {
        let ok = changes(Some(
            r#"{"changes": [{"category": "added", "change": "x"}]}"#,
        ))
        .unwrap();
        assert_eq!(ok.len(), 1);
        assert!(
            changes(Some(
                r#"{"changes": [{"category": "nope", "change": "x"}]}"#
            ))
            .is_err()
        );
        assert!(
            changes(Some(
                r#"{"changes": [{"category": "fixed", "change": " "}]}"#
            ))
            .is_err()
        );
        assert!(changes(None).unwrap().is_empty());
    }

    // covers: record::change
    #[test]
    fn a_change_file_is_validated_and_named_in_errors() {
        let ok = change(r#"{"category": "fixed", "change": "x"}"#, "a.json").unwrap();
        assert_eq!(ok.category, "fixed");
        let bad = change(r#"{"category": "nope", "change": "x"}"#, "b.json").unwrap_err();
        assert!(bad.starts_with("b.json: "), "{bad}");
        assert!(
            change("not json", "c.json")
                .unwrap_err()
                .starts_with("c.json: ")
        );
    }

    // covers: record::fragment_name
    #[test]
    fn a_change_file_is_named_by_its_stamp_and_first_words() {
        let none = |_: &str| false;
        assert_eq!(
            fragment_name("20261029T090622Z", "Fixed: `add` on Windows!", none),
            "20261029T090622Z-fixed-add-on-windows.json"
        );
        assert_eq!(
            fragment_name("20261029T090622Z", "ünïcode ✓", none),
            "20261029T090622Z-n-code.json"
        );
        assert_eq!(fragment_name("S", "✓", none), "S-change.json");
        let long = fragment_name("S", &"word ".repeat(30), none);
        assert!(long.len() <= "S-.json".len() + 40, "{long}");
        assert!(!long.contains("--") && !long.ends_with("-.json"), "{long}");
        let taken = |n: &str| n == "S-a.json" || n == "S-a-2.json";
        assert_eq!(fragment_name("S", "a", taken), "S-a-3.json");
    }

    // covers: record::brief
    #[test]
    fn a_brief_is_trimmed_and_never_blank() {
        assert_eq!(brief(" Faster.\n").as_deref(), Some("Faster."));
        assert_eq!(brief(" \n"), None);
    }

    // covers: record::summarizes
    // The lock keeps the last summary after a release without one; it is
    // that earlier release's, and the new release is not held to it.
    #[test]
    fn a_summary_belongs_to_the_version_it_names() {
        let cfg = Config::parse_all(
            std::path::Path::new("/repo"),
            r#"{"name": "demo", "package": "pkg.demo", "tag": "PKG-DEMODE-10-2026",
                "corpus": "corpus", "manifest": {"kind": "cargo-package", "path": "Cargo.toml"},
                "code": ["src/"]}"#,
            "release.json",
        )
        .unwrap()
        .remove(0);
        let v010 = Version::new(0, 1, 0);
        let v011 = Version::new(0, 1, 1);
        let content = "demo 0.1.0 in brief: the first release.";
        assert!(summarizes(&cfg, content, &v010));
        assert!(!summarizes(&cfg, content, &v011));
        assert!(!summarizes(&cfg, "other 0.1.0 in brief: x", &v010));
    }

    // covers: record::summary
    #[test]
    fn a_summary_is_optional_and_never_blank() {
        assert_eq!(
            summary(Some(r#"{"changes": [], "summary": " Faster. "}"#)).as_deref(),
            Some("Faster.")
        );
        assert_eq!(summary(Some(r#"{"changes": [], "summary": "  "}"#)), None);
        assert_eq!(summary(Some(r#"{"changes": []}"#)), None);
        assert_eq!(summary(None), None);
    }

    // covers: record::locked
    #[test]
    fn a_lock_row_is_found_by_slug() {
        let lock = r#"{"publets": [{"slug": "pkg.x#identity", "cid": "pub:sha2-256:abc"}]}"#;
        assert_eq!(
            locked(Some(lock), "pkg.x#identity").as_deref(),
            Some("pub:sha2-256:abc")
        );
        assert_eq!(locked(Some(lock), "pkg.y#identity"), None);
        assert_eq!(locked(None, "pkg.x#identity"), None);
    }

    fn with_keys(extra: &str) -> Result<Vec<Config>, String> {
        Config::parse_all(
            Path::new("/r"),
            &format!(
                r#"{{"name": "demo", "package": "pkg.demo", "tag": "PKG-DEMODE-10-2026",
                    "manifest": {{"kind": "cargo-package", "path": "Cargo.toml"}}{extra}}}"#
            ),
            "release.json",
        )
    }

    // covers: record::enrolled
    #[test]
    fn keys_map_lowercase_logins_to_lists_of_key_identifiers() {
        let cfg = with_keys(
            r#", "key": "pub:sha2-256:b", "keys": {"octo-cat": ["pub:sha2-256:a", "pub:sha2-256:b"],
                "mona": ["pub:sha2-256:b"]}"#,
        )
        .unwrap()
        .remove(0);
        assert_eq!(
            cfg.keys_of("Octo-Cat"),
            ["pub:sha2-256:a", "pub:sha2-256:b"]
        );
        assert!(cfg.keys_of("stranger").is_empty());
        // `key` beside `keys` is one they enrol, and each key is trusted
        // once, in the order of the logins.
        assert_eq!(cfg.trusted_keys(), ["pub:sha2-256:b", "pub:sha2-256:a"]);
        let stray =
            with_keys(r#", "key": "pub:sha2-256:c", "keys": {"octo-cat": ["pub:sha2-256:a"]}"#)
                .err()
                .unwrap();
        assert!(stray.contains("no login's `keys` enrols it"), "{stray}");
        for bad in [
            r#", "keys": ["pub:sha2-256:a"]"#,
            r#", "keys": {"Octo-Cat": ["pub:sha2-256:a"]}"#,
            r#", "keys": {"": ["pub:sha2-256:a"]}"#,
            r#", "keys": {"octo-cat": []}"#,
            r#", "keys": {"octo-cat": "pub:sha2-256:a"}"#,
            r#", "keys": {"octo-cat": ["sha2-256:a"]}"#,
        ] {
            let refused = with_keys(bad).err().unwrap();
            assert!(
                refused.starts_with("release.json's `keys` maps"),
                "{bad}: {refused}"
            );
        }
    }

    // covers: record::Config::trusted_keys
    #[test]
    fn without_keys_the_one_key_is_trusted() {
        let cfg = with_keys(r#", "key": "pub:sha2-256:b""#).unwrap().remove(0);
        assert_eq!(cfg.trusted_keys(), ["pub:sha2-256:b"]);
        assert!(with_keys("").unwrap()[0].trusted_keys().is_empty());
    }

    // covers: record::Config::parse_all
    // `require-approver` is off unless set, and needs `keys` when it is.
    #[test]
    fn require_approver_needs_enrolled_keys() {
        assert!(!with_keys("").unwrap()[0].require_approver);
        let on =
            with_keys(r#", "require-approver": true, "keys": {"octo-cat": ["pub:sha2-256:a"]}"#)
                .unwrap()
                .remove(0);
        assert!(on.require_approver);
        let refused = with_keys(r#", "require-approver": true, "key": "pub:sha2-256:a""#)
            .err()
            .unwrap();
        assert!(refused.contains("so it needs `keys`"), "{refused}");
    }

    // covers: record::keys_and_approver
    // require-approver is a strict boolean. The top's true applies to every
    // package, a package may set true under a top that leaves it unset or
    // false, and a package's false under the top's true is refused.
    #[test]
    fn require_approver_is_strict_and_the_top_true_binds_every_package() {
        let two = |top: &str, a: &str, b: &str| {
            Config::parse_all(
                Path::new("/r"),
                &format!(
                    r#"{{"keys": {{"octo-cat": ["pub:sha2-256:a"]}}{top}, "packages": [
                    {{"name": "a", "package": "pkg.a", "tag": "PKG-AAAAAA-10-2026",
                      "manifest": {{"kind": "cargo-package", "path": "a/Cargo.toml"}}{a}}},
                    {{"name": "b", "package": "pkg.b", "tag": "PKG-BBBBBB-10-2026",
                      "manifest": {{"kind": "cargo-package", "path": "b/Cargo.toml"}}{b}}}]}}"#
                ),
                "release.json",
            )
            .map(|all| all.iter().map(|c| c.require_approver).collect::<Vec<_>>())
        };
        let on = r#", "require-approver": true"#;
        let off = r#", "require-approver": false"#;
        assert_eq!(two(on, "", ""), Ok(vec![true, true]));
        assert_eq!(two("", on, ""), Ok(vec![true, false]));
        assert_eq!(two(off, on, ""), Ok(vec![true, false]));
        assert_eq!(two(on, on, ""), Ok(vec![true, true]));
        let loosened = two(on, "", off).unwrap_err();
        assert!(
            loosened.starts_with("b: release.json requires an approver for every package"),
            "{loosened}"
        );
        for bad in [
            r#", "require-approver": "true""#,
            r#", "require-approver": 1"#,
            r#", "require-approver": null"#,
        ] {
            let top = two(bad, "", "").unwrap_err();
            assert!(
                top.contains("at the top of release.json must be true or false"),
                "{top}"
            );
            let own = two("", bad, "").unwrap_err();
            assert!(
                own.starts_with("a: `require-approver` in its entry"),
                "{own}"
            );
        }
    }

    // covers: record::approver_in
    // A security claim names no approver, one, or -- refused -- several.
    #[test]
    fn a_release_records_at_most_one_approver() {
        let row = |kind: &str, name: &str, result: &str| crate::security::Row {
            kind: kind.to_owned(),
            name: name.to_owned(),
            command: String::new(),
            tool: String::new(),
            result: result.to_owned(),
        };
        let fact = row("fact", "approved_by", "mona");
        let a = row("approval", "approved_by", "octo-cat");
        let b = row("approval", "approved_by", "mona");
        let url = row("approval", "approval", "https://x/1");
        assert_eq!(approver_in("c", &[fact.clone(), url.clone()]), Ok(None));
        assert_eq!(
            approver_in("c", &[fact, a.clone(), url]),
            Ok(Some("octo-cat".to_owned()))
        );
        let two = approver_in("c", &[a.clone(), b]).unwrap_err();
        assert!(
            two.contains("c names 2 approvers (octo-cat, mona)"),
            "{two}"
        );
        // The same login twice is still two rows, and refused.
        assert!(approver_in("c", &[a.clone(), a]).is_err());
    }
}
