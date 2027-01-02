# pubrel

Version a package by what changed, and record each release as a version of
a publet.

A release of a package is a version of its **package publet**: `pkg.<name>`
in the package's own corpus. Its `identity` claim states the version, the
`vX.Y.Z` tag, and the commit. Its `release` claim lists what changed. The
publet's lineage is the release history, and `CHANGELOG.md` is generated
from it. The same tool and workflow release a Rust crate, a Cargo
workspace, or a Python package.

**Documentation:** this README and `pubrel --help` document the tool: its
commands, its files, and the interface it keeps stable.
[`CHANGELOG.md`](CHANGELOG.md) lists every release.
[`SECURITY.md`](SECURITY.md) says how to report a vulnerability and what is
checked.

## Using it

```sh
pubrel init                                  # release.json
pubrel add added "a new subcommand"          # every PR that changes code records a change
pubrel summary "Faster checks, and ..."      # optional: a paragraph opening the release
pubrel next                                  # the version the changes imply
pubrel prepare                               # on a clean main: cut a release PR
```

`pubrel prepare` moves the unreleased changes into the package publet, sets
the manifest version, publishes the package publet with the corpus's key,
regenerates `CHANGELOG.md`, and opens a `release/vX.Y.Z` pull request.
Merging it is the release: CI tags it.

### Unreleased changes: one file each

Each change waits for its release in a file of its own, in the package
publet's `unreleased/` directory:

```text
corpus/publets/pkg.pubrel/unreleased/
  20261029T090622Z-add-writes-each-change-to-a-file-of-its.json
  20261030T141502Z-check-names-the-file-it-could-not-read.json
  summary.md
```

`pubrel add` names each file by when the change was recorded (UTC) and its
first words, and writes `{"category": ..., "change": ...}` to it.
`pubrel summary` writes `summary.md`. Two pull requests that each record a
change add two different files, so they never conflict with each other.
`prepare` reads the files in name order, which is the order they were
recorded in, moves their changes into the release, and deletes them, so a
release pull request only deletes files there and conflicts with no open
pull request either. A file can be written or edited by hand; `next`,
`check` and `prepare` refuse one that is not JSON or has an unknown
category, and name it.

pubrel 0.5 kept every change in one `unreleased.json` beside the
directory. It is still read: its changes come first, then the directory's,
and its summary counts when there is no `summary.md`. The next release
deletes it. Reading it will be dropped in a later release.

### Commands

| Command | What it does |
|---|---|
| `init` | Writes `release.json`. |
| `add CATEGORY CHANGE...` | Records a change under one of `changed`, `removed`, `added`, `fixed`, `security`, `internal`, in a new file in `unreleased/`. |
| `add --answers NAME[,NAME] CATEGORY CHANGE...` | The same, answering questions that `propose` asks, by name. |
| `propose BASE [--links] [--write] [--json]` | Works out the changes to record from what the branch moved, and asks about what the code can't say. `--write` records the ones it is sure of. See [Calculated changes](#calculated-changes). |
| `summary [TEXT...]` | Sets the next release's summary, in `unreleased/summary.md`. With no text, prints it. |
| `next` | Prints the version the unreleased changes imply. |
| `check BASE` | For CI on a pull request: a change to a `code` path must add a file to `unreleased/`. A release must be exactly the bump its changes require, published, and signed by a key `release.json` trusts (`key`, or one of `keys`) when it names any, and its changelog must be what the package publet gives. The release it checks is the release record the corpus lock names, never another record of the same version that the branch adds. |
| `prepare [--no-pr]` | Cuts a release from `origin/main` in a worktree of its own, never editing this checkout: claims its `release/` branch on `origin` (a claim commit naming a random token, pid and time), works in `.git/pubrel/`, publishes the package publet, commits there, and opens a pull request. `--no-pr` stops after the commit and claims nothing. See [Where a prepare works](#where-a-prepare-works-and-one-that-does-not-finish). |
| `prepare --all [--no-pr]` | Cuts one release of every package with unreleased changes, in one pull request, in dependency order. See [Releasing several packages at once](#releasing-several-packages-at-once). |
| `prepare ... --approved-by LOGIN --approval URL --approved-plan SHA256 --approved-sha COMMIT` | Cuts a release in CI only if `origin/main` plans what was approved, and records who approved it, where, which plan and from which commit in its signed `security` claim. `PUBREL_APPROVED_BY`, `PUBREL_APPROVAL`, `PUBREL_APPROVED_PLAN` and `PUBREL_APPROVED_SHA` stand in for the flags. A release cut without them records no approval. See [Approval](#approval). |
| `ready [--all] [--json]` | Says what `prepare` would release from the commit checked out, and runs every check `prepare` runs before it signs, with no key, branch, push or publish. See [Ready to release](#ready-to-release). |
| `signer LOGIN` | Prints the one ML-DSA-87 key `release.json` enrols for a GitHub login under `keys`: the key a release that person approved is signed with. Fails if it enrols none, or several. See [Keys enrolled by login](#keys-enrolled-by-login). |
| `publish [--dry-run]` | `cargo publish --locked` of a `cargo-package` release, only from its tag. See [Publishing a crate](#publishing-a-crate). |
| `withdraw PR\|BRANCH` | After a release's pull request is closed unmerged: keeps `pub` from publishing its objects again. See [Withdrawing a release](#withdrawing-a-release). |
| `withdraw --unfinished [BRANCH]` | Clears what a `prepare` that was killed left: its worktree, its branch and its claim on `origin`. See [Where a prepare works](#where-a-prepare-works-and-one-that-does-not-finish). |
| `changelog` | Regenerates each package's changelog from its package publet. |
| `tag` | For CI on main: for each package whose manifest version is published and not yet tagged, creates the tag and the GitHub release, then refreshes jsDelivr for a package that lists `jsdelivr` files. |
| `--version` (or `version`) | Prints `pubrel X.Y.Z`. |
| `--help` | Prints the usage. |

When `release.json` lists several packages, `--package NAME` (or
`--package=NAME`) names the one that `add`, `propose`, `summary` and `prepare` act on,
and `prepare --all` releases every one that has changes. `next` without it
reports every package. `pubrel --help` (or `-h`, or
`help`) prints the usage to stdout. An unknown command prints it to
stderr, and fails.

## The rules

The version follows mechanically from the categories of what changed since
the last release, under Cargo's flavour of semantic versioning, the one
`cargo` resolves `^` requirements by:

| Category | Meaning | From 1.0.0 | Below 1.0.0 |
|---|---|---|---|
| `changed`, `removed` | an already-published interface changed: commands, flags, output that a program reads, exit codes, file formats, object shapes | major | minor |
| `added` | a new feature | minor | patch |
| `fixed`, `security` | the same functionality | patch | patch |
| `internal` | code changed, nothing users run did: a refactor, a crate moved | none | none |

Below 1.0.0, as Cargo reads `0.y.z`, `y` is the breaking part: `0.3.1` to
`0.4.0` breaks, and `0.3.1` to `0.3.2` does not, whatever it adds. So a
dependent's `^0.3` requirement takes every compatible release and no
breaking one.

A package never released before is first released at its manifest version,
raised to at least 0.1.0. `internal` changes never make a release on their
own. They wait for the next release something else makes, and are listed
in it.

### Withdrawing a release

A release cut by `prepare` but never merged must be withdrawn before the
next one is cut. `prepare` publishes into `pub`'s local store
(`corpus/.publet/`). Closing the release's pull request removes its objects
from git, but not from the store. Before 0.9, `pub` exports all it holds, so
the next release would carry the abandoned one's records too, permanently;
since, it exports only what a release publishes. With any `pub`, the closed
release's branch stays until it is withdrawn, and `prepare` stops at it.

```sh
gh pr close 42                  # the release pull request, unmerged
pubrel withdraw 42              # or the release branch: pubrel withdraw release/v1.2.3
pubrel prepare                  # from main, as usual
```

`pubrel withdraw` lists every object that release added in
`corpus/.draft-discards`, which `pub` never exports, except key objects and
the signatures that rotate a key: those are the corpus's, not the
release's, and the first release is the one that exports its key. It keeps that file out
of git through the clone's own exclude file. It refuses a release that is
already merged, and a branch that adds no release record. Given a pull
request number, it asks `gh` for its state: an open pull request must be
closed first. It then deletes the release branch from `origin` and from
this clone, unless it is a fork's, so the next release can use the name. As a backstop,
`prepare` and `check` refuse a release that carries records naming any
other commit, and `prepare` says so when a release cut again unchanged
reproduces a withdrawn object.

### Where a prepare works, and one that does not finish

`prepare` cuts the release from `origin/main` in a worktree of its own,
under the clone's git directory, detached at main, and plans the release
there, from main's changes, so the checkout you work in is never read for
the plan and never edited: its branch, its uncommitted edits and its files
stay as they were.

Each prepare has a folder of its own, `.git/pubrel/prepare-PID/`. It holds
the prepare's record, `prepare.json` (its pid, its claim's token, its
branch, its claim, and every link it made), written before anything else,
and the worktree, at `tree`. The worktree's `corpus/.publet/` links to the
checkout's store (`objects.redb`), `config` and signing key, never a copy,
with a `drafts.json` of its own. `pub`'s store is a redb database:
transactional, and opened by one process at a time, so a second `pub` waits
out an error rather than corrupting it. The corpus's `.draft-discards` and
the checkout's `.venv` are linked too, each kept out of git by its exact
path in the clone's exclude file, and a release that would commit a link
anyway is refused.

A parent that `corpus.json` names by a relative path, such as
`../../publet-corpus`, would resolve from the worktree to a place that does
not exist. The worktree is nested deep enough (`tree`, or `u/…/tree`) that
each one lands inside the prepare's folder, where a link to the parent as
the checkout reaches it sits; `corpus.json` is never edited, and an
absolute path is used as it is. When the prepare ends, however it ends, the
worktree and the links its record names are removed, only the links, never
what they point at, and nothing else under `.git/pubrel/`.

Before it changes anything, a prepare that opens a pull request claims its
release branch on `origin`: a commit of its own on `origin/main`, with
main's tree, naming a random token, the pid and the time, never the host,
since `origin` may be public, pushed with an empty lease. A
second prepare, from any clone, is refused while the branch is there:
"release/vX is being prepared, or was cut (branch on origin since T);
withdraw it first". The release commit replaces the claim, leased on it.

A release branch this clone already has stops a prepare before it changes
anything: one holding a release commit ("push it or delete it"), or one a
stopped prepare left. A prepare that fails removes its worktree, and the
branch it created (never one it found), and deletes its claim while the
branch is still that claim, so a branch that has gained its release commit
is never deleted. One that was killed leaves them:

```sh
pubrel withdraw --unfinished                   # what stopped prepares in this clone left
pubrel withdraw --unfinished release/v1.2.3    # that release's worktree, branch and claim
```

With no branch it clears only this clone's leftovers: the folders of
prepares no longer running (their worktrees and the links their records
name, and nothing else under `.git/pubrel/`), the branches they were on,
and the claims that name their tokens, even once git's own record of the
worktree is gone, or when the prepare died before it made its branch. A
claim on `origin` with no trace here may be another clone's prepare,
still running, so it is listed with its "Being prepared by pubrel X, token T, pid N, at
T" line and kept; name its branch to clear it. Where `pubrel` cannot tell
whether a prepare's process still runs (Windows), its worktree is kept for
the branch form.

It refuses a branch that holds a release commit, which is a release to
withdraw by its pull request. A claim that cannot be pushed for another
reason, such as the network, says git's own error. `pub`'s store keeps what an unfinished
attempt published. Cut again the same day from the same commit, the release
reproduces those records and carries them as its own. Cut on another day,
the attempt's records, and the signatures of them, differ: `prepare` lists
them in `corpus/.draft-discards`, undoes itself, and says to prepare again,
so the release carries only its own records.

A release may open with a summary, set by `pubrel summary`: a paragraph,
in prose, of what the release is about. It is published as a `summary`
claim, signed with the release, and the changelog and GitHub release show
it above the list of changes. Recording a change keeps it, and `prepare`
moves it into the release with the rows. A release without a summary is not held
to an earlier release's: `check` and `tag` require the summary signed only
when it names the version being released.

## release.json

`release.json` at the repository root says where everything is:

```json
{ "name": "publet-cli", "package": "pkg.publet-cli", "tag": "PKG-PUBCLI-10-2026",
  "corpus": "corpus",
  "manifest": { "kind": "cargo-workspace", "path": "Cargo.toml" },
  "code": ["crates/", "bin/", "porcelain/", "Cargo.toml", "Cargo.lock"],
  "command": { "name": "pub", "check": "pub --version" },
  "install": "cargo install --locked --git https://github.com/schryer/publet --tag {tag} publet-cli",
  "key": "pub:sha2-256:m2smuezcqpjeyy6iofa2pjl47lgbwu254hohndyhs2do34fcrcma" }
```

`tag` is the package's Section 9.1 tag, `<domain>-<name>-MM-YYYY`: 3 to 6 letters,
six letters, a month 01 to 12 and a four-digit year, such as `PKG-STHEME-11-2026`.
`pub` publishes no publet under another, so every command refuses one, and `check` fails
the pull request that brings it.

`key` is the corpus's author, which `pubrel init` records. When
`release.json` enrols no `keys` (see [Keys enrolled by login](#keys-enrolled-by-login)),
it is the key a release must be signed by: `check` and `tag` verify that the
package publet's `identity` and `release` claims carry a valid signature by
it, and that every object they read hashes to its identifier. Without `key`
or `keys` they warn and do not check signatures.

A key is replaced by rotating it (`pub sign --rotate`, publet spec Section
10.5): a new key object names the old one in `rotates`, and both keys sign
it for the purpose `rotation`. `release.json` then names the new key, and
every release from then on must carry its signature. `check` and `tag`
verify only the release being cut, which comes after the rotation, so a
signature by the retired key does not count, and the refusal names the key
that succeeded it. Releases already published are not checked again.

`tag` runs on main after a release merges, and checks the release against
the `release.json` main has then. So merge a change that removes or rotates
a key only when no merged release is still waiting for its tag; otherwise
`tag` refuses that release, as one signed by a key `release.json` no longer
trusts. To recover, put the key back by pull request, let `tag` run, and
remove it again. A package without `semver-checks` may instead leave that
version untagged and cut the next release with a key `release.json`
trusts. A package with `semver-checks` cannot: its next release's API is
checked against the last release's tag, so it needs the first way.

### Keys enrolled by login

A release approved in CI is signed with the approver's own key, which the
engine holds in Cloud KMS (`release-<package>-<login>`). Those keys are
enrolled under `keys`, by the GitHub login, in lowercase, of the person each
belongs to. A login lists one key per algorithm it signs with while the
package moves between them: the laptop's Ed25519 key and the ML-DSA-87 KMS
key, until a reviewed pull request drops the Ed25519 one after its
succession.

```json
{ "keys": { "octo-cat": ["pub:sha2-256:…laptop", "pub:sha2-384:…kms"] } }
```

`check` and `tag` accept a release signed by any enrolled key, and never by
a key that is reached only because an enrolled one rotates from it (see
above). A key still enrolled counts even after its succession, so dropping
it from `keys` is what ends its authority over new releases. When the
release's security record names who approved it (`approved_by`), only the
keys enrolled for that login count: a release signed by one person's key
cannot claim another's approval. A record that names more than one approver
is refused. A release cut without `--approved-by` names none, and any
enrolled key counts for it. Set `"require-approver": true` to refuse such a
release: `prepare` then refuses to cut without `--approved-by`, and `check`
and `tag` refuse a release whose security claim names no approver. It must
be `true` or `false` (a misspelt field name is ignored, like any field
pubrel does not know), and it needs `keys`. Set at the top, it applies to
every package, and no package may set it `false`. A package may set it
`true` on its own. It does not stop a cut on a laptop that passes
`--approved-by` with the login whose key the corpus signs as: nothing asks
GitHub whether that approval happened. The security claim that names the
approver must itself be signed, like the identity and release claims.

Once `keys` exists it is the whole trust set: a
`key` beside it must be one a login enrols, or `release.json` is refused,
and it keeps only its other jobs (the corpus's author on a laptop). `prepare --approved-by
LOGIN` refuses, before anything changes, when `release.json` enrols keys
and the corpus's author (`author=` in its `.publet/config`) is not one
enrolled for that login. `pubrel signer LOGIN` prints the login's one
ML-DSA-87 key, which the cut Job signs as. A key joins `keys` only through
a reviewed pull request: that change is the record of who may sign the
package's releases. `keys` is shared at the top like `key`, or set per package.

A release pull request may not change `release.json`. `check` refuses one
that does, since the keys, the approver it needs and the checks it records
come from `release.json`, and a release must not loosen the rules it is
checked by. Change `release.json` in a pull request of its own, then
prepare the release. `tag`, which runs on main, reads main's.

A repository that releases more than one package lists them under
`packages`. `corpus` and `key` at the top are shared:

```json
{ "corpus": "corpus", "key": "pub:sha2-256:…",
  "packages": [
    { "name": "publet-cli", "package": "pkg.publet-cli", "tag": "PKG-PUBCLI-10-2026",
      "manifest": { "kind": "cargo-workspace", "path": "Cargo.toml" },
      "code": ["crates/", "bin/", "porcelain/", "Cargo.toml", "Cargo.lock"] },
    { "name": "publet-core", "package": "pkg.publet-core", "tag": "PKG-PUBCOR-10-2026",
      "manifest": { "kind": "cargo-package", "path": "crates/publet-core/Cargo.toml" },
      "code": ["crates/publet-core/"] } ] }
```

Each package has its own `unreleased/` directory, package publet, changelog (beside
its manifest: `crates/publet-core/CHANGELOG.md`) and tag prefix
(`publet-core-v0.1.1`). The root package keeps `v`, and `tag-prefix` and
`changelog` override both. `check`, `changelog` and `tag` act on every
package. A changed path belongs to every package whose `code` covers it, so
a change to a crate the workspace also ships is recorded in both
directories. A
workspace bump never moves the pin of a crate released on its own, even
when their versions coincide. That crate's own release pins its new version
in the workspace: in every `cargo-workspace` package's manifest, and in the
repository's root `Cargo.toml`. So where every package is a
`cargo-package` and the root `Cargo.toml` is only the workspace, a crate's
release still moves its pin in `[workspace.dependencies]`. A breaking
release then still resolves, and the crates published after it declare the
version whose API they use.

### Releasing several packages at once

`pubrel prepare --all` releases every package whose unreleased changes
make a release (the ones `pubrel next` gives a version), in one pull
request. Each package is released after the packages it builds on: a crate
released on its own comes before the workspace whose crates depend on it,
so the workspace pins its new version and `Cargo.lock` records it. The
order comes from `cargo metadata`, from normal and build dependencies. A
dev-dependency is not published with a crate, so it does not order
releases. Packages with no order between them keep `release.json`'s order.

Every package's API check and security checks run first, each with its
own `PUBREL_PACKAGE` and `PUBREL_VERSION`. If any fails, nothing is
released and no branch is made. The branch is `release/` and the tags
joined by `+` (`release/publet-algorithms-v0.2.2+v0.2.2`), and the pull
request's title names every tag. When that branch name would pass GitHub's
255-byte limit for a ref, the branch is `release/<first tag>+<n>-more-<hash>`
instead, where `<n>` counts the other tags and `<hash>` is the first twelve
hex digits of the SHA-256 of the full name, and the title is
`Release <first tag> and <n> more`. Either way, the release's commits name
every tag on a `Release tags:` line, which `ready` reads to find a release
still open. The pull request's notes hold each package's under its name. Merging it releases
them all: `check` checks each release it carries, and `tag` tags each
package whose new version main holds. A package with nothing to release is
reported and left out. With one package to release, `--all` cuts the same
release `--package` would.

`install`, optional, is how a release is installed: release notes show it,
with `{tag}` replaced by the release's git tag and `{version}` by its
version.

Manifest kinds: `cargo-workspace` (the workspace version and every internal
path dependency pinned at it), `cargo-package`, `pyproject`, and `npm` (the
top-level `version` of a `package.json`, and the lockfile's own two copies
of it when a `package-lock.json` sits beside it; only those bytes change,
and npm is not run). `command` is optional, and a library has none.

### Served through jsDelivr

[jsDelivr](https://www.jsdelivr.com/) serves every git tag of a public
GitHub repository at `cdn.jsdelivr.net/gh/OWNER/REPO@TAG/PATH` as soon as
the tag exists, so a release needs nothing published there. A package
whose files are loaded that way may list them:

```json
"jsdelivr": { "files": ["app/app.js", "app/style.css"] }
```

After tagging, `pubrel tag` then asks jsDelivr for each file at the new
tag, so the first visitor does not wait while jsDelivr fetches it from
GitHub, and purges the URLs whose version range now resolves to the new
release (`@1`, `@1.2`, and no version). Ranges resolve only against `vX.Y.Z`
tags, so a package with another tag prefix is warmed and not purged. The
repository is `GITHUB_REPOSITORY` in Actions, or what `gh repo view` says.
Either step failing is a warning: the release is already made, and its
files are served all the same. Each path must be a plain path inside the
repository.

## Security checks

`release.json` may declare checks a release must pass, and facts to keep
beside them:

```json
"security": {
  "checks": [
    { "name": "advisories", "run": "cargo deny --locked check", "version": "cargo deny --version" },
    { "name": "supply chain", "run": "cargo vet --locked", "version": "cargo vet --version" }
  ],
  "facts": [
    { "name": "RustSec advisory database", "run": "git -C \"$(ls -d ~/.cargo/advisory-dbs/*/ | head -1)\" rev-parse HEAD" }
  ]
}
```

`pubrel prepare` runs every check before it changes anything, and cuts no
release if one fails. Each check and fact runs with the release it is
checking in its environment, `PUBREL_PACKAGE` (the package's name) and
`PUBREL_VERSION`, and without what the release is signed with (`PUB_SIGNER`
and the `RELEASE_TOKEN` it uses). So a check can judge that release: `pubrules audit --check`
finds the quality audit report for it this way. When that report is
missing, `prepare` names `pubrules audit prepare --package NAME` as the next
step. It records what ran in a `security` claim in the
package publet: each check's command, its tool and version, and the last
line the tool printed, beside each fact's value. The claim is signed with
the release, and the changelog and the GitHub release list it. `check` and
`tag` refuse a release whose record is missing or unsigned. What was
checked for a version is as verifiable as the version itself.

### Approval

A release cut in CI, rather than on a laptop, is the plan someone approved.
`prepare` takes all four of `--approved-by LOGIN` (a GitHub login),
`--approval URL` (an `https://` URL, such as the comment that approved
it), `--approved-plan SHA256` (the plan's SHA-256 that `pubrel ready`
printed) and `--approved-sha COMMIT` (the commit `ready` printed beside
it), or none of them. It plans the release from `origin/main` as `ready`
does and refuses, with `new changes landed after approval`, when that
plan's SHA-256 is not the one approved. A commit that changes nothing the
plan holds leaves it as it was. It then records five rows of kind
`approval` in the `security` claim, signed with the release: the four
values, and `cut_sha`, the commit the release was cut from. The changelog
lists them under its security checks. A package that declares no security
checks gets a `security` claim holding only the approval.

## Ready to release

`pubrel ready` answers, before anyone holds a key, whether `prepare` would
cut a release from this commit, and what it would be. It plans the release
as `prepare` does -- each package, the version it moves from and to, its
tag, summary and changes -- and runs the same checks through the same code:
the API check and every security check `release.json` declares, the
quality audit (`audit/<package>-<version>.md`, through `pubrules audit
--check`) among them. It needs no `pub`, makes no branch or worktree,
pushes nothing and publishes nothing. It runs every check, even after one
fails, and fails with one line per reason, each starting `not ready: `,
with the tool's output indented beneath it:

```console
$ pubrel ready
pubrel 0.9.2 -> 0.9.3 (v0.9.3) from 1a2b3c4d5e6f
  fixed: a fixed change
pubrel check: advisories, licences, bans and sources: advisories ok, bans ok, licenses ok, sources ok
...
plan sha256: 9f0c...
commit: 1a2b3c4d5e6f...
```

`--json` prints `ready`, the `commit` checked out, the plan (`packages`),
its `plan_sha256`, what each check found (`results`) and each failure's
`reason` and `detail`, and sends progress to stderr; it exits non-zero when
the release is not ready, too. The plan lists, for each package, `name`,
`package`, `from`, `to`, `tag`, `summary`, `rows` and the `checks` it must
pass. It holds neither the commit nor anything a check prints, so a commit
that changes nothing released, or running the checks again, names the same
plan. Its SHA-256 is that of the `packages` list's canonical JSON: compact,
with every object's keys sorted. A checkout with changes git does not hold
is not ready, as the plan would not be the commit's; nor is a package with
a `release/` branch on `origin` that is not merged into the commit checked
out: a release already cut, or being prepared. `ready` checks the tree it
is run in; `prepare` checks `origin/main`, so CI runs `ready` on a checkout
of main.

## Publishing a crate

A registry such as crates.io takes a version once. `cargo publish` run from
any commit but the release's would put bytes under that version that no
signed release record describes, and they could not be replaced. So after
CI's `pubrel tag` has tagged a release, publish it with `pubrel publish`,
which refuses, before cargo runs, unless:

- the package is a `cargo-package`, one crate;
- the checkout holds nothing git does not, which cargo would package too;
- the manifest's version is one the package publet records as released;
- `HEAD` is the commit that version's tag names, here and on `origin`,
  so a local tag of the same name cannot stand in for the one CI made.

```console
$ git fetch --tags origin && git switch --detach v0.1.1
$ pubrel publish --dry-run
$ pubrel publish
```

It then runs `cargo publish --locked --manifest-path MANIFEST`, with
`--dry-run` when asked. `prepare` also refreshes `fuzz/Cargo.lock`, where
cargo-fuzz's workspace records the crate, along with the other locks, so a
release leaves no lock naming the version before.

## API checks

A crate released on its own may set `"semver-checks": true` in its
`release.json` entry. Its public API is then compared with the one at its
last release's tag by
[`cargo-semver-checks`](https://github.com/obi1kenobi/cargo-semver-checks),
and may move only as far as the changes recorded since allow:

| recorded | the API may | level |
|---|---|---|
| `changed` or `removed` | break | major |
| `added` | grow, not break | minor |
| anything else | stay as it is | patch |

The level is what the change *is*, not the version it makes: below 1.0 a
break bumps the minor version, and is still a break. So a removed function
recorded as `fixed` fails `check` on its pull request, and again in
`prepare`, with the tool's findings and the `pubrel add` that would record
it. `check` runs it whenever the crate's code changes, and on a release
pull request. A crate never released has nothing to compare against, and
`check` says so.

The baseline is a git tag, so CI needs the tags (`fetch-depth: 0`, as the
shared workflow checks out) and the tool: pass `semver-checks-version`.

## Calculated changes

`pubrel propose BASE` works out what to record for a branch, for each
`cargo-package` in `release.json`. [pubdep](https://github.com/Sustenaut/pubdep)
0.2.1 or later says what moved in each crate, and has to be installed, in
`.venv` or on the `PATH`. pubrel calls no pubdep in any other command.

```console
$ pubrel propose origin/main
demo:
  calculated added: Adds `reach`
  asks code: its other code may have moved too, and nothing above says so
    answer with: pubrel add --answers code CATEGORY 'WHAT IT DOES NOW'
    the category is internal only if it does all that it did, and no more
```

A calculated change never claims less than what happened, and never more.
Where the code can't say which, it is a question. All but `code` come with a
suggestion, which is never recorded by itself:

| What moved | Calculated | Asked |
|---|---|---|
| a public name came, went, or has another signature | `added`, `removed` or `changed` | `code`, about the code beside it |
| other code | | `code` |
| a rule of the crate, or its SPEC | | `rule:ID`, `spec` |
| only comments in its Rust sources, where pubdep compares the crate, tests, workflows, files the crate is published without, a page beside the manifest, or a manifest's comments | `internal` | |
| another file, a source of a crate that pubdep doesn't compare (the workspace leaves it out, or the root has a pyproject.toml), or another key of the crate's manifest, or of the workspace's where the crate takes it | | `file:PATH` |
| a crate below a program, only by `fixed` or `security` changes | the same changes | |
| a crate below a program, in another way | | `below:NAME` |
| a crate below a library, by a break | | `below:NAME` |
| a dependency from outside the workspace: the version in a program's `Cargo.lock`, or the one a library asks for | | `below:dependencies` |

A page is a Markdown file that was there before, is no licence, and that no Rust
source of the repository names outside a comment, a `#![doc = include_str!(…)]`,
or the same above a `mod` or under `#[cfg(doctest)]`. Above a type it counts as
code, as a derive may print it. One that is taken in without its name, by
`include_dir!` or a name put together with `concat!`, is not seen: say so
yourself with `pubrel add`.

- **What it is compared with.** What moved is measured from where the branch
  left `BASE`. What to call it is measured against the crate's last release:
  a type that came and went between two releases is no removal. A change
  still waiting for release that this branch makes untrue is asked about,
  as `note:FILE`.
- **A library** settles its names only when it sets `semver-checks` and
  `cargo-semver-checks` finds no more than they say, as pubdep doesn't see
  every break. See [API checks](#api-checks).
- **Answering.** A question is open until a change this branch records names
  it: `pubrel add --answers code,rule:demo.reach fixed "..."`. `internal` is
  an answer too. A question about what lies below several packages is printed
  once, under all their names, and `pubrel add --package demo,demo-cli` records
  its answer for each; a package with another answer gets it alone. What is
  asked about a package's own code, or what it re-exports, is asked of each.
- **`--links`** has the note suggested for a rule name the scenarios that ran on
  a server's answers: "A rate is used as the office gives it. Partly proved, for
  these answers: The office gives a rate; The office is down". Under the
  question, a line for each says which: `recorded 2026-12-02`, `written by
  hand`, or the faults its calls met. It reads `coverage/links.json`, which
  `pubtest links` makes from a traced run of the suite (`make links`), and needs
  a pubdep that has `classify --links`. Nothing is said of a rule whose scenarios
  name no such answer: they may have run on a fake service.
- **A rule with a proof or a model** has it named in the note instead, with or
  without `--links`: "Proved of a model in Lean: `rate_kept`", or "Checked in
  a Quint model: ...", each with what the rule assumes. Neither is about the code
  itself, which its scenarios run. The question says when one states something
  else than it did, or no longer holds the rule. What the definitions behind it
  say counts as what it states. Whether that is less is for a person to read.
  This, and leaving out comments, needs pubdep 0.3.0, naming a lost proof 0.3.1,
  and following the definitions 0.4.0.
- **`--write`** records the calculated changes, and notes in each file what it
  was calculated from. Run again, it replaces or deletes only those of this
  branch that nobody has edited.

`propose` only reports: open questions don't fail it, and `check` doesn't
read them.

## CI

Every package calls the same workflow:

```yaml
release:
  uses: Sustenaut/pubrel/.github/workflows/release.yml@vX.Y.Z
  with: { pubrel-version: vX.Y.Z }   # add semver-checks-version: 0.51.0 for API checks
  permissions: { contents: write, id-token: write }
```

It has two jobs. `release` runs on a pull request and in a merge queue, and
may only read: the crate it checks is built there, build scripts and all.
`tag` runs on a push to main, and may write. The caller allows both rights
either way, because GitHub starts nothing where a called workflow's job asks
for more than its caller allows.

On a pull request it runs `pubrel check`. On main it runs `pubrel tag`,
which tags a published version and creates the GitHub release, for every
package whose version main now holds: one merged pull request from
`prepare --all` tags each package it releases. A package that fails to tag
does not stop the others, and `tag` fails after trying them all. CI never
signs anything: a release is signed when its package publet is published,
by whoever cut it.

The job runs on GitHub's `ubuntu-latest` unless `runs-on` names another
runner, such as a self-hosted runner scale set (`runs-on: sustenaut-ci`).
A runner without Rust gets the stable toolchain first, to install pubrel,
and a cache it can't reach only means pubrel is built again.

A repository whose tags a ruleset protects needs a pusher the ruleset lets
through, and an organization cannot name GitHub Actions as a bypass actor.
Create a GitHub App with contents write, install it on the repository, and
name it as the tag ruleset's bypass actor. The workflow gets a token of the
app, for that repository alone, in one of two ways.

**From an engine that holds the app's key**, so that no repository does:

```yaml
release:
  uses: Sustenaut/pubrel/.github/workflows/release.yml@vX.Y.Z
  with: { pubrel-version: vX.Y.Z, engine: https://engine.example }
  permissions: { contents: write, id-token: write }
```

On a push to main the workflow runs `pubrel tag --due`, which prints each tag
main publishes that is not there yet. If there is one, it sends the run's own
OIDC token (its audience is the engine's address) to `POST
ENGINE/release-tokens`. The engine answers 201 with `{"token": ...}`, or
`{"refused": "why"}`. A refusal (4xx) ends the job. No answer, or a 5xx, is
asked again for five minutes, as the engine may be being deployed. Where
nothing is due the engine isn't asked, so one that is down stops releases and
no other merge. The token is ended when the job is.

A repository the engine itself is built with needs a way round it. Keep the
key in an environment that only main may enter, name it as `app-environment`,
and pass the two secrets below as well: GitHub gives a called workflow its
environment's secret only where the caller names it. The key is then used,
with a warning, when the engine gives no token.

**From the key itself**, as secrets:

```yaml
release:
  uses: Sustenaut/pubrel/.github/workflows/release.yml@vX.Y.Z
  with: { pubrel-version: vX.Y.Z }
  permissions: { contents: write, id-token: write }
  secrets:
    RELEASE_APP_CLIENT_ID: ${{ secrets.RELEASE_APP_CLIENT_ID }}
    RELEASE_APP_KEY: ${{ secrets.RELEASE_APP_KEY }}
```

With neither it uses the workflow's own token. Pull request and merge queue
runs never get the app's token, and never tag.

## Why pubrel

- **The version is decided when a change lands, not at release time.** The
  pull request that makes a change records its category with `pubrel add`.
  `pubrel check` fails a pull request that changes a `code` path without
  recording a change. It also fails a release pull request whose version
  is not exactly the bump its changes require. Nobody chooses a version, and no commit
  message is parsed for one.
- **The release record is signed and checked.** Each release is a version
  of the package publet, signed with the corpus's key by whoever cuts it.
  `check` and `tag` verify that signature, and the hash of every object
  they read, with `publet-core`. They do it in CI, where no signing key is
  present.
- **What was checked is part of the release.** Declared security checks
  run before a release is cut, and their record is signed with it.
- **One tool for Rust, Python and npm.** The same commands and workflow
  release a Cargo package, a Cargo workspace with crates versioned on
  their own, a `pyproject.toml` package, and a `package.json` package.

## Related tools

Each was checked with `cargo info` at the version given. Its approach was
read from its own source or README.

| Tool | Version checked | How it picks a version | How pubrel differs |
|---|---|---|---|
| [release-plz](https://crates.io/crates/release-plz) | 0.3.170 | From conventional-commit messages (its crates.io description). It depends on `git-cliff-core`. | pubrel reads an explicit category row per change, not commit messages. |
| [knope](https://crates.io/crates/knope) | 0.23.0 | From conventional commits and changeset files in `.changeset/` (its README and source). | Its changeset files are the nearest thing to pubrel's rows. pubrel also signs the release record and checks the signature in CI. |
| [cargo-release](https://crates.io/crates/cargo-release) | 1.1.6 | The person releasing names it: `cargo release LEVEL\|VERSION`. | pubrel derives the version from recorded changes, and CI checks it. |

pubrel builds on these rather than reimplementing them:

| Crate | Version | What pubrel uses it for |
|---|---|---|
| [cargo-semver-checks](https://crates.io/crates/cargo-semver-checks) | 0.51.0 | Run as a tool, to compare a crate's API with its last release. |
| [`publet-core`](https://crates.io/crates/publet-core) | 0.3.1 | Canonical CBOR, content identifiers and signatures (ML-DSA-87, and legacy Ed25519), to read the package publet back and verify its signatures. |
| [`semver`](https://crates.io/crates/semver) | 1 | Versions, and the range of `pub` releases it drives. |
| [`toml_edit`](https://crates.io/crates/toml_edit) | 0.22 | Setting a manifest's version, keeping its comments and layout. 0.25.21 is out (crates.io, 2026-12-16); pubrel stays on 0.22 until the crates 0.25 brings in (`toml_parser`, `toml_writer`, `winnow` 1) are vetted. |
| [`serde_json`](https://crates.io/crates/serde_json) | 1 | `release.json`, the unreleased changes and the corpus lock. |

## Installation

```sh
cargo install --locked pubrel
```

Each GitHub release also names its own version
(`cargo install --locked pubrel --version X.Y.Z`).

Cutting a release (`pubrel prepare`) drives `pub` 0.1 to 0.10 (0.10.0 is the
latest released) to
build and publish the package publet, which signs it. That happens on the
machine of whoever cuts it:

```sh
cargo install --locked --git https://github.com/Sustenaut/publet --tag v0.10.0 publet-cli
```

Everything else (`next`, `check`, `tag`, `changelog`) reads the package
publet and verifies its signatures itself, with `publet-core`. So CI needs
only `pubrel`, `git`, and `gh` for `tag`.

## Versioning

pubrel's own releases follow Cargo's convention, through pubrel itself.
From 1.0, a breaking change bumps the major version, an addition the minor
version, and a fix the patch version. Below 1.0 each shifts one place: at
`0.y.z`, a break bumps `y` and anything compatible bumps `z`.

pubrel has no library API, so cargo-semver-checks does not apply to it.
Its versioned interface is what users and scripts depend on. A change to
any of the following is recorded as `changed` or `removed`:

- **Commands and flags:** those in the table under [Commands](#commands).
- **Exit codes:** 0 on success, and 1 on any failure, including an unknown
  command. Error messages go to stderr.
- **Output meant for scripts:**
  - `pubrel --version` prints `pubrel X.Y.Z`. The release workflow matches
    that line.
  - `pubrel next` prints the version alone. When `release.json` lists
    several packages and no `--package` is given, it prints one line per
    package: `NAME VERSION`, or `NAME: ` followed by why there is nothing
    to release.
  - `pubrel ready --json` prints its report, whether or not the release may be
    cut. Its keys are under [Ready to release](#ready-to-release).
  - `pubrel propose --json` prints, for each package, the notes it can
    calculate, those already written and the questions, and the packages it
    can't calculate.

  All other output is for people.
- **Files it reads and writes:** `release.json`, each package's
  `unreleased/` directory (one `.json` file per change, and
  `summary.md`), the claims it publishes in the package publet (which
  later versions read back), and the generated `CHANGELOG.md`.
- **The reusable workflow** `.github/workflows/release.yml`, its inputs
  and its secrets.

## Minimum Rust version

pubrel builds on Rust 1.88 (`rust-version` in `Cargo.toml`), the first
release where `let` chains are stable. CI builds it there, and every
release from 1.88 to 1.99 was checked when it was set. The repository
develops on the Rust that `rust-toolchain.toml` pins, and a scheduled run
tests the latest stable and beta. The minimum may rise in a release that
bumps the minor version, never in a patch release.

## Security

Report a vulnerability privately, through the repository's Security tab
("Report a vulnerability"). [`SECURITY.md`](SECURITY.md) says how, and
describes what is checked and what is not.
[`SUPPLY-CHAIN.md`](SUPPLY-CHAIN.md) lists every crate pubrel builds, and
how each is vouched for.

## Developing

```sh
make venv          # hash-locked Python environment for the functional suite
make check         # fmt, clippy, unit tests, docs, and the Gherkin suite
```

Testing is split as in publet. Rust unit tests cover invariants with no
user-visible surface, such as the bump arithmetic and manifest editing.
A Gherkin suite (`tests/features`) covers the behaviour of every command.
It drives the built binary against throwaway
repositories with a real `pub` and a fake `gh`. Binaries
are resolved from `PUBREL_BIN_DIR` and `PUB_BIN_DIR`. The shared testing
setup is [pubrules](https://github.com/schryer/pubrules)'s: the plugin those
fixtures and the common steps come from, `pubrules.mk`, the hash-locked pins,
and the CI workflow. `make sync-check` fails if the managed copies drift.

Part of what `pubrel check` reads from a pull request is fuzzed (`fuzz/`):
`release.json`, the unreleased changes, the corpus lock, and the manifests with
the version arithmetic. So is what `propose` reads of a branch. On a release pull request, `check` also reads the
package publet's objects from `corpus/objects/` and verifies their
signatures. That code is covered by the Gherkin suite and unit tests, and
is not fuzzed. `make fuzz-smoke` replays every input that once
found a bug (`fuzz/regressions/`), then fuzzes each target for a minute.
It needs nightly Rust and cargo-fuzz.

Two rules that span several people and branches, the release flow around an
audit and whose key may sign a release, are modelled in Quint ([models/](models/README.md)):
`make models` searches every order of their steps for one that breaks them.

pubrel's own CI calls its own release workflow from the checkout, so it is
held to the rules it provides.

## Licence

Apache-2.0: see [`LICENSE`](LICENSE).
