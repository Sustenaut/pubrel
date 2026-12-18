---
package: pubrel
version: 0.10.1
standard: 45390b67d5e4cbf27491f4de7ea4a2ca013482e4ebc474978fd5a1d49c65e163
blocking: 0
date: 2026-12-18
auditor: pubrules audit prepare (pubrules 0.65.0)
commit: d93313cbc36c62954f40d5e42583561fbd8a3cd6
last-release: v0.10.0
---

# Quality audit: pubrel 0.10.1

Prepared by `pubrules audit prepare` at `d93313c`, against the Rust crate standard named above. pubrel is a command-line tool (binary only): section 9 applies. 0.10.1 is the version to release (`pubrel next --package pubrel`), after `v0.10.0`.

Every rule a machine can decide is decided below, each finding with its file and line. 8 rule(s) that need judgement are under "Needs review", each with its mark and what the machine found for it; 5 more carry their verdict from 0.10.0, whose report judged them, since nothing they depend on has changed. `pubrules audit --check` refuses this report while any mark remains: a person judges each rule, writes the verdict in the rule's block in place of the mark (keeping its `<!-- rule -->` lines, so the next release can carry it), moves what they find into the sections above with `blocking` counted again. `pubrules audit draft --package pubrel` drafts those verdicts for that review. This file should be committed with the release's changes.

## Blocks a release

None.

## Falls short of the standard

1. **§4.1 fuzz targets** (`src/published.rs:136`). `read_object` reads outside input and no fuzz target reaches it, as far as calls can be followed, as at v0.10.0.
7. **§3.2 property tests** (`Cargo.toml`). proptest is not a dev-dependency. The cases with an invariant to state are the bump arithmetic, `ready::canonical`, and #164's lineage walk and `security_of`. Carried forward from 0.10.0, finding 4.
10. **§3.4 and §9.7, a `// covers:` comment that is not true** (`src/record.rs:1296`). It says `require_pub`, with no module path, and its test checks only `PUB_REQUIRED`. It should read `record::PUB_REQUIRED`. Carried forward from 0.10.0, finding 3.

## Worth considering

2. **§9.8 Related crates** (`README.md:599`). crates.io has `release-plz` 0.5.0 as of 2026-12-18; the row says 0.3.170: re-check the row at 0.5.0.
3. **§9.8 Related crates** (`README.md:600`). crates.io has `knope` 0.24.0 as of 2026-12-18; the row says 0.23.0: re-check the row at 0.24.0.
4. **§9.8 Related crates** (`README.md:601`). crates.io has `cargo-release` 1.1.7 as of 2026-12-18; the row says 1.1.6: re-check the row at 1.1.7.
5. **§9.8 Related crates** (`README.md:607`). crates.io has `cargo-semver-checks` 0.52.0 as of 2026-12-18; the row says 0.51.0: re-check the row at 0.52.0.
6. **§9.8 Related crates** (`README.md:610`). crates.io has `toml_edit` 0.25.22+spec-1.1.0 as of 2026-12-18; the row says 0.22: re-check the row at 0.25.22+spec-1.1.0.
8. **§9.2 module docs**. 57 private items have no docs (`clippy::missing_docs_in_private_items`); the first are under §9.2 in Judged rules.
9. **§9.8 Related tools** (`README.md:604`). The row names `toml_edit` 0.22, which `Cargo.lock` holds, and says why pubrel stays there. Its "0.25.21 is out (crates.io, 2026-12-16)" is a patch behind: crates.io has 0.25.22+spec-1.1.0. The reason still holds. The date and version could be brought up to date when the row is next touched. Carried forward from 0.9.7, finding 9 (carried from 0.10.0).
11. **§3.3 oracles** (`src/version.rs`). `version::next` is checked only against hand-written expected versions; `semver::VersionReq` could serve as an oracle for compatible bumps. Under the RS-TEST-01 exception. Carried forward from 0.10.0, finding 10.
12. **§10.1 writing** (`src/record.rs:902`). `security_of`'s refusal joins two ideas with a semicolon: "...; a release records one". Two sentences would read better. 0.10.0's finding 12 still holds for the other 50.
13. **§7.1 `SECURITY.md`.** It does not mention `pubrel publish`'s refusals; `require-approver` names an approver and does not prove an approval; and what the `release.json` comparison covers is stated only in the code. Carried forward from 0.10.0, findings 13, 14 and 16.
14. **§9.2, docs** (`src/unfinished.rs:169-171`, `:249-251`, `src/record.rs:854-859`). `open_releases` and `claim` still describe the branch name before #160 (0.10.0's finding 19). The four fields of `SecurityClaim` have no docs of their own; the struct doc names them.
15. **§9.4 scenarios** (`tests/features/verify.feature`, `tests/features/multi.feature:96-112`). One scenario needs `pub` 0.6 with no precondition saying so, and no scenario shows that `ready` reads a shortened release's `Release tags:` line. Carried forward from 0.10.0, findings 15 and 20.

## Judged rules

<!-- rule 3.2 judged -->
### §3.2 Property tests

Verdict: falls short, finding 7 (0.10.0's finding 4, carried). Since v0.10.0 three pull requests changed the package: #162 adds one SECURITY.md sentence (a label with no recorded change asks no approval), #163 bumps pubrules to 0.65.0 and touches no code, and #164 changes `record::releases` (`src/record.rs`) and its three callers in `src/main.rs`. #164's tests are fixed examples: the unit test `a_release_carries_the_security_record_of_its_own_identity` (a table of claims for `security_of`, with the refused and the locked cases) and one `security.feature` scenario. `security_of` and `lineage` have invariants a property test could state: the lineage walk ends on any `supersedes` map, cycles included, and `security_of` returns a claim only if it states the version and depends on the identity. `Cargo.toml` still has no dev-dependencies, so there is no proptest. Not blocking, as at 0.10.0.

What the machine found:
- changed since 0.10.0, so to judge again: `src/main.rs`, `src/record.rs`, `tests/features/security.feature`
- for every other file, 0.10.0's verdict stands: Verdict: falls short, finding 4. `Cargo.toml` still has no dev-dependencies, so there is no proptest. This release's new tests are examples with fixed inputs: - `require_approver_is_strict_and_the_top_true_binds_every_package`: a table of top and entry values, and three values that are not booleans; - four `security.feature` scenarios. A table suits the strict-boolean rule, which has a handful of cases. It is not an invariant over random sizes. Not blocking: the fuzz targets already run the version arithmetic and `release.json` parsing on random input. **Judged again after `ee072d9`, for pubre...
<!-- /rule -->

<!-- rule 3.3 judged -->
### §3.3 Oracles

Verdict: worth considering, finding 11 (0.10.0's finding 10, carried). Since v0.10.0 three pull requests changed the package: #162 adds one SECURITY.md sentence (a label with no recorded change asks no approval), #163 bumps pubrules to 0.65.0 and touches no code, and #164 changes `record::releases` (`src/record.rs`) and its three callers in `src/main.rs`. Which release claims form the lineage, and which security claim belongs to a release, are pubrel's own reading of its publet records. No other crate implements either. No oracle is in the tests, and RS-TEST-01's exception still covers `version::next`.

<!-- /rule -->

<!-- rule 3.4 judged -->
### §3.4 Every test says what it covers

Verdict: falls short, finding 10 (0.10.0's finding 3, carried). There are 61 `// covers:` comments. #164 adds one, and I read it against its test:
- **`src/record.rs:1256`, `record::security_of`** (`a_release_carries_the_security_record_of_its_own_identity`). The test calls `security_of` directly. It asserts that the claim depending on the release's identity is chosen over another attempt's claim for the same version and an older version's claim, that no identity and an unknown identity give none, that two claims on one identity are refused with both identifiers named, and that the locked one wins among them while an unlocked one is still refused. The claim holds.

`lineage`, `superseded`, `depends` and `change_rows` have no comment. The scenario "The changelog shows a release's own security record, not an abandoned attempt's" reaches all four through `pubrel changelog` (see §9.4). `src/record.rs:1296` still says `require_pub`, over a test that checks only `PUB_REQUIRED`. The other comments' tests have not changed since 0.10.0.

What the machine found:
- changed since 0.10.0, so to judge again: `src/main.rs`, `src/record.rs`, `tests/features/security.feature`
- for every other file, 0.10.0's verdict stands: Verdict: falls short, finding 3. There are 58 `// covers:` comments, one more than at v0.9.7. I read the new one against its test: - **`src/record.rs:1333`, `record::keys_and_approver`** (`require_approver_is_strict_and_the_top_true_binds_every_package`). The test calls `Config::parse_all`, which reaches `keys_and_approver` through `from_json` for each entry. It asserts that the top's `true` binds both packages, and that an entry's `true` stands alone under an unset or `false` top. It asserts that an entry's `false` under the top's `true` is refused, naming `b`. It asserts that a string, a num...
- `src/api.rs:142`: // covers: api::allowed
- `src/api.rs:152`: // covers: api::recorded
- `src/jsdelivr.rs:134`: // covers: jsdelivr::urls
- `src/jsdelivr.rs:150`: // covers: jsdelivr::urls
- `src/manifest.rs:404`: // covers: manifest::write, manifest::read
- 61 `// covers:` comments in all; spot-check that each test exercises what it claims
<!-- /rule -->

<!-- rule 7.1 judged -->
### §7.1 `SECURITY.md`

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
<!-- /rule -->

<!-- rule 9.2 judged -->
### §9.2 Module docs still matter

Verdict: worth considering, finding 8 and finding 14. `main.rs` and each module still open with a `//!` doc. #164's new functions each have a doc that says what they do and why: `superseded`, `lineage`, `depends`, `security_of`, `change_rows`, and the rewritten `releases`, whose `# Errors` names the refusal. The machine counts 57 undocumented private items, four more than at v0.10.0: they are the four fields of the new `SecurityClaim` struct (`src/record.rs:854-859`), whose struct doc names them. 0.10.0's finding 19 (the docs of `open_releases` and `claim` that #160 left behind, `src/unfinished.rs`) still holds: the file has not changed. Carried as finding 14.

What the machine found:
- changed since 0.10.0, so to judge again: `src/main.rs`, `src/record.rs`
- for every other file, 0.10.0's verdict stands: Verdict: worth considering, finding 11. `main.rs` and each of the 11 modules open with a `//!` doc that says what it does and why. Each item this release adds has a doc that says what it does and why: - `releases_here`, `same_release_json` and `part_cid` in `main.rs`; - `record::current_security`. The updated docs of `record_parts`, `keys_and_approver` and `approved_by` match the code. `Config::read_all`'s `# Errors` (`src/record.rs:128-139`), which `parse_all`'s refers to, now lists every refusal of `require-approver`: a value that is not `true` or `false`, a package's `false` under the top's...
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

Verdict: met, with finding 15. Since v0.10.0 three pull requests changed the package: #162 adds one SECURITY.md sentence (a label with no recorded change asks no approval), #163 bumps pubrules to 0.65.0 and touches no code, and #164 changes `record::releases` (`src/record.rs`) and its three callers in `src/main.rs`. #164 adds the scenario "The changelog shows a release's own security record, not an abandoned attempt's" (`tests/features/security.feature`). It cuts a release with one check declared, abandons it, withdraws it, declares a second check, cuts again, copies the abandoned branch's objects into the release branch, and runs `pubrel changelog`. Before #164 the changelog showed the abandoned 0.1.1 as a second release; now the newest section carries both checks. The functional suite passed 162 of 162 on #164's head. Running `pubrel changelog` on pubrel's own corpus gives a byte-identical CHANGELOG.md, so the lineage walk reaches back to 0.1.0 on a real history. 0.10.0's findings 15 (a scenario depends on the `pub` installed) and 20 (no scenario shows `ready` reads the `Release tags:` line) still hold, carried as finding 15.

What the machine found:
- changed since 0.10.0, so to judge again: `src/main.rs`, `src/record.rs`, `tests/features/security.feature`
- for every other file, 0.10.0's verdict stands: Verdict: met, with finding 15. The Gherkin suite runs the built binary. This release adds four scenarios to `security.feature`: - **"An approved release whose approval record lost its signature fails check".** With no checks declared, it removes the security claim's signatures, and `check` fails with "has no valid signature by". This covers `current_security` in `record_parts`. - **"A release pull request may not change release.json".** It cuts an approved release, then enrols the key for another login on the branch only, and `check` fails with the new refusal. - **"require-approver is true or...
- tests/features has 17 feature files
<!-- /rule -->

<!-- rule 9.7 judged -->
### §9.7 `// covers:` comments

Verdict: falls short, finding 10 (0.10.0's finding 3, carried). #164's comment names `record::security_of` by module path, as the rule asks, and it is true (§3.4). `src/record.rs:1296` still says `require_pub`, with no module path, over a test that checks only `PUB_REQUIRED`. There is no `TESTING.md` or doc-coverage guard, and a binary needs neither.

What the machine found:
- changed since 0.10.0, so to judge again: `src/main.rs`, `src/record.rs`, `tests/features/security.feature`
- for every other file, 0.10.0's verdict stands: Verdict: falls short, finding 3. The comments that name module-private items do so by module path, as the rule asks. That includes this release's `record::keys_and_approver`. The exception is still `src/record.rs:1122`, which gives `require_pub` and no module. There is no `TESTING.md` or doc-coverage guard, and a binary needs neither. **Judged again after `ee072d9`, for pubrel#160.** The two new comments name `unfinished::release_branch`, `unfinished::shortened` and `unfinished::release_title` by module path, as the rule asks, and both are true (§3.4). `src/record.rs:1122` still gives `require...
<!-- /rule -->

<!-- rule 10.1 judged -->
### §10.1 Writing

Verdict: worth considering, finding 12. The machine lists 50 sentences with a semicolon, the same count as at v0.10.0. I read the text since v0.10.0: #162's SECURITY.md sentence, #164's docs (`superseded`, `lineage`, `depends`, `security_of`, `releases`, `change_rows`) and its new error message. They name the claim, the field and the function exactly. The refusal `security_of` writes (`src/record.rs:902`), "the release X has N security records (...); a release records one", joins two ideas with a semicolon. As two sentences it would read "... has N security records (...). A release records one." 0.10.0's finding 12 still holds for the other sentences.

What the machine found:
- changed since 0.10.0, so to judge again: `SECURITY.md`, `src/main.rs`, `src/record.rs`
- for every other file, 0.10.0's verdict stands: Verdict: worth considering, finding 12. The machine lists 50 sentences with a semicolon, one more than at v0.9.7. Most are clauses that qualify the one before. I read the text this release adds: - the README's require-approver sentences and its paragraph on release pull requests and `release.json`; - `SECURITY.md`'s three changed paragraphs; - the docs of `releases_here`, `same_release_json`, `record_parts`, `part_cid`, `keys_and_approver`, `current_security`, `approved_by` and `Config::read_all`'s `# Errors`; - the new error messages. They name the field, function and command exactly, and hav...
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

## Checks not run

- **`make fuzz-smoke` and `make functional`:** CI runs them on the release pull request.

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
