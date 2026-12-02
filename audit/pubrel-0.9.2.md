---
package: pubrel
version: 0.9.2
standard: 45390b67d5e4cbf27491f4de7ea4a2ca013482e4ebc474978fd5a1d49c65e163
blocking: 0
date: 2026-12-02
auditor: pubrules audit prepare (pubrules 0.54.1), judged rules reviewed by Claude Code following rust-crate-quality
commit: e17bdcb8ce188092b620c684ff06ec2f7ead9db6
last-release: v0.9.1
---

# Quality audit: pubrel 0.9.2

Audited against the Rust crate standard named above, at `e17bdcb` (#119's
merge). 0.9.2 is the version `pubrel next --package pubrel` gives for its one
unreleased row, a `fixed` one: `pubrel prepare` drives pub 0.5 as well as 0.1
to 0.4. pubrel is a binary-only crate, so section 9 applies.

What changed since `v0.9.1`, in `src/`: `src/record.rs` alone, where the
range of `pub` releases pubrel drives is `>=0.1.0, <0.6.0` (was `<0.5.0`),
with its module and function docs, its error message and its unit test. The
README's one line on that range follows. The rest of the diff is the nightly's:
pubrules 0.51.0 to 0.54.1, whose `ci.yml` replaces `pr.yml`, `queue.yml`,
`main.yml` and `nightly.yml` with the same jobs, the integrations scan pin
and its `integrations.json`, and the review's license list. `Cargo.toml`,
`Cargo.lock`, `fuzz/`, `SECURITY.md`, `deny.toml`, `supply-chain/` and
`.github/workflows/release.yml` are the same, byte for byte, as at `v0.9.1`.

pub 0.5.0 changed only that keys and signatures are dated when they are made
(publet-cli's changelog). pubrel's functional suite, 120 scenarios, passed
against pub 0.5.0 built from its tag, and its 44 unit tests pass.

## Blocks a release

None.

## Falls short of the standard

1. **No fuzz target for the published objects `check` reads, nor for the
   JSON prepare reads** (section 4.1; `fuzz/fuzz_targets/`). Carried from
   0.9.1's finding 1, in code that has not changed: `published::read_object`
   (`src/published.rs:135`), `unfinished::relative_parents` and
   `Record::from_json` (`src/unfinished.rs`) have none. SECURITY.md states the
   first. The other entry points the machine lists (`Kind::parse`, `read`,
   `Config::read_all`, `Config::parse_all`, `version::parse`) are reached by
   the manifest, release_json and unreleased_json targets, as in 0.9.1.
2. **50 private items have no doc comment** (section 9.2), counted again on
   a fresh build (`cargo clippy -p pubrel -- -W
   clippy::missing_docs_in_private_items` after touching `src/main.rs`; the
   machine's 0 below comes from a cached build). The same 50 as 0.9.1's
   finding 2: the change added no item.

## Worth considering

3. **curve25519-dalek is vouched for only in part** (section 7). Carried
   from 0.9.1's finding 3: the lock and the vet record are unchanged.
4. **No property tests** (section 3.2; `Cargo.toml`). Carried from 0.9.1's
   finding 4.
5. **On Windows the worktree's links need symlink rights** (section 9.4).
   Carried from 0.9.1's finding 5.
6. **Related tools: newer releases exist** (section 9.8;
   `README.md:449-451`, `:457-458`). Checked on crates.io on 2026-12-02:
   release-plz 0.4.3, knope 0.24.0 and cargo-release 1.1.7, against 0.3.170,
   0.23.0 and 1.1.6 in the rows, as for 0.9.1. New since 0.9.1's report:
   cargo-semver-checks 0.52.0 is out, against 0.51.0 in its row. publet-core
   0.2.0 is out, and Cargo.lock holds 0.1.4, as the row says.
7. **Semicolons joining two ideas** (section 10.1). Carried from 0.9.1's
   finding 7. The change adds one sentence to `require_pub`'s doc
   (`src/record.rs:576-582`), in the shape the paragraph already had: a list
   of what each pub release changed, then "none of which pubrel relies on".

## Sections met

- **Section 9, metadata:** `documentation` points at the README.
- **Section 5, metadata:** description, licence, repository, documentation,
  keywords, categories, `include` and `rust-version` are set.
- **Section 5, include:** every pattern is anchored with `/`.
- **Section 5, publish-check:** pubrules.mk's `publish-check` builds in
  `target/publish-check`.
- **The standard** asks the same 14 rules to be reviewed as 0.9.1's did (the
  hash is the same), each judged here.
- **Section 9.3 versioned interface:** no command, flag, exit code, output
  meant for scripts, configuration file, workflow input or secret changed.
  The range of `pub` releases pubrel accepts widens, and its error message
  names the newer range and tag. A `pub` that was accepted still is, so the
  row is `fixed` and the release a patch.
- **Section 9.1 and 9.5:** `--help` prints the same text as at `v0.9.1`
  (compared on two builds) and exits 0. The README's install line for `pub`
  names the range the code accepts.
- **Section 3.4 and 9.7:** the one test changed is renamed for the range it
  checks, still `// covers: require_pub`, and checks 0.5.0 and 0.5.9 are
  admitted and 0.6.0 is not.
- **Section 9.4:** the functional suite, 120 scenarios, runs the built
  binary against a real `pub`. It passed against pub 0.5.0 locally, and runs
  in CI on the release pull request.
- **Section 7.1 SECURITY.md:** unchanged, and still true. The jobs it names
  now run from `ci.yml`, which the machine's lines name, on the same events:
  fuzzing runs on the merge queue, on a schedule and on a push to `main`
  whose tree no earlier run tested. Its line at `SECURITY.md:76` is not a
  finding, as 0.9.1's report explains.
- **Sections 3.3, 5.5, 9.2 module docs, and 10.1 for the README:** 0.9.1's
  judgements stand. The source and README they judge differ only in the
  range above, read for this report.
- **Not applicable to a command-line tool (binary only):** §1.1, §1.2, §1.3,
  §1.4, §1.5, §1.6, §1.7, §1.8, §1.9, §2.1, §2.2, §2.3, §2.4, §2.5, §2.6,
  §2.7, §3.1, §5.4.
- **RS-TEST-01:** under a declared exception (no test vectors yet: the
  version arithmetic and the files pubrel reads need cases from an
  independent source, such as Cargo's documented SemVer rules, generated
  outside pubrel), so not reported as a gap.

## Checks run

| Check | Result |
|---|---|
| `cargo doc -p pubrel --no-deps` | pass |
| `cargo clippy -p pubrel --all-targets` | pass |
| `cargo clippy -p pubrel -- -W clippy::missing_docs_in_private_items` | 0 undocumented private item(s) |
| `pubrel --help` | exit 0 |
| `cargo publish --dry-run --locked -p pubrel` | pass |
| `cargo +1.88 check --locked -p pubrel` (MSRV) | pass |
| `make supply-chain-check` (whole repository) | pass |
| `make deny` (whole repository) | pass |
| `make vet` (whole repository) | pass |

## Checks not run

- **`make fuzz-smoke` and `make functional`:** CI runs them on the release pull request.
