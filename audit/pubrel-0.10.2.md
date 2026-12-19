---
package: pubrel
version: 0.10.2
standard: 45390b67d5e4cbf27491f4de7ea4a2ca013482e4ebc474978fd5a1d49c65e163
blocking: 0
date: 2026-12-19
auditor: rust-crate-quality
commit: 7b35a952094f53db74adbd017d62fa4287d43d02
last-release: v0.10.1
---

# Quality audit: pubrel 0.10.2

Prepared by `pubrules audit prepare` at `dcee0bb`, against the Rust crate standard named above. pubrel is a command-line tool (binary only): section 9 applies. 0.10.2 is the version to release (`pubrel next --package pubrel`), after `v0.10.1`.

Every rule a machine can decide is decided below, each finding with its file and line. 11 rules that need judgement are under "Judged rules", judged by Claude at `dcee0bb` for #167 (the author of #167, so the verdicts were sent for independent review). 2 more carry their verdict from 0.10.1, since nothing they depend on has changed. After `dcee0bb`, `7b35a95` ("Move a crate's pin in the root workspace even where no package is the workspace", #170 part 1) changed `set_versions` (`src/main.rs:1468-1505`), added `tests/features/workspace-pins.feature` with its steps and a `crates` fixture, added a README paragraph (`README.md:334-339`) and recorded a `fixed` change row. rust-crate-quality judged again the 8 rules whose scope it touches: §3.2, §3.3, §3.4, §5.5, §9.2, §9.4, §9.7 and §10.1. Each has a paragraph headed "Judged again after `7b35a95`". The change adds no numbered finding. Finding 12 now also names `set_versions`'s doc. Finding 14 carries 0.10.1's finding 15, which still holds. Finding 7 moves under "Falls short", where its verdict puts it. README line numbers in findings 2 to 6 and 10 are given at `7b35a95`, 5 lines below where they were. A carried verdict keeps the finding numbers of the report it came from: §7.1's finding is finding 9 here, and §9.8's are findings 2 to 6 and 10. None of the findings blocks a release. This file should be committed with the release's changes.

## Blocks a release

None.

## Falls short of the standard

1. **§4.1 fuzz targets** (`src/published.rs:136`). `read_object` reads outside input and no fuzz target reaches it, as far as calls can be followed, as at v0.10.1.
7. **§3.2 property tests** (`Cargo.toml`). proptest is not a dev-dependency. `manifest::pin`, which `7b35a95` now also calls on the root `Cargo.toml`, is one more place an invariant could be stated.

## Worth considering

2. **§9.8 Related crates** (`README.md:604`). crates.io has `release-plz` 0.5.0 as of 2026-12-19; the row says 0.3.170: re-check the row at 0.5.0.
3. **§9.8 Related crates** (`README.md:605`). crates.io has `knope` 0.24.0 as of 2026-12-19; the row says 0.23.0: re-check the row at 0.24.0.
4. **§9.8 Related crates** (`README.md:606`). crates.io has `cargo-release` 1.1.7 as of 2026-12-19; the row says 1.1.6: re-check the row at 1.1.7.
5. **§9.8 Related crates** (`README.md:612`). crates.io has `cargo-semver-checks` 0.52.0 as of 2026-12-19; the row says 0.51.0: re-check the row at 0.52.0.
6. **§9.8 Related crates** (`README.md:615`). crates.io has `toml_edit` 0.25.22+spec-1.1.0 as of 2026-12-19; the row says 0.22: re-check the row at 0.25.22+spec-1.1.0.
8. **§9.2 module docs**. 53 private items have no docs (`clippy::missing_docs_in_private_items`); the first are under Judged rules.
9. **§7.1 `SECURITY.md`.** It does not mention `pubrel publish`'s refusals; `require-approver` names an approver and does not prove an approval; and what the `release.json` comparison covers is stated only in the code. Carried forward from 0.10.0, findings 13, 14 and 16 (carried from 0.10.1).
10. **§9.8 Related tools** (`README.md:615`). The row names `toml_edit` 0.22, which `Cargo.lock` holds, and says why pubrel stays there. Its "0.25.21 is out (crates.io, 2026-12-16)" is a patch behind: crates.io has 0.25.22+spec-1.1.0. The reason still holds. The date and version could be brought up to date when the row is next touched. Carried forward from 0.9.7, finding 9 (carried from 0.10.0) (carried from 0.10.1).
11. **§3.3 oracles** (`src/version.rs`). `version::next` is checked only against hand-written expected versions; `semver::VersionReq` could serve as an oracle for compatible bumps. Under the RS-TEST-01 exception. Carried forward from 0.10.1, finding 11.
12. **§10.1 writing**. The machine lists 50 sentences that join two ideas with a semicolon. #167 splits those in its own refusals; the others remain. Since `7b35a95`, `set_versions`'s doc (`src/main.rs:1468-1473`) is one sentence with a semicolon, a colon list and a "which" clause. Carried forward from 0.10.1, finding 12.
13. **§9.2 docs** (`src/unfinished.rs`). `open_releases` and `claim` still describe the branch name before #160. Carried forward from 0.10.0, finding 19.
14. **§9.4 scenarios** (`tests/features/verify.feature`, `tests/features/multi.feature`). One scenario needs `pub` 0.6 with no precondition saying so, and no scenario shows that `ready` reads a shortened release's `Release tags:` line. Neither file has changed since v0.10.1, and no feature file mentions `Release tags`. Carried forward from 0.10.1, finding 15.

## Judged rules

<!-- rule 3.2 judged -->
### §3.2 Property tests

Verdict: falls short, finding 7 (carried). Since v0.10.1 one pull request changes the package's code: #167, which makes `check`, `tag` and the release notes read the release record the corpus lock names (`record::current_release`), refuses a lineage claim that supersedes more than one claim (`record::lineage`), and refuses two lineage claims of one version unless one is the locked claim (`record::one_per_version`). #169 bumps pubrules to 0.65.1 and touches no code The nightly #168 moves GitHub Actions versions. #167's new invariants (a lineage holds at most one claim per version; a claim on the walk supersedes at most one claim) are tested by examples: the unit test `a_lineage_keeps_one_release_per_version` and two `security.feature` scenarios. proptest is still not a dev-dependency. A property test that builds random lineages and checks `one_per_version` and `lineage` would fit here.

**Judged again after `7b35a95`, for #170 (part 1).** Still falls short, finding 7. The commit changes `set_versions` (`src/main.rs:1487-1503`) so that a released `cargo-package` is also pinned in the repository's root `Cargo.toml`. Its tests are the two scenarios of `tests/features/workspace-pins.feature`, each a fixed two-crate workspace. `Cargo.toml` still has no dev-dependencies. `manifest::pin` has an invariant a property test could state: it changes only the `version` of the `[workspace.dependencies]` entries whose `path` is the released crate's directory, and returns `None` when there is none. Not blocking.

<!-- /rule -->

<!-- rule 3.3 judged -->
### §3.3 Oracles

Verdict: worth considering, finding 11 (0.10.1's finding 11, carried). Since v0.10.1 one pull request changes the package's code: #167, which makes `check`, `tag` and the release notes read the release record the corpus lock names (`record::current_release`), refuses a lineage claim that supersedes more than one claim (`record::lineage`), and refuses two lineage claims of one version unless one is the locked claim (`record::one_per_version`). #169 bumps pubrules to 0.65.1 and touches no code The nightly #168 moves GitHub Actions versions. Which claim is a release's own record is pubrel's reading of its publet records, and no other crate implements it. No oracle is in the tests. RS-TEST-01's exception still covers `version::next`.

**Judged again after `7b35a95`, for #170 (part 1).** Still worth considering, finding 11. The new step "the workspace has a Cargo.lock" (`tests/steps/test_pubrel.py:345-350`) runs `cargo generate-lockfile --offline`, and each new scenario asserts the version `Cargo.lock` records after `pubrel` runs `cargo update`. So Cargo's resolver, not pubrel, decides that the moved pin resolves. That is an end-to-end check rather than an oracle compared with pubrel's results, and `Cargo.toml` gains no dev-dependency. Finding 11 is about `version::next`, which the commit does not touch.

<!-- /rule -->

<!-- rule 3.4 judged -->
### §3.4 Every test says what it covers

Verdict: met. There are 63 `// covers:` comments. #167 adds one and fixes one, and I read both against their tests. `src/record.rs:1340`, `record::one_per_version`: the test calls `one_per_version` directly and asserts that the locked claim is kept over a planted claim of its version, that the error names both claims when neither is locked, and that no lock refuses. `src/record.rs:1405` now says `record::PUB_REQUIRED`, which is what its test checks (0.10.1's finding 10, resolved). The other comments are unchanged since 0.10.1, whose verdict read them.

**Judged again after `7b35a95`, for #170 (part 1).** Still met. The commit adds and removes no `// covers:` comment, so there are still 63. `set_versions` is private to `main.rs`, and the two new scenarios reach it through `pubrel prepare` and `pubrel prepare --all`. They test the change. With `src/main.rs` put back to before it (run on `a9d7a0d`, the same diff), both fail. The compatible one finds the root pin still at 0.1.0. The breaking one fails at `cargo update -p demo-algo --offline` with "failed to select a version for the requirement `demo-algo = "^0.1.0"`", the failure the commit names. At `7b35a95` both pass. The new code calls `manifest::pin` on the root `Cargo.toml`. Its claim at `src/manifest.rs:454` holds: `its_own_release_pins_it` calls `pin` on a workspace manifest, asserts the matching entry's new version, and asserts `None` for a directory with no entry.

<!-- /rule -->

<!-- rule 5.5 judged -->
### §5.5 The README is short and different from the crate docs

Verdict: met. The README still has a Documentation section, Usage, an example, Minimum Rust version and Security. #167 adds one sentence to the `check BASE` row of the commands table ("The release it checks is the release record the corpus lock names, never another record of the same version that the branch adds"). The README is not the crate docs: a binary-only crate has none on docs.rs.

**Judged again after `7b35a95`, for #170 (part 1).** Still met. The commit's one README change is the paragraph at `README.md:334-339`. It says that a crate's own release pins its new version in every `cargo-workspace` package's manifest and in the repository's root `Cargo.toml`, so a workspace with no package of its own still moves the pin. That is what `set_versions` does (`src/main.rs:1487-1503`). The claim that a breaking release then still resolves is what the second scenario of `workspace-pins.feature` shows, and it fails before the change (§3.4). The paragraph adds no section, and the README keeps its Documentation line (`README.md:13`), Usage, example, "Minimum Rust version" and "Security".

<!-- /rule -->

<!-- rule 9.1 judged -->
### §9.1 Its documentation is its README and its `--help`

Verdict: met. `--help` is byte for byte the same as at v0.10.1: 12 commands and 13 flags, each named in the README. The README's one change, in the `check BASE` row, says what `check` now reads and agrees with the code (`record::current_release`).

<!-- /rule -->

<!-- rule 9.2 judged -->
### §9.2 Module docs still matter

Verdict: worth considering, finding 8 and finding 13. `main.rs` and each module still open with a `//!` doc. #167's new items each have a doc that says what they do and why: `lineage` (rewritten, and why two edges are refused), `one_per_version`, and `current_release` with its `# Errors`. It also documents the four fields of `SecurityClaim`, so the machine counts 53 undocumented private items, four fewer than at v0.10.1. Finding 13: the docs of `unfinished::open_releases` and `unfinished::claim` still describe the branch name from before #160 (0.10.0's finding 19).

**Judged again after `7b35a95`, for #170 (part 1).** Still worth considering, findings 8 and 13. `set_versions`'s doc (`src/main.rs:1468-1473`) now says it pins the new version in every `cargo-workspace` package's manifest and in the root `Cargo.toml`. It says why: the root `Cargo.toml` is the workspace where no package is. That matches the code. The commit adds no item, and `cargo clippy -p pubrel -- -W clippy::missing_docs_in_private_items` still counts 53 undocumented private items at `7b35a95`.

<!-- /rule -->

<!-- rule 9.3 judged -->
### §9.3 Its versioned interface is what users depend on

Verdict: met. The usage text is byte for byte the same as at v0.10.1. No command, flag, exit code or file read changes. `check` and `tag` now refuse a release branch whose corpus holds a second release record of the released version, or a release claim with two `supersedes` edges. pubrel itself never writes either, so a release cut by `pubrel prepare` passes as before. The change is recorded as `fixed`, and that makes 0.10.2 right.

<!-- /rule -->

<!-- rule 9.4 judged -->
### §9.4 Its behaviour is tested end to end

Verdict: met. Since v0.10.1 one pull request changes the package's code: #167, which makes `check`, `tag` and the release notes read the release record the corpus lock names (`record::current_release`), refuses a lineage claim that supersedes more than one claim (`record::lineage`), and refuses two lineage claims of one version unless one is the locked claim (`record::one_per_version`). #169 bumps pubrules to 0.65.1 and touches no code The nightly #168 moves GitHub Actions versions. #167 adds two scenarios to `security.feature`. "A release branch that adds a release record of its own version fails check" plants a claim of the released version and commit plus a forged `supersedes` edge from the release, and expects `check` to refuse with "supersedes 2 claims". On v0.10.1's code this `check` passes, so the scenario is the hole. "A release whose lock names a release record of another version fails check" points the lock at the record the release supersedes, and expects "states 0.1.1, not 0.1.2". Both run the built binary. The functional suite passes 164 of 164.

**Judged again after `7b35a95`, for #170 (part 1).** Met, with finding 14. `tests/features/workspace-pins.feature` adds two scenarios that run the built `pubrel` on a workspace whose root `Cargo.toml` is no package and whose two crates are `cargo-package`s, with a real `Cargo.lock`. In the first, a compatible release of `demo-algo` raises its pin to 0.1.1 and leaves `demo`'s at 0.1.0. In the second, `pubrel prepare --all` after a breaking change to `demo-algo` releases it at 0.2.0 and `demo` at 0.1.1, moves both pins, and `Cargo.lock` records both. Both pass at `7b35a95`, and both fail with `set_versions` put back (§3.4). The new code also runs for a single crate whose own manifest is the root `Cargo.toml`. There `manifest::pin` finds no `[workspace.dependencies]` and writes nothing. That path, and a root `Cargo.toml` that is a `cargo-workspace` manifest, are run by the existing `changelog.feature`, `api.feature` and `multi.feature` scenarios. I ran only the two new scenarios. Finding 14 is 0.10.1's finding 15, which the verdict above leaves out and which still holds: `verify.feature` and `multi.feature` are unchanged since v0.10.1.

<!-- /rule -->

<!-- rule 9.5 judged -->
### §9.5 Its usage text is documentation

Verdict: met. `pubrel --help` exits 0 and prints 47 lines to stdout and nothing to stderr, the same text as at v0.10.1.

<!-- /rule -->

<!-- rule 9.7 judged -->
### §9.7 `// covers:` comments

Verdict: met. #167's comment names `record::one_per_version` by module path, and the comment over the `PUB_REQUIRED` test now names `record::PUB_REQUIRED` (0.10.1's finding 10, resolved). There is no `TESTING.md` or doc-coverage guard, and a binary needs neither.

**Judged again after `7b35a95`, for #170 (part 1).** Still met. The commit adds no `// covers:` comment. `set_versions` is covered end to end by the two new scenarios, which a binary may do in place of a comment (§9.4), and both fail without the change (§3.4).

<!-- /rule -->

<!-- rule 10.1 judged -->
### §10.1 Writing

Verdict: worth considering, finding 12. The machine lists 50 sentences with a semicolon. I read #167's text: its docs and the README sentence name the claim, the lock and the function exactly. Its three refusals, and `security_of`'s and `approver_in`'s, now say each idea in its own sentence ("... supersedes N claims (...). A release supersedes one"), which resolves 0.10.1's finding 12 for `src/record.rs`. The other semicolons are as at v0.10.1.

**Judged again after `7b35a95`, for #170 (part 1).** Still worth considering, finding 12. The README paragraph (`README.md:334-339`) and the feature's description use no semicolon. They name `cargo-workspace`, `cargo-package` and `[workspace.dependencies]` exactly. `set_versions`'s doc (`src/main.rs:1468-1473`) is one of the machine's 50. The commit lengthens that sentence with a colon list and a "which" clause, so one sentence carries three ideas. It could read: "... pins its new version in the workspace that depends on it. That is every `cargo-workspace` package's manifest, and the repository's root `Cargo.toml`. The root `Cargo.toml` is the workspace where every package is a `cargo-package`." This is added to finding 12. The change row says what was fixed and why, and the run in §3.4 shows its claim that `prepare` failed at `cargo update`.

<!-- /rule -->

## Carried from 0.10.1

<!-- rule 7.1 carried -->
### §7.1 `SECURITY.md` (carried from 0.10.1)

Verdict: met, with findings 13 and 14. Since v0.10.0 three pull requests changed the package: #162 adds one SECURITY.md sentence (a label with no recorded change asks no approval), #163 bumps pubrules to 0.65.0 and touches no code, and #164 changes `record::releases` (`src/record.rs`) and its three callers in `src/main.rs`. #162's sentence (`SECURITY.md:117-118`) says what the label check does for a pull request that records nothing, which pilot 1 showed on pubrel#162: a "not ready: nothing has changed" comment, and no approval asked. 0.10.0's finding 1 (the changelog and the GitHub release show security rows pubrel has not verified) is fixed by #164: `record::releases` now reads only the lineage the lock records, takes each release's rows from the security claim that depends on that release's own identity claim, and refuses two such claims unless one is the locked claim. `check`, `notes` and `changelog` all fail closed on that refusal. 0.10.0's findings 13 (`pubrel publish` not in SECURITY.md), 14 (`require-approver` names an approver and does not prove an approval) and 16 (what the `release.json` comparison covers) still hold, and are carried as finding 13. The checks the machine lists run where SECURITY.md says.

What the machine found:
- `SECURITY.md:83`: cargo deny, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:87`: cargo vet, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:96`: OSV-Scanner, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:97`: dependency review, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:101`: the 32-bit and big-endian tests, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:103`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:105`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:106`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:108`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:125`: cargo deny, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:125`: cargo vet, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:133`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)

Neither the rule's words nor what it depends on (`security`, `workflows`, `release-json:security`, `manifest:dependencies`) changed since 0.10.1.
<!-- /rule -->

<!-- rule 9.8 carried -->
### §9.8 Related tools (carried from 0.10.1, as judged for 0.9.5)

Verdict: worth considering, findings 6 to 10. #144 does not change the "Related tools" section or `Cargo.lock`. The section says how each tool was checked (`cargo info`, then its source or README), and each row has the version checked, as the rule asks.
- Four rows are a version behind crates.io: `release-plz`, `knope`, `cargo-release` and `cargo-semver-checks`. The same was true at v0.9.4. I ran `cargo info` at each stated version and each one exists. Where `cargo info` shows it, the stated approach still matches: `release-plz`'s description names conventional commits, and `knope`'s keywords name changesets. So each row's claim, the version checked, is still true.
- The `publet-core` row says 0.3.0, which is what `Cargo.lock` holds and the newest on crates.io. Its description of signatures "(ML-DSA-87, and legacy Ed25519)" matches `SigAlg` in `publet-core` 0.3.0's source.
- `semver` and `serde_json` name their major version, which `Cargo.lock` matches.
- The `toml_edit` row says what is out and why pubrel stays.

What the machine found:
- `README.md:557`: `release-plz` 0.3.170; not a dependency; crates.io: 0.5.0: is the claim checked by a run?
- `README.md:558`: `knope` 0.23.0; not a dependency; crates.io: 0.24.0: is the claim checked by a run?
- `README.md:559`: `cargo-release` 1.1.6; not a dependency; crates.io: 1.1.7: is the claim checked by a run?
- `README.md:565`: `cargo-semver-checks` 0.51.0; not a dependency; crates.io: 0.52.0: is the claim checked by a run?
- `README.md:566`: `publet-core` 0.3.0; Cargo.lock: 0.3.0; crates.io: 0.3.0: is the claim checked by a run?
- `README.md:567`: `semver` 1; Cargo.lock: 1.0.28; crates.io: 1.0.28: is the claim checked by a run?
- `README.md:568`: `toml_edit` 0.22; Cargo.lock: 0.22.27; crates.io: 0.25.21+spec-1.1.0: is the claim checked by a run?
- `README.md:569`: `serde_json` 1; Cargo.lock: 1.0.157; crates.io: 1.0.157: is the claim checked by a run?

Neither the rule's words nor what it depends on (`readme:related`, `lock:related`) changed since 0.9.5.

Neither the rule's words nor what it depends on (`readme:related`, `lock:related`) changed since 0.9.6.

Neither the rule's words nor what it depends on (`readme:related`, `lock:related`) changed since 0.9.7.

Neither the rule's words nor what it depends on (`readme:related`, `lock:related`) changed since 0.10.0.

Neither the rule's words nor what it depends on (`readme:related`, `lock:related`) changed since 0.10.1.
<!-- /rule -->

## Sections met

- **§9, metadata:** `documentation` points at the README.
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
| `cargo clippy -p pubrel -- -W clippy::missing_docs_in_private_items` | 53 undocumented private item(s) |
| `pubrel --help` | exit 0 |
| crates.io: the newest release of each Related crates row | 8 asked: 5 newer |
| `cargo publish --dry-run --locked -p pubrel` | pass |
| `cargo +1.88 check --locked -p pubrel` (MSRV) | pass |
| `make supply-chain-check` (whole repository) | pass |
| `make deny` (whole repository) | pass |
| `make vet` (whole repository) | pass |
| at `7b35a95`: `cargo test -p pubrel` | pass, 65 unit tests |
| at `7b35a95`: `cargo clippy -p pubrel --all-targets` | pass |
| at `7b35a95`: `cargo clippy -p pubrel -- -W clippy::missing_docs_in_private_items` | 53 undocumented private items |
| at `7b35a95`: `make functional` with `-k "compatible_release_raises or breaking_release_moves"` | 2 passed |
| the same two scenarios with `src/main.rs` put back before the change (on `a9d7a0d`, the same diff) | 2 failed, as they should |

## Checks not run

- **`make fuzz-smoke`, and `make functional` beyond the two new scenarios at `7b35a95`:** CI runs them on the release pull request.
- **The docs.rs build and `cargo test --doc`:** pubrel has no library target.
- **`--rescope`:** `pubrules audit --check` calls this report stale until `pubrules audit prepare --package pubrel --version 0.10.2 --rescope` records `7b35a95` as audited. That is left to whoever commits it.

## Scopes

What each judged rule's verdict depends on, hashed by `pubrules audit prepare` at the commit audited: the next release carries each verdict whose rule and scope are unchanged, and `pubrules audit --check` refuses this report if any changes before the release. Do not edit it.

```json pubrules-audit-scopes
{
 "commit": "7b35a952094f53db74adbd017d62fa4287d43d02",
 "files": {
  "each:docs": {
   "README.md": "54d9ca32fe9893aa59ea92b604f39987520cc46682d2bc449dc16c140809cb48",
   "SECURITY.md": "b16f8245d8fd30df87f94788de952b0c1437455b3291b7155cac45bd0f8331e0"
  },
  "each:features": {
   "tests/features/add.feature": "44bc893469dc0fc6d758163423e8e8a7b503d21389c990a73bcb3e35b40efe23",
   "tests/features/api.feature": "1699952988a673e31836e450b92a905bc64d4c4b49d119109a3660db9986b215",
   "tests/features/changelog.feature": "e3e57fbbcea0f328312da30a6fc382f5fc8508afec7984f97c15fb08d7531c59",
   "tests/features/check.feature": "b776774f8424cef74337eebdfe52425d6003311de81d1474e125f0a8eb917d62",
   "tests/features/cli.feature": "15a3dea3071c0ecb40beb53240b2cf42fe6a2d150529edd3bfbe74139deac710",
   "tests/features/fragments.feature": "e091eff2955339aadfdf88710766c36d737b74cf5cd5a20c4df331d79788a6a9",
   "tests/features/multi.feature": "444e134203523259b3bb258a129919872f4cf906cccf4c27775939e169751865",
   "tests/features/next.feature": "4e33c805057a741a7b44978095bc4831032a2c72f7008865fd1f97e65975cdc9",
   "tests/features/prepare.feature": "30d151bfc56d71314f3241602e358d7cdbc2e54544f2bf9c2757d1345e285457",
   "tests/features/publish.feature": "7b5a052cfb495fc5e1fdf31303d8531d17079a2f11a08de18d619b00da3241ef",
   "tests/features/ready.feature": "7fe4cda29447a92eebf83c298153c67aa29d7c845a8c88b57cb7fd3a75a50b92",
   "tests/features/security.feature": "dcbcb9fcba5f0b1a909146932d97416c10b4aef8381133af52b3b75e0ed6ae2c",
   "tests/features/summary.feature": "134cbf5f4eba46830c9d81a6a9dbb938a2ebcedc5b673eba73c4b16a262cc1ae",
   "tests/features/tag.feature": "ef538cf8d497b66ad82cf989a131d1a7b9470629d0b4c3abb3d5bc82513d21d6",
   "tests/features/unfinished.feature": "fba93f636dc78c9d01f5f86d66ebed8b9a14125248a55f4534cb803eec2201b3",
   "tests/features/verify.feature": "fb61305739d4a784d67e8811b5801ac182b14afce75f84ec817e195aa5f53d79",
   "tests/features/withdraw.feature": "29c8539cef5931de45365fcaef9bd999310f2894fc5b8d32556a4aef2e6c0e89",
   "tests/features/workspace-pins.feature": "5c8c47e222ce37e1af4d15243aa3cac3b5fc9aafce4d5c7f9e16d80584728697"
  },
  "each:sources": {
   "src/api.rs": "174d716591dd0e5decb619949578d88289dd413df5e2dfd78bceeeab33d375dd",
   "src/jsdelivr.rs": "36d518694f0128c76a894da4bca5a873a2fff39d340557f35b18958726bbb0eb",
   "src/main.rs": "72624c6a1d64a6cb1fb3f6c00f289f59741ea971160e3097c3f3c0a4c224f09f",
   "src/manifest.rs": "ccdd7e2353b20c0607fb4acd5efee7048fd77aa783e3c8bfa15b194e5ee0d87a",
   "src/order.rs": "c1637b740efca8f6632769546fcdf80b4e6195f7c4fa872d0b879531357c38e8",
   "src/published.rs": "cd3e187283f3e62fe9428ce658911c1c0f553af81c452620049efe618d1619f4",
   "src/ready.rs": "f3fcc3ff6b0ac05d8d7d1037de31d128f212eb7c4cadd7f5fea8e4eb3fac9395",
   "src/record.rs": "189eb7dd708a26719c9c34c73f0790ea96a10ca1e55aceab5667b1cf31ca965b",
   "src/security.rs": "cba660b035c439d5550c81aa8d3ad198db4665a6459eed64ca0d8c237b04cc48",
   "src/unfinished.rs": "065a2c8ddfc05bcb20704ea32493ac98760e37951ae48e105b06f2e939e65776",
   "src/version.rs": "86ab6689c0701ce13cf7238cda1d6853c97f84a64898ff2d50411cea7043ec0d",
   "src/withdraw.rs": "50eeda1794c5880c37be3ac58f6d8031fd93c95803bcd884208222c8dc1842af"
  }
 },
 "package": "pubrel",
 "rules": {
  "10.1": {
   "parts": {},
   "status": "judged",
   "text": "21ad1c6544cf2ecd95a74ee0d8deba405911c5ffe6f6ab2d0772ecc989179616"
  },
  "3.2": {
   "parts": {
    "manifest:dev-dependencies": "de602b621975225ce108f16075ceaba8cefc28f08125acdc115e36aa3479ebbb"
   },
   "status": "judged",
   "text": "3f5a906de8836e8dd0a8d85371e085e7f2066d02509783a40eb58e9c655f9582"
  },
  "3.3": {
   "parts": {
    "manifest:dev-dependencies": "de602b621975225ce108f16075ceaba8cefc28f08125acdc115e36aa3479ebbb",
    "tests": "7a2ebc16007be79f9be7c9ec1bd4efd4ca5fd483134a11e65a776cc1100cd339"
   },
   "status": "judged",
   "text": "0d68534cd0642375f3ec136c4474fc1c8af2b375092a2dd13d200467a9568be2"
  },
  "3.4": {
   "parts": {},
   "status": "judged",
   "text": "71376b49ec2616e319b7a929ceaf1c94549cc55ab180bbf275f33732a9303b4a"
  },
  "5.5": {
   "parts": {
    "crate-docs": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
    "readme": "54d9ca32fe9893aa59ea92b604f39987520cc46682d2bc449dc16c140809cb48"
   },
   "status": "judged",
   "text": "bcc459163f8cd1d3eb1351cd664a8eda29d5cb1b0603ea5066da3f1ab7b97f98"
  },
  "7.1": {
   "judged_in": "0.10.1",
   "parts": {
    "manifest:dependencies": "dfc2bb4deaee4352d581edae7c72d6462cd8a5d4d171c98eaec6c7af67c0022a",
    "release-json:security": "f07cd03df12c887532c69b9cc8c0f616c00cb337a30ebcbcbc212fab61f99155",
    "security": "2b137fb1bb06df5bc78261323a62901e1d4982251ee8782242a15772f5a71caa",
    "workflows": "5871df388f002fd7dcdd6e165d725b5959685e8d891d627b9dffff13012e1e89"
   },
   "status": "carried",
   "text": "6885dd578efd5d54e93f651f32d57ddd1822f7d77dff4f67e7fedd817e19ad95"
  },
  "9.1": {
   "parts": {
    "readme:commands": "b5fd6ac6a1899a4e822a08c368bbd8e4cd2ca2b1c60425a680369f810bfc698f",
    "usage": "f9941275b1ac7c76f7df03b22ab8740761892406692b258210b13d4fa4f2a52a"
   },
   "status": "judged",
   "text": "6b1bfdcd02375dab61098a3388d399f682f06f85b2bf3624ef04d195660af48e"
  },
  "9.2": {
   "parts": {},
   "status": "judged",
   "text": "5fbdd5009f148a9134d00939fddadefda9851a3e1b8daf7116a527fb59efb95c"
  },
  "9.3": {
   "parts": {
    "readme:commands": "b5fd6ac6a1899a4e822a08c368bbd8e4cd2ca2b1c60425a680369f810bfc698f",
    "usage": "f9941275b1ac7c76f7df03b22ab8740761892406692b258210b13d4fa4f2a52a"
   },
   "status": "judged",
   "text": "72bf18612ced655e4fb551539145a00b9a755fe493e5dd99f4aa5a302e8875da"
  },
  "9.4": {
   "parts": {},
   "status": "judged",
   "text": "1e8f2936e7cb8f9cca9ea3b0872f39af40599ed3a42c75e29ff0ffba548001df"
  },
  "9.5": {
   "parts": {
    "readme:commands": "b5fd6ac6a1899a4e822a08c368bbd8e4cd2ca2b1c60425a680369f810bfc698f",
    "usage": "f9941275b1ac7c76f7df03b22ab8740761892406692b258210b13d4fa4f2a52a"
   },
   "status": "judged",
   "text": "01236a89e574f18234282104fbe072a26d61fd6f299a5fb817113b603d076947"
  },
  "9.7": {
   "parts": {},
   "status": "judged",
   "text": "eb462ebaa1c25054d361e00fe7127cfad8d5d45b8751c7753b7441e33cf970fe"
  },
  "9.8": {
   "judged_in": "0.9.5",
   "parts": {
    "lock:related": "54b31599603bddd4e7f2e4f51b1890a6e1dfbc383692f6374742f3ebeab59832",
    "readme:related": "0fca693474b0c85e5048137e78cc9d0060e1c0b2c51d83cd1e56263285cb15a4"
   },
   "status": "carried",
   "text": "1e7dea5f62a02feebee889e972d98a4aca988963d4452a5e8a1792c82b834ca6"
  }
 },
 "version": 1
}
```
