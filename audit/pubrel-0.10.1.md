---
package: pubrel
version: 0.10.1
standard: 45390b67d5e4cbf27491f4de7ea4a2ca013482e4ebc474978fd5a1d49c65e163
blocking: 0
date: 2026-12-18
auditor: rust-crate-quality
commit: d93313cbc36c62954f40d5e42583561fbd8a3cd6
last-release: v0.10.0
---

# Quality audit: pubrel 0.10.1

Prepared by `pubrules audit prepare` at `d93313c`, against the Rust crate standard named above, and judged at the same commit. `d93313c` is main after pubrel#162, #163 and #164. pubrel is a command-line tool (binary only), so section 9 applies. 0.10.1 is the version to release (`pubrel next --package pubrel`), after `v0.10.0`.

Every rule a machine can decide is decided below, each finding with its file and line. The eight rules that need judgement were read against the code and docs at `d93313c` and `git diff v0.10.0..d93313c`. Five more carry their verdict from 0.10.0, since nothing they depend on changed.

What changed since v0.10.0: `record::releases` now reads only the `release` claims of the lineage the corpus lock records (back along `supersedes`), and gives each release the security claim that depends on its own identity claim. It returns an error when one release has two security claims and the lock names neither. `check_release`, `notes` and `write_changelog` pass that error on. `SECURITY.md` gains one sentence on a labelled pull request with nothing to release. CI moves to pubrules 0.65.0. Findings 10 to 19 are carried from 0.10.0 where they still hold, renumbered.

## Blocks a release

None.

## Falls short of the standard

1. **§4.1 fuzz targets** (`src/published.rs:136`). `read_object` reads outside input and no fuzz target reaches it, as far as calls can be followed, as at v0.10.0. This release adds more code that reads object content from `objects/`: `record::superseded`, `depends`, `change_rows`, `lineage` and `security_of`. None of it is fuzzed.
10. **§7.1, the changelog and the GitHub release show security rows that pubrel has not verified** (`src/record.rs:923-1020`). Narrowed since 0.10.0, finding 1. `record::releases` now keeps only the lineage the lock records, and takes each release's rows from the security claim that depends on its identity, so another attempt's claim no longer stands in. It still verifies no signature:
    - With no security claim in the lock (no checks declared), a single unsigned claim added for the release's identity is shown in `CHANGELOG.md` and the GitHub release, `approved_by` row and all. `check` does not read it as the approver (`approved_by` reads only the lock's claim).
    - The lineage follows `supersedes` relations read from `objects/` in `read_dir` order, and keeps the first one for each `from` (`supersedes.entry(from).or_insert(to)`). A relation added to a release pull request that names the current release as `from` can bring another `release` claim into the lineage. `check_release` then takes the release's categories from the first release in that list whose version matches (`src/main.rs:713-716`), and computes the expected version from them. Before 0.10.1 every `release` claim in `objects/` was read, so this is narrower than before. Picking the release whose `cid` the lock records, instead of the first with that version, would close it in `check`.
    - Two claims for one identity with neither locked now fail `check`, `tag` and `changelog`, which fails closed.

    Found by reading, not by a run.
11. **§3.4 and §9.7, a `// covers:` comment that is not true** (`src/record.rs:1296`). It says `require_pub`, with no module path. The test under it checks `PUB_REQUIRED` and never calls `require_pub`. It should read `record::PUB_REQUIRED`. Carried from 0.10.0, finding 3.
12. **§9.2, two docs #160 left behind** (`src/unfinished.rs:169-171`, `:249-251`). `open_releases` does not say a shortened branch's tags come from its tip's `Release tags:` line, and `claim` does not say the claim commit names every tag. `src/unfinished.rs` has not changed since v0.10.0. Carried from 0.10.0, finding 19.

## Worth considering

2. **§9.8 Related crates** (`README.md:599`). crates.io has `release-plz` 0.5.0 as of 2026-12-18; the row says 0.3.170: re-check the row at 0.5.0.
3. **§9.8 Related crates** (`README.md:600`). crates.io has `knope` 0.24.0 as of 2026-12-18; the row says 0.23.0: re-check the row at 0.24.0.
4. **§9.8 Related crates** (`README.md:601`). crates.io has `cargo-release` 1.1.7 as of 2026-12-18; the row says 1.1.6: re-check the row at 1.1.7.
5. **§9.8 Related crates** (`README.md:607`). crates.io has `cargo-semver-checks` 0.52.0 as of 2026-12-18; the row says 0.51.0: re-check the row at 0.52.0.
6. **§9.8 Related crates** (`README.md:610`). crates.io has `toml_edit` 0.25.22+spec-1.1.0 as of 2026-12-18; the row says 0.22: re-check the row at 0.25.22+spec-1.1.0.
7. **§3.2 property tests** (`Cargo.toml`). proptest is not a dev-dependency.
8. **§9.2 module docs**. 57 private items have no docs (`clippy::missing_docs_in_private_items`), four more than at v0.10.0. The four are the fields of the new `record::SecurityClaim`, whose struct doc names them. Every other new item has a doc. `record::approved_by`'s summary still omits that it returns `None` when the claim cannot be read (carried from 0.10.0, finding 11).
9. **§9.8 Related tools** (`README.md:604`). The row names `toml_edit` 0.22, which `Cargo.lock` holds, and says why pubrel stays there. Its "0.25.21 is out (crates.io, 2026-12-16)" is a patch behind: crates.io has 0.25.22+spec-1.1.0. The reason still holds. The date and version could be brought up to date when the row is next touched. Carried forward from 0.9.7, finding 9 (carried from 0.10.0).
13. **§3.3 oracles** (`src/version.rs`). `version::next` is checked only against hand-written expected versions. `semver::VersionReq` could serve as the oracle for which bumps are compatible. Under the declared RS-TEST-01 exception. Carried from 0.10.0, finding 10.
14. **§10.1 writing**. The machine lists 50 sentences with a semicolon. The new text adds one: `security_of`'s error, "…security records (…); a release records one" (`src/record.rs:902`). The items of 0.10.0's findings 12 and 21 still stand, since `README.md` and `src/unfinished.rs` are unchanged: among them `SECURITY.md:39`'s 125-character line, "security record" against "security claim" in the README, the long `require_pub` and `release_branch` docs, and `release_branch`'s "never share a branch". This release's own docs (`releases`, `lineage`, `security_of`, `SecurityClaim`, `superseded`, `change_rows`, `depends`) say what each does and why, with exact names. `security_of`'s doc is long, but each sentence carries one idea.
15. **§7.1 `SECURITY.md`** does not mention `pubrel publish` and its four refusals. Carried from 0.10.0, finding 13.
16. **§7.1 `require-approver` names an approver, and does not prove an approval** (`src/security.rs:160-207`). Nothing in pubrel asks GitHub whether the login approved anything; the label route's environment approval does, outside pubrel. Carried from 0.10.0, finding 14.
17. **§9.4 one scenario depends on the `pub` installed** (`tests/features/verify.feature`). It needs `pub` 0.6, and `record.rs` admits 0.1 to 0.7. Carried from 0.10.0, finding 15.
18. **§7.1 what the `release.json` comparison covers** (`src/main.rs`). A pull request that drops or renames a package in `release.json` is not a release to `check`; only `release.json` is compared; line endings; unknown fields are ignored. Carried from 0.10.0, finding 16.
19. **§9.4 scenarios.** The new scenario covers an abandoned attempt's objects added to the release branch. No scenario adds a stray `supersedes` relation, or a second security claim for the same identity (the unit test covers `security_of`'s refusal, not its path through `check`). The `Release tags:` gap of 0.10.0's finding 20 still stands.

## Judged rules

<!-- rule 3.2 judged -->
### §3.2 Property tests

Verdict: falls short, finding 7. `Cargo.toml` still has no dev-dependencies, so there is no proptest. This release's new tests are fixed examples: `a_release_carries_the_security_record_of_its_own_identity` and one `security.feature` scenario. `lineage` has an invariant a property test could state over random `supersedes` maps, cycles included: it always contains the locked claim and always ends. It ends by construction, since a claim already in the set stops the walk. Not blocking: the fuzz targets still run the version arithmetic and `release.json` parsing on random input.

<!-- /rule -->

<!-- rule 3.3 judged -->
### §3.3 Oracles

Verdict: worth considering, finding 13. This release adds no algorithm another crate implements: the lineage and which security claim belongs to a release are pubrel's own reading of its corpus. The oracle gap for `version::next` stands, under RS-TEST-01's exception.

<!-- /rule -->

<!-- rule 3.4 judged -->
### §3.4 Every test says what it covers

Verdict: falls short, finding 11. There are 61 `// covers:` comments. I read the new one against its test:
- **`src/record.rs:1256`, `record::security_of`** (`a_release_carries_the_security_record_of_its_own_identity`). The test calls `security_of` directly. It checks that the claim depending on the release's identity is chosen over another attempt's and an older version's, that no identity or an unknown one gives none, that two claims for one identity are refused with both named, that the locked one wins, and that a lock naming neither is still refused. The claim holds.

`lineage`, `superseded`, `change_rows` and `depends` have no comment. The new scenario reaches `lineage` and `superseded` through `pubrel changelog`. `src/record.rs:1296` still says `require_pub` over a test of `PUB_REQUIRED`.

What the machine found:
- `src/api.rs:142`: // covers: api::allowed
- `src/api.rs:152`: // covers: api::recorded
- `src/jsdelivr.rs:134`: // covers: jsdelivr::urls
- `src/jsdelivr.rs:150`: // covers: jsdelivr::urls
- `src/manifest.rs:404`: // covers: manifest::write, manifest::read
- 61 `// covers:` comments in all; spot-check that each test exercises what it claims
<!-- /rule -->

<!-- rule 7.1 judged -->
### §7.1 `SECURITY.md`

Verdict: falls short, finding 10, with findings 15, 16 and 18. `SECURITY.md` says how to report privately, what `check`, `tag` and `prepare` verify, what CI runs and on which events, and what fuzzing found. Its one new sentence, "A labelled pull request that records no change gets a comment saying there is nothing to release, and no approval is asked for", describes pubrules' `release.yml` (pubrel#162): `approve` runs only with a plan sha, as its `if:` says. CI moves from pubrules 0.64.2 to 0.65.0. The machine matched the same 12 checks to `.github/workflows/ci.yml`, so what `SECURITY.md` says CI runs still holds.

I looked for ways around the new reading of the corpus:
- `check` and `tag` verify signatures through `record_parts` and `part_cid`, which read the lock, not `releases`. This release does not change them.
- `releases` is now a `Result`, and its three callers pass the error on, so a corpus with two unlocked security claims for one release fails closed everywhere.
- `check_release` still takes the release it checks from `releases` by version, not by the locked `cid`. Finding 10 says how a stray `supersedes` relation reaches it. It affects the version arithmetic `check` does, not which signatures it verifies, and it needs an object added in the release pull request, which the review sees.
- I ran `pubrel changelog` with the build at `d93313c` on this repository's corpus. It rewrote `CHANGELOG.md` byte for byte the same, all 30 releases, so the lineage walk keeps every published release here.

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
<!-- /rule -->

<!-- rule 9.2 judged -->
### §9.2 Module docs still matter

Verdict: falls short, findings 12 and 8. `main.rs` and each module open with a `//!` doc that says what it does and why. Each item this release adds has a doc: `change_rows`, `superseded`, `lineage`, `SecurityClaim`, `depends` and `security_of`. Each matches the code. `releases`'s doc now says which lineage it reads and has an `# Errors` section that matches the one error it returns. The clippy lint counts 57 undocumented private items. The four new ones are `SecurityClaim`'s fields. The two docs #160 left behind are unchanged (finding 12).

What the machine found:
- `src/api.rs:110`: missing documentation for a function
- `src/api.rs:124`: missing documentation for a function
- `src/api.rs:133`: missing documentation for a function
- `src/jsdelivr.rs:76`: missing documentation for a function
- `src/manifest.rs:49`: missing documentation for a method
- `src/manifest.rs:59`: missing documentation for a function
- `src/manifest.rs:142`: missing documentation for a function
- `src/manifest.rs:241`: missing documentation for a function
- `src/manifest.rs:285`: missing documentation for a field
- `src/manifest.rs:286`: missing documentation for a field
<!-- /rule -->

<!-- rule 9.4 judged -->
### §9.4 Its behaviour is tested end to end

Verdict: met, with findings 17 and 19. The Gherkin suite runs the built binary. This release adds "The changelog shows a release's own security record, not an abandoned attempt's" to `security.feature`. It cuts a release, abandons and withdraws it, cuts again with a different check, adds the abandoned branch's objects to the release branch, and runs `pubrel changelog`. It asserts the new check's row under "Security checks", so the abandoned attempt's claim is not shown. That is the case `security_of` and `lineage` exist for.

`make test` at `d93313c` passes 64 unit tests and `make functional` passes 162 scenarios, against `pub` 0.6.1.

What the machine found:
- tests/features has 17 feature files
<!-- /rule -->

<!-- rule 9.7 judged -->
### §9.7 `// covers:` comments

Verdict: falls short, finding 11. The new comment names `record::security_of` by module path, as the rule asks, and it is true (§3.4). `src/record.rs:1296` still gives `require_pub` with no module. There is no `TESTING.md` or doc-coverage guard, and a binary needs neither.

<!-- /rule -->

<!-- rule 10.1 judged -->
### §10.1 Writing

Verdict: worth considering, finding 14. I read the text this release adds: the docs of `releases`, `lineage`, `security_of`, `SecurityClaim`, `superseded`, `change_rows` and `depends`, the new error message, the change row and `SECURITY.md`'s new sentence. They name the claim types, fields and functions exactly, and have no "simply" or "just". The error message joins two ideas with a semicolon. 0.10.0's writing findings carry, since the README and `src/unfinished.rs` are unchanged.

What the machine found:
- `README.md:53`: two ideas joined by a semicolon
- `README.md:165`: two ideas joined by a semicolon
- `README.md:197`: two ideas joined by a semicolon
- `README.md:254`: two ideas joined by a semicolon
- `README.md:370`: two ideas joined by a semicolon
- `README.md:465`: two ideas joined by a semicolon
- `README.md:472`: two ideas joined by a semicolon
- `README.md:475`: two ideas joined by a semicolon
- `SECURITY.md:47`: two ideas joined by a semicolon
- `src/api.rs:43`: two ideas joined by a semicolon
- `src/jsdelivr.rs:98`: two ideas joined by a semicolon
- `src/main.rs:7`: two ideas joined by a semicolon
- `src/main.rs:1472`: two ideas joined by a semicolon
- `src/manifest.rs:147`: two ideas joined by a semicolon
- `src/manifest.rs:258`: two ideas joined by a semicolon
- `src/published.rs:7`: two ideas joined by a semicolon
- `src/published.rs:57`: two ideas joined by a semicolon
- `src/published.rs:277`: two ideas joined by a semicolon
- `src/published.rs:306`: two ideas joined by a semicolon
- `src/published.rs:321`: two ideas joined by a semicolon
- and 30 more
<!-- /rule -->

## Carried from 0.10.0

<!-- rule 5.5 carried -->
### §5.5 The README is short and different from the crate docs (carried from 0.10.0)

Verdict: met. The README has what the rule asks for:
- a Documentation line that says what the docs cover (`README.md:13`);
- Usage (`Using it`);
- an example (the commands under it);
- Minimum Rust version;
- Security, which points to `SECURITY.md` and says how to report.

It is long, not short, because a binary-only crate has no crate docs and section 9.1 makes the README carry them. I read the new text against the code at `e25a1df`:
- **True:** with `require-approver`, `prepare` refuses to cut without `--approved-by` (`approval_fits`), and `check` and `tag` refuse a release whose security claim names no approver (`approver_of`).
- **True:** it must be `true` or `false`, and it needs `keys` when it is on. Set at the top, it applies to every package, and no package may set it `false`. A package may set it `true` on its own. `keys_and_approver` does each, and the unit test shows it. A misspelt field name is ignored (`README.md:287-288`), as `Config::from_json` does.
- **True for `check` and `tag`:** the security claim that names the approver must be signed. `record_parts` adds it whenever it is the current release's, and `approved_by` reads no other claim. Finding 1 notes that the changelog reads more widely.
- **True:** `check` refuses a release pull request that changes `release.json`, and `tag` reads main's. Finding 16 notes how a pull request can avoid being seen as a release.
- **True now:** "`check` and `tag` refuse a release whose record is missing or unsigned" (`README.md:414-415`). At `340a3fa` it was false from a package's second release on. `part_cid` now takes the security part from `current_security` in `check_release`, `tag_one` and `exported_cleanly`, so an earlier release's claim does not count. The new scenario "A release cut without its declared checks fails check, though an earlier release passed them" shows it.
**Judged again after `ee072d9`, for pubrel#160.** The README's one change is `README.md:616`: `pub` "(0.1 to 0.7)", where it said 0.6. No released `pub` 0.7 exists, which is finding 18. `README.md:349-350` still gives the branch as the tags joined by `+`, and a release of many packages now gets a shortened name. That is finding 17. Both block. `README.md:31`'s `release/vX.Y.Z`, for one package, still holds, since one tag is shortened only when it passes 236 bytes (255, less `refs/heads/release/`). Verdict: blocks, findings 17 and 18.

Neither the rule's words nor what it depends on (`readme`, `crate-docs`) changed since 0.10.0.
<!-- /rule -->

<!-- rule 9.1 carried -->
### §9.1 Its documentation is its README and its `--help` (carried from 0.10.0, as judged for 0.9.5)

Verdict: met at `101d547`; at `4e1b6e8` it blocked a release (see Sections met). The README opens with what pubrel is for and its central commands (`Using it`). It has the commands table, "Why pubrel", "Related tools", "Installation", "Versioning" and "Minimum Rust version". `--help` names 12 commands and `--version`. The README's table has a row for each, including `signer LOGIN`, which #144 adds to both with the same meaning. The flags in the help text are the ones in the README. What fails is the README's account of `key` at `README.md:237-241`, which #144's new section contradicts.

What the machine found:
- `README.md`: sections pubrel | Using it | Unreleased changes: one file each | Commands | The rules | Withdrawing a release | Where a prepare works, and one that does not finish | release.json | Keys enrolled by login | Releasing several packages at once | Served through jsDelivr | Security checks | Approval | Ready to re
- the usage text names 12 command(s) and 13 flag(s); the README names each

Neither the rule's words nor what it depends on (`usage`, `readme:commands`) changed since 0.9.5.

Neither the rule's words nor what it depends on (`usage`, `readme:commands`) changed since 0.9.6.

Neither the rule's words nor what it depends on (`usage`, `readme:commands`) changed since 0.9.7.

Neither the rule's words nor what it depends on (`usage`, `readme:commands`) changed since 0.10.0.
<!-- /rule -->

<!-- rule 9.3 carried -->
### §9.3 Its versioned interface is what users depend on (carried from 0.10.0, as judged for 0.9.5)

Verdict: met. The README's "Versioning" section names the interface: commands and flags (the commands table), exit codes (0 or 1), the output meant for scripts, and the files and workflow it reads. Since v0.9.4 the interface gains the `signer` command, whose output is one key identifier on stdout, meant for scripts. `release.json` gains the `keys` field. #143 makes a `sig` object with no `alg` fail to verify. Each is recorded as `added`, and none removes or changes a command, flag or field a user relied on. A `release.json` without `keys` reads and verifies as before. So 0.9.5 is right. `signer` exits 1 with a message on stderr when a login has no ML-DSA-87 key or more than one, which is the documented rule.

What the machine found:
- since v0.9.4: commands added `signer`, removed none; flags added none, removed none

Neither the rule's words nor what it depends on (`usage`, `readme:commands`) changed since 0.9.5.

Neither the rule's words nor what it depends on (`usage`, `readme:commands`) changed since 0.9.6.

Neither the rule's words nor what it depends on (`usage`, `readme:commands`) changed since 0.9.7.

Neither the rule's words nor what it depends on (`usage`, `readme:commands`) changed since 0.10.0.
<!-- /rule -->

<!-- rule 9.5 carried -->
### §9.5 Its usage text is documentation (carried from 0.10.0, as judged for 0.9.5)

Verdict: met. `pubrel --help` exits 0 and prints 47 lines to stdout and nothing to stderr. Against v0.9.4 it gains only the three lines for `signer LOGIN`: "the one ML-DSA-87 key release.json enrols for a GitHub login under `keys`: what an approved release is signed with". The README's row says the same and adds when it fails. `pubrel signer` with no login prints "usage: pubrel signer LOGIN" and exits 1.

Neither the rule's words nor what it depends on (`usage`, `readme:commands`) changed since 0.9.5.

Neither the rule's words nor what it depends on (`usage`, `readme:commands`) changed since 0.9.6.

Neither the rule's words nor what it depends on (`usage`, `readme:commands`) changed since 0.9.7.

Neither the rule's words nor what it depends on (`usage`, `readme:commands`) changed since 0.10.0.
<!-- /rule -->

<!-- rule 9.8 carried -->
### §9.8 Related tools (carried from 0.10.0, as judged for 0.9.5)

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
| `cargo clippy -p pubrel -- -W clippy::missing_docs_in_private_items` | 57 undocumented private item(s) |
| `pubrel --help` | exit 0 |
| crates.io: the newest release of each Related crates row | 8 asked: 5 newer |
| `cargo publish --dry-run --locked -p pubrel` | pass |
| `cargo +1.88 check --locked -p pubrel` (MSRV) | pass |
| `make supply-chain-check` (whole repository) | pass |
| `make deny` (whole repository) | pass |
| `make vet` (whole repository) | pass |
| `make test` and `make functional` with `pub` 0.6.1 (review, at `d93313c`) | 64 unit tests and 162 of 162 scenarios pass |
| `pubrel changelog` built at `d93313c` (review) | `CHANGELOG.md` unchanged, 30 releases |

## Checks not run

- **`make fuzz-smoke`:** CI runs it on the release pull request.
- **`make vectors-check`:** pubrel has no test vectors, under the RS-TEST-01 exception.

## Scopes

What each judged rule's verdict depends on, hashed by `pubrules audit prepare` at the commit audited: the next release carries each verdict whose rule and scope are unchanged, and `pubrules audit --check` refuses this report if any changes before the release. Do not edit it.

```json pubrules-audit-scopes
{
 "commit": "d93313cbc36c62954f40d5e42583561fbd8a3cd6",
 "files": {
  "each:docs": {
   "README.md": "f0a67b90c32d260cf3632be0a486a11618745ce84ae624e83654b6e74be1dc63",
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
   "tests/features/security.feature": "5f5fa8fc1744b8ec67a8c252e162c07a44adbbca0fe42b2a86f6108b23ffb12a",
   "tests/features/summary.feature": "134cbf5f4eba46830c9d81a6a9dbb938a2ebcedc5b673eba73c4b16a262cc1ae",
   "tests/features/tag.feature": "ef538cf8d497b66ad82cf989a131d1a7b9470629d0b4c3abb3d5bc82513d21d6",
   "tests/features/unfinished.feature": "fba93f636dc78c9d01f5f86d66ebed8b9a14125248a55f4534cb803eec2201b3",
   "tests/features/verify.feature": "fb61305739d4a784d67e8811b5801ac182b14afce75f84ec817e195aa5f53d79",
   "tests/features/withdraw.feature": "29c8539cef5931de45365fcaef9bd999310f2894fc5b8d32556a4aef2e6c0e89"
  },
  "each:sources": {
   "src/api.rs": "174d716591dd0e5decb619949578d88289dd413df5e2dfd78bceeeab33d375dd",
   "src/jsdelivr.rs": "36d518694f0128c76a894da4bca5a873a2fff39d340557f35b18958726bbb0eb",
   "src/main.rs": "3fcffd60be04f55b886a71ed39b1fcb4bb603d068cbdd0038b22a9ed8bdea67f",
   "src/manifest.rs": "ccdd7e2353b20c0607fb4acd5efee7048fd77aa783e3c8bfa15b194e5ee0d87a",
   "src/order.rs": "c1637b740efca8f6632769546fcdf80b4e6195f7c4fa872d0b879531357c38e8",
   "src/published.rs": "cd3e187283f3e62fe9428ce658911c1c0f553af81c452620049efe618d1619f4",
   "src/ready.rs": "f3fcc3ff6b0ac05d8d7d1037de31d128f212eb7c4cadd7f5fea8e4eb3fac9395",
   "src/record.rs": "6c76be404059351c48f53f39cdf370fed77640b5539e6c8ff464f0986f13b3ff",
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
    "tests": "c83884a596de069f8e1f8efd3aeaae2131d6ccb033834d638caaa89110e6a309"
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
   "judged_in": "0.10.0",
   "parts": {
    "crate-docs": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
    "readme": "f0a67b90c32d260cf3632be0a486a11618745ce84ae624e83654b6e74be1dc63"
   },
   "status": "carried",
   "text": "bcc459163f8cd1d3eb1351cd664a8eda29d5cb1b0603ea5066da3f1ab7b97f98"
  },
  "7.1": {
   "parts": {
    "manifest:dependencies": "dfc2bb4deaee4352d581edae7c72d6462cd8a5d4d171c98eaec6c7af67c0022a",
    "release-json:security": "f07cd03df12c887532c69b9cc8c0f616c00cb337a30ebcbcbc212fab61f99155",
    "security": "2b137fb1bb06df5bc78261323a62901e1d4982251ee8782242a15772f5a71caa",
    "workflows": "5871df388f002fd7dcdd6e165d725b5959685e8d891d627b9dffff13012e1e89"
   },
   "status": "judged",
   "text": "6885dd578efd5d54e93f651f32d57ddd1822f7d77dff4f67e7fedd817e19ad95"
  },
  "9.1": {
   "judged_in": "0.9.5",
   "parts": {
    "readme:commands": "567d377eed4c5b6546671bcd521bb5247b2963cc136161b0c86bc7671267d920",
    "usage": "f9941275b1ac7c76f7df03b22ab8740761892406692b258210b13d4fa4f2a52a"
   },
   "status": "carried",
   "text": "6b1bfdcd02375dab61098a3388d399f682f06f85b2bf3624ef04d195660af48e"
  },
  "9.2": {
   "parts": {},
   "status": "judged",
   "text": "5fbdd5009f148a9134d00939fddadefda9851a3e1b8daf7116a527fb59efb95c"
  },
  "9.3": {
   "judged_in": "0.9.5",
   "parts": {
    "readme:commands": "567d377eed4c5b6546671bcd521bb5247b2963cc136161b0c86bc7671267d920",
    "usage": "f9941275b1ac7c76f7df03b22ab8740761892406692b258210b13d4fa4f2a52a"
   },
   "status": "carried",
   "text": "72bf18612ced655e4fb551539145a00b9a755fe493e5dd99f4aa5a302e8875da"
  },
  "9.4": {
   "parts": {},
   "status": "judged",
   "text": "1e8f2936e7cb8f9cca9ea3b0872f39af40599ed3a42c75e29ff0ffba548001df"
  },
  "9.5": {
   "judged_in": "0.9.5",
   "parts": {
    "readme:commands": "567d377eed4c5b6546671bcd521bb5247b2963cc136161b0c86bc7671267d920",
    "usage": "f9941275b1ac7c76f7df03b22ab8740761892406692b258210b13d4fa4f2a52a"
   },
   "status": "carried",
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
