---
package: pubrel
version: 0.11.2
standard: 45390b67d5e4cbf27491f4de7ea4a2ca013482e4ebc474978fd5a1d49c65e163
blocking: 0
date: 2026-12-27
auditor: pubrules audit prepare (pubrules 0.77.0)
commit: 94febed5e5faa4a8bed6d78813ad88aa2ec89cbd
last-release: v0.11.1
---

# Quality audit: pubrel 0.11.2

Prepared by `pubrules audit prepare` at `94febed`, against the Rust crate standard named above. pubrel is a command-line tool (binary only): section 9 applies. 0.11.2 is the version to release (`pubrel next --package pubrel`), after `v0.11.1`.

Every rule a machine can decide is decided below, each finding with its file and line. 11 rule(s) that need judgement were judged for #214 and #215 and are under "Judged rules"; 2 more carry their verdict from 0.11.1, whose report judged or carried them, since nothing they depend on has changed. The auditor line names the tool that prepared the report; the verdicts were written by Claude (Opus 5.6), who also wrote #214 and #215, from the diff since v0.11.1, the test runs and clippy, for David to accept with the release. This file should be committed with the release's changes.

## Blocks a release

None.

## Falls short of the standard

1. **§4.1 fuzz targets** (`src/published.rs:136`). `read_object` reads outside input and no fuzz target reaches it, as far as calls can be followed, as at v0.11.1.

## Worth considering

2. **§9.8 Related crates** (`README.md:669`). crates.io has `release-plz` 0.5.1 as of 2026-12-27; the row says 0.3.170: re-check the row at 0.5.1.
3. **§9.8 Related crates** (`README.md:670`). crates.io has `knope` 0.24.0 as of 2026-12-27; the row says 0.23.0: re-check the row at 0.24.0.
4. **§9.8 Related crates** (`README.md:671`). crates.io has `cargo-release` 1.1.7 as of 2026-12-27; the row says 1.1.6: re-check the row at 1.1.7.
5. **§9.8 Related crates** (`README.md:677`). crates.io has `cargo-semver-checks` 0.52.0 as of 2026-12-27; the row says 0.51.0: re-check the row at 0.52.0.
6. **§9.8 Related crates** (`README.md:678`). the row for `publet-core` says 0.3.0; Cargo.lock has 0.3.1: re-check the claim at that version.
7. **§9.8 Related crates** (`README.md:678`). crates.io has `publet-core` 0.3.1 as of 2026-12-27; the row says 0.3.0: re-check the row at 0.3.1.
8. **§9.8 Related crates** (`README.md:680`). crates.io has `toml_edit` 0.25.22+spec-1.1.0 as of 2026-12-27; the row says 0.22: re-check the row at 0.25.22+spec-1.1.0.
9. **§3.2 property tests** (`Cargo.toml`). proptest is not a dev-dependency.
10. **§9.2 module docs**. 85 private items have no docs (`clippy::missing_docs_in_private_items`); 84 at v0.11.1.
11. **§9.8 Related crates**. Findings 2 to 8 were found at 0.11.0 or 0.11.1 already, and the rows have not been checked again since.
12. **§3.3 oracles** (`src/version.rs`). `version::next` is checked only against hand-written expected versions; `semver::VersionReq` could serve as an oracle for compatible bumps. Under the RS-TEST-01 exception. Carried forward from 0.11.1, finding 13.
13. **§10.1 writing**. The machine lists the sentences that join two ideas with a semicolon. `set_versions`'s doc (`src/main.rs`) still carries three ideas, and the README's withdraw paragraph joins two. Carried forward from 0.11.1, finding 14.
14. **§9.2 docs** (`src/unfinished.rs`). `open_releases` and `claim` still describe the branch name before #160. Carried forward from 0.11.1, finding 15.
15. **§9.4 scenarios** (`tests/features/verify.feature`, `tests/features/multi.feature`). One scenario needs `pub` 0.6 with no precondition saying so, and no scenario shows that `ready` reads a shortened release's `Release tags:` line. Carried forward from 0.11.1, finding 16.

## Judged rules

<!-- rule 3.2 judged -->
### §3.2 Property tests

Verdict: falls short, finding 9 (carried). Since v0.11.1 two changes touch the package: questions about what lies below several packages are printed once, with `add --package A,B` (#214), and `propose --links` (#215). `propose`'s invariant, that a crate whose own code moved is always asked about, is still asserted by the fuzz target over any names. The new functions turn pubdep's answer into words and have no invariant of that kind beyond it. proptest is still not a dev-dependency. Not blocking.
<!-- /rule -->

<!-- rule 3.3 judged -->
### §3.3 Oracles

Verdict: worth considering, finding 12 (carried). Since v0.11.1 two changes touch the package: questions about what lies below several packages are printed once, with `add --package A,B` (#214), and `propose --links` (#215). No other crate names the answers a rule was tested on. `version.rs` has not changed, so RS-TEST-01's exception still covers `version::next`.
<!-- /rule -->

<!-- rule 3.4 judged -->
### §3.4 Every test says what it covers

Verdict: met. Since v0.11.1 two changes touch the package: questions about what lies below several packages are printed once, with `add --package A,B` (#214), and `propose --links` (#215). The three older tests that 0.11.1's finding 2 named now say what they cover: `order::by_dependency` twice, and `security::shell` with `security::last_line`. Each was read against its test, which calls what it names. That makes 72 `// covers:` comments on 72 unit tests. No unit test was added: `propose::tested`, `propose::fault`, `propose::promised`, `proposal::own`, `proposal::shared` and `each` are covered by the scenarios in `tests/features/propose.feature` and `multi.feature`, as section 9 allows.
<!-- /rule -->

<!-- rule 5.5 judged -->
### §5.5 The README is short and different from the crate docs

Verdict: met. Since v0.11.1 two changes touch the package: questions about what lies below several packages are printed once, with `add --package A,B` (#214), and `propose --links` (#215). The README's section "Calculated changes" gains what `--links` says and how one answer is recorded for several packages. It keeps its Documentation line, Usage, an example, Minimum Rust version and Security.
<!-- /rule -->

<!-- rule 9.1 judged -->
### §9.1 Its documentation is its README and its `--help`

Verdict: met. Since v0.11.1 two changes touch the package: questions about what lies below several packages are printed once, with `add --package A,B` (#214), and `propose --links` (#215). `--help` and the README both name `--links` and `--package NAME,NAME` and say the same of them. The command table's row for `propose` leaves `--links` out, and the section it points to describes it. The README says that `--links` needs a pubdep that has `classify --links`. The newest pubdep released when this was written has not; with it, pubdep's own refusal is shown.
<!-- /rule -->

<!-- rule 9.2 judged -->
### §9.2 Module docs still matter

Verdict: worth considering, findings 10 and 14. Since v0.11.1 two changes touch the package: questions about what lies below several packages are printed once, with `add --package A,B` (#214), and `propose --links` (#215). The new functions and types have docs, but for `propose::word`, which is why the count of undocumented private items rises from 84 to 85. The split of the two modules is as it was: `propose.rs` runs nothing. Finding 14 still holds, as `src/unfinished.rs` has not changed.
<!-- /rule -->

<!-- rule 9.3 judged -->
### §9.3 Its versioned interface is what users depend on

Verdict: met. Since v0.11.1 two changes touch the package: questions about what lies below several packages are printed once, with `add --package A,B` (#214), and `propose --links` (#215). One flag is added and one takes more than it did: `add --package` accepts several names. `propose --json` gains the key `tested` for each question. No command, flag, key or exit code is removed or changed. What `propose` prints for a person is laid out otherwise, and the README now says that only output a program reads is an interface, and names `propose --json` and `ready --json` as such. Both changes are recorded as `added`, which below 1.0 makes 0.11.2.
<!-- /rule -->

<!-- rule 9.4 judged -->
### §9.4 Its behaviour is tested end to end

Verdict: met, with finding 15 (carried). Since v0.11.1 two changes touch the package: questions about what lies below several packages are printed once, with `add --package A,B` (#214), and `propose --links` (#215). `propose.feature` has eight more scenarios and outlines (43) and `multi.feature` two. They run the built program, with a stand-in for pubdep that answers in its words. The whole suite passes: 236 scenarios, run at the commit before the three comments and the README's lines were added. `propose --links` was also run by hand with the unreleased pubdep that has `classify --links`, and not in the suite.
<!-- /rule -->

<!-- rule 9.5 judged -->
### §9.5 Its usage text is documentation

Verdict: met. Since v0.11.1 two changes touch the package: questions about what lies below several packages are printed once, with `add --package A,B` (#214), and `propose --links` (#215). `pubrel --help` exits 0 and prints 57 lines to stdout and nothing to stderr. The new lines say what `--links` does and where it reads from, and that `add` takes several packages. The code agrees.
<!-- /rule -->

<!-- rule 9.7 judged -->
### §9.7 `// covers:` comments

Verdict: met. Three `// covers:` comments are added (72 now), each naming private items by module path, such as `security::shell`. There is no `TESTING.md` or doc-coverage guard, and a binary needs neither.
<!-- /rule -->

<!-- rule 10.1 judged -->
### §10.1 Writing

Verdict: worth considering, finding 13 (carried). Since v0.11.1 two changes touch the package: questions about what lies below several packages are printed once, with `add --package A,B` (#214), and `propose --links` (#215). The new docs and messages name commands, files and keys exactly, and describe nothing planned as done. One new sentence of the README, and one of the usage text, join two ideas with a semicolon. The others the machine lists are as at v0.11.1.
<!-- /rule -->

## Carried from 0.11.1

<!-- rule 7.1 carried -->
### §7.1 `SECURITY.md` (carried from 0.11.1)

Verdict: met.

Neither the rule's words nor what it depends on (`security`, `workflows`, `release-json:security`, `manifest:dependencies`) changed since 0.11.1, whose report (`audit/pubrel-0.11.1.md`) gives the reasons.
<!-- /rule -->

<!-- rule 9.8 carried -->
### §9.8 Related tools (carried from 0.11.1, as judged for 0.11.0)

Verdict: worth considering, findings 2 to 8 and 11.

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
| `cargo clippy -p pubrel -- -W clippy::missing_docs_in_private_items` | 85 undocumented private item(s) |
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
 "commit": "94febed5e5faa4a8bed6d78813ad88aa2ec89cbd",
 "files": {
  "each:docs": {
   "README.md": "a4c25611d2c026da9d55e283dae405697942a3363f31ccfe3a636daad7cf7a5b",
   "SECURITY.md": "f9273947e8a655fa5a386242d71c8a57f624076b10fb9dcb83c7a4ddb2571a59"
  },
  "each:features": {
   "tests/features/add.feature": "44bc893469dc0fc6d758163423e8e8a7b503d21389c990a73bcb3e35b40efe23",
   "tests/features/api.feature": "1699952988a673e31836e450b92a905bc64d4c4b49d119109a3660db9986b215",
   "tests/features/changelog.feature": "e3e57fbbcea0f328312da30a6fc382f5fc8508afec7984f97c15fb08d7531c59",
   "tests/features/check.feature": "b776774f8424cef74337eebdfe52425d6003311de81d1474e125f0a8eb917d62",
   "tests/features/cli.feature": "15a3dea3071c0ecb40beb53240b2cf42fe6a2d150529edd3bfbe74139deac710",
   "tests/features/fragments.feature": "e091eff2955339aadfdf88710766c36d737b74cf5cd5a20c4df331d79788a6a9",
   "tests/features/multi.feature": "b975e27135b566810403685d1bbc7a3dccc00a54d3fdd9dc9b657f8fbb75a1f4",
   "tests/features/next.feature": "4e33c805057a741a7b44978095bc4831032a2c72f7008865fd1f97e65975cdc9",
   "tests/features/prepare.feature": "29da4882f7c13f6b9cfba3038ae54ce04c92f80362655fa05fa26a2fe7567d31",
   "tests/features/propose.feature": "88dadc293f1c675a03e45df28f17edfd4fbdf2e6780d43bdc214a94501e0f716",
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
   "src/main.rs": "af5c6e9133b2c56ff12a876c62aee4d765a13ee8269c8ae47da9dfbadcf4fa25",
   "src/manifest.rs": "ccdd7e2353b20c0607fb4acd5efee7048fd77aa783e3c8bfa15b194e5ee0d87a",
   "src/order.rs": "365bf0a2be56e3db9f82d08c0112d5b6f0bf190d97ee4528ab731b8b4e25e03f",
   "src/proposal.rs": "4eef1b1ea55317968b78986c21f544a24dddd8d8c0f49ae380cc2432f8a75274",
   "src/propose.rs": "01866b9650bf2cc08135ad6ffcf51885257fc4b3a0f0531ed64c997ac0cd18d5",
   "src/published.rs": "cd3e187283f3e62fe9428ce658911c1c0f553af81c452620049efe618d1619f4",
   "src/ready.rs": "f3fcc3ff6b0ac05d8d7d1037de31d128f212eb7c4cadd7f5fea8e4eb3fac9395",
   "src/record.rs": "4709b4d1a6a876916fc4e436578f7a636604018088192203d24353bf3574ff83",
   "src/security.rs": "65f48fcf0c8fd8c794324f895fdf87025f8d727115a7eb4620da8693f583787e",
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
    "tests": "3d50399fa06f22475815660d19745c3a85c2657eac0fc67248c612dbb07fb4bf"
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
    "readme": "a4c25611d2c026da9d55e283dae405697942a3363f31ccfe3a636daad7cf7a5b"
   },
   "status": "judged",
   "text": "bcc459163f8cd1d3eb1351cd664a8eda29d5cb1b0603ea5066da3f1ab7b97f98"
  },
  "7.1": {
   "judged_in": "0.11.1",
   "parts": {
    "manifest:dependencies": "dfc2bb4deaee4352d581edae7c72d6462cd8a5d4d171c98eaec6c7af67c0022a",
    "release-json:security": "f07cd03df12c887532c69b9cc8c0f616c00cb337a30ebcbcbc212fab61f99155",
    "security": "96b9d0923f19b89493f5fd87e82445c69fe4c9733afc3367e64835ac80ed650d",
    "workflows": "0ad516375ba5c1193040e1c22c57f72e81d138cd5ed52fa90c4090128548dfec"
   },
   "status": "carried",
   "text": "6885dd578efd5d54e93f651f32d57ddd1822f7d77dff4f67e7fedd817e19ad95"
  },
  "9.1": {
   "parts": {
    "readme:commands": "0fadab4a88f76a3956180fed5ba2e72bf4bf26522fdfdfb6e4b427412af14f8e",
    "usage": "2ea18ad8b61b886568cb453015f3a4002748fa5764660c701f8868add3b849fa"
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
    "usage": "2ea18ad8b61b886568cb453015f3a4002748fa5764660c701f8868add3b849fa"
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
    "usage": "2ea18ad8b61b886568cb453015f3a4002748fa5764660c701f8868add3b849fa"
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
