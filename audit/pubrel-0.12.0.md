---
package: pubrel
version: 0.12.0
standard: 45390b67d5e4cbf27491f4de7ea4a2ca013482e4ebc474978fd5a1d49c65e163
blocking: 0
date: 2027-01-02
auditor: pubrules audit prepare (pubrules 0.86.0)
commit: f6d8d058ee5b9ade100f98f3f97e2f992b1c2ed1
last-release: v0.11.5
---

# Quality audit: pubrel 0.12.0

Prepared by `pubrules audit prepare` at `f6d8d05`, against the Rust crate standard named above. pubrel is a command-line tool (binary only): section 9 applies. 0.12.0 is the version to release (`pubrel next --package pubrel`), after `v0.11.5`.

Every rule a machine can decide is decided below, each finding with its file and line. 12 rule(s) that need judgement were judged for the one pull request that changes the package since 0.11.5 (#241) and are under "Judged rules"; 2 more carry their verdict from 0.11.5, since nothing they depend on has changed. The auditor line names the tool that prepared the report. The verdicts were written by Claude (Opus 5.6), in a session that did not write #241, from the diff since v0.11.5 and the test runs named here, for David to accept with the release. This file should be committed before the release.

## Blocks a release

None.

## Falls short of the standard

1. **§4.1 fuzz targets** (`src/published.rs:136`). `read_object` reads outside input and no fuzz target reaches it, as far as calls can be followed, as at v0.11.5.

## Worth considering

2. **§9.8 Related crates** (`README.md:685`). crates.io has `release-plz` 0.5.1 as of 2027-01-02; the row says 0.3.170: re-check the row at 0.5.1.
3. **§9.8 Related crates** (`README.md:686`). crates.io has `knope` 0.24.1 as of 2027-01-02; the row says 0.23.0: re-check the row at 0.24.1.
4. **§9.8 Related crates** (`README.md:687`). crates.io has `cargo-release` 1.1.7 as of 2027-01-02; the row says 1.1.6: re-check the row at 1.1.7.
5. **§9.8 Related crates** (`README.md:693`). crates.io has `cargo-semver-checks` 0.52.0 as of 2027-01-02; the row says 0.51.0: re-check the row at 0.52.0.
6. **§9.8 Related crates** (`README.md:696`). crates.io has `toml_edit` 0.25.22+spec-1.1.0 as of 2027-01-02; the row says 0.22: re-check the row at 0.25.22+spec-1.1.0.
7. **§3.2 property tests** (`Cargo.toml`). proptest is not a dev-dependency.
8. **§9.2 module docs**. 86 private items have no docs (`clippy::missing_docs_in_private_items`), as many as at v0.11.5. `src/api.rs`, `src/jsdelivr.rs` and `src/manifest.rs` have the first of them.
9. **§9.8 Related crates**. Findings 2 to 6 were found at 0.11.0 or 0.11.1 already, and the rows have not been checked again since. Carried forward from 0.11.5.
10. **§7.1 `SECURITY.md`**. It does not say how the crate reaches crates.io (`crates.yml`), name the attested musl binary each release carries or `make vectors-check`, or say that a labelled release can be cut in the workflow's own job. Carried forward from 0.11.5, and filed as #240. Since #241 its list of what `check` verifies also lacks the changelog, and it does not say that checks and facts run without the release's signer.
11. **§10.1 writing**. The machine lists the sentences that join two ideas with a semicolon. `set_versions`'s doc (`src/main.rs`) still carries three ideas, and the README's withdraw paragraph joins two. Carried forward from 0.11.5. In the README's "Security checks", the sentence that starts "So a check can judge that release" gives the reason for `PUBREL_PACKAGE` and `PUBREL_VERSION`. It now follows the words about the signer, and no longer reads as their reason.
12. **§9.2 docs** (`src/unfinished.rs`). `open_releases`' doc describes a branch name that carries every tag, and not the shortened name #160 brought. Carried forward from 0.11.5.
13. **§9.4 scenarios** (`tests/features/verify.feature`, `tests/features/multi.feature`). One scenario needs `pub` 0.6 with no precondition saying so, and no scenario shows that `ready` reads a shortened release's `Release tags:` line. Neither file has changed. Carried forward from 0.11.5.
14. **§9.5 usage text** (`src/main.rs`). `--help` says that `check` holds a release to the bump its changes require and to being published. It does not say that the changelog is checked too, which the README's command table does.
15. **§9.3 interface** (`README.md`, "Versioning"). The list of what is versioned does not name what a check or fact finds in its environment. #241 treats it as versioned, since taking two variables away is recorded as `changed`.
16. **§10.1 messages** (`src/security.rs:409`). When a tool from `.venv` is not installed, the refusal says "the security checks run" it. Since #241 it can be a fact that does.

## Judged rules

<!-- rule 3.1 judged -->
### §3.1 Test vectors from independent sources

Verdict: met, as judged for 0.11.5. `testdata/` and `tools/vectors/generate.py` have not changed: 167 cases, and each names a `source`. `audit prepare` noted again that none does, which is wrong (Sustenaut/pubrules#549). `make vectors-check` passed here. #241 adds nothing that an outside source could state: what a changelog looks like is pubrel's own format.
<!-- /rule -->

<!-- rule 3.2 judged -->
### §3.2 Property tests

Verdict: worth considering, finding 7 (carried). #241 adds no invariant over many inputs. That a release's changelog equals what its record gives is checked on two releases and not on generated ones. The fuzz targets have not changed, and proptest is still not a dev-dependency.
<!-- /rule -->

<!-- rule 3.3 judged -->
### §3.3 Oracles

Verdict: met, as judged for 0.11.5: `semver::VersionReq` judges the bumps `version::next` makes. #241 implements no standard that an established crate could be compared on.
<!-- /rule -->

<!-- rule 3.4 judged -->
### §3.4 Every test says what it covers

Verdict: met. No unit test is added or changed: 79 `// covers:` comments on 79 unit tests. The code #241 changes is `check_release`, `changelog_text`, `security::shell` and `security::venv_current`. Four scenarios in `changelog.feature` and `security.feature` cover it, as section 9 allows.
<!-- /rule -->

<!-- rule 5.5 judged -->
### §5.5 The README is short and different from the crate docs

Verdict: met. Two places changed: the `check BASE` row says that the changelog must be what the package publet gives, and "Security checks" says that checks and facts run without `PUB_SIGNER` and `RELEASE_TOKEN`. It keeps its Documentation line, Usage, an example, Minimum Rust version and Security. It is not short, but it is the tool's only documentation, as section 9 has it.
<!-- /rule -->

<!-- rule 9.1 judged -->
### §9.1 Its documentation is its README and its `--help`

Verdict: met, with finding 14. The README names every command and flag of `--help`, as the machine found, and its `check` row says what the code now does. `--help` describes `check` in two lines and leaves the changelog out. It says nothing that is wrong.
<!-- /rule -->

<!-- rule 9.2 judged -->
### §9.2 Module docs still matter

Verdict: worth considering, findings 8 and 12. The one new function, `changelog_text`, has a doc. A comment in `check_release` says why the file is held to the signed record: people and the workflows that build a release read it. The docs of `Release` and `venv_current` say what #241 changed in them. 86 private items have no docs, as at v0.11.5.
<!-- /rule -->

<!-- rule 9.3 judged -->
### §9.3 Its versioned interface is what users depend on

Verdict: met, with finding 15. No command, flag, exit code or output for scripts changes, and the changelog's text is made as before. A check or fact that read `PUB_SIGNER` or `RELEASE_TOKEN` stops working. That is recorded as `changed`, which below 1.0 makes 0.12.0. `check` now refuses an edited changelog, and that is recorded as `fixed`: the file always said not to edit it, and the signed record is what the README calls the source. A repository whose committed changelog was edited by hand will meet the refusal in its next release's pull request, and the message says how to mend it.
<!-- /rule -->

<!-- rule 9.4 judged -->
### §9.4 Its behaviour is tested end to end

Verdict: met, with finding 13 (carried). #241 adds four scenarios, which run as five tests: a release with an edited changelog, one without its changelog, a fact that runs a stale tool, and each of the two variables. All five fail with v0.11.5 built from its tag, and for the right reason: it passes both changelogs, runs the stale tool, and gives the fact the secret. The whole suite passed at `f6d8d05` with pub 0.10.0 built from its tag: 259 tests, and 79 unit tests.
<!-- /rule -->

<!-- rule 9.5 judged -->
### §9.5 Its usage text is documentation

Verdict: met, with finding 14. `pubrel --help` exits 0 and prints 57 lines to stdout and nothing to stderr. The text is the same as at v0.11.5.
<!-- /rule -->

<!-- rule 9.7 judged -->
### §9.7 `// covers:` comments

Verdict: met. None is added or taken out (79). There is no `TESTING.md` or doc-coverage guard, and a binary needs neither.
<!-- /rule -->

<!-- rule 10.1 judged -->
### §10.1 Writing

Verdict: worth considering, findings 11 and 16. The new refusal names the file, says why it is refused and gives the command that mends it. The new docs and the three recorded changes name variables and commands exactly. The README's paragraph on the environment lost its thread, and one older message now says "checks" where a fact can be meant. The other sentences the machine lists are as at v0.11.5.
<!-- /rule -->

## Carried from 0.11.5

<!-- rule 7.1 carried -->
### §7.1 `SECURITY.md` (carried from 0.11.5)

Verdict: met, with finding 10.

Neither the rule's words nor what it depends on (`security`, `workflows`, `release-json:security`, `manifest:dependencies`) changed since 0.11.5, whose report (`audit/pubrel-0.11.5.md`) gives the reasons.
<!-- /rule -->

<!-- rule 9.8 carried -->
### §9.8 Related tools (carried from 0.11.5)

Verdict: worth considering, findings 2 to 6 and 9.

Neither the rule's words nor what it depends on (`readme:related`, `lock:related`) changed since 0.11.5, whose report (`audit/pubrel-0.11.5.md`) gives the reasons.
<!-- /rule -->

## Sections met

- **§9, metadata:** `documentation` points at the README.
- **§5, metadata:** description, licence, repository, documentation, keywords, categories, `include` and `rust-version` are set.
- **§5, include:** every pattern is anchored with `/`.
- **§5, publish-check:** pubrules.mk's `publish-check` builds in `target/publish-check`.
- **Not applicable to a command-line tool (binary only):** §1.1, §1.2, §1.3, §1.4, §1.5, §1.6, §1.7, §1.8, §1.9, §2.1, §2.2, §2.3, §2.4, §2.5, §2.6, §2.7, §5.4.

## Checks run

| Check | Result |
|---|---|
| `cargo doc -p pubrel --no-deps` | pass |
| `cargo clippy -p pubrel --all-targets` | pass |
| `cargo clippy -p pubrel -- -W clippy::missing_docs_in_private_items` | 86 undocumented private item(s) |
| `pubrel --help` | exit 0 |
| crates.io: the newest release of each Related crates row | 8 asked: 5 newer |
| `cargo publish --dry-run --locked -p pubrel` | pass |
| `cargo +1.88 check --locked -p pubrel` (MSRV) | pass |
| `make vectors-check` (whole repository) | pass |
| `make supply-chain-check` (whole repository) | pass |
| `make deny` (whole repository) | pass |
| `make vet` (whole repository) | pass |
| `cargo test --locked` | 79 passed |
| the functional suite (pub 0.10.0) | 259 passed |

## Checks not run

- **`make fuzz-smoke`:** CI runs it in the merge queue.

## Scopes

What each judged rule's verdict depends on, hashed by `pubrules audit prepare` at the commit audited: the next release carries each verdict whose rule and scope are unchanged, and `pubrules audit --check` refuses this report if any changes before the release. Do not edit it.

```json pubrules-audit-scopes
{
 "commit": "f6d8d058ee5b9ade100f98f3f97e2f992b1c2ed1",
 "files": {
  "each:docs": {
   "README.md": "a12b33c3a9afec760dd8f358d8c48dad6bcc7e74998f1614692b6c46c4bd87dd",
   "SECURITY.md": "f9273947e8a655fa5a386242d71c8a57f624076b10fb9dcb83c7a4ddb2571a59"
  },
  "each:features": {
   "tests/features/add.feature": "44bc893469dc0fc6d758163423e8e8a7b503d21389c990a73bcb3e35b40efe23",
   "tests/features/api.feature": "1699952988a673e31836e450b92a905bc64d4c4b49d119109a3660db9986b215",
   "tests/features/changelog.feature": "dc7f263a07991338404c30670f13619f82e184952a19ec97af32a36edfa4c613",
   "tests/features/check.feature": "9105a758c1c4de82af81fb7496cd7db02751313c102d851353d8bb3c1cc6ea90",
   "tests/features/cli.feature": "15a3dea3071c0ecb40beb53240b2cf42fe6a2d150529edd3bfbe74139deac710",
   "tests/features/fragments.feature": "e091eff2955339aadfdf88710766c36d737b74cf5cd5a20c4df331d79788a6a9",
   "tests/features/multi.feature": "b975e27135b566810403685d1bbc7a3dccc00a54d3fdd9dc9b657f8fbb75a1f4",
   "tests/features/next.feature": "4e33c805057a741a7b44978095bc4831032a2c72f7008865fd1f97e65975cdc9",
   "tests/features/prepare.feature": "f6321ce4b5d4d647a381a850404b1f0481de996feef29ce2b5bce5da2e7caec4",
   "tests/features/propose.feature": "f753a2036701ae9d0ff24d328cd9227c1671e4395d62260f846819e91294570e",
   "tests/features/publish.feature": "7b5a052cfb495fc5e1fdf31303d8531d17079a2f11a08de18d619b00da3241ef",
   "tests/features/ready.feature": "72380b842ca8e11cb8bb1e7a5d7dcc7b0f8e78299a6342a87747be1818fd0146",
   "tests/features/security.feature": "c1c2af5de8563a6df6b9fef3f572a5a040b4a47ac4f0e4fe972297fb3f649c49",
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
   "src/main.rs": "16e4554f8fb126634344f0725cc97f7a2557d0eb4e075a16ddc20ce3b616b58d",
   "src/manifest.rs": "ccdd7e2353b20c0607fb4acd5efee7048fd77aa783e3c8bfa15b194e5ee0d87a",
   "src/order.rs": "365bf0a2be56e3db9f82d08c0112d5b6f0bf190d97ee4528ab731b8b4e25e03f",
   "src/proposal.rs": "ebdbcb9ec32fc62790d237beb50b4dff2c12f1276126bd295ec41e1bce97f42b",
   "src/propose.rs": "52580acfaadaba1e74aa0ef90c0f1768a7bfa55eebbeaa7646e7f7db1ea1f14d",
   "src/published.rs": "cd3e187283f3e62fe9428ce658911c1c0f553af81c452620049efe618d1619f4",
   "src/ready.rs": "f3fcc3ff6b0ac05d8d7d1037de31d128f212eb7c4cadd7f5fea8e4eb3fac9395",
   "src/record.rs": "16c6694fb4a2f6f61026a4fd4d86da9ba267bea375e08ff59027da8a87c1e78e",
   "src/security.rs": "f05d8072046162cf63086532f0e270761ff4ec443d0f3a52bd20e00e3edaba70",
   "src/unfinished.rs": "065a2c8ddfc05bcb20704ea32493ac98760e37951ae48e105b06f2e939e65776",
   "src/vectors.rs": "ae7696b68f16ce263238a29a7ad643b20ffeca2b3f728a474d278afab8fde6d3",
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
  "3.1": {
   "parts": {
    "testdata": "f575e8cf4fe482cfc1cf81313818158086c486526f5ad3d4cfe45a341ffebf7b",
    "tests": "743f6b23680487c2cd0722a1ff01a12ca3b25e0fbafeb11a6ed9b11dd95b2808"
   },
   "status": "judged",
   "text": "035eeea65fee6f16198a13e24157401aa09d4d06b4b73d317fd8fd57baebabd0"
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
    "tests": "743f6b23680487c2cd0722a1ff01a12ca3b25e0fbafeb11a6ed9b11dd95b2808"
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
    "readme": "a12b33c3a9afec760dd8f358d8c48dad6bcc7e74998f1614692b6c46c4bd87dd"
   },
   "status": "judged",
   "text": "bcc459163f8cd1d3eb1351cd664a8eda29d5cb1b0603ea5066da3f1ab7b97f98"
  },
  "7.1": {
   "judged_in": "0.11.5",
   "parts": {
    "manifest:dependencies": "dfc2bb4deaee4352d581edae7c72d6462cd8a5d4d171c98eaec6c7af67c0022a",
    "release-json:security": "f07cd03df12c887532c69b9cc8c0f616c00cb337a30ebcbcbc212fab61f99155",
    "security": "96b9d0923f19b89493f5fd87e82445c69fe4c9733afc3367e64835ac80ed650d",
    "workflows": "80cca838e06c9ed63e4909c3b46a9fc54a56e05fbb43aef9224e07f2cd3cb48d"
   },
   "status": "carried",
   "text": "6885dd578efd5d54e93f651f32d57ddd1822f7d77dff4f67e7fedd817e19ad95"
  },
  "9.1": {
   "parts": {
    "readme:commands": "91ae7ad08c3969cca4d8e3d2c8d58eb76ef842fc224dcb8294709f826620f935",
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
    "readme:commands": "91ae7ad08c3969cca4d8e3d2c8d58eb76ef842fc224dcb8294709f826620f935",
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
    "readme:commands": "91ae7ad08c3969cca4d8e3d2c8d58eb76ef842fc224dcb8294709f826620f935",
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
   "judged_in": "0.11.5",
   "parts": {
    "lock:related": "af0744677b487b48d9bac70fcc25dbd47332a7464101a45e0e275228938cb71b",
    "readme:related": "cf3b22805dfa18c96aee93a06ea9833372c6dca31ce7e0c06d52c40e1b6b33ca"
   },
   "status": "carried",
   "text": "1e7dea5f62a02feebee889e972d98a4aca988963d4452a5e8a1792c82b834ca6"
  }
 },
 "version": 1
}
```
