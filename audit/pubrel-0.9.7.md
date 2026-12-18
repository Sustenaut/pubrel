---
package: pubrel
version: 0.9.7
standard: 45390b67d5e4cbf27491f4de7ea4a2ca013482e4ebc474978fd5a1d49c65e163
blocking: 0
date: 2026-12-18
auditor: rust-crate-quality
commit: daf4ab144c31fc3dd472084e27acc37df2b9c282
last-release: v0.9.6
---

# Quality audit: pubrel 0.9.7

Prepared by `pubrules audit prepare` at `daf4ab1`, against the Rust crate standard named above. The rules were judged at `ed1df0b`; `daf4ab1` changes only the README, to fix what blocked there, and the README was read again at it. `ed1df0b` is branch `claude/pubrel-require-approver`: main at v0.9.6, plus "require-approver, one approver per release, and when to drop a key" (`912d15a`) a clippy fix (`ed1df0b`), and a README fix for this audit (`daf4ab1`). pubrel is a command-line tool (binary only), so section 9 applies. 0.9.7 is the version to release (`pubrel next --package pubrel`), after `v0.9.6`.

Every rule a machine can decide is decided below, each finding with its file and line. The nine rules that need judgement were read against the code and docs at `ed1df0b` and the diff since `v0.9.6`. Four more carry their verdict from 0.9.6, since nothing they depend on changed.

What changed since `v0.9.6`, answering 0.9.6's findings 14 and 16:
- **require-approver.** `release.json` may set `"require-approver": true`, per package or at the top. `record::keys_and_approver` refuses it without `keys`. `prepare` then refuses to cut without `--approved-by` (`approval_fits`, `src/main.rs:1098`). `check` and `tag` refuse a release whose security claim names no approver (`approver_of`, `src/main.rs:588`).
- **One approver.** `record::approved_by` now returns `Result`, and `record::approver_in` refuses a security claim with more than one `approved_by` row.
- **Docs.** The README's "Keys enrolled by login" describes both. A new paragraph after the rotation paragraph says when to merge a key removal or rotation, and how to recover from one merged too early. `SECURITY.md`'s approver paragraph is updated.
- **Tests.** Two unit tests and three `security.feature` scenarios. Two change rows, `added` and `fixed`, so 0.9.7 is the right version before 1.0.

**Nothing blocks the release.** At `ed1df0b` one finding did: the README's second way to recover from a key change merged before `tag` does not work for a package that sets `semver-checks`. `daf4ab1` limits that route to packages without `semver-checks` (see Sections met). 0.9.6's finding 14 is resolved as written, and finding 16 is answered except for that route (see Sections met). This file should be committed with the release's changes.

## Blocks a release

None. The finding that blocked at `ed1df0b` is fixed at `daf4ab1`: see the first entry under Sections met.

## Falls short of the standard

2. **§4.1 fuzz targets** (`src/published.rs:136`). `read_object` reads outside input, and no fuzz target reaches it, as far as calls can be followed. The same holds for `require_signed` and for `record::approved_by` and `record::approver_in`, which read the security claim's rows. The four targets in `fuzz/fuzz_targets/` read `release.json`, the unreleased changes, the corpus lock and the manifests. `release_json.rs` reaches the new `require-approver` parsing, through `Config::parse_all`. Carried forward from 0.9.6, finding 2.
3. **§3.4 and §9.7, a `// covers:` comment that is not true** (`src/record.rs:1082`). It says `require_pub`, with no module path. The test under it checks `PUB_REQUIRED` and never calls `require_pub`. It should read `record::PUB_REQUIRED`. The other 56 comments name items in their own module that the test exercises, including the two this release adds. Carried forward from 0.9.6, finding 3.
4. **§3.2 property tests** (`Cargo.toml`). proptest is not a dev-dependency. The cases with an invariant to state are the bump arithmetic (`version::next`) and `ready::canonical` (a plan hashes the same whatever order its keys are written in). Carried forward from 0.9.6, finding 4.

## Worth considering

5. **§9.8 Related tools** (`README.md:577`). crates.io has `release-plz` 0.5.0 as of 2026-12-18, and the row says 0.3.170. Re-check the row at 0.5.0. Carried forward from 0.9.6, finding 5.
6. **§9.8 Related tools** (`README.md:578`). crates.io has `knope` 0.24.0 as of 2026-12-18, and the row says 0.23.0. Re-check the row at 0.24.0. Carried forward from 0.9.6, finding 6.
7. **§9.8 Related tools** (`README.md:579`). crates.io has `cargo-release` 1.1.7 as of 2026-12-18, and the row says 1.1.6. Re-check the row at 1.1.7. Carried forward from 0.9.6, finding 7.
8. **§9.8 Related tools** (`README.md:585`). crates.io has `cargo-semver-checks` 0.52.0 as of 2026-12-18, and the row says 0.51.0. Re-check the row at 0.52.0. The CI example in the README names the same version. Carried forward from 0.9.6, finding 8.
9. **§9.8 Related tools** (`README.md:588`). The row names `toml_edit` 0.22, which `Cargo.lock` holds, and says why pubrel stays there. Its "0.25.21 is out (crates.io, 2026-12-16)" is a patch behind: `cargo info toml_edit` gives 0.25.22+spec-1.1.0. The reason still holds. The date and version could be brought up to date when the row is next touched. Carried forward from 0.9.6, finding 9.
10. **§3.3 oracles** (`src/version.rs`). `version::next` is checked only against hand-written expected versions. `semver` is already a dependency, and its `VersionReq` "^0.3.1" is Cargo's own reading of a compatible bump. A test could ask it whether each bump `next` makes is compatible. This is under the declared RS-TEST-01 exception, so not a gap yet. Carried forward from 0.9.6, finding 10.
11. **§9.2 module docs**. 53 private items have no docs (`clippy::missing_docs_in_private_items`), the same count as v0.9.6. Every module opens with a `//!` doc, and every item this release adds is documented. One new doc is imprecise: `record::approved_by` (`src/record.rs:849-851`) says `None` "if there is no such claim or row", but it also returns `None` when the claim cannot be read. Carried forward from 0.9.6, finding 11, with the new item added.
12. **§10.1 writing**. The machine lists 49 sentences that join two ideas with a semicolon, five more than at v0.9.6. The exceptions in the new text:
    - `README.md:254` joins the rule and its consequence with "; otherwise".
    - `README.md:285` is an unwrapped line of 103 characters, where the require-approver sentences were spliced in.
    - The README says "security record" (`:278`, `:284`) where `SECURITY.md` and the code say "security claim".

    The 0.9.6 items still stand:
    - `README.md:247-250` carries three ideas in one sentence.
    - The `require_pub` doc (`src/record.rs:644`) is one sentence of some 80 words.
    - The `Config::keys` and `trusted_keys` docs each join two ideas with a semicolon.
    - "the engine" and "the cut Job" (`README.md:263`, `:291`) are named without saying what they are.

    0.9.6's long lines at `README.md:268` and `:270` were rewrapped. Carried forward from 0.9.6, finding 12, with the new items added.
13. **§7.1 `SECURITY.md`** does not mention `pubrel publish`. The README describes its four refusals, and they guard against putting unsigned bytes under a version that crates.io accepts only once. A line under "What pubrel checks for you" would put them where a reporter looks. Carried forward from 0.9.6, finding 13.
14. **§7.1 `require-approver` names an approver, and does not prove an approval** (`src/security.rs:160-207`, `README.md:281-284`). `Approval::from` checks the four values' form only. Nothing in pubrel asks GitHub whether the login approved anything. So the holder of an enrolled key can still cut a release on a laptop: they pass `--approved-by` with their own login, and `check` and `tag` accept it, signed by their own key. The setting does what the docs say: every release then names a login, and that login's key signed it. At `ed1df0b` the README's "set `"require-approver": true` to refuse that too" could be read as refusing laptop cuts; `daf4ab1` adds that it does not stop a laptop cut that passes `--approved-by`, since nothing asks GitHub whether that approval happened. What the approval's URL, plan and commit prove still rests on the review of the release pull request. What remains of 0.9.6's finding 14, whose two parts are resolved.
15. **§9.4 one scenario depends on the `pub` installed** (`tests/features/verify.feature`, "The signer is the ML-DSA-87 key enrolled for a login"). It passes only if `pub` makes an ML-DSA-87 key, which needs `pub` 0.6. `record.rs` still admits `pub` 0.5. At `ed1df0b`, against `pub` 0.6.1, all 156 scenarios pass. A precondition step that states the `pub` version would make a failure on `pub` 0.5 say why. Carried forward from 0.9.6, finding 15.
16. **§7.1 how `require-approver` is read** (`src/record.rs:89-93`, `src/main.rs:435`).
    - **From the branch.** `check` reads `release.json` from the branch it checks, as it does `keys`. A release pull request that also drops `require-approver` passes `check`, and `tag` then reads main's copy, which has lost it too. The pull request's review is the only guard, as `SECURITY.md` says of `keys`. Reading `require-approver` from the base in `check_release` would make the setting hold against the release that would drop it.
    - **Fails open.** Only the JSON value `true` turns it on. A string `"true"`, a misspelt key, or a package entry's `null` leaves it off with no message. A package entry's `false` overrides the top's `true`. The `keys_and_approver` doc reads "whether its entry, or the top it shares, sets" it, which suggests either one is enough. Refusing a value that is not a boolean would turn a typo into an error.
17. **§7.1 an approver read from a claim `check` does not verify** (`src/main.rs:557-560`). `record_parts` verifies the `security` claim's signature only when `release.json` declares security checks. A package that declares none, with `require-approver` set, has a security claim that holds only the approval. `check` and `tag` read the approver from it without verifying its signature. This lets no one sign who could not already: the `identity` and `release` claims must still be signed by a key enrolled for the login the claim names. But the record that satisfies `require-approver` is then unverified. Adding `security` to `record_parts` whenever the lock records a security claim, or whenever `require_approver` is set, would close it.

## Judged rules

<!-- rule 3.2 judged -->
### §3.2 Property tests

Verdict: falls short, finding 4. `Cargo.toml` still has no dev-dependencies, so there is no proptest. This release's new tests are examples with fixed inputs:
- `require_approver_needs_enrolled_keys`: off by default, on with `keys`, refused without them;
- `a_release_records_at_most_one_approver`: no approver, one beside a `fact` row of the same name, two, and the same login twice.

Examples suit what they check. Neither rule is an invariant over random sizes. Not blocking: the fuzz targets already run the version arithmetic and `release.json` parsing on random input.
<!-- /rule -->

<!-- rule 3.3 judged -->
### §3.3 Oracles

Verdict: worth considering, finding 10. No established crate implements pubrel's rule for which bump a category needs. So for most of it there is no other tool to compare with in the tests. The part that has an independent statement is compatibility under Cargo's `^` rule, and `semver::VersionReq` implements that. No oracle is in the tests now, and RS-TEST-01's exception says so. This release adds no algorithm another crate implements: `require-approver` and the one-approver rule are pubrel's own policy.
<!-- /rule -->

<!-- rule 3.4 judged -->
### §3.4 Every test says what it covers

Verdict: falls short, finding 3. There are 57 `// covers:` comments, two more than at v0.9.6. I read both new ones against their tests:
- **`src/record.rs:1277`, `record::Config::parse_all`** (`require_approver_needs_enrolled_keys`). The test calls `with_keys`, which calls `Config::parse_all`, which reaches `keys_and_approver` through `from_json`. It asserts the field is off by default, on with `keys`, and refused with only `key`, matching "so it needs `keys`". The claim holds.
- **`src/record.rs:1293`, `record::approver_in`** (`a_release_records_at_most_one_approver`). It calls `approver_in` directly with no approver, a `fact` row named `approved_by` (ignored), one approver, two approvers, and the same login twice. The claim holds.

The more-than-one-approver refusal has no scenario. `prepare` never writes two `approved_by` rows, so a scenario would need a step that forges a signed claim, which the suite lacks. The unit test covers the decision. `approver_of` passes the error on with `?`, and its other two branches are covered by the new scenarios. That is adequate. `src/record.rs:1082` still says `require_pub`, and its test still checks only `PUB_REQUIRED`. The other comments were judged at v0.9.6, and their tests have not changed.

What the machine found:
- `src/api.rs:142`: // covers: api::allowed
- `src/api.rs:152`: // covers: api::recorded
- `src/jsdelivr.rs:134`: // covers: jsdelivr::urls
- `src/jsdelivr.rs:150`: // covers: jsdelivr::urls
- `src/manifest.rs:404`: // covers: manifest::write, manifest::read
- 57 `// covers:` comments in all; spot-check that each test exercises what it claims
<!-- /rule -->

<!-- rule 5.5 judged -->
### §5.5 The README is short and different from the crate docs

Verdict: met at `daf4ab1`; at `ed1df0b` the recovery advice blocked (see Sections met). The README has what the rule asks for:
- a Documentation line that says what the docs cover (`README.md:13`);
- Usage (`Using it`);
- an example (the commands under it);
- Minimum Rust version;
- Security, which points to `SECURITY.md` and says how to report.

It is long, not short, because a binary-only crate has no crate docs and section 9.1 makes the README carry them. I read the new text against the code at `ed1df0b`:
- **True:** `tag` runs on main and checks a release against the `release.json` main has then. The release workflow runs it on every push to main, at that push's commit.
- **True:** putting the key back by pull request recovers. The push that merges it runs `tag`, and `tag_one` tags the manifest's version when it is published and untagged.
- **True at `daf4ab1`:** leaving the version untagged and cutting the next release is now offered only to a package without `semver-checks`, and the README says why a package with it needs the first way.
- **True:** a record naming more than one approver is refused (`approver_in`, through `approver_of` in `check_release` and `tag_one`).
- **True:** with `require-approver`, `prepare` refuses without `--approved-by` before it makes a branch, and `check` and `tag` refuse a record with no approver. The first two new scenarios show both.
- **True:** it needs `keys`, and is shared at the top or set per package. `keys_and_approver` takes the entry's value, or the top's, and `approval_fits`, `check_release` and `tag_one` each apply it per package. Finding 16 notes that an entry's `false` overrides the top's `true`.
<!-- /rule -->

<!-- rule 7.1 judged -->
### §7.1 `SECURITY.md`

Verdict: met, with findings 13, 14, 16 and 17. `SECURITY.md` says how to report privately, what `check`, `tag` and `prepare` verify, what CI runs and on which events, and what fuzzing found. I read its changed paragraph (`SECURITY.md:49-54`) against the code at `ed1df0b`:
- "refuse a claim that names more than one" is true: `approver_in` refuses two rows, even of the same login.
- "unless `release.json` sets `"require-approver": true`: then `prepare`, `check` and `tag` refuse a release that names no approver" is true. `approval_fits` refuses in `prepare` before the branch is made, and `approver_of` refuses in `check_release` and `tag_one`.

0.9.6's finding 14 had two parts, and this release does what each asked: a setting that requires `approved_by`, checked by `check` and `tag`, and a refusal of a claim with more than one. Finding 14 here is what remains: the approval is self-declared. Looking for gaps in the new logic found findings 16 and 17. Neither lets someone without an enrolled key sign a release. The machine matched 12 checks, all run from `.github/workflows/ci.yml`. The fuzz paragraph still says the package publet's objects are not fuzzed (finding 2). The document still lacks `pubrel publish` (finding 13).

What the machine found:
- `SECURITY.md:75`: cargo deny, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:79`: cargo vet, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:88`: OSV-Scanner, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:89`: dependency review, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:93`: the 32-bit and big-endian tests, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:95`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:97`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:98`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:100`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:106`: cargo deny, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:106`: cargo vet, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:114`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
<!-- /rule -->

<!-- rule 9.2 judged -->
### §9.2 Module docs still matter

Verdict: worth considering, finding 11. `main.rs` and each of the 11 modules open with a `//!` doc that says what it does and why. I ran the clippy lint at `ed1df0b` and counted 53 undocumented private items, as at v0.9.6. Each item this release adds has a doc that says what it does and why:
- `approver_of` and `approval_fits` in `main.rs`;
- `Config::require_approver`, `Enrolment`, `keys_and_approver` and `approver_in` in `record.rs`;
- `record::approved_by`, whose new `# Errors` names the one case it refuses.

The exceptions are `approved_by`'s summary (finding 11) and `keys_and_approver`'s wording on precedence (finding 16).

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

Verdict: met, with finding 15. The Gherkin suite runs the built binary. This release adds three scenarios to `security.feature`:
- **"With require-approver, a release without an approver is not cut".** `prepare` fails naming `--approved-by LOGIN`, the manifest still states 0.1.0, and origin has no release branch.
- **"With require-approver, a release that records no approver fails check".** It cuts without an approver, turns the setting on in the release branch, and expects `check` to fail with "records no approver".
- **"With require-approver, an approved release passes check".**

The new steps set `require-approver` on main or on the branch checked out, as their docstrings say. The one-approver rule has no scenario, and that is adequate (see §3.4). No scenario runs `tag` with `require-approver`. `tag_one` calls the same `approver_of` as `check_release`.

I ran `make functional` at `ed1df0b` against `pub` 0.6.1: all 156 scenarios pass. `make test` passes 60 unit tests.

What the machine found:
- tests/features has 17 feature files
<!-- /rule -->

<!-- rule 9.7 judged -->
### §9.7 `// covers:` comments

Verdict: falls short, finding 3. The comments that name module-private items do so by module path, as the rule asks. That includes this release's `record::approver_in` and `record::Config::parse_all`. The exception is still `src/record.rs:1082`, which gives `require_pub` and no module. There is no `TESTING.md` or doc-coverage guard, and a binary needs neither.
<!-- /rule -->

<!-- rule 10.1 judged -->
### §10.1 Writing

Verdict: worth considering, finding 12. The machine lists 49 sentences with a semicolon, five more than at v0.9.6. Most are clauses that qualify the one before. I read the text this release adds:
- the README's new rotation-order paragraph and the require-approver sentences;
- `SECURITY.md`'s approver paragraph;
- the docs of `approver_of`, `approval_fits`, `Config::require_approver`, `keys_and_approver`, `approved_by` and `approver_in`;
- the new error messages.

They name the field, function and command exactly, and have no "simply" or "just". The exceptions are in finding 12. The README's second recovery route was not true for every package; `daf4ab1` limits it.

What the machine found:
- `README.md:53`: two ideas joined by a semicolon
- `README.md:165`: two ideas joined by a semicolon
- `README.md:197`: two ideas joined by a semicolon
- `README.md:254`: two ideas joined by a semicolon
- `README.md:282`: two ideas joined by a semicolon
- `README.md:348`: two ideas joined by a semicolon
- `README.md:443`: two ideas joined by a semicolon
- `README.md:450`: two ideas joined by a semicolon
- `README.md:453`: two ideas joined by a semicolon
- `SECURITY.md:44`: two ideas joined by a semicolon
- `src/api.rs:43`: two ideas joined by a semicolon
- `src/jsdelivr.rs:98`: two ideas joined by a semicolon
- `src/main.rs:7`: two ideas joined by a semicolon
- `src/main.rs:1424`: two ideas joined by a semicolon
- `src/manifest.rs:147`: two ideas joined by a semicolon
- `src/manifest.rs:258`: two ideas joined by a semicolon
- `src/published.rs:7`: two ideas joined by a semicolon
- `src/published.rs:57`: two ideas joined by a semicolon
- `src/published.rs:277`: two ideas joined by a semicolon
- `src/published.rs:306`: two ideas joined by a semicolon
- and 29 more
<!-- /rule -->

## Carried from 0.9.6

<!-- rule 9.1 carried -->
### §9.1 Its documentation is its README and its `--help` (carried from 0.9.6, as judged for 0.9.5)

Verdict: met at `101d547`; at `4e1b6e8` it blocked a release (see Sections met). The README opens with what pubrel is for and its central commands (`Using it`). It has the commands table, "Why pubrel", "Related tools", "Installation", "Versioning" and "Minimum Rust version". `--help` names 12 commands and `--version`. The README's table has a row for each, including `signer LOGIN`, which #144 adds to both with the same meaning. The flags in the help text are the ones in the README. What fails is the README's account of `key` at `README.md:237-241`, which #144's new section contradicts.

What the machine found:
- `README.md`: sections pubrel | Using it | Unreleased changes: one file each | Commands | The rules | Withdrawing a release | Where a prepare works, and one that does not finish | release.json | Keys enrolled by login | Releasing several packages at once | Served through jsDelivr | Security checks | Approval | Ready to re
- the usage text names 12 command(s) and 13 flag(s); the README names each

Neither the rule's words nor what it depends on (`usage`, `readme:commands`) changed since 0.9.5.

Neither the rule's words nor what it depends on (`usage`, `readme:commands`) changed since 0.9.6.
<!-- /rule -->

<!-- rule 9.3 carried -->
### §9.3 Its versioned interface is what users depend on (carried from 0.9.6, as judged for 0.9.5)

Verdict: met. The README's "Versioning" section names the interface: commands and flags (the commands table), exit codes (0 or 1), the output meant for scripts, and the files and workflow it reads. Since v0.9.4 the interface gains the `signer` command, whose output is one key identifier on stdout, meant for scripts. `release.json` gains the `keys` field. #143 makes a `sig` object with no `alg` fail to verify. Each is recorded as `added`, and none removes or changes a command, flag or field a user relied on. A `release.json` without `keys` reads and verifies as before. So 0.9.5 is right. `signer` exits 1 with a message on stderr when a login has no ML-DSA-87 key or more than one, which is the documented rule.

What the machine found:
- since v0.9.4: commands added `signer`, removed none; flags added none, removed none

Neither the rule's words nor what it depends on (`usage`, `readme:commands`) changed since 0.9.5.

Neither the rule's words nor what it depends on (`usage`, `readme:commands`) changed since 0.9.6.
<!-- /rule -->

<!-- rule 9.5 carried -->
### §9.5 Its usage text is documentation (carried from 0.9.6, as judged for 0.9.5)

Verdict: met. `pubrel --help` exits 0 and prints 47 lines to stdout and nothing to stderr. Against v0.9.4 it gains only the three lines for `signer LOGIN`: "the one ML-DSA-87 key release.json enrols for a GitHub login under `keys`: what an approved release is signed with". The README's row says the same and adds when it fails. `pubrel signer` with no login prints "usage: pubrel signer LOGIN" and exits 1.

Neither the rule's words nor what it depends on (`usage`, `readme:commands`) changed since 0.9.5.

Neither the rule's words nor what it depends on (`usage`, `readme:commands`) changed since 0.9.6.
<!-- /rule -->

<!-- rule 9.8 carried -->
### §9.8 Related tools (carried from 0.9.6, as judged for 0.9.5)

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
<!-- /rule -->

## Sections met

- **Fixed before release, at `daf4ab1` (was finding 1 at `ed1df0b`, blocking, §9.1 and §10.1): the second recovery route.** The README now offers "leave that version untagged and cut the next release" only to a package without `semver-checks`, and says a package with it needs the first way, since its next release's API is checked against the last release's tag. What the finding said at `ed1df0b`:
  1. **§9.1 and §10.1, a false claim in the README: the second recovery route fails for a package with `semver-checks`** (`README.md:252-258`).
     - **What it says.** After a key change that makes `tag` refuse a merged release: "To recover, either put the key back by pull request, let `tag` run, and remove it again, or leave that version untagged and cut the next release with a key `release.json` trusts."
     - **What the code does.** For a package that sets `"semver-checks": true`, the next release's API check runs against the last release's tag. `prepare` calls `check_api` (`src/main.rs:540`, from `run_checks` at `:822`), with the last version the package publet records, which is the untagged one. `api::check` (`src/api.rs:53-68`) then refuses: "the tag … does not exist here; fetch tags". `check` on the next release's pull request does the same (`src/main.rs:681`). Fetching tags cannot help, since the tag was never made. So that package cannot cut its next release until the stranded version is tagged, which means the first route.
     - **Evidence.** The scenario "Without the last release's tag, the check says how to get it" (`tests/features/api.feature:76`) deletes the last release's tag and expects `check` to fail this way. It passed in `make functional` at `ed1df0b`. The route works for a package without `semver-checks`: `tag_one` tags only the manifest's current version (`src/main.rs:1518`), so the next release is tagged and the earlier version stays untagged. The first route works for every package: the release workflow runs `tag` on every push to main, so merging the key back tags the waiting version.
     - **Why it blocks.** The standard requires `semver-checks` of every library crate it governs (RS-VER-03), so the advice fails for the common case. A reader who follows it is stuck with no next release and no hint why.
     - **Suggested fix (docs only).** Limit the second route: "or, for a package without `semver-checks`, leave that version untagged and cut the next release with a key `release.json` trusts. A package with `semver-checks` checks its next release against the last release's tag, so it needs the first way." A code fix, such as `api::check` falling back to the last tagged release, is a person's decision.
- **0.9.6's finding 14, resolved as written.** It asked for two things. A `release.json` setting that requires `approved_by`, checked by `check` and `tag`: `require-approver` does that, and `prepare` refuses early too. A refusal of a security claim with more than one `approved_by` row, so the changelog and the check agree: `record::approver_in` does that. What remains is finding 14 here: the approval is self-declared.
- **0.9.6's finding 16, answered.** It asked for one sentence in the README: merge a rotation only once the last release is tagged. `README.md:252-258` says that, and why, and gives two ways to recover. The first works. The second failed for a package with `semver-checks`; `daf4ab1` limits it to packages without.
- **§9.1, §9.3 and §9.5:** carried from 0.9.6 (above). This release adds no command or flag and changes no usage text. `release.json` gains `require-approver`, off unless set, recorded as `added`. `check` and `tag` refuse a security claim with more than one approver, which `prepare` never writes, recorded as `fixed`. A `release.json` without the setting reads and verifies as before, so 0.9.7 is the right version.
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
| `make lint`, `make doc`, `make msrv`, `make publish-check`, `make doc-coverage-check` (review, at `ed1df0b`) | all pass |
| `make test` (review, at `ed1df0b`) | pass, 60 unit tests |
| `make functional` (review, at `ed1df0b`, `pub` 0.6.1) | 156 of 156 pass, the three new `security.feature` scenarios and `api.feature`'s "Without the last release's tag" among them |
| `cargo info` for `release-plz`, `knope`, `cargo-release`, `cargo-semver-checks`, `toml_edit`, `publet-core` (review) | 0.5.0, 0.24.0, 1.1.7, 0.52.0, 0.25.22+spec-1.1.0, 0.3.0 |

## Checks not run

- **`make fuzz-smoke`:** CI runs it on the release pull request.
- **`make vectors-check`:** pubrel has no test vectors, under the RS-TEST-01 exception. The target fails for want of `tools/vectors/generate.py`.
- **The docs.rs build:** pubrel is binary only, so docs.rs renders no pages for it (§9.1).
- **Finding 1 end to end:** no run stranded a release by removing its key and then cut the next one. The verdict rests on reading `check_api`, `api::check` and `tag_one`, and on `api.feature`'s scenario for a missing baseline tag.

## Scopes

What each judged rule's verdict depends on, hashed by `pubrules audit prepare` at the commit audited: the next release carries each verdict whose rule and scope are unchanged, and `pubrules audit --check` refuses this report if any changes before the release. Do not edit it.

```json pubrules-audit-scopes
{
 "commit": "daf4ab144c31fc3dd472084e27acc37df2b9c282",
 "files": {
  "each:docs": {
   "README.md": "2119b4cdd1ae35ef34c40afee7fedd8fd914f2ba5069fbb58102838a63432553",
   "SECURITY.md": "b1a9994aaa8c6e382d5c009301ae94482edec98740b12eb04df601e4b3b0590f"
  },
  "each:features": {
   "tests/features/add.feature": "44bc893469dc0fc6d758163423e8e8a7b503d21389c990a73bcb3e35b40efe23",
   "tests/features/api.feature": "1699952988a673e31836e450b92a905bc64d4c4b49d119109a3660db9986b215",
   "tests/features/changelog.feature": "e3e57fbbcea0f328312da30a6fc382f5fc8508afec7984f97c15fb08d7531c59",
   "tests/features/check.feature": "b776774f8424cef74337eebdfe52425d6003311de81d1474e125f0a8eb917d62",
   "tests/features/cli.feature": "15a3dea3071c0ecb40beb53240b2cf42fe6a2d150529edd3bfbe74139deac710",
   "tests/features/fragments.feature": "e091eff2955339aadfdf88710766c36d737b74cf5cd5a20c4df331d79788a6a9",
   "tests/features/multi.feature": "c46112e3e05db41ce3d44aaaedceca7272bc91679ef656639567d7a01fd42892",
   "tests/features/next.feature": "4e33c805057a741a7b44978095bc4831032a2c72f7008865fd1f97e65975cdc9",
   "tests/features/prepare.feature": "30d151bfc56d71314f3241602e358d7cdbc2e54544f2bf9c2757d1345e285457",
   "tests/features/publish.feature": "7b5a052cfb495fc5e1fdf31303d8531d17079a2f11a08de18d619b00da3241ef",
   "tests/features/ready.feature": "7fe4cda29447a92eebf83c298153c67aa29d7c845a8c88b57cb7fd3a75a50b92",
   "tests/features/security.feature": "4e297fd0d140d30fc856c4462856f9cf7f4f41a473eac749699d2f7a2c78a5a5",
   "tests/features/summary.feature": "134cbf5f4eba46830c9d81a6a9dbb938a2ebcedc5b673eba73c4b16a262cc1ae",
   "tests/features/tag.feature": "ef538cf8d497b66ad82cf989a131d1a7b9470629d0b4c3abb3d5bc82513d21d6",
   "tests/features/unfinished.feature": "fba93f636dc78c9d01f5f86d66ebed8b9a14125248a55f4534cb803eec2201b3",
   "tests/features/verify.feature": "c9418e2695b986e3738ac3fdf1d82b7bd8efcadef0010e96c7454ccd8a34e752",
   "tests/features/withdraw.feature": "29c8539cef5931de45365fcaef9bd999310f2894fc5b8d32556a4aef2e6c0e89"
  },
  "each:sources": {
   "src/api.rs": "174d716591dd0e5decb619949578d88289dd413df5e2dfd78bceeeab33d375dd",
   "src/jsdelivr.rs": "36d518694f0128c76a894da4bca5a873a2fff39d340557f35b18958726bbb0eb",
   "src/main.rs": "9a08daffcfccd4200445d0d94b8ab3c9aea197334d42b23514952900c1e813bd",
   "src/manifest.rs": "ccdd7e2353b20c0607fb4acd5efee7048fd77aa783e3c8bfa15b194e5ee0d87a",
   "src/order.rs": "c1637b740efca8f6632769546fcdf80b4e6195f7c4fa872d0b879531357c38e8",
   "src/published.rs": "cd3e187283f3e62fe9428ce658911c1c0f553af81c452620049efe618d1619f4",
   "src/ready.rs": "f3fcc3ff6b0ac05d8d7d1037de31d128f212eb7c4cadd7f5fea8e4eb3fac9395",
   "src/record.rs": "e60fb85ab6aaf385de6d7a83784bf304f5a92dc4ae5b7605d8a23cd52a6a4f61",
   "src/security.rs": "cba660b035c439d5550c81aa8d3ad198db4665a6459eed64ca0d8c237b04cc48",
   "src/unfinished.rs": "cd1e4cff485b0c5144a05f798ec72b2508d85ea7a8963735ed19a343beb6df8f",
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
    "tests": "97e61bf2351e25b76b09c2944b16eb48f83db95c4b1d1faab2988e31fa1a2ab2"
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
    "readme": "2119b4cdd1ae35ef34c40afee7fedd8fd914f2ba5069fbb58102838a63432553"
   },
   "status": "judged",
   "text": "bcc459163f8cd1d3eb1351cd664a8eda29d5cb1b0603ea5066da3f1ab7b97f98"
  },
  "7.1": {
   "parts": {
    "manifest:dependencies": "dfc2bb4deaee4352d581edae7c72d6462cd8a5d4d171c98eaec6c7af67c0022a",
    "release-json:security": "f07cd03df12c887532c69b9cc8c0f616c00cb337a30ebcbcbc212fab61f99155",
    "security": "b622c7a15ac1bcfb6e91d6e6148b8e0f762024caee05770cbb62adde19e2f690",
    "workflows": "656e3a31a797b3d6a3d407bf4025c2c86a9a041ac023ebb9bff5198a0c4b1958"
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
