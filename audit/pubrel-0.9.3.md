---
package: pubrel
version: 0.9.3
standard: 45390b67d5e4cbf27491f4de7ea4a2ca013482e4ebc474978fd5a1d49c65e163
blocking: 0
date: 2026-12-15
auditor: pubrules audit prepare (pubrules 0.59.0), judged rules reviewed by Claude Code following rust-crate-quality
commit: 3fbcfa178a0d25a6aad0ee7a835c25dc4129e008
last-release: v0.9.2
---

# Quality audit: pubrel 0.9.3

Audited against the Rust crate standard named above, at `3fbcfa1` (#132's
merge). 0.9.3 is the version `pubrel next --package pubrel` gives for its four
unreleased rows. Two are `added`, which is a patch release before 1.0: `pubrel
ready`, and `prepare`'s four approval flags. One is `fixed`: `prepare` runs
every security check before it reports. One is `security`: serde_json 1.0.157.
pubrel is a binary-only crate, so section 9 applies.

What changed since `v0.9.2`, in `src/`:
- `src/ready.rs` is new: the plan's canonical JSON, its SHA-256 and the
  `ready` report.
- `src/security.rs`: `run` collects every failure, and `Approval` reads and
  checks the four approval values and turns them into `approval` rows.
- `src/unfinished.rs`: `open_releases` finds a release branch already open on
  origin. A branch whose tags are all on origin counts as done.
- `src/main.rs`: the `ready` command, and `prepare`'s approval check, which
  refuses with "new changes landed after approval".
- `src/record.rs`: two lines that render the approval rows.

`fuzz/src/lib.rs` compiles `src/ready.rs`, which `security.rs` now imports.
The README gains "Ready to release" and "Approval". The rest of the diff is the
nightly's: the pubrules pin, the integrations pin, and serde_json and serde in
both lock files and in `supply-chain/imports.lock`. `Cargo.toml`, `deny.toml`,
`SECURITY.md`, `fuzz/fuzz_targets/` and `.github/workflows/release.yml` are
unchanged since `v0.9.2`.

## Blocks a release

None.

## Falls short of the standard

1. **No fuzz target for the published objects `check` reads, nor for the
   JSON prepare reads, nor for the approval values** (section 4.1;
   `fuzz/fuzz_targets/`). Carried from 0.9.2's finding 1:
   `published::read_object` (`src/published.rs:135`),
   `unfinished::relative_parents` and `Record::from_json` have none.
   - New in this release: `security::Approval::from` (`src/security.rs`)
     checks four values from flags or the environment, and has no target.
     They come from the release workflow, not from a file a stranger writes,
     and their unit test tries the malformed shapes: a partial set, a bad
     login, a non-https URL, wrong-length hex. A target would still be cheap,
     since it is a pure function of four strings.
   - `unfinished::remote_tags` parses `git ls-remote` output from origin, has
     a unit test, and no target either.
   - The entry points the machine lists (`Kind::parse`, `read`,
     `Config::read_all`, `Config::parse_all`, `version::parse`) are reached by
     the manifest, release_json and unreleased_json targets, as in 0.9.2.
2. **53 private items have no doc comment** (section 9.2). That is 50 carried
   from 0.9.2, and three new: `security::hex_of` (`src/security.rs:144`) and
   the fields `api` and `security` of `Checked` (`src/main.rs:771-772`). The
   count comes from `cargo clippy -p pubrel -- -W
   clippy::missing_docs_in_private_items` on a fresh build, after touching
   `src/main.rs`. The machine's 0 below comes from a cached build.

## Worth considering

3. **curve25519-dalek is vouched for only in part** (section 7). Carried
   from 0.9.2's finding 3. The change touches only serde_json and serde in the
   lock.
4. **No property tests** (section 3.2; `Cargo.toml`). Carried from 0.9.2's
   finding 4. `ready::canonical` would gain one: a plan hashes the same
   whatever order its keys are written in. Today one unit test shows this for
   a single pair.
5. **On Windows the worktree's links need symlink rights** (section 9.4).
   Carried from 0.9.2's finding 5.
6. **Related tools: newer releases exist** (section 9.8;
   `README.md:505-507`, `:513-514`). Checked on crates.io on 2026-12-15:
   - release-plz 0.5.0, knope 0.24.0 and cargo-release 1.1.7 are out, against
     0.3.170, 0.23.0 and 1.1.6 in the rows.
   - cargo-semver-checks 0.52.0 is out, against 0.51.0.
   - publet-core 0.2.1 is out. Cargo.lock holds 0.1.4, as the row says.
7. **Semicolons joining two ideas** (section 10.1). Carried from 0.9.2's
   finding 7. The machine now lists 41. The new ones are in the docs of
   `ready.rs` and `security.rs`, in the shape the older ones have: a clause
   that qualifies the one before it, such as "an empty value is no value".

## Sections met

- **§9, metadata:** `documentation` points at the README.
- **The standard** asks the same 14 rules to be reviewed as 0.9.2's did (the
  hash is the same), each judged here.
- **§9.3 versioned interface:** the README names the interface. This release
  adds to it and removes or changes nothing:
  - the `ready [--all] [--json]` command, with its JSON report;
  - `prepare`'s four approval flags and their four variables;
  - the `approval` rows in the signed security claim.
  A `prepare` without the approval flags cuts the same release as before. Its
  one visible difference is that it names every failed security check instead
  of the first, which is a `fixed` row. All rows are `added` or `fixed`, so
  this is a patch release before 1.0.
- **§9.1 and §9.5:** `--help` exits 0, prints to stdout, and gains exactly
  the `ready` command and `prepare`'s four approval flags. Both were compared
  with `v0.9.2`'s output on two release builds. The README's "Commands",
  "Ready to release" and "Approval" sections describe both, with the same flag
  names and variables.
- **§3.4 and §9.7:** the six new `// covers:` comments name items in their
  own module, and each test exercises them:
  - `ready::Failure`, `ready::messages`, `ready::canonical`,
    `ready::plan_sha256` and `ready::report`;
  - `security::Approval::from`, `security::Approval::rows`,
    `security::Approval::plan` and `security::run`;
  - `unfinished::remote_tags` and `unfinished::released`.
  The 50 unit tests pass.
- **§9.4:** the functional suite runs the built binary. Its new
  `ready.feature` and the approval scenarios in `security.feature` passed with
  the rest, 136 scenarios, on #132's branch. CI runs the suite on the release
  pull request.
- **§7.1 SECURITY.md:** unchanged and still true. The jobs it names run from
  `ci.yml`, on the events the machine lists. #132's first merge-queue run
  failed in its fuzz job until `cd8175d` added `ready.rs` to the fuzz crate.
  That is the fuzz build at work, not a finding of fuzzing.
- **§3.3, §5.5 and §9.2 module docs:** 0.9.2's judgements stand.
  `src/ready.rs` opens with a module doc that says what `ready` does and why
  its hash leaves out the commit. The README stays short of the crate's
  internals.
- **§5, metadata:** description, licence, repository, documentation, keywords, categories, `include` and `rust-version` are set.
- **§5, include:** every pattern is anchored with `/`.
- **§5, publish-check:** pubrules.mk's `publish-check` builds in `target/publish-check`.
- **Not applicable to a command-line tool (binary only):** §1.1, §1.2, §1.3, §1.4, §1.5, §1.6, §1.7, §1.8, §1.9, §2.1, §2.2, §2.3, §2.4, §2.5, §2.6, §2.7, §3.1, §5.4.
- **RS-TEST-01:** under a declared exception (no test vectors yet: the version arithmetic and the files pubrel reads need cases from an independent source, such as Cargo's documented SemVer rules, generated outside pubrel), so not reported as a gap.

## Checks run

| Check | Result |
|---|---|
| `cargo doc -p pubrel --no-deps` | pass |
| `cargo clippy -p pubrel --all-targets` | pass |
| `cargo clippy -p pubrel -- -W clippy::missing_docs_in_private_items` | 0 undocumented private item(s) |
| `pubrel --help` | exit 0 |
| `cargo publish --dry-run --locked -p pubrel` (with --allow-dirty: the tree has uncommitted changes) | pass |
| `cargo +1.88 check --locked -p pubrel` (MSRV) | pass |
| `make supply-chain-check` (whole repository) | pass |
| `make deny` (whole repository) | pass |
| `make vet` (whole repository) | pass |

## Checks not run

- **`make fuzz-smoke` and `make functional`:** CI runs them on the release pull request.
