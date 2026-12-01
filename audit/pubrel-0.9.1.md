---
package: pubrel
version: 0.9.1
standard: 45390b67d5e4cbf27491f4de7ea4a2ca013482e4ebc474978fd5a1d49c65e163
blocking: 0
date: 2026-12-01
auditor: pubrules audit prepare (pubrules 0.51.0), judged rules reviewed by Claude Code following rust-crate-quality
commit: 613c954eee8ec76d569f8a53f84fa6aeccf020b6
last-release: v0.9.0
---

# Quality audit: pubrel 0.9.1

Audited against the Rust crate standard named above, at `613c954`: main at
`4aa9490` (#125's merge), with the correction below. 0.9.1 is the version
`pubrel next --package pubrel` gives for its two unreleased rows: a
`security` row (#121, curve25519-dalek 5.0.0 to 5.1.0) and an `internal` one
(#125, the temporary ignores and the forced simd backend go). pubrel is a
binary-only crate, so section 9 applies. `src/`, `Cargo.toml`, the README
and the fuzz targets are the same, byte for byte, as at `v0.9.0`. What
changed: one crate in both lock files, its vet record and SUPPLY-CHAIN.md,
deny and OSV settings, release.yml's two install lines, SECURITY.md, and the
removal of `.cargo/config.toml` and `tests/features/advisories.feature`.

`613c954` corrects SECURITY.md, which said every dependency is covered by an
imported audit, a trusted publisher or an exemption. curve25519-dalek 5.1.0
is covered by the exemption for 5.0.0 and this project's own audit of what
changed since.

## Blocks a release

None.

## Falls short of the standard

1. **No fuzz target for the published objects `check` reads, nor for the
   JSON prepare reads** (section 4.1; `fuzz/fuzz_targets/`). Carried from
   0.9.0's finding 2, in code that has not changed: `published::read_object`
   (`src/published.rs:135`), `unfinished::relative_parents`
   (`src/unfinished.rs:278`) and `Record::from_json`
   (`src/unfinished.rs:200`) have none. SECURITY.md states the first.
2. **50 private items have no doc comment** (section 9.2), counted again on
   a fresh build (`cargo clippy -p pubrel -- -W
   clippy::missing_docs_in_private_items` after touching `src/main.rs`; the
   machine's 0 below comes from a cached build). The same 50 as 0.9.0's
   finding 3.

## Worth considering

3. **curve25519-dalek is vouched for only in part** (section 7). 0.9.0's
   finding 1, a dependency with a known advisory, is resolved: 5.1.0 fixes
   RUSTSEC-2026-0620, and `cargo deny` passes with nothing ignored. The vet
   record is a delta audit, 5.0.0 to 5.1.0, certified by David with the
   reading done by Claude and not by a cryptographer, as its notes say, on
   the exemption for 5.0.0. `cargo vet` counts it as partially audited;
   SUPPLY-CHAIN.md, which pubrules generates, counts it among the audited
   and says "audited by this project", with the same notes in its row.
4. **No property tests** (section 3.2; `Cargo.toml`). Carried from 0.9.0's
   finding 4.
5. **On Windows the worktree's links need symlink rights** (section 9.4).
   Carried from 0.9.0's finding 5.
6. **Related tools: newer releases exist** (section 9.8;
   `README.md:449-451`, `:458`). Checked on crates.io on 2026-12-01, as for
   0.9.0: release-plz 0.4.3, knope 0.24.0 and cargo-release 1.1.7, against
   0.3.170, 0.23.0 and 1.1.6 in the rows; publet-core 0.2.0 is out, and
   Cargo.lock holds 0.1.4, as the row says.
7. **Semicolons joining two ideas** (section 10.1). Carried from 0.9.0's
   finding 7.

## Sections met

- **Section 9, metadata:** `documentation` points at the README.
- **Section 5, metadata:** description, licence, repository, documentation,
  keywords, categories, `include` and `rust-version` are set.
- **Section 5, include:** every pattern is anchored with `/`.
- **Section 5, publish-check:** pubrules.mk's `publish-check` builds in
  `target/publish-check`.
- **The standard** asks the same 14 rules to be reviewed as 0.9.0's did (the
  hash is the same), each judged here.
- **Section 9.3 versioned interface:** no command, flag, exit code, output,
  configuration file or workflow input or secret changed. release.yml's
  installs no longer pass a cargo `--config`; with 5.1.0 in the lock a
  build's AVX-512 backend is the fixed one, so the `security` and `internal`
  rows give a patch.
- **Section 9.4:** 0.9.0's finding 8 is resolved: its push to
  main minted the release app's token with `client-id`, and the app made the
  tag and the release. The functional suite has 120 scenarios: the four of
  `advisories.feature` went with the ignores they guarded.
- **Section 7.1 SECURITY.md:** agrees with deny.toml, which ignores nothing,
  with OSV, which has no ignores, and, after `613c954`, with
  `supply-chain/`. The machine's finding at `SECURITY.md:76` misreads
  "fuzzing of part of what `check` reads from a pull request", as 0.7.0's
  report explains: that line is under the merge queue and pushes to main,
  where fuzzing runs.
- **Sections 3.3, 3.4, 9.1, 9.2 module docs, 9.5, 9.7, 5.5, and 10.1 for the
  README:** 0.9.0's judgements stand, as the source and README they judge
  are identical. They were not read again for this report, and 0.9.0
  carried 3.3, 3.4, 9.2 module docs, 9.5 and 9.7 from 0.8.2. `--help` runs
  and exits 0.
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
