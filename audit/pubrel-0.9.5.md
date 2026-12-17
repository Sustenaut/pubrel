---
package: pubrel
version: 0.9.5
standard: 45390b67d5e4cbf27491f4de7ea4a2ca013482e4ebc474978fd5a1d49c65e163
blocking: 0
date: 2026-12-16
auditor: rust-crate-quality
commit: 1ae6685db92987008cd317bdd1ac87ffa3336d99
last-release: v0.9.4
---

# Quality audit: pubrel 0.9.5

Prepared by `pubrules audit prepare` at `1ae6685` (main with #143 and #144, and this audit's doc fixes), against the Rust crate standard named above. pubrel is a command-line tool (binary only), so section 9 applies. 0.9.5 is the version to release (`pubrel next --package pubrel`), after `v0.9.4`.

Every rule a machine can decide is decided below, each finding with its file and line. The 13 rules that need judgement were read against the code at `4e1b6e8` and the diff since `v0.9.4`. That covers pubrel#143 (ML-DSA-87 release keys) and pubrel#144 (release keys enrolled by GitHub login under `keys`). Each rule has its verdict under "Judged rules". Nothing blocks the release. At `4e1b6e8` two findings did: `SECURITY.md` and one paragraph of the README said that `key` alone decides which signatures count. `101d547` fixed both (see Sections met), and `1ae6685` changes nothing else the judged rules read. This file should be committed with the release's changes.

What changed since `v0.9.4`, in `src/`:
- pubrel#143 moved `publet-core` from 0.1.4 to 0.3. The verifier in `published.rs` now accepts an ML-DSA-87 (`mldsa87`) release key as well as an Ed25519 one. A signature counts only if its `alg` is its key's. A rotation from an Ed25519 key to an ML-DSA-87 one is followed. `record.rs` admits `pub` `>=0.1.0, <0.7.0`.
- pubrel#144 adds `keys` to `release.json`, a map from lowercase GitHub login to that person's key identifiers (`record::enrolled`). Once `keys` exists, `Config::trusted_keys` returns every enrolled key and nothing else. A `key` beside `keys` must be one a login enrols, or `release.json` is refused. `require_signed` accepts a signature by any trusted key, or by a key one of them rotates from. The new `pubrel signer LOGIN` prints the one ML-DSA-87 key enrolled for a login. `prepare --approved-by LOGIN` refuses before creating a branch when `keys` exists and the corpus's `author=` is not enrolled for that login (`approver_signs`, `src/main.rs:1049`).

The four unreleased rows are `added` (#143), `fixed` twice (its docs), and `added` (#144), so 0.9.5 is the right version before 1.0.

I read #144's code against its docs. `enrolled` refuses a non-object, an empty or non-lowercase login, an empty list, a non-string entry, an identifier without `pub:`, and a `key` that no login enrols. The seven `keys_map_lowercase_logins_to_lists_of_key_identifiers` cases check each of these. `trusted_keys` ignores `key` once `keys` is non-empty, and parsing makes `key` a member of `keys`, so the trust set is exactly the enrolled keys, as the README's new section says. The `release_json` fuzz target calls `Config::parse_all`, so it reaches the new parser. #144 does not change pubrel's own `release.json`, which still names one `key`.

## Blocks a release

None. The two findings that blocked at `4e1b6e8` were fixed at `101d547`: see the first two entries under Sections met.

## Falls short of the standard

3. **§4.1 fuzz targets** (`src/published.rs:136`). `read_object` reads outside input, and no fuzz target reaches it, as far as calls can be followed, as at v0.9.4. The same holds for `require_signed` (`src/published.rs:288`), whose key and signature parsing this release extends to ML-DSA-87 and to several enrolled keys. The four targets in `fuzz/fuzz_targets/` read `release.json` (now including `keys`), the unreleased changes, the corpus lock and the manifests. Carried forward from 0.9.4, finding 1.
4. **§3.4 and §9.7 a `// covers:` comment that is not true** (`src/record.rs:1010`). It says `require_pub`, with no module path. The test under it checks `PUB_REQUIRED` and never calls `require_pub`. It should read `record::PUB_REQUIRED`. The other 53 comments, including the five #143 and #144 add, name items in their own module that the test exercises. Carried forward from 0.9.4, finding 2.
5. **§3.2 property tests** (`Cargo.toml`). proptest is not a dev-dependency, as at v0.9.4. The bump arithmetic (`version::next`) and `ready::canonical` (a plan hashes the same whatever order its keys are written in) are the cases with an invariant to state. Carried forward from 0.9.4, finding 3.

## Worth considering

6. **§9.8 Related tools** (`README.md:557`). crates.io has `release-plz` 0.5.0 as of 2026-12-16, and the row says 0.3.170. `cargo info release-plz@0.3.170` confirms the row's description at the version it names. Re-check the row at 0.5.0.
7. **§9.8 Related tools** (`README.md:558`). crates.io has `knope` 0.24.0 as of 2026-12-16, and the row says 0.23.0, which `cargo info` confirms exists with the `changeset` keyword. Re-check the row at 0.24.0.
8. **§9.8 Related tools** (`README.md:559`). crates.io has `cargo-release` 1.1.7 as of 2026-12-16, and the row says 1.1.6. Re-check the row at 1.1.7.
9. **§9.8 Related tools** (`README.md:565`). crates.io has `cargo-semver-checks` 0.52.0 as of 2026-12-16, and the row says 0.51.0. Re-check the row at 0.52.0. The CI example in the README names the same version.
10. **§9.8 Related tools** (`README.md:568`). The machine flags `toml_edit` 0.22 against 0.25.21. The row already says 0.25.21 is out, gives the date, and says why pubrel stays on 0.22 until the crates 0.25 brings in are vetted. Nothing to change here.
11. **§3.3 oracles** (`src/version.rs`). `version::next` is checked only against hand-written expected versions. `semver` is already a dependency, and its `VersionReq` "^0.3.1" is Cargo's own reading of a compatible bump. A test could ask it whether each bump `next` makes is compatible. This is under the declared RS-TEST-01 exception, so not a gap yet. Carried forward from 0.9.4, finding 10.
12. **§9.2 module docs**. 53 private items have no docs (`clippy::missing_docs_in_private_items`), the same count as v0.9.4. Every module opens with a `//!` doc. What this release adds is documented: `PublicKey`, `public_key`, `signed_by` and `key_chain` in #143, and `Config::keys`, `trusted_keys`, `keys_of`, `enrolled`, `signer` and `approver_signs` in #144. Carried forward from 0.9.4, finding 11.
13. **§10.1 writing**. 42 sentences join two ideas with a semicolon, two more than at `1f4326a`. The text this release adds is mostly plain. The exceptions:
    - The `require_pub` doc (`src/record.rs:608`) has grown into one sentence of some 80 words, which lists each `pub` minor version.
    - The `Config::keys` doc (`src/record.rs:55`) and the `trusted_keys` doc (`src/record.rs:257`) each join two ideas with a semicolon.
    - The README's sentence at `README.md:265-267` carries three ideas: the trust set, the refusal of a stray `key`, and what `key` is still for.
    - "Keys enrolled by login" names "the engine" (`README.md:253`) and "the cut Job" (`README.md:271`) without saying what they are. The README introduces neither, and pubrel does not run either. The key naming `release-<package>-<login>` matches `shared-infra/infra/release-keys.tf`, which I read. A link to the engine's own documentation would let a reader check it.

    Carried forward from 0.9.4, finding 12, with the #144 items added.
14. **§7.1 `SECURITY.md`** does not mention `pubrel publish`. The README describes its four refusals, and they guard against putting unsigned bytes under a version that crates.io accepts only once. A line under "What pubrel checks for you" would put them where a reporter looks. Carried forward from 0.9.4, finding 13.
15. **§7.1 two properties of the new trust model that the docs should state** (`src/published.rs:288`, `src/main.rs:1049`). Neither is a defect, but both decide who can sign a release, so `SECURITY.md` should say them:
    - A key that an enrolled key rotates from still verifies new releases, not only old ones (`key_chain`, `src/published.rs:239`). So dropping the Ed25519 key from `keys` after its succession to ML-DSA-87, as `README.md:255-258` describes, does not stop it signing. The README's "that change is the record of who may sign the package's releases" (`README.md:272`) leaves this out. Only a key object that is never succeeded, or a separate refusal of retired keys, would end it.
    - `check` and `tag` accept a signature by any login's key, not the approver's. Only `prepare` ties the signer to the approver, by reading `author=` from the corpus's local `.publet/config` before it cuts. Nothing in the published release lets `check` confirm that the key that signed belongs to the `approved_by` login in the security claim.
16. **§9.4 one scenario depends on the `pub` installed** (`tests/features/verify.feature`, "The signer is the ML-DSA-87 key enrolled for a login"). It enrols the corpus's own key and expects `signer` to print it. That holds only if `pub` made an ML-DSA-87 key, which needs `pub` 0.6. With `pub` 0.5.1, which `record.rs` still admits, the scenario fails: `make functional` on `4e1b6e8` passed 151 of 152 and failed this one with "enrols no ML-DSA-87 key". CI pins `pub` v0.6.1 and passed. A precondition step that skips or states the `pub` version would make the failure say why.

## Judged rules

<!-- rule 3.2 judged -->
### §3.2 Property tests

Verdict: falls short, finding 5. `Cargo.toml` still has no dev-dependencies, so there is no proptest. The unit tests state examples, which is right for what they check. Two invariants would hold at random sizes: a bump never lowers a version, and a plan's hash does not depend on key order. #143's and #144's changes in `published.rs` and `record.rs` add example tests: signature checks with fixed keys, and the `keys` shapes `release.json` refuses. Examples suit both. #144 adds one invariant a property test could state: `trusted_keys` holds each enrolled key exactly once, whatever the logins and lists. Its unit test checks one case of it. Not blocking: the fuzz targets already run the version arithmetic and `release.json` parsing on random input, and found the arithmetic's one bug (`u64::MAX`).
<!-- /rule -->

<!-- rule 3.3 judged -->
### §3.3 Oracles

Verdict: worth considering, finding 11. No established crate implements pubrel's rule for which bump a category needs, so for most of it there is no other tool to compare with in the tests. The part that has an independent statement is compatibility under Cargo's `^` rule, and `semver::VersionReq` implements that. No oracle is in the tests now, and RS-TEST-01's exception says so. The signature checks call `publet-core`'s `verify` and do not reimplement ML-DSA-87 or Ed25519. #144's enrolment is pubrel's own format. Neither has anything of pubrel's own to compare with another implementation.
<!-- /rule -->

<!-- rule 3.4 judged -->
### §3.4 Every test says what it covers

Verdict: falls short, finding 4. There are 54 `// covers:` comments, seven more than at v0.9.4. I read the new ones against their tests:
- `src/published.rs:458` and `:503`, `published::require_signed` (#143): an ML-DSA-87 signature labelled `ed25519` is refused and a correctly labelled one passes. A legacy Ed25519 release verifies only once both keys sign the rotation.
- `published::require_signed`, `a_release_signed_by_any_enrolled_key_verifies` (#144): with three keys enrolled for two logins, an unsigned claim is refused naming "any of the 3 keys release.json trusts". A signature by the second login's ML-DSA-87 key then passes.
- `published::require_signed`, `an_enrolled_key_that_is_not_a_key_fails`: an enrolled identifier with no object stops the check with "the release key:".
- `published::signer`: one ML-DSA-87 key is returned, case-insensitively. A login with only Ed25519, one with two ML-DSA-87 keys, and one with none are each refused with their own message.
- `record::enrolled`: the test calls `Config::parse_all`, which calls `enrolled`, on one good map and seven refusals, including a `key` no login enrols.
- `record::Config::trusted_keys`: one `key` without `keys` is trusted, and none without either.

Each claim holds. `src/record.rs:1010` is unchanged in what it claims: it says `require_pub`, and its test still checks only `PUB_REQUIRED`. The other comments were judged at v0.9.4, and their tests have not changed.

What the machine found:
- `src/api.rs:142`: // covers: api::allowed
- `src/api.rs:152`: // covers: api::recorded
- `src/jsdelivr.rs:134`: // covers: jsdelivr::urls
- `src/jsdelivr.rs:150`: // covers: jsdelivr::urls
- `src/manifest.rs:404`: // covers: manifest::write, manifest::read
- 54 `// covers:` comments in all; spot-check that each test exercises what it claims
<!-- /rule -->

<!-- rule 5.5 judged -->
### §5.5 The README is short and different from the crate docs

Verdict: met, as judged for v0.9.4. The README has what the rule asks for:
- a Documentation line that says what the docs cover (`README.md:12`);
- Usage (`Using it`);
- an example (the five commands under it);
- Minimum Rust version;
- Security, which points to `SECURITY.md` and says how to report.

It is 669 lines, not short, because a binary-only crate has no crate docs and section 9.1 makes the README carry them. #143 changed the `publet-core` row and "Installation", and both agree with `record.rs`. #144 adds the `signer` row, the `check` row's "a key `release.json` trusts (`key`, or one of `keys`)", and "Keys enrolled by login". Those three agree with the code. The `key` paragraph at `README.md:237`, which #144 left unchanged, did not; `101d547` fixed it (§9.1).
<!-- /rule -->

<!-- rule 7.1 judged -->
### §7.1 `SECURITY.md`

Verdict: met at `101d547`, with findings 14 and 15; at `4e1b6e8` it blocked a release (see Sections met). `SECURITY.md` says how to report privately, what `check`, `tag` and `prepare` verify, what CI runs and on which events, and what fuzzing found. #144 did not change it. Its account of signatures, "by the key `release.json` names, or by a key it rotates from" and "If `release.json` names no `key`, they ... do not check signatures", was true at `1f4326a` and is false for any repository that enrols `keys`. Who is trusted to sign is what a security reader needs most from this document. The rest still holds. The `cargo vet` paragraph, fixed at `1f4326a`, matches `supply-chain/`, and #144 adds no dependency. The machine matched 12 checks, all run from `.github/workflows/ci.yml`. The fuzz paragraph still says the package publet's objects are not fuzzed, which is finding 3. The document still lacks `pubrel publish` (finding 14).

What the machine found:
- `SECURITY.md:60`: cargo deny, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:64`: cargo vet, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:73`: OSV-Scanner, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:74`: dependency review, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:78`: the 32-bit and big-endian tests, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:80`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:82`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:83`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:85`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:91`: cargo deny, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:91`: cargo vet, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:99`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
<!-- /rule -->

<!-- rule 9.1 judged -->
### §9.1 Its documentation is its README and its `--help`

Verdict: met at `101d547`; at `4e1b6e8` it blocked a release (see Sections met). The README opens with what pubrel is for and its central commands (`Using it`). It has the commands table, "Why pubrel", "Related tools", "Installation", "Versioning" and "Minimum Rust version". `--help` names 12 commands and `--version`. The README's table has a row for each, including `signer LOGIN`, which #144 adds to both with the same meaning. The flags in the help text are the ones in the README. What fails is the README's account of `key` at `README.md:237-241`, which #144's new section contradicts.

What the machine found:
- `README.md`: sections pubrel | Using it | Unreleased changes: one file each | Commands | The rules | Withdrawing a release | Where a prepare works, and one that does not finish | release.json | Keys enrolled by login | Releasing several packages at once | Served through jsDelivr | Security checks | Approval | Ready to re
- the usage text names 12 command(s) and 13 flag(s); the README names each
<!-- /rule -->

<!-- rule 9.2 judged -->
### §9.2 Module docs still matter

Verdict: worth considering, finding 12. `main.rs` and each of the 11 modules open with a `//!` doc that says what it does and why. 53 private items have no doc comment. I ran the clippy lint at `4e1b6e8` and counted 53, the figure the machine gives and the one at v0.9.4. Every item #143 and #144 add or change is documented. That includes `approver_signs` in `main.rs`, `signer` in `published.rs`, and `Config::keys`, `trusted_keys`, `keys_of` and `enrolled` in `record.rs`. Each doc says what the item does and why.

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

<!-- rule 9.3 judged -->
### §9.3 Its versioned interface is what users depend on

Verdict: met. The README's "Versioning" section names the interface: commands and flags (the commands table), exit codes (0 or 1), the output meant for scripts, and the files and workflow it reads. Since v0.9.4 the interface gains the `signer` command, whose output is one key identifier on stdout, meant for scripts. `release.json` gains the `keys` field. #143 makes a `sig` object with no `alg` fail to verify. Each is recorded as `added`, and none removes or changes a command, flag or field a user relied on. A `release.json` without `keys` reads and verifies as before. So 0.9.5 is right. `signer` exits 1 with a message on stderr when a login has no ML-DSA-87 key or more than one, which is the documented rule.

What the machine found:
- since v0.9.4: commands added `signer`, removed none; flags added none, removed none
<!-- /rule -->

<!-- rule 9.4 judged -->
### §9.4 Its behaviour is tested end to end

Verdict: met, with finding 16. The Gherkin suite runs the built binary. #144 adds six scenarios:
- two in `security.feature`: an approved release signed by its approver's enrolled key, and one refused because the corpus's author is enrolled for another login, leaving no branch;
- four in `verify.feature`: `check` passes a release signed by an enrolled key, `check` fails one with its signatures removed, and `signer` succeeds for an enrolled login and fails for one with no key.

CI's functional job passed on #144 against `pub` v0.6.1, the version the workflow pins. I ran `make functional` on `4e1b6e8` against `pub` 0.5.1, and 151 of 152 scenarios passed. The one that failed needs an ML-DSA-87 key, which `pub` 0.5.1 does not make (finding 16). The 57 unit tests pass, five more than at `1f4326a`.

What the machine found:
- tests/features has 17 feature files
<!-- /rule -->

<!-- rule 9.5 judged -->
### §9.5 Its usage text is documentation

Verdict: met. `pubrel --help` exits 0 and prints 47 lines to stdout and nothing to stderr. Against v0.9.4 it gains only the three lines for `signer LOGIN`: "the one ML-DSA-87 key release.json enrols for a GitHub login under `keys`: what an approved release is signed with". The README's row says the same and adds when it fails. `pubrel signer` with no login prints "usage: pubrel signer LOGIN" and exits 1.
<!-- /rule -->

<!-- rule 9.7 judged -->
### §9.7 `// covers:` comments

Verdict: falls short, finding 4. The comments that name module-private items do so by module path, as the rule asks. That includes #143's two `published::require_signed` and #144's `published::require_signed`, `published::signer`, `record::enrolled` and `record::Config::trusted_keys`. The exception is `src/record.rs:1010`, which gives `require_pub` and no module. There is no `TESTING.md` or doc-coverage guard, and a binary needs neither.
<!-- /rule -->

<!-- rule 9.8 judged -->
### §9.8 Related tools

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
<!-- /rule -->

<!-- rule 10.1 judged -->
### §10.1 Writing

Verdict: worth considering, finding 13. The machine lists 42 sentences with a semicolon, two more than at `1f4326a`. Most are clauses that qualify the one before. The new ones are in the `Config::keys` and `trusted_keys` docs. I read the text #144 adds:
- the README's `check` and `signer` rows and "Keys enrolled by login";
- the `signer` usage lines;
- the docs of `approver_signs`, `require_signed`, `signer`, `Config::keys`, `trusted_keys`, `keys_of` and `enrolled`;
- the new error messages.

They name the field, command and algorithm exactly, and have no "simply" or "just". The exceptions are in finding 13: one long README sentence, and "the engine" and "the cut Job", which the README never introduces. The README's `key` paragraph, which #144 left untrue, was fixed at `101d547`.

What the machine found:
- `README.md:53`: two ideas joined by a semicolon
- `README.md:165`: two ideas joined by a semicolon
- `README.md:197`: two ideas joined by a semicolon
- `README.md:328`: two ideas joined by a semicolon
- `README.md:423`: two ideas joined by a semicolon
- `README.md:430`: two ideas joined by a semicolon
- `README.md:433`: two ideas joined by a semicolon
- `src/api.rs:43`: two ideas joined by a semicolon
- `src/jsdelivr.rs:98`: two ideas joined by a semicolon
- `src/main.rs:7`: two ideas joined by a semicolon
- `src/main.rs:1390`: two ideas joined by a semicolon
- `src/manifest.rs:147`: two ideas joined by a semicolon
- `src/manifest.rs:258`: two ideas joined by a semicolon
- `src/published.rs:7`: two ideas joined by a semicolon
- `src/published.rs:57`: two ideas joined by a semicolon
- `src/published.rs:284`: two ideas joined by a semicolon
- `src/published.rs:285`: two ideas joined by a semicolon
- `src/ready.rs:26`: two ideas joined by a semicolon
- `src/record.rs:46`: two ideas joined by a semicolon
- `src/record.rs:55`: two ideas joined by a semicolon
- and 22 more
<!-- /rule -->

## Carried from 0.9.4

None: every rule left for review changed, or what it depends on did.

## Sections met

- **Fixed before release, at `101d547` (was finding 1 at `4e1b6e8`, blocking, §7.1):** `SECURITY.md` now says a release must be signed by a key `release.json` trusts (every key enrolled under `keys`, or, when it enrols none, the one `key`), or by a key one of those rotates from; that without `key` or `keys` they warn and do not check signatures; that a change to either is a reviewed change to `release.json`; and that `prepare --approved-by LOGIN` refuses unless the corpus's author is enrolled for that login.
- **Fixed before release, at `101d547` (was finding 2 at `4e1b6e8`, blocking, §9.1):** the README's `key` paragraph now says `key` is the key a release must be signed by only when `release.json` enrols no `keys`, links to "Keys enrolled by login", and says "Without `key` or `keys`".
- **Fixed before release, at `1f4326a` (was finding 1 at `693aad7`, blocking, §7.1):** `SECURITY.md`'s `cargo vet` line now says publet-core and pubsign are trusted as this project's own crates, and that aws-lc-rs and aws-lc-sys, the AWS-LC code that verifies ML-DSA-87 signatures, are trusted through their publisher (justsmth) on this project's own decision of 2026-12-14, not on an imported audit. The same commit rewords the `public_key` doc (`src/published.rs:179-181`) to name the `pub` version that makes each kind of key, which settles that part of the writing finding.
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
| `pubrel --help` | exit 0, 47 lines on stdout, nothing on stderr |
| crates.io: the newest release of each Related crates row | 8 asked: 5 newer |
| `cargo publish --dry-run --locked -p pubrel` | pass |
| `cargo +1.88 check --locked -p pubrel` (MSRV) | pass |
| `make supply-chain-check` (whole repository) | pass |
| `make deny` (whole repository) | pass |
| `make vet` (whole repository) | pass |
| `cargo test -p pubrel` (review, at `4e1b6e8`) | pass, 57 unit tests |
| `make functional` (review, at `4e1b6e8`, `pub` 0.5.1) | 151 of 152 pass; the `signer` scenario needs a `pub` 0.6 key (finding 16) |
| `gh pr checks 144` (review) | functional, test (3 OSes), gates, audit, osv, release all pass |
| `cargo info` at each Related tools row's stated version (review, at `693aad7`; rows unchanged since) | all four exist; 0.5.0, 0.24.0, 1.1.7, 0.52.0 newest |
| the six imported `cargo vet` audit sets, searched for `aws-lc` and user 156764 (review, at `693aad7`) | no entry |
| `shared-infra/infra/release-keys.tf`, read for the README's KMS key name (review) | names `release-<package>-<login>` |

## Checks not run

- **`make fuzz-smoke`:** CI runs it on the release pull request.
- **The docs.rs build:** pubrel is binary only, so docs.rs renders no pages for it (§9.1).

## Scopes

What each judged rule's verdict depends on, hashed by `pubrules audit prepare` at the commit audited: the next release carries each verdict whose rule and scope are unchanged, and `pubrules audit --check` refuses this report if any changes before the release. Do not edit it.

```json pubrules-audit-scopes
{
 "commit": "1ae6685db92987008cd317bdd1ac87ffa3336d99",
 "files": {
  "each:docs": {
   "README.md": "353a2c9d8c18d77fc460fd96232e6df3222f9bde443a7eba56bf5ae4deaaa131",
   "SECURITY.md": "ab92ea126f414ad2c938691d6ae119d18f17d3702ab143751081ecb8e852070f"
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
   "tests/features/security.feature": "795c7022e65e16739f5edc21694d5320f0dac78cb9357f70bfb904bad3300c64",
   "tests/features/summary.feature": "134cbf5f4eba46830c9d81a6a9dbb938a2ebcedc5b673eba73c4b16a262cc1ae",
   "tests/features/tag.feature": "ef538cf8d497b66ad82cf989a131d1a7b9470629d0b4c3abb3d5bc82513d21d6",
   "tests/features/unfinished.feature": "fba93f636dc78c9d01f5f86d66ebed8b9a14125248a55f4534cb803eec2201b3",
   "tests/features/verify.feature": "c9418e2695b986e3738ac3fdf1d82b7bd8efcadef0010e96c7454ccd8a34e752",
   "tests/features/withdraw.feature": "29c8539cef5931de45365fcaef9bd999310f2894fc5b8d32556a4aef2e6c0e89"
  },
  "each:sources": {
   "src/api.rs": "174d716591dd0e5decb619949578d88289dd413df5e2dfd78bceeeab33d375dd",
   "src/jsdelivr.rs": "36d518694f0128c76a894da4bca5a873a2fff39d340557f35b18958726bbb0eb",
   "src/main.rs": "35ef8aa070777450bd1a729fba2fc3c7bd6a6beed43076b896f7bb1728659736",
   "src/manifest.rs": "ccdd7e2353b20c0607fb4acd5efee7048fd77aa783e3c8bfa15b194e5ee0d87a",
   "src/order.rs": "c1637b740efca8f6632769546fcdf80b4e6195f7c4fa872d0b879531357c38e8",
   "src/published.rs": "16a6b0d0f624cf54e79843826dcc6bbe618d7d278a641a20c6533461df51cbea",
   "src/ready.rs": "f3fcc3ff6b0ac05d8d7d1037de31d128f212eb7c4cadd7f5fea8e4eb3fac9395",
   "src/record.rs": "e449e754fc8093e08107b877fbd44d5c980450615103a2fcd2bd6cdd3f9441b5",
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
    "tests": "ff9108bc12c7b7e3757f4f19743f63f8e0d7e2c14466904e9b604bfc8a506bce"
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
    "readme": "353a2c9d8c18d77fc460fd96232e6df3222f9bde443a7eba56bf5ae4deaaa131"
   },
   "status": "judged",
   "text": "bcc459163f8cd1d3eb1351cd664a8eda29d5cb1b0603ea5066da3f1ab7b97f98"
  },
  "7.1": {
   "parts": {
    "manifest:dependencies": "dfc2bb4deaee4352d581edae7c72d6462cd8a5d4d171c98eaec6c7af67c0022a",
    "release-json:security": "f07cd03df12c887532c69b9cc8c0f616c00cb337a30ebcbcbc212fab61f99155",
    "security": "b96086e8e3912b9d54c76855ba363fe109853be8cfd63977895e8bb906eb3bcd",
    "workflows": "94b843d83e2ae7a5dafb66da9a5d34d3671ac2d798209f901bb058e7d88fc502"
   },
   "status": "judged",
   "text": "6885dd578efd5d54e93f651f32d57ddd1822f7d77dff4f67e7fedd817e19ad95"
  },
  "9.1": {
   "parts": {
    "readme:commands": "567d377eed4c5b6546671bcd521bb5247b2963cc136161b0c86bc7671267d920",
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
    "readme:commands": "567d377eed4c5b6546671bcd521bb5247b2963cc136161b0c86bc7671267d920",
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
    "readme:commands": "567d377eed4c5b6546671bcd521bb5247b2963cc136161b0c86bc7671267d920",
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
