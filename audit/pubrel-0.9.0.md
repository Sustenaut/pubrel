---
package: pubrel
version: 0.9.0
standard: 45390b67d5e4cbf27491f4de7ea4a2ca013482e4ebc474978fd5a1d49c65e163
blocking: 0
date: 2026-12-01
auditor: pubrules audit prepare (pubrules 0.51.0), judged rules reviewed by Claude Code following rust-crate-quality
commit: 80581f391002ce3f733ac2e2a06ab778a8304cde
last-release: v0.8.2
---

# Quality audit: pubrel 0.9.0

Audited against the Rust crate standard named above, at `80581f3`: main at
`c8ef81b`, with the two corrections below. 0.9.0 is the version
`pubrel next --package pubrel` gives for its three unreleased rows: a
`changed` row (#120, release.yml takes the release app's client id), a
`security` row (#122, curve25519-dalek's simd backend forced and one
advisory ignored until 2026-12-14) and an `internal` one (GitHub Actions).
pubrel is a binary-only crate, so section 9 applies. `src/`, `Cargo.toml`,
`Cargo.lock` and the fuzz targets are the same, byte for byte, as at
`v0.8.2`. What changed is release.yml, the managed files, `.cargo/`,
deny and OSV settings, one exemption's note, one new feature file, and
the README's example.

`80581f3` corrects two texts the release would have carried: the `security`
row said pubrel's builds leave the AVX-512 backend out whatever target
features are on (`RUSTFLAGS` replaces that setting, and a `cargo install`
elsewhere does not read it), and SECURITY.md said `cargo deny` and OSV fail
on any advisory.

## Blocks a release

None.

## Falls short of the standard

1. **A dependency with a known advisory ships** (section 7). pubrel builds
   on curve25519-dalek 5.0.0 (RUSTSEC-2026-0620), through publet-core and
   ed25519-dalek. `deny.toml` and both `osv-scanner.toml` files ignore that
   one advisory until 2026-12-14, with the reason, by David's decision of
   2026-11-30, and `tests/features/advisories.feature` fails from that day.
   The faulty backend is not compiled in by this repository's builds or by
   release.yml's installs. A `cargo install pubrel` elsewhere, with
   `avx512ifma` and `avx512vl` on, compiles it in; the advisory's worst case
   for ed25519-dalek is a valid signature rejected. 5.1.0 fixes it (#121,
   on hold). Not counted as blocking, on that decision.
2. **No fuzz target for the published objects `check` reads, nor for the
   JSON prepare reads** (section 4.1; `fuzz/fuzz_targets/`). Carried from
   0.8.2's finding 1, in code that has not changed: `published::read_object`
   (`src/published.rs:135`), `unfinished::relative_parents`
   (`src/unfinished.rs:278`) and `Record::from_json`
   (`src/unfinished.rs:200`) have none. SECURITY.md states the first.
3. **50 private items have no doc comment** (section 9.2), counted on a
   fresh build (`cargo clippy -p pubrel -- -W
   clippy::missing_docs_in_private_items` after touching `src/main.rs`; the
   machine's 0 below comes from a cached build). The same 50 as 0.8.2's
   finding 2.

## Worth considering

4. **No property tests** (section 3.2; `Cargo.toml`). Carried from 0.8.2,
   with the lexical arithmetic on relative parents (`src/unfinished.rs:242`,
   `:263`) as the place they would help most.
5. **On Windows the worktree's links need symlink rights** (section 9.4).
   Carried from 0.8.2's finding 4.
6. **Related tools: newer releases exist** (section 9.8;
   `README.md:449-451`, `:458`). Checked on crates.io on 2026-12-01:
   release-plz 0.4.3, knope 0.24.0 and cargo-release 1.1.7, against 0.3.170,
   0.23.0 and 1.1.6 in the rows. New since 0.8.2: publet-core 0.2.0 is out,
   and Cargo.lock holds 0.1.4, as the row says. cargo-semver-checks 0.51.0
   is the latest.
7. **Semicolons joining two ideas** (section 10.1). Carried from 0.8.2's
   finding 6. The two changed rows use them too.
8. **The client id is first used on main** (section 9.4). release.yml mints
   the app's token only on a push to main, so no pull request check runs it,
   and 0.9.0's own tag is the first use of `client-id`. If the secret were
   missing, the workflow's own token would be used, and the tag ruleset
   would refuse the tag.

## Sections met

- **Section 9, metadata:** `documentation` points at the README.
- **Section 5, metadata:** description, licence, repository, documentation,
  keywords, categories, `include` and `rust-version` are set.
- **Section 5, include:** every pattern is anchored with `/`.
- **Section 5, publish-check:** pubrules.mk's `publish-check` builds in
  `target/publish-check`.
- **The standard** asks the same 14 rules to be reviewed as 0.8.2's did
  (the hash is the same), each judged here.
- **Section 9.3 versioned interface:** no command, flag, exit code or output
  changed. The reusable workflow's secret `RELEASE_APP_ID` became
  `RELEASE_APP_CLIENT_ID`, which breaks a caller that passes the old one; it
  is recorded as `changed`, so below 1.0 a minor, and the row says what a
  caller does. pubrules 0.51.0 writes callers the new secret from pubrel
  0.9.0.
- **Section 9.1:** the README's workflow example passes the new secret, and
  release.yml's header and secret descriptions agree with it.
- **Section 9.4:** `tests/features/advisories.feature` is new, with four
  scenarios (two from an outline), 124 in all; the date guard was seen to
  fail with a past date. With `avx512ifma` and `avx512vl` on, main before
  #122 chose the avx512 backend, and the branch and release.yml's `--config`
  each chose simd, read from the build script's output.
- **Section 7.1 SECURITY.md:** says the ignores, after `80581f3`. The
  machine's finding at `SECURITY.md:78` misreads "fuzzing of part of what
  `check` reads from a pull request", as 0.7.0's report explains: that line
  is under the merge queue and pushes to main, where fuzzing runs.
- **Sections 3.3, 3.4, 9.2 module docs, 9.5, 9.7:** 0.8.2's judgements stand,
  as the source they judge is identical. They were not read again for this
  report, except that `--help` runs and exits 0.
- **Section 5.5, 10.1 README:** one line changed since 0.8.2, read here.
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
