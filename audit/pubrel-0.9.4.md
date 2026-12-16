---
package: pubrel
version: 0.9.4
standard: 45390b67d5e4cbf27491f4de7ea4a2ca013482e4ebc474978fd5a1d49c65e163
blocking: 0
date: 2026-12-16
auditor: pubrules audit prepare (pubrules 0.61.0), judged rules reviewed by Claude Code following rust-crate-quality
commit: 1d1eafc7df63bbe5f0cea1ed31a874dbbe27f020
last-release: v0.9.3
---

# Quality audit: pubrel 0.9.4

Prepared by `pubrules audit prepare` at `1d1eafc`, against the Rust crate standard named above. pubrel is a command-line tool (binary only): section 9 applies. 0.9.4 is the version to release (`pubrel next --package pubrel`), after `v0.9.3`.

Every rule a machine can decide is decided below, each finding with its file and line. The 13 rules that need judgement were read against the code at `1d1eafc` and the diff since `v0.9.3`, and each has its verdict under "Judged rules". None blocks the release. This file should be committed with the release's changes.

What changed since `v0.9.3`, in `src/`: `pubrel publish` (#136: `main.rs`, 116 lines, with `publish.feature`), `refresh_fuzz_lock` in `manifest.rs`, and `withdraw::commit_named` (#137). #138 moved the pubrules pin to 0.61.0, which changes only the runner each CI job picks; `Cargo.toml`, `deny.toml`, `SECURITY.md`, `fuzz/` and `release.yml` are unchanged. The three unreleased rows are `added` (`publish`) and two `fixed`, so 0.9.4 is the right version before 1.0.

## Blocks a release

None.

## Falls short of the standard

1. **§4.1 fuzz targets** (`src/published.rs:135`). `read_object` reads outside input and no fuzz target reaches it, as far as calls can be followed, as at v0.9.3. `publish`, new in this release, reads no file from outside: it runs git and compares commit ids.
2. **§3.4 and §9.7 a `// covers:` comment that is not true** (`src/record.rs:929`). It says `require_pub`, with no module path, and the test under it checks `PUB_REQUIRED`, the range of `pub` releases pubrel drives, and never calls `require_pub`. It should read `record::PUB_REQUIRED`. The other 46 comments name items in their own module that the test exercises.

## Worth considering

3. **§9.8 Related crates** (`README.md:531`). crates.io has `release-plz` 0.5.0 as of 2026-12-16; the row says 0.3.170: re-check the row at 0.5.0.
4. **§9.8 Related crates** (`README.md:532`). crates.io has `knope` 0.24.0 as of 2026-12-16; the row says 0.23.0: re-check the row at 0.24.0.
5. **§9.8 Related crates** (`README.md:533`). crates.io has `cargo-release` 1.1.7 as of 2026-12-16; the row says 1.1.6: re-check the row at 1.1.7.
6. **§9.8 Related crates** (`README.md:539`). crates.io has `cargo-semver-checks` 0.52.0 as of 2026-12-16; the row says 0.51.0: re-check the row at 0.52.0. The CI example at `README.md:467` names the same version.
7. **§9.8 Related crates** (`README.md:540`). crates.io has `publet-core` 0.2.1 as of 2026-12-16; the row says 0.1.4, which is what `Cargo.lock` holds: re-check the row at 0.2.1 when pubrel moves.
8. **§9.8 Related crates** (`README.md:542`). The machine flags `toml_edit` 0.22 against 0.25.21. The row already says 0.25.21 is out, with the date, and why pubrel stays on 0.22 until the crates 0.25 brings in are vetted. Nothing to change here.
9. **§3.2 property tests** (`Cargo.toml`). proptest is not a dev-dependency, as at v0.9.3. The bump arithmetic (`version::next`) and `ready::canonical` (a plan hashes the same whatever order its keys are written in) are the cases with an invariant to state.
10. **§3.3 oracles** (`src/version.rs`). `version::next` is checked only against hand-written expected versions. `semver` is already a dependency, and `VersionReq` "^0.3.1" is Cargo's own reading of what a compatible bump is: a test could ask it whether each bump `next` makes is, or is not, compatible. Under the declared RS-TEST-01 exception, so not a gap yet.
11. **§9.2 module docs**. 53 private items have no docs (`clippy::missing_docs_in_private_items`), the same count as v0.9.3. Every module opens with a `//!` doc, and the code this release adds (`publish`, `refresh_fuzz_lock`) is documented.
12. **§10.1 writing**. 41 sentences join two ideas with a semicolon, the count at v0.9.3. The text this release adds has none.
13. **§7.1 `SECURITY.md`** does not mention `pubrel publish`. The README describes its four refusals, and they guard against putting unsigned bytes under a version crates.io takes once. A line under "What pubrel checks for you" would put them where a reporter looks.

## Judged rules

<!-- rule 3.2 judged -->
### §3.2 Property tests

Verdict: falls short, finding 9. `Cargo.toml` has no dev-dependencies, so there is no proptest. The unit tests state examples, which is right for what they check, but two invariants would hold at random sizes: a bump never lowers a version, and a plan's hash does not depend on key order. Not blocking: the fuzz targets already run the version arithmetic on random input, and found its one bug (`u64::MAX`).
<!-- /rule -->

<!-- rule 3.3 judged -->
### §3.3 Oracles

Verdict: worth considering, finding 10. No established crate implements pubrel's rule for which bump a category needs, so a tests-only comparison with another tool does not exist for most of it. The part that has an independent statement is compatibility under Cargo's `^` rule, and `semver::VersionReq` implements that. No oracle is in the tests now, and RS-TEST-01's exception says so.
<!-- /rule -->

<!-- rule 3.4 judged -->
### §3.4 Every test says what it covers

Verdict: falls short, finding 2. I read each of the 47 `// covers:` comments against its test's name and assertions. 46 hold: for example `api::allowed` and `api::recorded` are called with the inputs the test names, `jsdelivr::urls` is called for a plain and a prefixed tag, `manifest::pin` is called on a workspace, and `withdraw::commit_named` and `withdraw::strays` are what `records_name_their_commit_and_others_are_strays` asserts on. One is not: `src/record.rs:929`. This release's new code has no `// covers:` comment of its own: `publish` and `refresh_fuzz_lock` are covered by the functional suite (`publish.feature`), not by a unit test, so nothing claims them falsely.

What the machine found:
- `src/api.rs:142`: // covers: api::allowed
- `src/api.rs:152`: // covers: api::recorded
- `src/jsdelivr.rs:134`: // covers: jsdelivr::urls
- `src/jsdelivr.rs:150`: // covers: jsdelivr::urls
- `src/manifest.rs:404`: // covers: manifest::write, manifest::read
- 47 `// covers:` comments in all; spot-check that each test exercises what it claims
<!-- /rule -->

<!-- rule 5.5 judged -->
### §5.5 The README is short and different from the crate docs

Verdict: met, as judged for v0.9.3. The README has what the rule asks for: a Documentation line that says what the docs cover (`README.md:12`), Usage (`Using it`), an example (the five commands under it), Minimum Rust version and Security, which points to `SECURITY.md` and says how to report. It is 643 lines, not short, because a binary-only crate has no crate docs and section 9.1 makes the README carry them. This release adds one section, "Publishing a crate", and one row in the commands table.
<!-- /rule -->

<!-- rule 7.1 judged -->
### §7.1 `SECURITY.md`

Verdict: met, with finding 13. `SECURITY.md` says how to report privately, what `check`, `tag` and `prepare` verify, what CI runs and on which events, and what fuzzing found. It is unchanged since v0.9.3, and still true: the 12 jobs the machine matched all run from `.github/workflows/ci.yml`, whose only change is the pubrules pin, v0.59.0 to v0.61.0, and I read that diff in `rust-ci.yml`: it changes how each job picks its runner and no job's steps. The fuzz paragraph still says the package publet's objects are not fuzzed, which is finding 1. What it lacks is `pubrel publish`.

What the machine found:
- `SECURITY.md:59`: cargo deny, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:63`: cargo vet, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:69`: OSV-Scanner, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:70`: dependency review, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:74`: the 32-bit and big-endian tests, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:76`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:78`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:79`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:81`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:87`: cargo deny, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:87`: cargo vet, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:95`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
<!-- /rule -->

<!-- rule 9.1 judged -->
### §9.1 Its documentation is its README and its `--help`

Verdict: met. The README opens with what pubrel is for and its central commands (`Using it`), has the commands table, "Why pubrel", "Related tools", "Installation", "Versioning" and "Minimum Rust version". `--help` names 12 commands and `--version`, and the README's table has a row for each, including `publish [--dry-run]`, which this release adds to both with the same words. The flags in the help text are the ones in the README.

What the machine found:
- `README.md`: sections pubrel | Using it | Unreleased changes: one file each | Commands | The rules | Withdrawing a release | Where a prepare works, and one that does not finish | release.json | Releasing several packages at once | Served through jsDelivr | Security checks | Approval | Ready to release | Publishing a crat
- the usage text names 11 command(s) and 13 flag(s); the README names each
<!-- /rule -->

<!-- rule 9.2 judged -->
### §9.2 Module docs still matter

Verdict: worth considering, finding 11. `main.rs` and each of the 11 modules open with a `//!` doc that says what it does and why. 53 private items have no doc comment: I ran the clippy lint and counted 53, the figure the machine gives and the one at v0.9.3. The functions this release adds are documented.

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

Verdict: met. The README's "Versioning" section names the interface: commands and flags (the commands table), exit codes (0 or 1), the output meant for scripts, and the files and workflow it reads. This release adds `publish` and its `--dry-run`, and removes or changes nothing, so recording it as `added` is right, and `pubrel next` gives 0.9.4. `publish` exits 1 with a "not published:" message on stderr for each refusal, which is the documented rule.

What the machine found:
- since v0.9.3: commands added `publish`, removed none; flags added `--dry-run`, removed none
<!-- /rule -->

<!-- rule 9.4 judged -->
### §9.4 Its behaviour is tested end to end

Verdict: met. The Gherkin suite runs the built binary: I ran `make functional` on `1d1eafc` and it passed, 146 scenarios in 17 feature files, and the 50 unit tests pass. This release's `publish.feature` has 8 scenarios, one for each of the four refusals and the type check, and a release that refreshes `fuzz/Cargo.lock`. The suite puts a stand-in `cargo` first on the path and checks the arguments it was given, so a real `cargo publish` is not run by any test. That is right for a command that cannot be undone.

What the machine found:
- tests/features has 17 feature files
<!-- /rule -->

<!-- rule 9.5 judged -->
### §9.5 Its usage text is documentation

Verdict: met. `pubrel --help` exits 0, prints 44 lines to stdout and nothing to stderr. Against v0.9.3 it gains only the four lines for `publish`, which say what it does and what it refuses. The README's row says the same.

What the machine found:
- `pubrel --help` exits 0 and prints 44 lines to stdout, nothing to stderr
- the usage text changed since v0.9.3: read the new lines
<!-- /rule -->

<!-- rule 9.7 judged -->
### §9.7 `// covers:` comments

Verdict: falls short, finding 2. The comments that name module-private items do so by module path, as the rule asks, except `src/record.rs:929`, which gives `require_pub` and no module. There is no `TESTING.md` or doc-coverage guard, and a binary needs neither.
<!-- /rule -->

<!-- rule 9.8 judged -->
### §9.8 Related tools

Verdict: worth considering, findings 3 to 8. The section says how each tool was checked (`cargo info`, then its source or README) and each row has the version checked, as the rule asks. Six of the eight are no longer the newest on crates.io. The rows were already a version behind on 2026-12-15, so nothing here is new, and the claim in each row, the version checked, is still true. Re-reading five tools' approaches to move the version is work for a docs change. The `toml_edit` row is current: it says what is out and why pubrel stays.

What the machine found:
- `README.md:531`: `release-plz` 0.3.170; not a dependency; crates.io: 0.5.0: is the claim checked by a run?
- `README.md:532`: `knope` 0.23.0; not a dependency; crates.io: 0.24.0: is the claim checked by a run?
- `README.md:533`: `cargo-release` 1.1.6; not a dependency; crates.io: 1.1.7: is the claim checked by a run?
- `README.md:539`: `cargo-semver-checks` 0.51.0; not a dependency; crates.io: 0.52.0: is the claim checked by a run?
- `README.md:540`: `publet-core` 0.1.4; Cargo.lock: 0.1.4; crates.io: 0.2.1: is the claim checked by a run?
- `README.md:541`: `semver` 1; Cargo.lock: 1.0.28; crates.io: 1.0.28: is the claim checked by a run?
- `README.md:542`: `toml_edit` 0.22; Cargo.lock: 0.22.27; crates.io: 0.25.21+spec-1.1.0: is the claim checked by a run?
- `README.md:543`: `serde_json` 1; Cargo.lock: 1.0.157; crates.io: 1.0.157: is the claim checked by a run?
<!-- /rule -->

<!-- rule 10.1 judged -->
### §10.1 Writing

Verdict: worth considering, finding 12. The machine lists 41 sentences with a semicolon, the same count as v0.9.3; they are clauses that qualify the one before. I read the text this release adds, "Publishing a crate", the `publish` row and help text, and the `publish` doc comment. They are plain, name the command and the refusal, and have no "simply" or "just"; the README says what is done, not what is planned.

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
- `src/published.rs:6`: two ideas joined by a semicolon
- `src/published.rs:56`: two ideas joined by a semicolon
- `src/published.rs:278`: two ideas joined by a semicolon
- `src/published.rs:279`: two ideas joined by a semicolon
- `src/ready.rs:26`: two ideas joined by a semicolon
- `src/record.rs:45`: two ideas joined by a semicolon
- `src/record.rs:67`: two ideas joined by a semicolon
- and 21 more
<!-- /rule -->

## Carried from 0.9.3

Nothing carried: audit/pubrel-0.9.3.md at v0.9.3: it has no scopes block (written before pubrules recorded scopes).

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
| crates.io: the newest release of each Related crates row | 8 asked: 6 newer |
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
 "commit": "1d1eafc7df63bbe5f0cea1ed31a874dbbe27f020",
 "files": {
  "each:docs": {
   "README.md": "e4b8bfe32a6ff508d18b528239c64c030d8edcc1961fc8f35d17090c6afda757",
   "SECURITY.md": "c6b7b0d2455ef340c8a908c63f5ea874bfbf8407a6eb7546b86547950837ae4a"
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
   "tests/features/verify.feature": "7e20a2c5163f5ac91d5d724e627dc6323896df4bf578574a017063fff14fa1f7",
   "tests/features/withdraw.feature": "29c8539cef5931de45365fcaef9bd999310f2894fc5b8d32556a4aef2e6c0e89"
  },
  "each:sources": {
   "src/api.rs": "174d716591dd0e5decb619949578d88289dd413df5e2dfd78bceeeab33d375dd",
   "src/jsdelivr.rs": "36d518694f0128c76a894da4bca5a873a2fff39d340557f35b18958726bbb0eb",
   "src/main.rs": "28ff0ebc51079b8fcd5d87d2dbeb6601a7f232ad1d398aac0bd496d7d7909d16",
   "src/manifest.rs": "ccdd7e2353b20c0607fb4acd5efee7048fd77aa783e3c8bfa15b194e5ee0d87a",
   "src/order.rs": "c1637b740efca8f6632769546fcdf80b4e6195f7c4fa872d0b879531357c38e8",
   "src/published.rs": "5b08dcfbb8fc949737b7686479b29193e06a8638dd5cdfb11b3606eaa7bf53a1",
   "src/ready.rs": "f3fcc3ff6b0ac05d8d7d1037de31d128f212eb7c4cadd7f5fea8e4eb3fac9395",
   "src/record.rs": "d7a61a2452b6d8b7b4e66caadbaf679b87225836ed0ad62b30b19821a45fda89",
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
    "tests": "7868c91b3e7d3bc854713dce11da88a95c359e8d77ce55549eddd710e39eae34"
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
    "readme": "e4b8bfe32a6ff508d18b528239c64c030d8edcc1961fc8f35d17090c6afda757"
   },
   "status": "judged",
   "text": "bcc459163f8cd1d3eb1351cd664a8eda29d5cb1b0603ea5066da3f1ab7b97f98"
  },
  "7.1": {
   "parts": {
    "manifest:dependencies": "dfc2bb4deaee4352d581edae7c72d6462cd8a5d4d171c98eaec6c7af67c0022a",
    "release-json:security": "f07cd03df12c887532c69b9cc8c0f616c00cb337a30ebcbcbc212fab61f99155",
    "security": "82047c130d59742d841ae2bc3340365934974cca42ab12b2920d515b1425fc1e",
    "workflows": "94b843d83e2ae7a5dafb66da9a5d34d3671ac2d798209f901bb058e7d88fc502"
   },
   "status": "judged",
   "text": "6885dd578efd5d54e93f651f32d57ddd1822f7d77dff4f67e7fedd817e19ad95"
  },
  "9.1": {
   "parts": {
    "readme:commands": "2a2904aa0b0a4e4463dca467cf5a112dfd3c01b58555e0f9b7cb19e897846e96",
    "usage": "41b067a3ee03ec434209de74f4a2a9e73edb8daab2c74da0a15deee5d85f702f"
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
    "readme:commands": "2a2904aa0b0a4e4463dca467cf5a112dfd3c01b58555e0f9b7cb19e897846e96",
    "usage": "41b067a3ee03ec434209de74f4a2a9e73edb8daab2c74da0a15deee5d85f702f"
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
    "readme:commands": "2a2904aa0b0a4e4463dca467cf5a112dfd3c01b58555e0f9b7cb19e897846e96",
    "usage": "41b067a3ee03ec434209de74f4a2a9e73edb8daab2c74da0a15deee5d85f702f"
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
    "lock:related": "397ceef7e2eff6f087c07f43d694c48004c6c55c822ee170917bcbc47f939819",
    "readme:related": "eba05ae7dd92c08d5f361b3dad46fd2a13b20288ac7cc6bbe421bb5110b02dee"
   },
   "status": "judged",
   "text": "1e7dea5f62a02feebee889e972d98a4aca988963d4452a5e8a1792c82b834ca6"
  }
 },
 "version": 1
}
```
