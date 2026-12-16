---
package: pubrel
version: 0.9.5
standard: 45390b67d5e4cbf27491f4de7ea4a2ca013482e4ebc474978fd5a1d49c65e163
blocking: 0
date: 2026-12-16
auditor: rust-crate-quality
commit: 1f4326adf3708ffd51b21e7bed9d75c216e7b357
last-release: v0.9.4
---

# Quality audit: pubrel 0.9.5

Prepared by `pubrules audit prepare` at `693aad7`, against the Rust crate standard named above. pubrel is a command-line tool (binary only), so section 9 applies. 0.9.5 is the version to release (`pubrel next --package pubrel`), after `v0.9.4`.

Every rule a machine can decide is decided below, each finding with its file and line. The 10 rules that need judgement were read against the code at `693aad7` and the diff since `v0.9.4`, and each has its verdict under "Judged rules". 3 more carry their verdict from 0.9.4, since nothing they depend on has changed. One finding blocks the release: `SECURITY.md` says the release's new cryptography crates are vouched for in a way they are not (finding 1). This file should be committed with the release's changes.

What changed since `v0.9.4`, in `src/`: pubrel#143 moved `publet-core` from 0.1.4 to 0.3. The verifier in `published.rs` now accepts an ML-DSA-87 (`mldsa87`) release key as well as an Ed25519 one. A signature counts only if its `alg` is its key's. A rotation from an Ed25519 key to an ML-DSA-87 one is followed, and two new unit tests cover this. `record.rs` admits `pub` `>=0.1.0, <0.7.0` and names `--tag v0.6.1` in its install hint. Outside `src/`, CI's `pub` pin moved to publet v0.6.1. `cargo vet` gained a trust in AWS's publisher (justsmth) for `aws-lc-rs` and `aws-lc-sys`, a first-party trust in `pubsign`, and eight exemptions. `693aad7` changed only docs: the README's `publet-core` row, `SECURITY.md` and `published.rs`'s module doc. The two unreleased rows are `added` and `fixed`, so 0.9.5 is the right version before 1.0.

I read the verifier change against `publet-core` 0.3.0's source. `SigAlg::from_id` admits exactly `ed25519` and `mldsa87`, so "is not an mldsa87 or ed25519 key" names every key it refuses. `verify` checks the purpose and then the signature with the algorithm it is given. Before 0.9.5, a `sig` object with no `alg` could still verify. The new rule refuses one, so I ran the Gherkin suite against `pub` 0.5.1, whose corpora are Ed25519-signed, and all 146 scenarios pass. CI's functional job passed on #143 against `pub` v0.6.1. `release / release` passed there too: that is `pubrel check` verifying pubrel's own Ed25519-signed history with the new code.

## Blocks a release

None. What blocked at `693aad7` was fixed at `1f4326a`: see the first entry under Sections met.

## Falls short of the standard

2. **§4.1 fuzz targets** (`src/published.rs:136`). `read_object` reads outside input, and no fuzz target reaches it, as far as calls can be followed, as at v0.9.4. The same holds for `require_signed` (`src/published.rs:286`), whose key and signature parsing this release extends to ML-DSA-87. The four targets in `fuzz/fuzz_targets/` read `release.json`, the unreleased changes, the corpus lock and the manifests. Carried forward from 0.9.4, finding 1.
3. **§3.4 and §9.7 a `// covers:` comment that is not true** (`src/record.rs:931`). It says `require_pub`, with no module path. The test under it checks `PUB_REQUIRED`, now up to 0.6, and never calls `require_pub`. It should read `record::PUB_REQUIRED`. The other 48 comments, including this release's two new `published::require_signed` ones, name items in their own module that the test exercises. Carried forward from 0.9.4, finding 2.
4. **§3.2 property tests** (`Cargo.toml`). proptest is not a dev-dependency, as at v0.9.4. The bump arithmetic (`version::next`) and `ready::canonical` (a plan hashes the same whatever order its keys are written in) are the cases with an invariant to state. Carried forward from 0.9.4, finding 3.

## Worth considering

5. **§9.8 Related tools** (`README.md:531`). crates.io has `release-plz` 0.5.0 as of 2026-12-16, and the row says 0.3.170. `cargo info release-plz@0.3.170` confirms the row's description at the version it names. Re-check the row at 0.5.0.
6. **§9.8 Related tools** (`README.md:532`). crates.io has `knope` 0.24.0 as of 2026-12-16, and the row says 0.23.0, which `cargo info` confirms exists with the `changeset` keyword. Re-check the row at 0.24.0.
7. **§9.8 Related tools** (`README.md:533`). crates.io has `cargo-release` 1.1.7 as of 2026-12-16, and the row says 1.1.6. Re-check the row at 1.1.7.
8. **§9.8 Related tools** (`README.md:539`). crates.io has `cargo-semver-checks` 0.52.0 as of 2026-12-16, and the row says 0.51.0. Re-check the row at 0.52.0. The CI example at `README.md:467` names the same version.
9. **§9.8 Related tools** (`README.md:542`). The machine flags `toml_edit` 0.22 against 0.25.21. The row already says 0.25.21 is out, gives the date, and says why pubrel stays on 0.22 until the crates 0.25 brings in are vetted. Nothing to change here.
10. **§3.3 oracles** (`src/version.rs`). `version::next` is checked only against hand-written expected versions. `semver` is already a dependency, and its `VersionReq` "^0.3.1" is Cargo's own reading of a compatible bump. A test could ask it whether each bump `next` makes is compatible. This is under the declared RS-TEST-01 exception, so not a gap yet. Carried forward from 0.9.4, finding 10.
11. **§9.2 module docs**. 53 private items have no docs (`clippy::missing_docs_in_private_items`), the same count as v0.9.4. Every module opens with a `//!` doc. What this release adds (the `PublicKey` type, the new `public_key`, `signed_by` and `key_chain` signatures) is documented. Carried forward from 0.9.4, finding 11.
12. **§10.1 writing**. 40 sentences join two ideas with a semicolon, one fewer than at v0.9.4. The text this release adds is plain, with two small exceptions:
    - The `require_pub` doc (`src/record.rs:580`) has grown into one sentence of some 80 words, which lists each `pub` minor version.
    - The `public_key` doc (`src/published.rs:181`) said Ed25519 is the algorithm "every release before publet-core 0.3 was signed with". Releases are signed by `pub`; fixed at `1f4326a` to name the `pub` version.

    Carried forward from 0.9.4, finding 12.
13. **§7.1 `SECURITY.md`** does not mention `pubrel publish`. The README describes its four refusals, and they guard against putting unsigned bytes under a version that crates.io accepts only once. A line under "What pubrel checks for you" would put them where a reporter looks. Carried forward from 0.9.4, finding 13.

## Judged rules

<!-- rule 3.2 judged -->
### §3.2 Property tests

Verdict: falls short, finding 4. `Cargo.toml` still has no dev-dependencies, so there is no proptest. The unit tests state examples, which is right for what they check. Two invariants would hold at random sizes: a bump never lowers a version, and a plan's hash does not depend on key order. This release's changes in `published.rs` and `record.rs` add example tests, which are right for signature checks with fixed keys. They add no invariant that a property test would state better. Not blocking: the fuzz targets already run the version arithmetic on random input, and found its one bug (`u64::MAX`).
<!-- /rule -->

<!-- rule 3.3 judged -->
### §3.3 Oracles

Verdict: worth considering, finding 10. No established crate implements pubrel's rule for which bump a category needs, so for most of it there is no other tool to compare with in the tests. The part that has an independent statement is compatibility under Cargo's `^` rule, and `semver::VersionReq` implements that. No oracle is in the tests now, and RS-TEST-01's exception says so. The new signature checks call `publet-core`'s `verify` and do not reimplement ML-DSA-87 or Ed25519, so there is nothing of pubrel's own there to compare.
<!-- /rule -->

<!-- rule 3.4 judged -->
### §3.4 Every test says what it covers

Verdict: falls short, finding 3. There are 49 `// covers:` comments, two more than at v0.9.4. I read the two new ones (`src/published.rs:458` and `:503`, both `published::require_signed`):
- `an_mldsa87_release_key_verifies_and_its_algorithm_must_match` calls `require_signed` on a sha2-384 record. It asserts an error for an ML-DSA-87 signature labelled `ed25519`, and `Ok` once a correctly labelled one is added.
- `a_legacy_ed25519_release_verifies_after_succession_to_mldsa87` asserts an error before the rotation is signed, and `Ok` once both keys have signed it.

Both claims hold. `src/record.rs:931` is unchanged in what it claims: it says `require_pub`, and its test, now renamed `the_releases_of_pub_it_drives_are_from_0_1_up_to_0_6`, still checks only `PUB_REQUIRED`. The other comments were judged at v0.9.4, and their tests have not changed.

What the machine found:
- `src/api.rs:142`: // covers: api::allowed
- `src/api.rs:152`: // covers: api::recorded
- `src/jsdelivr.rs:134`: // covers: jsdelivr::urls
- `src/jsdelivr.rs:150`: // covers: jsdelivr::urls
- `src/manifest.rs:404`: // covers: manifest::write, manifest::read
- 49 `// covers:` comments in all; spot-check that each test exercises what it claims
<!-- /rule -->

<!-- rule 5.5 judged -->
### §5.5 The README is short and different from the crate docs

Verdict: met, as judged for v0.9.4. The README has what the rule asks for:
- a Documentation line that says what the docs cover (`README.md:12`);
- Usage (`Using it`);
- an example (the five commands under it);
- Minimum Rust version;
- Security, which points to `SECURITY.md` and says how to report.

It is 643 lines, not short, because a binary-only crate has no crate docs and section 9.1 makes the README carry them. This release changes only the `publet-core` row in "Related tools" and the `pub` range and install command in "Installation". Both now agree with `record.rs` (`>=0.1.0, <0.7.0`, `--tag v0.6.1`), and `git ls-remote` shows the tag `v0.6.1` exists in Sustenaut/publet.
<!-- /rule -->

<!-- rule 7.1 judged -->
### §7.1 `SECURITY.md`

Verdict: met at `1f4326a`, with finding 13; at `693aad7` it blocked a release (see Sections met). `SECURITY.md` says how to report privately, what `check`, `tag` and `prepare` verify, what CI runs and on which events, and what fuzzing found. This release changes its account of signatures to "ML-DSA-87, or legacy Ed25519", and that is true of `published.rs`. The machine matched 12 checks, and all of them run from `.github/workflows/ci.yml`, whose only change is the `pub` tool pin. The fuzz paragraph still says the package publet's objects are not fuzzed, which is finding 2. The `cargo vet` paragraph is no longer true: it accounts for every dependency through imported audits, publishers the imported organisations trust, exemptions, or `publet-core`'s first-party trust. `aws-lc-rs`, `aws-lc-sys` and `pubsign`, new in this release, are trusted in `supply-chain/audits.toml` on this project's own decision, which the paragraph does not mention. The curve25519-dalek sentence is still true: `Cargo.lock` has 5.1.0. The document still lacks `pubrel publish`.

What the machine found:
- `SECURITY.md:60`: cargo deny, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:64`: cargo vet, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:70`: OSV-Scanner, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:71`: dependency review, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:75`: the 32-bit and big-endian tests, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:77`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:79`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:80`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:82`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:88`: cargo deny, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:88`: cargo vet, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:96`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
<!-- /rule -->

<!-- rule 9.2 judged -->
### §9.2 Module docs still matter

Verdict: worth considering, finding 11. `main.rs` and each of the 11 modules open with a `//!` doc that says what it does and why. `published.rs`'s doc now names both signature algorithms, and `record.rs`'s names the `pub` range 0.1 to 0.6. 53 private items have no doc comment. I ran the clippy lint and counted 53, the figure the machine gives and the one at v0.9.4. What this release adds or changes in `published.rs` (`PublicKey`, `public_key`, `signed_by`, `key_chain`) is documented.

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

Verdict: met. The Gherkin suite runs the built binary. I ran `make functional` on `693aad7` against `pub` 0.5.1, and it passed: 146 scenarios in 17 feature files. CI's functional job passed on #143 against `pub` v0.6.1, the version the workflow pins, so both signature algorithms' corpora are exercised end to end. The 52 unit tests pass, two more than at v0.9.4. `verify.feature` changes only the refusal text it expects for a key that is neither algorithm.

What the machine found:
- tests/features has 17 feature files
<!-- /rule -->

<!-- rule 9.7 judged -->
### §9.7 `// covers:` comments

Verdict: falls short, finding 3. The comments that name module-private items do so by module path, as the rule asks, including this release's two `published::require_signed`. The exception is `src/record.rs:931`, which gives `require_pub` and no module. There is no `TESTING.md` or doc-coverage guard, and a binary needs neither.
<!-- /rule -->

<!-- rule 9.8 judged -->
### §9.8 Related tools

Verdict: worth considering, findings 5 to 9. The section says how each tool was checked (`cargo info`, then its source or README), and each row has the version checked, as the rule asks.
- Four rows are a version behind crates.io: `release-plz`, `knope`, `cargo-release` and `cargo-semver-checks`. The same was true at v0.9.4. I ran `cargo info` at each stated version and each one exists. Where `cargo info` shows it, the stated approach still matches: `release-plz`'s description names conventional commits, and `knope`'s keywords name changesets. So each row's claim, the version checked, is still true.
- The `publet-core` row now says 0.3.0, which is what `Cargo.lock` holds and the newest on crates.io. Its description of signatures "(ML-DSA-87, and legacy Ed25519)" matches `SigAlg` in `publet-core` 0.3.0's source. This resolves 0.9.4's finding 8.
- `semver` and `serde_json` name their major version, which `Cargo.lock` matches.
- The `toml_edit` row says what is out and why pubrel stays.

What the machine found:
- `README.md:531`: `release-plz` 0.3.170; not a dependency; crates.io: 0.5.0: is the claim checked by a run?
- `README.md:532`: `knope` 0.23.0; not a dependency; crates.io: 0.24.0: is the claim checked by a run?
- `README.md:533`: `cargo-release` 1.1.6; not a dependency; crates.io: 1.1.7: is the claim checked by a run?
- `README.md:539`: `cargo-semver-checks` 0.51.0; not a dependency; crates.io: 0.52.0: is the claim checked by a run?
- `README.md:540`: `publet-core` 0.3.0; Cargo.lock: 0.3.0; crates.io: 0.3.0: is the claim checked by a run?
- `README.md:541`: `semver` 1; Cargo.lock: 1.0.28; crates.io: 1.0.28: is the claim checked by a run?
- `README.md:542`: `toml_edit` 0.22; Cargo.lock: 0.22.27; crates.io: 0.25.21+spec-1.1.0: is the claim checked by a run?
- `README.md:543`: `serde_json` 1; Cargo.lock: 1.0.157; crates.io: 1.0.157: is the claim checked by a run?
<!-- /rule -->

<!-- rule 10.1 judged -->
### §10.1 Writing

Verdict: worth considering, finding 12. The machine lists 40 sentences with a semicolon, one fewer than at v0.9.4. They are clauses that qualify the one before. I read the text this release changes:
- the README's `publet-core` row and "Installation";
- `SECURITY.md`'s signature bullet;
- `published.rs`'s module doc and its `public_key` and `require_signed` docs;
- `record.rs`'s module doc, `require_pub` doc and install hint.

They name the algorithms and versions exactly, have no "simply" or "just", and describe what the code does now. The two exceptions are in finding 12.

What the machine found:
- `README.md:53`: two ideas joined by a semicolon
- `README.md:164`: two ideas joined by a semicolon
- `README.md:196`: two ideas joined by a semicolon
- `README.md:302`: two ideas joined by a semicolon
- `README.md:397`: two ideas joined by a semicolon
- `README.md:404`: two ideas joined by a semicolon
- `README.md:407`: two ideas joined by a semicolon
- `src/api.rs:43`: two ideas joined by a semicolon
- `src/jsdelivr.rs:98`: two ideas joined by a semicolon
- `src/main.rs:7`: two ideas joined by a semicolon
- `src/main.rs:1344`: two ideas joined by a semicolon
- `src/manifest.rs:147`: two ideas joined by a semicolon
- `src/manifest.rs:258`: two ideas joined by a semicolon
- `src/published.rs:7`: two ideas joined by a semicolon
- `src/published.rs:57`: two ideas joined by a semicolon
- `src/published.rs:283`: two ideas joined by a semicolon
- `src/published.rs:284`: two ideas joined by a semicolon
- `src/ready.rs:26`: two ideas joined by a semicolon
- `src/record.rs:45`: two ideas joined by a semicolon
- `src/record.rs:67`: two ideas joined by a semicolon
- and 20 more
<!-- /rule -->

## Carried from 0.9.4

<!-- rule 9.1 carried -->
### §9.1 Its documentation is its README and its `--help` (carried from 0.9.4)

Verdict: met. The README opens with what pubrel is for and its central commands (`Using it`), has the commands table, "Why pubrel", "Related tools", "Installation", "Versioning" and "Minimum Rust version". `--help` names 12 commands and `--version`, and the README's table has a row for each, including `publish [--dry-run]`, which this release adds to both with the same words. The flags in the help text are the ones in the README.

What the machine found:
- `README.md`: sections pubrel | Using it | Unreleased changes: one file each | Commands | The rules | Withdrawing a release | Where a prepare works, and one that does not finish | release.json | Releasing several packages at once | Served through jsDelivr | Security checks | Approval | Ready to release | Publishing a crat
- the usage text names 11 command(s) and 13 flag(s); the README names each

Neither the rule's words nor what it depends on (`usage`, `readme:commands`) changed since 0.9.4.
<!-- /rule -->

<!-- rule 9.3 carried -->
### §9.3 Its versioned interface is what users depend on (carried from 0.9.4)

Verdict: met. The README's "Versioning" section names the interface: commands and flags (the commands table), exit codes (0 or 1), the output meant for scripts, and the files and workflow it reads. This release adds `publish` and its `--dry-run`, and removes or changes nothing, so recording it as `added` is right, and `pubrel next` gives 0.9.4. `publish` exits 1 with a "not published:" message on stderr for each refusal, which is the documented rule.

What the machine found:
- since v0.9.3: commands added `publish`, removed none; flags added `--dry-run`, removed none

Neither the rule's words nor what it depends on (`usage`, `readme:commands`) changed since 0.9.4.
<!-- /rule -->

<!-- rule 9.5 carried -->
### §9.5 Its usage text is documentation (carried from 0.9.4)

Verdict: met. `pubrel --help` exits 0, prints 44 lines to stdout and nothing to stderr. Against v0.9.3 it gains only the four lines for `publish`, which say what it does and what it refuses. The README's row says the same.

What the machine found:
- `pubrel --help` exits 0 and prints 44 lines to stdout, nothing to stderr
- the usage text changed since v0.9.3: read the new lines

Neither the rule's words nor what it depends on (`usage`, `readme:commands`) changed since 0.9.4.
<!-- /rule -->

## Sections met

- **Fixed before release, at `1f4326a` (was finding 1, blocking, §7.1):** `SECURITY.md`'s `cargo vet` line now says publet-core and pubsign are trusted as this project's own crates, and that aws-lc-rs and aws-lc-sys, the AWS-LC code that verifies ML-DSA-87 signatures, are trusted through their publisher (justsmth) on this project's own decision of 2026-12-14, not on an imported audit. The same commit rewords the `public_key` doc (`src/published.rs:179-181`) to name the `pub` version that makes each kind of key, which settles that part of the writing finding.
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
| `cargo test -p pubrel` (review, at `693aad7`) | pass, 52 unit tests |
| `make functional` (review, at `693aad7`, `pub` 0.5.1) | pass, 146 scenarios |
| `cargo info` at each Related tools row's stated version (review) | all four exist; 0.5.0, 0.24.0, 1.1.7, 0.52.0 newest |
| the six imported `cargo vet` audit sets, fetched from their URLs and searched for `aws-lc` and user 156764 (review) | no entry |
| `git ls-remote` for Sustenaut/publet `v0.6.1` (review) | tag exists |
| `gh pr checks 143` (review) | functional, test (3 OSes), gates, release all pass |

## Checks not run

- **`make fuzz-smoke`:** CI runs it on the release pull request.
- **The docs.rs build:** pubrel is binary only, so docs.rs renders no pages for it (§9.1).

## Scopes

What each judged rule's verdict depends on, hashed by `pubrules audit prepare` at the commit audited: the next release carries each verdict whose rule and scope are unchanged, and `pubrules audit --check` refuses this report if any changes before the release. Do not edit it.

```json pubrules-audit-scopes
{
 "commit": "1f4326adf3708ffd51b21e7bed9d75c216e7b357",
 "files": {
  "each:docs": {
   "README.md": "0a1a50864bea83028508ad185866c91c90c3a5fbb7309e6d9c07474fe4587369",
   "SECURITY.md": "6e8be47e31e2643e42f4b318d790c7fad5be9fcbab4b68cb5b7aa5e6c6ebdad6"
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
   "tests/features/security.feature": "ae55b16ec7ee9768c9cda43653da8ff6b8b61c16aa2115e3dd97608f13b47f88",
   "tests/features/summary.feature": "134cbf5f4eba46830c9d81a6a9dbb938a2ebcedc5b673eba73c4b16a262cc1ae",
   "tests/features/tag.feature": "ef538cf8d497b66ad82cf989a131d1a7b9470629d0b4c3abb3d5bc82513d21d6",
   "tests/features/unfinished.feature": "fba93f636dc78c9d01f5f86d66ebed8b9a14125248a55f4534cb803eec2201b3",
   "tests/features/verify.feature": "a7b9767b5530154d1acc71bd8da5f71c1254facfc7606639cecc8104b9c53230",
   "tests/features/withdraw.feature": "29c8539cef5931de45365fcaef9bd999310f2894fc5b8d32556a4aef2e6c0e89"
  },
  "each:sources": {
   "src/api.rs": "174d716591dd0e5decb619949578d88289dd413df5e2dfd78bceeeab33d375dd",
   "src/jsdelivr.rs": "36d518694f0128c76a894da4bca5a873a2fff39d340557f35b18958726bbb0eb",
   "src/main.rs": "28ff0ebc51079b8fcd5d87d2dbeb6601a7f232ad1d398aac0bd496d7d7909d16",
   "src/manifest.rs": "ccdd7e2353b20c0607fb4acd5efee7048fd77aa783e3c8bfa15b194e5ee0d87a",
   "src/order.rs": "c1637b740efca8f6632769546fcdf80b4e6195f7c4fa872d0b879531357c38e8",
   "src/published.rs": "a5b86a19cefc0b326109427388e9148239ab9217d6c6d050b9de0817a862c888",
   "src/ready.rs": "f3fcc3ff6b0ac05d8d7d1037de31d128f212eb7c4cadd7f5fea8e4eb3fac9395",
   "src/record.rs": "9bc585fa1ed2468c918b4c0dfd6970f84abfb4cdb18cf526f7d571fe45b17801",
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
    "tests": "7ce99495e981d647ff04fb8b969c9b34cf61029017b04a44b3a3fa48575b24ee"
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
    "readme": "0a1a50864bea83028508ad185866c91c90c3a5fbb7309e6d9c07474fe4587369"
   },
   "status": "judged",
   "text": "bcc459163f8cd1d3eb1351cd664a8eda29d5cb1b0603ea5066da3f1ab7b97f98"
  },
  "7.1": {
   "parts": {
    "manifest:dependencies": "dfc2bb4deaee4352d581edae7c72d6462cd8a5d4d171c98eaec6c7af67c0022a",
    "release-json:security": "f07cd03df12c887532c69b9cc8c0f616c00cb337a30ebcbcbc212fab61f99155",
    "security": "7803835db47441d2db3d83e4e1de12ea371b59363f488dfa613218ccdee9b4e0",
    "workflows": "94b843d83e2ae7a5dafb66da9a5d34d3671ac2d798209f901bb058e7d88fc502"
   },
   "status": "judged",
   "text": "6885dd578efd5d54e93f651f32d57ddd1822f7d77dff4f67e7fedd817e19ad95"
  },
  "9.1": {
   "judged_in": "0.9.4",
   "parts": {
    "readme:commands": "2a2904aa0b0a4e4463dca467cf5a112dfd3c01b58555e0f9b7cb19e897846e96",
    "usage": "41b067a3ee03ec434209de74f4a2a9e73edb8daab2c74da0a15deee5d85f702f"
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
   "judged_in": "0.9.4",
   "parts": {
    "readme:commands": "2a2904aa0b0a4e4463dca467cf5a112dfd3c01b58555e0f9b7cb19e897846e96",
    "usage": "41b067a3ee03ec434209de74f4a2a9e73edb8daab2c74da0a15deee5d85f702f"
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
   "judged_in": "0.9.4",
   "parts": {
    "readme:commands": "2a2904aa0b0a4e4463dca467cf5a112dfd3c01b58555e0f9b7cb19e897846e96",
    "usage": "41b067a3ee03ec434209de74f4a2a9e73edb8daab2c74da0a15deee5d85f702f"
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
   "parts": {
    "lock:related": "54b31599603bddd4e7f2e4f51b1890a6e1dfbc383692f6374742f3ebeab59832",
    "readme:related": "0fca693474b0c85e5048137e78cc9d0060e1c0b2c51d83cd1e56263285cb15a4"
   },
   "status": "judged",
   "text": "1e7dea5f62a02feebee889e972d98a4aca988963d4452a5e8a1792c82b834ca6"
  }
 },
 "version": 1
}
```
