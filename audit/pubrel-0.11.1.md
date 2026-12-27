---
package: pubrel
version: 0.11.1
standard: 45390b67d5e4cbf27491f4de7ea4a2ca013482e4ebc474978fd5a1d49c65e163
blocking: 0
date: 2026-12-27
auditor: pubrules audit prepare (pubrules 0.77.0)
commit: 9a6deb75e2dee506a4cf5ef6fece8f0431559a50
last-release: v0.11.0
---

# Quality audit: pubrel 0.11.1

Prepared by `pubrules audit prepare` at `9a6deb7`, against the Rust crate standard named above. pubrel is a command-line tool (binary only): section 9 applies. 0.11.1 is the version to release (`pubrel next --package pubrel`), after `v0.11.0`.

Every rule a machine can decide is decided below, each finding with its file and line. 12 rule(s) that need judgement were judged for #205 and #211 and are under "Judged rules"; 1 more carries its verdict from 0.11.0, whose report judged it, since nothing it depends on has changed. The auditor line names the tool that prepared the report; the verdicts were written by Claude (Opus 5.6), who also wrote #211, from the diff since v0.11.0, the test runs and clippy, for David to accept with the release. This file should be committed with the release's changes.

## Blocks a release

None.

## Falls short of the standard

1. **§4.1 fuzz targets** (`src/published.rs:136`). `read_object` reads outside input and no fuzz target reaches it, as far as calls can be followed, as at v0.11.0.
2. **§3.4 what tests cover** (`src/order.rs:213`, `src/order.rs:226`, `src/security.rs:524`). Three unit tests have no `// covers:` comment, as at v0.11.0: `packages_with_no_order_between_them_keep_release_json_order`, `a_cycle_is_refused` and `a_result_is_read_from_stdout_and_warnings_on_stderr_are_ignored`. Not blocking.

## Worth considering

3. **§9.8 Related crates** (`README.md:657`). crates.io has `release-plz` 0.5.1 as of 2026-12-27; the row says 0.3.170: re-check the row at 0.5.1.
4. **§9.8 Related crates** (`README.md:658`). crates.io has `knope` 0.24.0 as of 2026-12-27; the row says 0.23.0: re-check the row at 0.24.0.
5. **§9.8 Related crates** (`README.md:659`). crates.io has `cargo-release` 1.1.7 as of 2026-12-27; the row says 1.1.6: re-check the row at 1.1.7.
6. **§9.8 Related crates** (`README.md:665`). crates.io has `cargo-semver-checks` 0.52.0 as of 2026-12-27; the row says 0.51.0: re-check the row at 0.52.0.
7. **§9.8 Related crates** (`README.md:666`). the row for `publet-core` says 0.3.0; Cargo.lock has 0.3.1: re-check the claim at that version.
8. **§9.8 Related crates** (`README.md:666`). crates.io has `publet-core` 0.3.1 as of 2026-12-27; the row says 0.3.0: re-check the row at 0.3.1.
9. **§9.8 Related crates** (`README.md:668`). crates.io has `toml_edit` 0.25.22+spec-1.1.0 as of 2026-12-27; the row says 0.22: re-check the row at 0.25.22+spec-1.1.0.
10. **§3.2 property tests** (`Cargo.toml`). proptest is not a dev-dependency.
11. **§9.2 module docs**. 84 private items have no docs (`clippy::missing_docs_in_private_items`); 53 at v0.11.0.
12. **§9.8 Related crates** (`README.md:615`). the row for `publet-core` says 0.3.0; Cargo.lock has 0.3.1: re-check the claim at that version (carried from 0.11.0).
13. **§3.3 oracles** (`src/version.rs`). `version::next` is checked only against hand-written expected versions; `semver::VersionReq` could serve as an oracle for compatible bumps. Under the RS-TEST-01 exception. Carried forward from 0.11.0, finding 12.
14. **§10.1 writing**. The machine lists the sentences that join two ideas with a semicolon. `set_versions`'s doc (`src/main.rs`) still carries three ideas, and the README's withdraw paragraph joins two. Carried forward from 0.11.0, finding 13.
15. **§9.2 docs** (`src/unfinished.rs`). `open_releases` and `claim` still describe the branch name before #160. Carried forward from 0.11.0, finding 14.
16. **§9.4 scenarios** (`tests/features/verify.feature`, `tests/features/multi.feature`). One scenario needs `pub` 0.6 with no precondition saying so, and no scenario shows that `ready` reads a shortened release's `Release tags:` line. Carried forward from 0.11.0, finding 15.

## Judged rules

<!-- rule 3.2 judged -->
### §3.2 Property tests

Verdict: falls short, finding 10 (carried). Since v0.11.0 two changes touch the package: rule ids on the release and key scenarios (#205), and `pubrel propose` with `add --answers` (#211: `src/propose.rs`, `src/proposal.rs`, `record::origin` and `write_change`). `propose` has a real invariant over many inputs: a crate whose own code moved is always asked about, whatever lines its interface lost or gained. The new fuzz target asserts it, over any names. proptest is still not a dev-dependency. Not blocking.
<!-- /rule -->

<!-- rule 3.3 judged -->
### §3.3 Oracles

Verdict: worth considering, finding 13 (carried). Since v0.11.0 two changes touch the package: rule ids on the release and key scenarios (#205), and `pubrel propose` with `add --answers` (#211: `src/propose.rs`, `src/proposal.rs`, `record::origin` and `write_change`). No other crate works out change notes from pubdep's answer. How far a public API moved is checked against `cargo-semver-checks` when `propose` runs, not in the tests, where a stand-in answers for it. `version.rs` has not changed, so RS-TEST-01's exception still covers `version::next`.
<!-- /rule -->

<!-- rule 3.4 judged -->
### §3.4 Every test says what it covers

Verdict: falls short, finding 2: three older tests have no `// covers:` comment. Since v0.11.0 two changes touch the package: rule ids on the release and key scenarios (#205), and `pubrel propose` with `add --answers` (#211: `src/propose.rs`, `src/proposal.rs`, `record::origin` and `write_change`). Seven unit tests come with `src/propose.rs`, and each names the functions it calls: `item` (through which `path` and `past_generics` run), `manifest_keys`, `inherited`, `quiet_path`, `left_out`, `outside` and `asked`. That makes 69 `// covers:` comments on 72 unit tests. `propose::read`, `propose::propose` and `src/proposal.rs` are covered by the scenarios in `tests/features/propose.feature`, as section 9 allows.
<!-- /rule -->

<!-- rule 5.5 judged -->
### §5.5 The README is short and different from the crate docs

Verdict: met. Since v0.11.0 two changes touch the package: rule ids on the release and key scenarios (#205), and `pubrel propose` with `add --answers` (#211: `src/propose.rs`, `src/proposal.rs`, `record::origin` and `write_change`). The README gains the section "Calculated changes", two rows in its command table and a line on fuzzing. It still has its Documentation line, Usage, an example, Minimum Rust version and Security, and stays different from the crate docs, which docs.rs does not render for a program.
<!-- /rule -->

<!-- rule 7.1 judged -->
### §7.1 `SECURITY.md`

Verdict: met. Since v0.11.0 two changes touch the package: rule ids on the release and key scenarios (#205), and `pubrel propose` with `add --answers` (#211: `src/propose.rs`, `src/proposal.rs`, `record::origin` and `write_change`). SECURITY.md says that what `propose` reads of a branch is fuzzed, which `fuzz/fuzz_targets/propose.rs` does. The checks it lists run in ci.yml as the machine found. 0.11.0's one limit stands: the package publet's objects are not fuzzed (finding 1), and SECURITY.md says so. Runtime dependencies are the same.
<!-- /rule -->

<!-- rule 9.1 judged -->
### §9.1 Its documentation is its README and its `--help`

Verdict: met. Since v0.11.0 two changes touch the package: rule ids on the release and key scenarios (#205), and `pubrel propose` with `add --answers` (#211: `src/propose.rs`, `src/proposal.rs`, `record::origin` and `write_change`). `--help` and the README's command table both name `propose BASE [--write] [--json]` and `add --answers`, and say the same of them. The section "Calculated changes" shows the command, its output and what each kind of change becomes. Its table was read against `src/propose.rs` and agrees.
<!-- /rule -->

<!-- rule 9.2 judged -->
### §9.2 Module docs still matter

Verdict: worth considering, findings 11 and 15. Since v0.11.0 two changes touch the package: rule ids on the release and key scenarios (#205), and `pubrel propose` with `add --answers` (#211: `src/propose.rs`, `src/proposal.rs`, `record::origin` and `write_change`). Both new modules begin with what they do and why, and their split: `propose.rs` runs nothing and `proposal.rs` runs the tools. Every `pub` item has docs. The count of undocumented private items rises from 53 to 84. The new ones are mostly short helpers, such as one function for each kind of question. Finding 14 still holds, as `src/unfinished.rs` has not changed.
<!-- /rule -->

<!-- rule 9.3 judged -->
### §9.3 Its versioned interface is what users depend on

Verdict: met. Since v0.11.0 two changes touch the package: rule ids on the release and key scenarios (#205), and `pubrel propose` with `add --answers` (#211: `src/propose.rs`, `src/proposal.rs`, `record::origin` and `write_change`). One command and two flags are added, and none is removed or changed: `add` without `--answers` writes the same file as before. The files of `unreleased/` may now hold `answers` and `calculated`, which `next`, `check` and `prepare` don't read. The change is recorded as `added`, which below 1.0 makes 0.11.1.
<!-- /rule -->

<!-- rule 9.4 judged -->
### §9.4 Its behaviour is tested end to end

Verdict: met, with finding 16 (carried). Since v0.11.0 two changes touch the package: rule ids on the release and key scenarios (#205), and `pubrel propose` with `add --answers` (#211: `src/propose.rs`, `src/proposal.rs`, `record::origin` and `write_change`). `propose.feature` runs the built program in 44 scenarios, with stand-ins for pubdep and cargo-semver-checks that answer in their words. The whole suite passes: 219 scenarios. The other changed features only gained rule ids and scenarios for retired keys. The real pubdep 0.2.1 and cargo-semver-checks were run by hand on publet, as #211 says, and not in the suite.
<!-- /rule -->

<!-- rule 9.5 judged -->
### §9.5 Its usage text is documentation

Verdict: met. Since v0.11.0 two changes touch the package: rule ids on the release and key scenarios (#205), and `pubrel propose` with `add --answers` (#211: `src/propose.rs`, `src/proposal.rs`, `record::origin` and `write_change`). `pubrel --help` exits 0 and prints 54 lines to stdout and nothing to stderr. The new lines say what `propose` does, what `--write` does, and that it needs pubdep and reads cargo packages only. The code agrees.
<!-- /rule -->

<!-- rule 9.7 judged -->
### §9.7 `// covers:` comments

Verdict: met. Seven `// covers:` comments are added (69 now), each naming private items by module path, such as `propose::left_out`. There is no `TESTING.md` or doc-coverage guard, and a binary needs neither.
<!-- /rule -->

<!-- rule 10.1 judged -->
### §10.1 Writing

Verdict: worth considering, finding 14 (carried). Since v0.11.0 two changes touch the package: rule ids on the release and key scenarios (#205), and `pubrel propose` with `add --answers` (#211: `src/propose.rs`, `src/proposal.rs`, `record::origin` and `write_change`). The new docs, README section and messages say what is asked and why, name commands and files exactly, and describe nothing planned as done. No new sentence of the README joins two ideas with a semicolon. The others the machine lists are as at v0.11.0.
<!-- /rule -->

## Carried from 0.11.0

<!-- rule 9.8 carried -->
### §9.8 Related tools (carried from 0.11.0)

Verdict: worth considering, findings 3 to 9 and 12.

Neither the rule's words nor what it depends on (`readme:related`, `lock:related`) changed since 0.11.0, whose report (`audit/pubrel-0.11.0.md`) gives the reasons.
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
| `cargo clippy -p pubrel -- -W clippy::missing_docs_in_private_items` | 84 undocumented private item(s) |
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
 "commit": "9a6deb75e2dee506a4cf5ef6fece8f0431559a50",
 "files": {
  "each:docs": {
   "README.md": "96d35358af705cff00a5b137c56438592f2420c086d3c109801de042cb78d57b",
   "SECURITY.md": "f9273947e8a655fa5a386242d71c8a57f624076b10fb9dcb83c7a4ddb2571a59"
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
   "tests/features/prepare.feature": "29da4882f7c13f6b9cfba3038ae54ce04c92f80362655fa05fa26a2fe7567d31",
   "tests/features/propose.feature": "7613e7d4183fc75e2fc9af7a127a2838763514549c0d6302fb2603fb01a927c1",
   "tests/features/publish.feature": "7b5a052cfb495fc5e1fdf31303d8531d17079a2f11a08de18d619b00da3241ef",
   "tests/features/ready.feature": "72380b842ca8e11cb8bb1e7a5d7dcc7b0f8e78299a6342a87747be1818fd0146",
   "tests/features/security.feature": "18601e2dc2d122b83538d4d20d12d44e2f9d80c5f4a72eddcd4d86a53eec50a9",
   "tests/features/summary.feature": "134cbf5f4eba46830c9d81a6a9dbb938a2ebcedc5b673eba73c4b16a262cc1ae",
   "tests/features/tag.feature": "1f5599afef28dda54081623885b458486e0227407fba1ca3ec541f3abd71f81b",
   "tests/features/unfinished.feature": "c8a354c4d5f81ca4e7ae62239ed06466e2207792c8bdaf3d71557e3d395d0960",
   "tests/features/verify.feature": "ad0075d0a491b6757d00f168fbd835a6c8f07537f3d67d4d62ea6bb91feb8ef5",
   "tests/features/withdraw.feature": "2f03091063d3c8211cde033bf6a74bbed79c80331ee51bec7275edda50213657",
   "tests/features/workspace-pins.feature": "5c8c47e222ce37e1af4d15243aa3cac3b5fc9aafce4d5c7f9e16d80584728697"
  },
  "each:sources": {
   "src/api.rs": "174d716591dd0e5decb619949578d88289dd413df5e2dfd78bceeeab33d375dd",
   "src/jsdelivr.rs": "36d518694f0128c76a894da4bca5a873a2fff39d340557f35b18958726bbb0eb",
   "src/main.rs": "3ebf5f0f1b47b5ba7f8f593be8b61f59ff392ceb9290417e6e27086d7f5322ff",
   "src/manifest.rs": "ccdd7e2353b20c0607fb4acd5efee7048fd77aa783e3c8bfa15b194e5ee0d87a",
   "src/order.rs": "c1637b740efca8f6632769546fcdf80b4e6195f7c4fa872d0b879531357c38e8",
   "src/proposal.rs": "dda72fa001baaebecfddd951482337218f5f2f3bdede8d7909eedb0fada039fd",
   "src/propose.rs": "b20000679b62d8029ee361e9f92ffa09f31082168b39123bb636c4b66e363cd1",
   "src/published.rs": "cd3e187283f3e62fe9428ce658911c1c0f553af81c452620049efe618d1619f4",
   "src/ready.rs": "f3fcc3ff6b0ac05d8d7d1037de31d128f212eb7c4cadd7f5fea8e4eb3fac9395",
   "src/record.rs": "4709b4d1a6a876916fc4e436578f7a636604018088192203d24353bf3574ff83",
   "src/security.rs": "cba660b035c439d5550c81aa8d3ad198db4665a6459eed64ca0d8c237b04cc48",
   "src/unfinished.rs": "065a2c8ddfc05bcb20704ea32493ac98760e37951ae48e105b06f2e939e65776",
   "src/version.rs": "86ab6689c0701ce13cf7238cda1d6853c97f84a64898ff2d50411cea7043ec0d",
   "src/withdraw.rs": "eebf874968fb100a5bf32bf68faa6e68026a2c4a103e8784d294277b3f66b092"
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
    "tests": "5372b4ff8fd19dccbb3d716114a62fbc0cafbbbedfb8ba584e3c63bd33478677"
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
    "readme": "96d35358af705cff00a5b137c56438592f2420c086d3c109801de042cb78d57b"
   },
   "status": "judged",
   "text": "bcc459163f8cd1d3eb1351cd664a8eda29d5cb1b0603ea5066da3f1ab7b97f98"
  },
  "7.1": {
   "parts": {
    "manifest:dependencies": "dfc2bb4deaee4352d581edae7c72d6462cd8a5d4d171c98eaec6c7af67c0022a",
    "release-json:security": "f07cd03df12c887532c69b9cc8c0f616c00cb337a30ebcbcbc212fab61f99155",
    "security": "96b9d0923f19b89493f5fd87e82445c69fe4c9733afc3367e64835ac80ed650d",
    "workflows": "0ad516375ba5c1193040e1c22c57f72e81d138cd5ed52fa90c4090128548dfec"
   },
   "status": "judged",
   "text": "6885dd578efd5d54e93f651f32d57ddd1822f7d77dff4f67e7fedd817e19ad95"
  },
  "9.1": {
   "parts": {
    "readme:commands": "0fadab4a88f76a3956180fed5ba2e72bf4bf26522fdfdfb6e4b427412af14f8e",
    "usage": "fff9c142646b6f97d8139a06701ca1ed5dea4ee88915f392a4a82e8911480357"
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
    "readme:commands": "0fadab4a88f76a3956180fed5ba2e72bf4bf26522fdfdfb6e4b427412af14f8e",
    "usage": "fff9c142646b6f97d8139a06701ca1ed5dea4ee88915f392a4a82e8911480357"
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
    "readme:commands": "0fadab4a88f76a3956180fed5ba2e72bf4bf26522fdfdfb6e4b427412af14f8e",
    "usage": "fff9c142646b6f97d8139a06701ca1ed5dea4ee88915f392a4a82e8911480357"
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
   "judged_in": "0.11.0",
   "parts": {
    "lock:related": "a8d6e079de6d84507159cfd578b61764e2018250a6ffaa63c6b14eecdda81718",
    "readme:related": "0fca693474b0c85e5048137e78cc9d0060e1c0b2c51d83cd1e56263285cb15a4"
   },
   "status": "carried",
   "text": "1e7dea5f62a02feebee889e972d98a4aca988963d4452a5e8a1792c82b834ca6"
  }
 },
 "version": 1
}
```
