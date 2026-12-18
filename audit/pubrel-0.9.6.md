---
package: pubrel
version: 0.9.6
standard: 45390b67d5e4cbf27491f4de7ea4a2ca013482e4ebc474978fd5a1d49c65e163
blocking: 0
date: 2026-12-18
auditor: rust-crate-quality
commit: 257881e5cc96f74fd0a48eba05c69eaa503d77b3
last-release: v0.9.5
---

# Quality audit: pubrel 0.9.6

Prepared by `pubrules audit prepare` at `257881e`, against the Rust crate standard named above. `257881e` is main with pubrel#148 merged, plus "A retired key never verifies a release" (`b3cd337`) and a docs fix (`257881e`), the fixes for what this audit found at `b52b7b8` and `b3cd337`. pubrel is a command-line tool (binary only), so section 9 applies. 0.9.6 is the version to release (`pubrel next --package pubrel`), after `v0.9.5`.

Every rule a machine can decide is decided below, each finding with its file and line. The nine rules that need judgement were read against the code at `b3cd337`, and the docs again at `257881e`, and the diff since `v0.9.5`. Four more carry their verdict from 0.9.5, since nothing they depend on changed.

At `b52b7b8` one finding blocked the release: a retired key could sign a new release through a copied successor release. `b3cd337` fixes it. At `b3cd337` one finding blocked: SECURITY.md said a key a rotation retired "never counts", which is false while that key is still enrolled under `keys`. `257881e` fixes the wording in all three places (see Sections met). **Nothing blocks the release.** This file should be committed with the release's changes.

What changed since `v0.9.5`, in `src/`:
- **Approvers.** pubrel#148 adds `Signing { approved_by }` to `require_signed`. When `release.json` enrols `keys` and the release's security claim names `approved_by` (`record::approved_by`), only that login's keys count (`trusted_for`).
- **Retired keys.** `b3cd337` takes out #148's version-ordered trust in retired keys (`before_succession`, `Signing.version`). In `require_signed`, a signature counts only from a key that `trusted_for` returns. A key reached only through a rotation never counts, and the chain is walked only to name the signer's successor in the refusal.
- **Callers.** `check_release` and `tag_one` in `main.rs` pass the approver.

The two unreleased rows are `fixed`, so 0.9.6 is the right version before 1.0.

## Blocks a release

None. The findings that blocked at `b52b7b8` and `b3cd337` are fixed: see the first two entries under Sections met.

## Falls short of the standard

2. **§4.1 fuzz targets** (`src/published.rs:136`). `read_object` reads outside input, and no fuzz target reaches it, as far as calls can be followed, as at v0.9.5. The same holds for `require_signed` (`src/published.rs:326`) and for `record::approved_by`, which #148 adds and which reads the security claim's rows. The four targets in `fuzz/fuzz_targets/` read `release.json`, the unreleased changes, the corpus lock and the manifests. Carried forward from 0.9.5, finding 3.
3. **§3.4 and §9.7, a `// covers:` comment that is not true** (`src/record.rs:1023`). It says `require_pub`, with no module path. The test under it checks `PUB_REQUIRED` and never calls `require_pub`. It should read `record::PUB_REQUIRED`. The other 54 comments name items in their own module that the test exercises, including the ones #148 and `b3cd337` add or reword. Carried forward from 0.9.5, finding 4.
4. **§3.2 property tests** (`Cargo.toml`). proptest is not a dev-dependency, as at v0.9.5. The cases with an invariant to state are the bump arithmetic (`version::next`) and `ready::canonical` (a plan hashes the same whatever order its keys are written in). Carried forward from 0.9.5, finding 5.

## Worth considering

5. **§9.8 Related tools** (`README.md:562`). crates.io has `release-plz` 0.5.0 as of 2026-12-18, and the row says 0.3.170. Re-check the row at 0.5.0. Carried forward from 0.9.5, finding 6.
6. **§9.8 Related tools** (`README.md:563`). crates.io has `knope` 0.24.0 as of 2026-12-18, and the row says 0.23.0. Re-check the row at 0.24.0. Carried forward from 0.9.5, finding 7.
7. **§9.8 Related tools** (`README.md:564`). crates.io has `cargo-release` 1.1.7 as of 2026-12-18, and the row says 1.1.6. Re-check the row at 1.1.7. Carried forward from 0.9.5, finding 8.
8. **§9.8 Related tools** (`README.md:570`). crates.io has `cargo-semver-checks` 0.52.0 as of 2026-12-18, and the row says 0.51.0. Re-check the row at 0.52.0. The CI example in the README names the same version. Carried forward from 0.9.5, finding 9.
9. **§9.8 Related tools** (`README.md:573`). The row names `toml_edit` 0.22, which `Cargo.lock` holds, and says why pubrel stays there. Its "0.25.21 is out (crates.io, 2026-12-16)" is now a patch behind: `cargo info toml_edit` gives 0.25.22+spec-1.1.0. The reason still holds. The date and version could be brought up to date when the row is next touched. Carried forward from 0.9.5, finding 10.
10. **§3.3 oracles** (`src/version.rs`). `version::next` is checked only against hand-written expected versions. `semver` is already a dependency, and its `VersionReq` "^0.3.1" is Cargo's own reading of a compatible bump. A test could ask it whether each bump `next` makes is compatible. This is under the declared RS-TEST-01 exception, so not a gap yet. Carried forward from 0.9.5, finding 11.
11. **§9.2 module docs**. 53 private items have no docs (`clippy::missing_docs_in_private_items`), the same count as v0.9.5. Every module opens with a `//!` doc. What #148 and `b3cd337` add or change is documented: `Signing` and its `approved_by` field, `trusted_for`, `require_signed` and `record::approved_by`. Carried forward from 0.9.5, finding 12.
12. **§10.1 writing**. The machine lists 44 sentences that join two ideas with a semicolon, two more than at v0.9.5. The exceptions in the new text:
    - `README.md:247-250` carries three ideas in one sentence: what `check` and `tag` verify, that a retired key's signature does not count, and what the refusal names.
    - `README.md:268` and `:270` are unwrapped lines of about 110 and 120 characters, where #148's approver sentence was spliced into the paragraph.

    The 0.9.5 items still stand:
    - The `require_pub` doc (`src/record.rs:608`) is one sentence of some 80 words.
    - The `Config::keys` and `trusted_keys` docs each join two ideas with a semicolon.
    - "the engine" and "the cut Job" (`README.md:255`, `:276`) are named without saying what they are.

    Carried forward from 0.9.5, finding 13, with the new items added.
13. **§7.1 `SECURITY.md`** does not mention `pubrel publish`. The README describes its four refusals, and they guard against putting unsigned bytes under a version that crates.io accepts only once. A line under "What pubrel checks for you" would put them where a reporter looks. Carried forward from 0.9.5, finding 14.
14. **§7.1 what the approver binding does not cover** (`src/record.rs:817`, `src/published.rs:279`). #148 resolves the second part of 0.9.5's finding 15: a release that names an approver must be signed by that login's keys. Two properties remain. Neither makes a statement in the docs false, but both decide who can sign:
    - The binding holds only when the security claim carries an `approved_by` row. A release without one, or with no security claim where `release.json` declares no security checks, accepts any enrolled key. `SECURITY.md:50-51` says this for a laptop cut. Nothing in `check` requires an approval where the release workflow always records one. So the holder of any enrolled key can cut a release that names no approver. A `release.json` setting that requires `approved_by`, checked by `check` and `tag`, would close this.
    - `record::approved_by` binds to the first `approval`/`approved_by` row. The changelog section (`src/record.rs:885`) prints every approval row. A security claim with two `approved_by` rows would show both while `check` bound only the first. Refusing a claim with more than one would keep the record and the check in agreement.
15. **§9.4 one scenario depends on the `pub` installed** (`tests/features/verify.feature`, "The signer is the ML-DSA-87 key enrolled for a login"). It passes only if `pub` made an ML-DSA-87 key, which needs `pub` 0.6. `record.rs` still admits `pub` 0.5. `make functional` at `b3cd337`, against `pub` 0.5.1, passed 152 of 153 and failed this one with "release.json enrols no ML-DSA-87 key for Octo-Cat". CI pins `pub` v0.6.1. A precondition step that states the `pub` version would make the failure say why. Carried forward from 0.9.5, finding 16, still apt.
16. **§7.1 a release cut before a rotation cannot be tagged after it** (`src/main.rs:1488`, `SECURITY.md:41-42`). `tag` checks the release against the `release.json` it finds on main. Suppose a pull request that drops or replaces the signing key merges after a release is merged but before `tag` runs. `tag` then refuses that release. The failure is safe, since nothing is tagged. But it contradicts "the release being cut, which comes after any rotation `release.json` records", and no document says how to recover. One sentence in the README's rotation paragraph would cover it: merge a rotation only once the last release is tagged.

## Judged rules

<!-- rule 3.2 judged -->
### §3.2 Property tests

Verdict: falls short, finding 4. `Cargo.toml` still has no dev-dependencies, so there is no proptest. The signature tests that #148 and `b3cd337` add or change are examples with fixed keys:
- a retired key refused, before and after both keys sign the rotation, and with a copied later release;
- a succession that needs the new key;
- an approver's keys against another's.

Examples suit what they check. `b3cd337` removes the one version-ordered rule #148 had, so no new invariant over random input comes from this release. Not blocking: the fuzz targets already run the version arithmetic and `release.json` parsing on random input.
<!-- /rule -->

<!-- rule 3.3 judged -->
### §3.3 Oracles

Verdict: worth considering, finding 10. No established crate implements pubrel's rule for which bump a category needs. So for most of it there is no other tool to compare with in the tests. The part that has an independent statement is compatibility under Cargo's `^` rule, and `semver::VersionReq` implements that. No oracle is in the tests now, and RS-TEST-01's exception says so. #148 and `b3cd337` add no algorithm another crate implements. The signature checks still call `publet-core`'s `verify`.
<!-- /rule -->

<!-- rule 3.4 judged -->
### §3.4 Every test says what it covers

Verdict: falls short, finding 3. There are 55 `// covers:` comments, one more than at v0.9.5. I read each comment that #148 and `b3cd337` add or reword against its test:
- **`src/published.rs:520`, `published::require_signed`** (`a_release_signed_by_a_retired_key_is_refused`). An Ed25519 release by the key the release key rotates from is tested at three stages:
  - while only the new key has signed the rotation, it is refused as "no valid signature";
  - after the old key signs the new key for another purpose, it is still refused that way;
  - once both have signed the rotation, it is refused naming "signed only by <old>, which <new> succeeded".

  After a later release by the new key is added, it is still refused. The comment's four claims hold.
- **`src/published.rs:569`, `published::require_signed, published::trusted_for`.** A release by `a`'s key passes with approver `a` and with `A`. It is refused with approver `b`, naming `b`'s keys, and with `mona`, who has none. It passes with no approver. Each branch of `trusted_for` is exercised.
- **`src/published.rs:654`, `published::require_signed`** (`after_succession_to_mldsa87_a_release_needs_the_new_key`). After an Ed25519-to-ML-DSA-87 rotation that both keys signed, the Ed25519 key's release is refused as a retired key's, and the ML-DSA-87 key's verifies. The claim holds.
- **`src/published.rs:691`** (`a_key_outside_the_chain_is_refused`). Its comment now says the refusal "names the key it was checked against". The test asserts the error ends with "the key release.json names", so the claim holds.

`record::approved_by` has no unit test. The `security.feature` scenario that #148 adds reaches it through `check`. `src/record.rs:1023` still says `require_pub`, and its test still checks only `PUB_REQUIRED`. The other comments were judged at v0.9.5, and their tests have not changed.

What the machine found:
- `src/api.rs:142`: // covers: api::allowed
- `src/api.rs:152`: // covers: api::recorded
- `src/jsdelivr.rs:134`: // covers: jsdelivr::urls
- `src/jsdelivr.rs:150`: // covers: jsdelivr::urls
- `src/manifest.rs:404`: // covers: manifest::write, manifest::read
- 55 `// covers:` comments in all; spot-check that each test exercises what it claims
<!-- /rule -->

<!-- rule 5.5 judged -->
### §5.5 The README is short and different from the crate docs

Verdict: met. The README has what the rule asks for:
- a Documentation line that says what the docs cover (`README.md:12`);
- Usage (`Using it`);
- an example (the five commands under it);
- Minimum Rust version;
- Security, which points to `SECURITY.md` and says how to report.

It is long, not short, because a binary-only crate has no crate docs and section 9.1 makes the README carry them. I read the rotation paragraph (`README.md:244-250`) and the "Keys enrolled by login" paragraph (`README.md:266-272`) against `require_signed` and `trusted_for`:
- **True:** a signature by a key that the trusted key rotates from does not count, the refusal names its successor, and already published releases are not checked again.
- **True:** a release that names an approver needs that login's keys.
- **Wording, fixed at `257881e`:** "never by a key one of them rotates from" read as if rotation alone revoked a key. It now says a key reached only through a rotation never counts, and that a key still enrolled counts until it is dropped, which is what the code does.
<!-- /rule -->

<!-- rule 7.1 judged -->
### §7.1 `SECURITY.md`

Verdict: met at `257881e`, with findings 13, 14 and 16; at `b3cd337` it blocked a release (see Sections met). `SECURITY.md` says how to report privately, what `check`, `tag` and `prepare` verify, what CI runs and on which events, and what fuzzing found. I read its two changed passages against the code at `b3cd337`:
- **The signature bullet** (`SECURITY.md:25-29`) now names only the trusted keys and the approver rule. Both are true of `trusted_for` and `require_signed`.
- **The rotation paragraph** (`SECURITY.md:39-46`):
  - "Nothing a branch adds to the corpus, such as a copied later release, changes this" is now true. `require_signed` no longer reads release history, and the scratch reproduction of `b52b7b8`'s finding refuses at `b3cd337` with "a key a rotation retired signs no new release".
  - Its first sentence was false for a retired key that is still enrolled. `257881e` rewrites it: a key counts only while `release.json` trusts it directly, and an enrolled key counts after its succession until a reviewed pull request removes it.
- **The approver paragraph** (`SECURITY.md:48-51`) is true, and says that a release with no approver accepts any enrolled key.

0.9.5's finding 15 asked for both trust-model properties to be stated. #148 and `b3cd337` state them and change the code behind them, so that finding is replaced by findings 14 and 16. The machine matched 12 checks, all run from `.github/workflows/ci.yml`. The fuzz paragraph still says the package publet's objects are not fuzzed (finding 2). The document still lacks `pubrel publish` (finding 13).

What the machine found:
- `SECURITY.md:72`: cargo deny, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:76`: cargo vet, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:85`: OSV-Scanner, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:86`: dependency review, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:90`: the 32-bit and big-endian tests, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:92`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:94`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:95`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:97`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:103`: cargo deny, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:103`: cargo vet, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:111`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
<!-- /rule -->

<!-- rule 9.2 judged -->
### §9.2 Module docs still matter

Verdict: worth considering, finding 11. `main.rs` and each of the 11 modules open with a `//!` doc that says what it does and why. I ran the clippy lint at `b3cd337` and counted 53 undocumented private items, as at v0.9.5. #148 and `b3cd337` add or change these items, and each has a doc that says what it does and why:
- `Signing` and its `approved_by` field;
- `trusted_for`;
- `require_signed`, whose `# Errors` names the approver with no enrolled key;
- `record::approved_by`.

The `require_signed` doc repeated the "never counts" wording; `257881e` fixed it with the SECURITY.md text.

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

Verdict: met, with finding 15. The Gherkin suite runs the built binary. #148 adds one scenario to `security.feature`: "A release approved by one login and signed by another's key fails check". It cuts a release approved by `octo-cat`, moves the enrolled key to `mona`, and expects `check` to fail naming `octo-cat`. No scenario makes a rotation, so the retired-key rule is covered by unit tests only. `b3cd337` makes that rule independent of the corpus's history, so it no longer depends on what `check_release` reads.

I ran `make functional` at `b3cd337` against `pub` 0.5.1. 152 of 153 scenarios pass, the new one among them. The one that fails needs a `pub` 0.6 key (finding 15). `make test` passes 58 unit tests.

What the machine found:
- tests/features has 17 feature files
<!-- /rule -->

<!-- rule 9.7 judged -->
### §9.7 `// covers:` comments

Verdict: falls short, finding 3. The comments that name module-private items do so by module path, as the rule asks. That includes #148's `published::trusted_for`. `b3cd337` removes the comment that named `published::before_succession`, along with that function. The exception is `src/record.rs:1023`, which gives `require_pub` and no module. There is no `TESTING.md` or doc-coverage guard, and a binary needs neither.
<!-- /rule -->

<!-- rule 10.1 judged -->
### §10.1 Writing

Verdict: worth considering, finding 12. The machine lists 44 sentences with a semicolon, two more than at v0.9.5. Most are clauses that qualify the one before. I read the text #148 and `b3cd337` add:
- the README's rotation paragraph and the approver sentence;
- SECURITY.md's signature bullet and its rotation and approver paragraphs;
- the docs of `Signing`, `trusted_for`, `require_signed` and `record::approved_by`;
- the new error messages.

They name the field, function and command exactly, and have no "simply" or "just". The exceptions are in finding 12. The overstatement "never counts" was fixed at `257881e`.

What the machine found:
- `README.md:53`: two ideas joined by a semicolon
- `README.md:165`: two ideas joined by a semicolon
- `README.md:197`: two ideas joined by a semicolon
- `README.md:333`: two ideas joined by a semicolon
- `README.md:428`: two ideas joined by a semicolon
- `README.md:435`: two ideas joined by a semicolon
- `README.md:438`: two ideas joined by a semicolon
- `src/api.rs:43`: two ideas joined by a semicolon
- `src/jsdelivr.rs:98`: two ideas joined by a semicolon
- `src/main.rs:7`: two ideas joined by a semicolon
- `src/main.rs:1394`: two ideas joined by a semicolon
- `src/manifest.rs:147`: two ideas joined by a semicolon
- `src/manifest.rs:258`: two ideas joined by a semicolon
- `src/published.rs:7`: two ideas joined by a semicolon
- `src/published.rs:57`: two ideas joined by a semicolon
- `src/published.rs:277`: two ideas joined by a semicolon
- `src/published.rs:321`: two ideas joined by a semicolon
- `src/published.rs:323`: two ideas joined by a semicolon
- `src/published.rs:324`: two ideas joined by a semicolon
- `src/ready.rs:26`: two ideas joined by a semicolon
- and 24 more
<!-- /rule -->

## Carried from 0.9.5

<!-- rule 9.1 carried -->
### §9.1 Its documentation is its README and its `--help` (carried from 0.9.5)

Verdict: met at `101d547`; at `4e1b6e8` it blocked a release (see Sections met). The README opens with what pubrel is for and its central commands (`Using it`). It has the commands table, "Why pubrel", "Related tools", "Installation", "Versioning" and "Minimum Rust version". `--help` names 12 commands and `--version`. The README's table has a row for each, including `signer LOGIN`, which #144 adds to both with the same meaning. The flags in the help text are the ones in the README. What fails is the README's account of `key` at `README.md:237-241`, which #144's new section contradicts.

What the machine found:
- `README.md`: sections pubrel | Using it | Unreleased changes: one file each | Commands | The rules | Withdrawing a release | Where a prepare works, and one that does not finish | release.json | Keys enrolled by login | Releasing several packages at once | Served through jsDelivr | Security checks | Approval | Ready to re
- the usage text names 12 command(s) and 13 flag(s); the README names each

Neither the rule's words nor what it depends on (`usage`, `readme:commands`) changed since 0.9.5.
<!-- /rule -->

<!-- rule 9.3 carried -->
### §9.3 Its versioned interface is what users depend on (carried from 0.9.5)

Verdict: met. The README's "Versioning" section names the interface: commands and flags (the commands table), exit codes (0 or 1), the output meant for scripts, and the files and workflow it reads. Since v0.9.4 the interface gains the `signer` command, whose output is one key identifier on stdout, meant for scripts. `release.json` gains the `keys` field. #143 makes a `sig` object with no `alg` fail to verify. Each is recorded as `added`, and none removes or changes a command, flag or field a user relied on. A `release.json` without `keys` reads and verifies as before. So 0.9.5 is right. `signer` exits 1 with a message on stderr when a login has no ML-DSA-87 key or more than one, which is the documented rule.

What the machine found:
- since v0.9.4: commands added `signer`, removed none; flags added none, removed none

Neither the rule's words nor what it depends on (`usage`, `readme:commands`) changed since 0.9.5.
<!-- /rule -->

<!-- rule 9.5 carried -->
### §9.5 Its usage text is documentation (carried from 0.9.5)

Verdict: met. `pubrel --help` exits 0 and prints 47 lines to stdout and nothing to stderr. Against v0.9.4 it gains only the three lines for `signer LOGIN`: "the one ML-DSA-87 key release.json enrols for a GitHub login under `keys`: what an approved release is signed with". The README's row says the same and adds when it fails. `pubrel signer` with no login prints "usage: pubrel signer LOGIN" and exits 1.

Neither the rule's words nor what it depends on (`usage`, `readme:commands`) changed since 0.9.5.
<!-- /rule -->

<!-- rule 9.8 carried -->
### §9.8 Related tools (carried from 0.9.5)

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
<!-- /rule -->

## Sections met

- **Fixed before release, at `257881e` (was finding 1 at `b3cd337`, blocking, §7.1): an enrolled key that a rotation retired still counts.** SECURITY.md said "A key a rotation retired never counts", the `require_signed` doc said the same, and README.md:266-267 said "never by a key one of them rotates from". A key still enrolled under `keys` heads its own chain and counts, as the README's succession prescribes. `257881e` rewords all three: a key counts only while `release.json` trusts it directly; one reached only through a rotation never counts; an enrolled key counts after its succession until a reviewed pull request removes it. The code is unchanged. What the finding said at `b3cd337`:
  1. **§7.1 a false claim in `SECURITY.md`: an enrolled key that a rotation retired still counts** (`SECURITY.md:39-44`).
     - **What it says.** "A key a rotation retired never counts: the newer key's object names it in `rotates`, and both keys signed that object". That defines "retired" by the rotation alone.
     - **What the code does.** `require_signed` (`src/published.rs:326`) walks a chain from each key `trusted_for` returns, and accepts a signature by the head of any chain. A key that is still enrolled under `keys` heads its own chain, so it counts whether or not another key rotates from it. That is the README's own transition state: a login lists "the laptop's Ed25519 key and the ML-DSA-87 KMS key, until a reviewed pull request drops the Ed25519 one after its succession" (`README.md:257-260`).
     - **Reproduced** at unit level, in a scratch copy of `b3cd337`; nothing was committed. Enrol an Ed25519 key and an ML-DSA-87 key that rotates from it for `octo-cat`, both signing the rotation. A release signed by the Ed25519 key returns `Ok` from `require_signed`, with no approver and with `approved_by: octo-cat`.
     - **Why it matters.** The same paragraph ends "removing a key from `keys` after its succession ends its authority". That is true, and it contradicts the first sentence. Who may sign is what a security reader takes from this paragraph. Read alone, it says that rotating revokes the old key, which it does not until the key leaves `keys`.
     - **The same wording elsewhere.** The `require_signed` doc says "A key a rotation retired (see `key_chain`) never counts" (`src/published.rs:304`). `README.md:266-267` says "never by a key one of them rotates from", which a reader can square with its next clause only by reading "never" as applying to keys that are not themselves enrolled.
     - **Suggested fix** (docs only). In all three places, say that a key reached only through a rotation, one that `release.json` does not trust directly, never counts. Add that a key still enrolled under `keys` counts until a reviewed pull request removes it, even after its succession. The code needs no change.
- **Fixed before release, at `b3cd337` (was finding 1 at `b52b7b8`, blocking, §7.1 and §9.1): a retired key could sign a new release.** At `b52b7b8`, `before_succession` let a key a rotation retired count on any release older than one its successor signed. It read that history from every claim in the working tree's `corpus/objects/`. So a branch that copied in a later release by the successor let the retired key sign the release being cut. The docs said it could not.
  - **What changed.** `b3cd337` removes `before_succession` and `Signing.version`. `require_signed` now returns `Ok` only for a signature by the head of a chain, a key `trusted_for` returns. It no longer reads release history at all.
  - **Checked.** I re-ran the reproduction against a scratch copy of `b3cd337`: the retired key's 0.2.1 beside a copied successor 0.3.0. It is now refused with "a key a rotation retired signs no new release". The new unit test `a_release_signed_by_a_retired_key_is_refused` makes the same check.
  - **Wording.** The "older than its successor's first" wording is gone from README.md, the test comments and the change row. The row now reads "check and tag no longer accept a signature by a key a rotation retired".
- **0.9.5's finding 15, resolved as written.** It asked `SECURITY.md` to state two properties of the trust model. #148 and `b3cd337` change both and state them. A key reached only through a rotation never verifies a release. A release that names its approver must be signed by that login's keys. What remains is findings 1, 14 and 16.
- **§9.1, §9.3 and §9.5:** carried from 0.9.5 (above). #148 and `b3cd337` add no command or flag and change no usage text. `check` and `tag` now refuse two kinds of release they accepted at v0.9.5: one signed only by a key a rotation retired, and one signed by a key not enrolled for its recorded approver. The `fixed` row records that change.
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
| `make lint`, `make doc`, `make msrv`, `make publish-check` (review, at `b3cd337`) | all pass |
| `make test` (review, at `b3cd337`) | pass, 58 unit tests |
| `make functional` (review, at `b3cd337`, `pub` 0.5.1) | 152 of 153 pass; the `signer` scenario needs a `pub` 0.6 key (finding 15) |
| `gh pr checks 148` (review, before `b3cd337`) | functional, test (3 OSes), gates, audit, osv, review, sonar, release all pass |
| `cargo info toml_edit` (review) | 0.25.22+spec-1.1.0 newest |
| scratch unit tests against copies of `b52b7b8` and `b3cd337`, not committed (review) | at `b52b7b8` a retired key's 0.2.1 verified beside a copied successor 0.3.0; at `b3cd337` it is refused. At `b3cd337` an enrolled Ed25519 key that an enrolled ML-DSA-87 key rotates from still verifies a release, as the docs say from `257881e` |

## Checks not run

- **`make fuzz-smoke`:** CI runs it on the release pull request.
- **The docs.rs build:** pubrel is binary only, so docs.rs renders no pages for it (§9.1).
- **A rotation through `pubrel check` end to end:** the functional suite has no step that rotates a key, and `pub` 0.5.1 makes no ML-DSA-87 key. The retired-key verdicts rest on reading `require_signed` and on the scratch unit tests.

## Scopes

What each judged rule's verdict depends on, hashed by `pubrules audit prepare` at the commit audited: the next release carries each verdict whose rule and scope are unchanged, and `pubrules audit --check` refuses this report if any changes before the release. Do not edit it.

```json pubrules-audit-scopes
{
 "commit": "257881e5cc96f74fd0a48eba05c69eaa503d77b3",
 "files": {
  "each:docs": {
   "README.md": "6e0c853239b58a2534153f84d33c09ac9717090d7cbcec0ca9f439837744d43a",
   "SECURITY.md": "8aa8753427b652340b033c852baf3418b3c72eda94faae72f5736156781ddf66"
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
   "tests/features/security.feature": "6f3a639897a5a14858a03aa42fa63e63ee6ac01a158fffc75b56495f3630b444",
   "tests/features/summary.feature": "134cbf5f4eba46830c9d81a6a9dbb938a2ebcedc5b673eba73c4b16a262cc1ae",
   "tests/features/tag.feature": "ef538cf8d497b66ad82cf989a131d1a7b9470629d0b4c3abb3d5bc82513d21d6",
   "tests/features/unfinished.feature": "fba93f636dc78c9d01f5f86d66ebed8b9a14125248a55f4534cb803eec2201b3",
   "tests/features/verify.feature": "c9418e2695b986e3738ac3fdf1d82b7bd8efcadef0010e96c7454ccd8a34e752",
   "tests/features/withdraw.feature": "29c8539cef5931de45365fcaef9bd999310f2894fc5b8d32556a4aef2e6c0e89"
  },
  "each:sources": {
   "src/api.rs": "174d716591dd0e5decb619949578d88289dd413df5e2dfd78bceeeab33d375dd",
   "src/jsdelivr.rs": "36d518694f0128c76a894da4bca5a873a2fff39d340557f35b18958726bbb0eb",
   "src/main.rs": "668092f88435c1cb7b85edf66f2408e0735ad6345fb8f8d67574cbc216cc07d8",
   "src/manifest.rs": "ccdd7e2353b20c0607fb4acd5efee7048fd77aa783e3c8bfa15b194e5ee0d87a",
   "src/order.rs": "c1637b740efca8f6632769546fcdf80b4e6195f7c4fa872d0b879531357c38e8",
   "src/published.rs": "cd3e187283f3e62fe9428ce658911c1c0f553af81c452620049efe618d1619f4",
   "src/ready.rs": "f3fcc3ff6b0ac05d8d7d1037de31d128f212eb7c4cadd7f5fea8e4eb3fac9395",
   "src/record.rs": "8204aee5b61948148f0668040fb084cde36e0acf6d56e8fc505a513566aead97",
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
    "tests": "9202351befda1121f63a93b7e89165d43d04c4ffae34448fada6fe28e5ea1bc7"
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
    "readme": "6e0c853239b58a2534153f84d33c09ac9717090d7cbcec0ca9f439837744d43a"
   },
   "status": "judged",
   "text": "bcc459163f8cd1d3eb1351cd664a8eda29d5cb1b0603ea5066da3f1ab7b97f98"
  },
  "7.1": {
   "parts": {
    "manifest:dependencies": "dfc2bb4deaee4352d581edae7c72d6462cd8a5d4d171c98eaec6c7af67c0022a",
    "release-json:security": "f07cd03df12c887532c69b9cc8c0f616c00cb337a30ebcbcbc212fab61f99155",
    "security": "cbe0df2cdaa9be0cdce7cabe517537aa8fbb47d93a6cd1d83b2033eb47ccf50f",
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
