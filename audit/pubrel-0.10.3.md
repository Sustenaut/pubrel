---
package: pubrel
version: 0.10.3
standard: 45390b67d5e4cbf27491f4de7ea4a2ca013482e4ebc474978fd5a1d49c65e163
blocking: 0
date: 2026-12-23
auditor: pubrules audit prepare (pubrules 0.67.0), judged in Claude Code
commit: dd34e662ea406677a4dfe58b11f44cf94fd8125c
last-release: v0.10.2
---

# Quality audit: pubrel 0.10.3

Prepared by `pubrules audit prepare` at `9a3d29f` plus uncommitted changes, against the Rust crate standard named above. pubrel is a command-line tool (binary only): section 9 applies. 0.10.3 is the version to release (`pubrel next --package pubrel`), after `v0.10.2`.

Every rule a machine can decide is decided below, each finding with its file and line. 8 rule(s) that need judgement were judged for #187 and are under "Judged rules"; 5 more carry their verdict from 0.10.2, whose report judged them, since nothing they depend on has changed. `pubrules audit --check` refuses this report while any mark remains: a person judges each rule, writes the verdict in the rule's block in place of the mark (keeping its `<!-- rule -->` lines, so the next release can carry it), moves what they find into the sections above with `blocking` counted again. `pubrules audit draft --package pubrel` drafts those verdicts for that review. This file should be committed with the release's changes.

## Blocks a release

None.

## Falls short of the standard

1. **§4.1 fuzz targets** (`src/published.rs:136`). `read_object` reads outside input and no fuzz target reaches it, as far as calls can be followed, as at v0.10.2.

## Worth considering

2. **§9.8 Related crates** (`README.md:604`). crates.io has `release-plz` 0.5.0 as of 2026-12-23; the row says 0.3.170: re-check the row at 0.5.0.
3. **§9.8 Related crates** (`README.md:605`). crates.io has `knope` 0.24.0 as of 2026-12-23; the row says 0.23.0: re-check the row at 0.24.0.
4. **§9.8 Related crates** (`README.md:606`). crates.io has `cargo-release` 1.1.7 as of 2026-12-23; the row says 1.1.6: re-check the row at 1.1.7.
5. **§9.8 Related crates** (`README.md:612`). crates.io has `cargo-semver-checks` 0.52.0 as of 2026-12-23; the row says 0.51.0: re-check the row at 0.52.0.
6. **§9.8 Related crates** (`README.md:613`). crates.io has `publet-core` 0.3.1 as of 2026-12-23; the row says 0.3.0: re-check the row at 0.3.1.
7. **§9.8 Related crates** (`README.md:615`). crates.io has `toml_edit` 0.25.22+spec-1.1.0 as of 2026-12-23; the row says 0.22: re-check the row at 0.25.22+spec-1.1.0.
8. **§3.2 property tests** (`Cargo.toml`). proptest is not a dev-dependency.
9. **§9.2 module docs**. 53 private items have no docs (`clippy::missing_docs_in_private_items`); the first are under Needs review.
10. **§3.3 oracles** (`src/version.rs`). `version::next` is checked only against hand-written expected versions; `semver::VersionReq` could serve as an oracle for compatible bumps. Under the RS-TEST-01 exception. Carried forward from 0.10.1, finding 11 (carried from 0.10.2).
11. **§9.8 Related tools** (`README.md:615`). The row names `toml_edit` 0.22, which `Cargo.lock` holds, and says why pubrel stays there. Its "0.25.21 is out (crates.io, 2026-12-16)" is a patch behind: crates.io has 0.25.22+spec-1.1.0. The reason still holds. The date and version could be brought up to date when the row is next touched. Carried forward from 0.9.7, finding 9 (carried from 0.10.0) (carried from 0.10.1) (carried from 0.10.2).

12. **§7.1 `SECURITY.md`.** It does not mention `pubrel publish`'s refusals; `require-approver` names an approver and does not prove an approval; and what the `release.json` comparison covers is stated only in the code. Carried forward from 0.10.2, finding 9.
13. **§10.1 writing**. The machine lists the sentences that join two ideas with a semicolon. `set_versions`'s doc (`src/main.rs:1468-1473`) still carries three ideas. Carried forward from 0.10.2, finding 12.
14. **§9.2 docs** (`src/unfinished.rs`). `open_releases` and `claim` still describe the branch name before #160. Carried forward from 0.10.2, finding 13.
15. **§9.4 scenarios** (`tests/features/verify.feature`, `tests/features/multi.feature`). One scenario needs `pub` 0.6 with no precondition saying so, and no scenario shows that `ready` reads a shortened release's `Release tags:` line. Carried forward from 0.10.2, finding 14.

## Judged rules

<!-- rule 3.2 judged -->
### §3.2 Property tests

Verdict: falls short, finding 8 (0.10.2's finding 7, carried). Since v0.10.2 one pull request changes the package's code: #187, which admits pub 0.8 (`record::PUB_REQUIRED` becomes `>=0.1.0, <0.9.0`), and changes the doc of `require_pub`, its refusal message and the README's install line to name 0.8 and publet v0.8.0. The `PUB_REQUIRED` unit test admits 0.8.0 and 0.8.9 and refuses 0.9.0. No other code changes. The changed range is a `semver::VersionReq` checked by examples at its edges (0.0.9, 0.1.0, 0.8.9, 0.9.0), which is what a range needs. proptest is still not a dev-dependency, as before. Not blocking.

<!-- /rule -->

<!-- rule 3.4 judged -->
### §3.4 Every test says what it covers

Verdict: met. Since v0.10.2 one pull request changes the package's code: #187, which admits pub 0.8 (`record::PUB_REQUIRED` becomes `>=0.1.0, <0.9.0`), and changes the doc of `require_pub`, its refusal message and the README's install line to name 0.8 and publet v0.8.0. The `PUB_REQUIRED` unit test admits 0.8.0 and 0.8.9 and refuses 0.9.0. No other code changes. The one changed test keeps `// covers: record::PUB_REQUIRED` (`src/record.rs`), and its body checks only that range, now including 0.8.0 and 0.8.9 as admitted and 0.9.0 as refused. With the range put back to `<0.8.0`, the test fails on 0.8.0. The other comments are unchanged since 0.10.2, whose verdict read them.

<!-- /rule -->

<!-- rule 5.5 judged -->
### §5.5 The README is short and different from the crate docs

Verdict: met. Since v0.10.2 one pull request changes the package's code: #187, which admits pub 0.8 (`record::PUB_REQUIRED` becomes `>=0.1.0, <0.9.0`), and changes the doc of `require_pub`, its refusal message and the README's install line to name 0.8 and publet v0.8.0. The `PUB_REQUIRED` unit test admits 0.8.0 and 0.8.9 and refuses 0.9.0. No other code changes. The README's one change is the install paragraph (`pubrel prepare` drives `pub` 0.1 to 0.8, and the install command names `--tag v0.8.0`). It still has its Documentation line, Usage, an example, Minimum Rust version and Security.

<!-- /rule -->

<!-- rule 7.1 judged -->
### §7.1 `SECURITY.md`

Verdict: met, with finding 12 (0.10.2's finding 9, carried). Since v0.10.2 one pull request changes the package's code: #187, which admits pub 0.8 (`record::PUB_REQUIRED` becomes `>=0.1.0, <0.9.0`), and changes the doc of `require_pub`, its refusal message and the README's install line to name 0.8 and publet v0.8.0. The `PUB_REQUIRED` unit test admits 0.8.0 and 0.8.9 and refuses 0.9.0. No other code changes. SECURITY.md does not change, and nothing the checks it lists depend on changes. Admitting pub 0.8 changes no signature check: `check`, `tag` and the release notes verify signatures in-process with `publet-core`, not through `pub`. 0.10.2's finding 9 still holds.

<!-- /rule -->

<!-- rule 9.2 judged -->
### §9.2 Module docs still matter

Verdict: worth considering, findings 9 and 14. Since v0.10.2 one pull request changes the package's code: #187, which admits pub 0.8 (`record::PUB_REQUIRED` becomes `>=0.1.0, <0.9.0`), and changes the doc of `require_pub`, its refusal message and the README's install line to name 0.8 and publet v0.8.0. The `PUB_REQUIRED` unit test admits 0.8.0 and 0.8.9 and refuses 0.9.0. No other code changes. `require_pub`'s doc now says what pub 0.8.0 adds, that CI runs the suite against pub 0.7.0 (its tools pin, publet tag `pub-verify-v0.6.2`), and that 0.8 is admitted on a laptop run of the suite against the released pub 0.8.0. That is true of this pull request's checks. `cargo clippy -p pubrel -- -W clippy::missing_docs_in_private_items` still counts 53. Finding 14 (0.10.2's finding 13, `unfinished::open_releases` and `claim`) still holds.

<!-- /rule -->

<!-- rule 9.4 judged -->
### §9.4 Its behaviour is tested end to end

Verdict: met, with finding 15 (0.10.2's finding 14, carried). Since v0.10.2 one pull request changes the package's code: #187, which admits pub 0.8 (`record::PUB_REQUIRED` becomes `>=0.1.0, <0.9.0`), and changes the doc of `require_pub`, its refusal message and the README's install line to name 0.8 and publet v0.8.0. The `PUB_REQUIRED` unit test admits 0.8.0 and 0.8.9 and refuses 0.9.0. No other code changes. The functional suite runs the built binary against the `pub` on `PUB_BIN_DIR`. Run against the released pub 0.8.0, it passes 166 of 166, and the unit tests 65 of 65. CI runs it against pub 0.7.0, as before. No scenario changes. A follow-up moves CI's pub pin to v0.8.0.

<!-- /rule -->

<!-- rule 9.7 judged -->
### §9.7 `// covers:` comments

Verdict: met. The one changed test keeps its comment naming `record::PUB_REQUIRED` by module path. No comment is added or removed. There is no `TESTING.md` or doc-coverage guard, and a binary needs neither.

<!-- /rule -->

<!-- rule 10.1 judged -->
### §10.1 Writing

Verdict: worth considering, finding 13 (0.10.2's finding 12, carried). Since v0.10.2 one pull request changes the package's code: #187, which admits pub 0.8 (`record::PUB_REQUIRED` becomes `>=0.1.0, <0.9.0`), and changes the doc of `require_pub`, its refusal message and the README's install line to name 0.8 and publet v0.8.0. The `PUB_REQUIRED` unit test admits 0.8.0 and 0.8.9 and refuses 0.9.0. No other code changes. The README sentence and the refusal message name the versions and the tag exactly. `require_pub`'s doc keeps the one long sentence it had at v0.10.2, which lists what each pub release changed; #187 adds a clause for 0.8.0 to it and two plain sentences after it. That sentence was already among the machine's list. The other semicolons are as at v0.10.2.

<!-- /rule -->

## Carried from 0.10.2

<!-- rule 3.3 carried -->
### §3.3 Oracles (carried from 0.10.2)

Verdict: worth considering, finding 11 (0.10.1's finding 11, carried). Since v0.10.1 one pull request changes the package's code: #167, which makes `check`, `tag` and the release notes read the release record the corpus lock names (`record::current_release`), refuses a lineage claim that supersedes more than one claim (`record::lineage`), and refuses two lineage claims of one version unless one is the locked claim (`record::one_per_version`). #169 bumps pubrules to 0.65.1 and touches no code The nightly #168 moves GitHub Actions versions. Which claim is a release's own record is pubrel's reading of its publet records, and no other crate implements it. No oracle is in the tests. RS-TEST-01's exception still covers `version::next`.

**Judged again after `7b35a95`, for #170 (part 1).** Still worth considering, finding 11. The new step "the workspace has a Cargo.lock" (`tests/steps/test_pubrel.py:345-350`) runs `cargo generate-lockfile --offline`, and each new scenario asserts the version `Cargo.lock` records after `pubrel` runs `cargo update`. So Cargo's resolver, not pubrel, decides that the moved pin resolves. That is an end-to-end check rather than an oracle compared with pubrel's results, and `Cargo.toml` gains no dev-dependency. Finding 11 is about `version::next`, which the commit does not touch.

Neither the rule's words nor what it depends on (`manifest:dev-dependencies`, `tests`) changed since 0.10.2.
<!-- /rule -->

<!-- rule 9.1 carried -->
### §9.1 Its documentation is its README and its `--help` (carried from 0.10.2)

Verdict: met. `--help` is byte for byte the same as at v0.10.1: 12 commands and 13 flags, each named in the README. The README's one change, in the `check BASE` row, says what `check` now reads and agrees with the code (`record::current_release`).

Neither the rule's words nor what it depends on (`usage`, `readme:commands`) changed since 0.10.2.
<!-- /rule -->

<!-- rule 9.3 carried -->
### §9.3 Its versioned interface is what users depend on (carried from 0.10.2)

Verdict: met. The usage text is byte for byte the same as at v0.10.1. No command, flag, exit code or file read changes. `check` and `tag` now refuse a release branch whose corpus holds a second release record of the released version, or a release claim with two `supersedes` edges. pubrel itself never writes either, so a release cut by `pubrel prepare` passes as before. The change is recorded as `fixed`, and that makes 0.10.2 right.

Neither the rule's words nor what it depends on (`usage`, `readme:commands`) changed since 0.10.2.
<!-- /rule -->

<!-- rule 9.5 carried -->
### §9.5 Its usage text is documentation (carried from 0.10.2)

Verdict: met. `pubrel --help` exits 0 and prints 47 lines to stdout and nothing to stderr, the same text as at v0.10.1.

Neither the rule's words nor what it depends on (`usage`, `readme:commands`) changed since 0.10.2.
<!-- /rule -->

<!-- rule 9.8 carried -->
### §9.8 Related tools (carried from 0.10.2, as judged for 0.9.5)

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

Neither the rule's words nor what it depends on (`readme:related`, `lock:related`) changed since 0.10.2.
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
| crates.io: the newest release of each Related crates row | 8 asked: 6 newer |
| `cargo publish --dry-run --locked -p pubrel` (with --allow-dirty: the tree has uncommitted changes) | pass |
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
 "commit": "dd34e662ea406677a4dfe58b11f44cf94fd8125c",
 "files": {
  "each:docs": {
   "README.md": "b7b4f48ce6e261d1e3eada1a8d0a3f3503691113396a57c8e162e54a36f4446b",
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
   "src/record.rs": "50772e8bc31b629a683e31c513a734619f24bc31491737ee37f354b3cc6f213b",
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
   "judged_in": "0.10.2",
   "parts": {
    "manifest:dev-dependencies": "de602b621975225ce108f16075ceaba8cefc28f08125acdc115e36aa3479ebbb",
    "tests": "7a2ebc16007be79f9be7c9ec1bd4efd4ca5fd483134a11e65a776cc1100cd339"
   },
   "status": "carried",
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
    "readme": "b7b4f48ce6e261d1e3eada1a8d0a3f3503691113396a57c8e162e54a36f4446b"
   },
   "status": "judged",
   "text": "bcc459163f8cd1d3eb1351cd664a8eda29d5cb1b0603ea5066da3f1ab7b97f98"
  },
  "7.1": {
   "parts": {
    "manifest:dependencies": "dfc2bb4deaee4352d581edae7c72d6462cd8a5d4d171c98eaec6c7af67c0022a",
    "release-json:security": "f07cd03df12c887532c69b9cc8c0f616c00cb337a30ebcbcbc212fab61f99155",
    "security": "2b137fb1bb06df5bc78261323a62901e1d4982251ee8782242a15772f5a71caa",
    "workflows": "7e55c01336f17e9d904e6d098a26164367946f1d0f6c4f3409056f464b979bc5"
   },
   "status": "judged",
   "text": "6885dd578efd5d54e93f651f32d57ddd1822f7d77dff4f67e7fedd817e19ad95"
  },
  "9.1": {
   "judged_in": "0.10.2",
   "parts": {
    "readme:commands": "b5fd6ac6a1899a4e822a08c368bbd8e4cd2ca2b1c60425a680369f810bfc698f",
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
   "judged_in": "0.10.2",
   "parts": {
    "readme:commands": "b5fd6ac6a1899a4e822a08c368bbd8e4cd2ca2b1c60425a680369f810bfc698f",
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
   "judged_in": "0.10.2",
   "parts": {
    "readme:commands": "b5fd6ac6a1899a4e822a08c368bbd8e4cd2ca2b1c60425a680369f810bfc698f",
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
