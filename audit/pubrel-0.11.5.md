---
package: pubrel
version: 0.11.5
standard: 45390b67d5e4cbf27491f4de7ea4a2ca013482e4ebc474978fd5a1d49c65e163
blocking: 0
date: 2027-01-02
auditor: pubrules audit prepare (pubrules 0.86.0)
commit: d5afa93c55abcedd440d398dee2c58470e62f0e3
last-release: v0.11.4
---

# Quality audit: pubrel 0.11.5

Prepared by `pubrules audit prepare` at `d5afa93`, against the Rust crate standard named above. pubrel is a command-line tool (binary only): section 9 applies. 0.11.5 is the version to release (`pubrel next --package pubrel`), after `v0.11.4`.

Every rule a machine can decide is decided below, each finding with its file and line. 11 rule(s) that need judgement were judged for the changes since 0.11.4 and are under "Judged rules"; 3 more carry their verdict from 0.11.4, whose report carried them, since nothing they depend on has changed. The auditor line names the tool that prepared the report. The verdicts were written by Claude (Opus 5.6), in a session that wrote none of those changes, from the diff since v0.11.4 and the test runs named here, for David to accept with the release. This file should be committed before the release.

## Blocks a release

None.

## Falls short of the standard

1. **§4.1 fuzz targets** (`src/published.rs:136`). `read_object` reads outside input and no fuzz target reaches it, as far as calls can be followed, as at v0.11.4.

## Worth considering

2. **§9.8 Related crates** (`README.md:684`). crates.io has `release-plz` 0.5.1 as of 2027-01-02; the row says 0.3.170: re-check the row at 0.5.1.
3. **§9.8 Related crates** (`README.md:685`). crates.io has `knope` 0.24.1 as of 2027-01-02; the row says 0.23.0: re-check the row at 0.24.1.
4. **§9.8 Related crates** (`README.md:686`). crates.io has `cargo-release` 1.1.7 as of 2027-01-02; the row says 1.1.6: re-check the row at 1.1.7.
5. **§9.8 Related crates** (`README.md:692`). crates.io has `cargo-semver-checks` 0.52.0 as of 2027-01-02; the row says 0.51.0: re-check the row at 0.52.0.
6. **§9.8 Related crates** (`README.md:695`). crates.io has `toml_edit` 0.25.22+spec-1.1.0 as of 2027-01-02; the row says 0.22: re-check the row at 0.25.22+spec-1.1.0.
7. **§3.2 property tests** (`Cargo.toml`). proptest is not a dev-dependency.
8. **§9.2 module docs**. 86 private items have no docs (`clippy::missing_docs_in_private_items`), as many as at v0.11.4. `src/api.rs`, `src/jsdelivr.rs` and `src/manifest.rs` have the first of them.
9. **§9.8 Related crates**. Findings 2 to 6 were found at 0.11.0 or 0.11.1 already, and the rows have not been checked again since.
10. **§7.1 `SECURITY.md`** (`SECURITY.md`, "What is checked in pubrel itself"). It does not say how the crate reaches crates.io since `crates.yml` came: by trusted publishing, from the release's tag, with crates.io's checksum compared with the attached `.crate`. Nor does it name the attested musl binary each release carries, or `make vectors-check`, which CI now requires. It says the engine cuts a labelled release "in a Job of its own", which is one of the two ways pubrules' `release.yml` describes: the cut can also run in the workflow's own job.
11. **§10.1 writing**. The machine lists the sentences that join two ideas with a semicolon. `set_versions`'s doc (`src/main.rs:1540`) still carries three ideas, and the README's withdraw paragraph joins two. Carried forward from 0.11.4, whose remark on `require_pub`'s doc is settled.
12. **§9.2 docs** (`src/unfinished.rs:167`). `open_releases`' doc describes a branch name that carries every tag, and not the shortened name #160 brought. Carried forward from 0.11.4, whose remark on `require_pub`'s doc is settled.
13. **§9.4 scenarios** (`tests/features/verify.feature`, `tests/features/multi.feature`). One scenario needs `pub` 0.6 with no precondition saying so, and no scenario shows that `ready` reads a shortened release's `Release tags:` line. Neither file has changed. Carried forward from 0.11.4.

## Judged rules

<!-- rule 3.1 judged -->
### §3.1 Test vectors from independent sources

Verdict: met. This is new in 0.11.5, and RS-TEST-01's exception is gone. `testdata/versions.json` holds 137 cases and `testdata/files.json` 30, and all 167 name a `source`. `audit prepare` noted here that none does, which is wrong: it looks for lists called `cases` or `vectors`, and these files name their lists by what they hold.

The sources are independent of pubrel. `tools/vectors/generate.py` calls neither pubrel nor a crate it uses. Which text is a version comes from the regular expression in Semantic Versioning's FAQ. Manifests, change files and locks are read by Python's `tomllib` and `json`. Signed objects are encoded by RFC 8949's deterministic rules, in an encoder held to eight of the RFC's own examples. The weakest source is the one for bumps: the script's table of what each category means is this project's own reading of Semantic Versioning's items 6 to 8. Each bump it gives is checked there against the Cargo book's caret rule.

The cases are read by `src/vectors.rs` and not `tests/vectors.rs`, because a program has no library for a test in `tests/` to call. `make vectors-check` regenerates and compares them. It passed here, and CI's functional job requires it.
<!-- /rule -->

<!-- rule 3.2 judged -->
### §3.2 Property tests

Verdict: falls short, finding 7 (carried). The new tests compare fixed cases with their sources, and add no invariant over generated inputs. The fuzz targets have not changed. proptest is still not a dev-dependency. Not blocking.
<!-- /rule -->

<!-- rule 3.3 judged -->
### §3.3 Oracles

Verdict: met. 0.11.4's finding 12 is settled. `each_set_of_changes_bumps_what_semver_and_cargo_say` (`src/vectors.rs`) asks `semver::VersionReq` whether `^previous` takes each of 100 bumps `version::next` makes, and holds its answer to the vectors. `semver` is an ordinary dependency here, since pubrel uses it. No established crate implements the rest of what pubrel decides, such as the category each change needs.
<!-- /rule -->

<!-- rule 3.4 judged -->
### §3.4 Every test says what it covers

Verdict: met. Six unit tests are added, all in `src/vectors.rs`, and each has its comment: 79 `// covers:` comments on 79 unit tests. I read all six. Each calls the items it names (`version::parse`, `version::next`, `manifest::read`, `record::change`, `record::locked`, `published::claim_content` and `published::kind_and_purpose`) and compares what they return. They claim items of other modules, because `vectors` has none of its own, as `tests/vectors.rs` would in a library. The change to `check` is covered by two scenarios in `tests/features/check.feature`, as section 9 allows.
<!-- /rule -->

<!-- rule 5.5 judged -->
### §5.5 The README is short and different from the crate docs

Verdict: met. Two places changed: what the definitions behind a proof count for, and the pubdep versions `propose` needs (0.4.0 to follow definitions), and the `publet-core` row, now 0.3.1. It keeps its Documentation line, Usage, an example, Minimum Rust version and Security. At 807 lines it is not short, but it is the tool's only documentation, as section 9 has it.
<!-- /rule -->

<!-- rule 7.1 judged -->
### §7.1 `SECURITY.md`

Verdict: met, with finding 10. It says how to report privately, what is checked and when, and what fuzzing found. Each check it lists runs in `ci.yml`, as the machine found. What it lacks is what came since 0.11.4. `crates.yml` publishes the crate by trusted publishing and attaches an attested binary, and CI requires `vectors-check`. I read `crates.yml`: it packages only a tag whose commit is on the default branch, the registry token exists only in the job that uploads, and nothing a pull request does reaches a job that can write. So the text is incomplete and not unsafe to rely on. Not blocking.
<!-- /rule -->

<!-- rule 9.2 judged -->
### §9.2 Module docs still matter

Verdict: worth considering, findings 8 and 12. The new module `vectors` has docs that say what it does and why it is not in `tests/`. `releases_here` and `recorded_since` say what `start` is, and a comment in `check` says why a branch is compared with where it left its base. `record::require_pub`'s docs are now a list with one entry for each pub release, and no longer call 0.7 unreleased. 86 private items have no docs, as at v0.11.4.
<!-- /rule -->

<!-- rule 9.4 judged -->
### §9.4 Its behaviour is tested end to end

Verdict: met, with finding 13 (carried). `check.feature` has two more scenarios, for a release merged on main after a branch began: the branch's own recorded change still counts, and a change main has since released does not count as the branch's. Both fail with v0.11.4 built from its tag: its `check` takes the branch for a release, and looks for records only main has. The whole suite passed at `d5afa93` with pub 0.10.0 built from its tag: 254 tests, and 79 unit tests.
<!-- /rule -->

<!-- rule 9.7 judged -->
### §9.7 `// covers:` comments

Verdict: met. Six comments are added and none is taken out (79). They name module-private items by their path, as the rule allows. There is no `TESTING.md` or doc-coverage guard, and a binary needs neither.
<!-- /rule -->

<!-- rule 9.8 judged -->
### §9.8 Related tools

Verdict: worth considering, findings 2 to 6 and 9. Each row still names the version checked and how. The `publet-core` row now says 0.3.1, as `Cargo.lock` does, which settles 0.11.4's findings 6 and 7. The rows for release-plz, knope, cargo-release and cargo-semver-checks are behind crates.io, and I did not check their claims at the newer versions. The `toml_edit` row says why pubrel stays on 0.22. None blocks a release.
<!-- /rule -->

<!-- rule 10.1 judged -->
### §10.1 Writing

Verdict: worth considering, finding 11. The new docs are plain and name versions, functions and sources exactly. `require_pub`'s one long sentence is now a list. Its 0.6.0 entry joins two ideas with a semicolon. The README's new sentences say one thing each. The other sentences the machine lists are as at v0.11.4.
<!-- /rule -->

## Carried from 0.11.4

<!-- rule 9.1 carried -->
### §9.1 Its documentation is its README and its `--help` (carried from 0.11.4, as judged for 0.11.2)

Verdict: met.

Neither the rule's words nor what it depends on (`usage`, `readme:commands`) changed since 0.11.2, whose report (`audit/pubrel-0.11.2.md`) gives the reasons.
<!-- /rule -->

<!-- rule 9.3 carried -->
### §9.3 Its versioned interface is what users depend on (carried from 0.11.4, as judged for 0.11.2)

Verdict: met.

Neither the rule's words nor what it depends on (`usage`, `readme:commands`) changed since 0.11.2, whose report (`audit/pubrel-0.11.2.md`) gives the reasons.
<!-- /rule -->

<!-- rule 9.5 carried -->
### §9.5 Its usage text is documentation (carried from 0.11.4, as judged for 0.11.2)

Verdict: met.

Neither the rule's words nor what it depends on (`usage`, `readme:commands`) changed since 0.11.2, whose report (`audit/pubrel-0.11.2.md`) gives the reasons.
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
| `make functional` (pub 0.10.0) | 254 passed |

## Checks not run

- **`make fuzz-smoke`:** CI runs it in the merge queue.

## Scopes

What each judged rule's verdict depends on, hashed by `pubrules audit prepare` at the commit audited: the next release carries each verdict whose rule and scope are unchanged, and `pubrules audit --check` refuses this report if any changes before the release. Do not edit it.

```json pubrules-audit-scopes
{
 "commit": "d5afa93c55abcedd440d398dee2c58470e62f0e3",
 "files": {
  "each:docs": {
   "README.md": "c2622c7f87118a1252ec3035c972210ab21b7757b3a42bd69e9586550b457213",
   "SECURITY.md": "f9273947e8a655fa5a386242d71c8a57f624076b10fb9dcb83c7a4ddb2571a59"
  },
  "each:features": {
   "tests/features/add.feature": "44bc893469dc0fc6d758163423e8e8a7b503d21389c990a73bcb3e35b40efe23",
   "tests/features/api.feature": "1699952988a673e31836e450b92a905bc64d4c4b49d119109a3660db9986b215",
   "tests/features/changelog.feature": "e3e57fbbcea0f328312da30a6fc382f5fc8508afec7984f97c15fb08d7531c59",
   "tests/features/check.feature": "9105a758c1c4de82af81fb7496cd7db02751313c102d851353d8bb3c1cc6ea90",
   "tests/features/cli.feature": "15a3dea3071c0ecb40beb53240b2cf42fe6a2d150529edd3bfbe74139deac710",
   "tests/features/fragments.feature": "e091eff2955339aadfdf88710766c36d737b74cf5cd5a20c4df331d79788a6a9",
   "tests/features/multi.feature": "b975e27135b566810403685d1bbc7a3dccc00a54d3fdd9dc9b657f8fbb75a1f4",
   "tests/features/next.feature": "4e33c805057a741a7b44978095bc4831032a2c72f7008865fd1f97e65975cdc9",
   "tests/features/prepare.feature": "f6321ce4b5d4d647a381a850404b1f0481de996feef29ce2b5bce5da2e7caec4",
   "tests/features/propose.feature": "f753a2036701ae9d0ff24d328cd9227c1671e4395d62260f846819e91294570e",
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
   "src/main.rs": "4470aae51941bed52c7440bed38ae593edb1e51d70438eaf46d7990fdb958f62",
   "src/manifest.rs": "ccdd7e2353b20c0607fb4acd5efee7048fd77aa783e3c8bfa15b194e5ee0d87a",
   "src/order.rs": "365bf0a2be56e3db9f82d08c0112d5b6f0bf190d97ee4528ab731b8b4e25e03f",
   "src/proposal.rs": "ebdbcb9ec32fc62790d237beb50b4dff2c12f1276126bd295ec41e1bce97f42b",
   "src/propose.rs": "52580acfaadaba1e74aa0ef90c0f1768a7bfa55eebbeaa7646e7f7db1ea1f14d",
   "src/published.rs": "cd3e187283f3e62fe9428ce658911c1c0f553af81c452620049efe618d1619f4",
   "src/ready.rs": "f3fcc3ff6b0ac05d8d7d1037de31d128f212eb7c4cadd7f5fea8e4eb3fac9395",
   "src/record.rs": "16c6694fb4a2f6f61026a4fd4d86da9ba267bea375e08ff59027da8a87c1e78e",
   "src/security.rs": "65f48fcf0c8fd8c794324f895fdf87025f8d727115a7eb4620da8693f583787e",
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
    "tests": "77d5f6882908d23d83deaf967438df2978bd9d06731f368e194985361294a1e3"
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
    "tests": "77d5f6882908d23d83deaf967438df2978bd9d06731f368e194985361294a1e3"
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
    "readme": "c2622c7f87118a1252ec3035c972210ab21b7757b3a42bd69e9586550b457213"
   },
   "status": "judged",
   "text": "bcc459163f8cd1d3eb1351cd664a8eda29d5cb1b0603ea5066da3f1ab7b97f98"
  },
  "7.1": {
   "parts": {
    "manifest:dependencies": "dfc2bb4deaee4352d581edae7c72d6462cd8a5d4d171c98eaec6c7af67c0022a",
    "release-json:security": "f07cd03df12c887532c69b9cc8c0f616c00cb337a30ebcbcbc212fab61f99155",
    "security": "96b9d0923f19b89493f5fd87e82445c69fe4c9733afc3367e64835ac80ed650d",
    "workflows": "80cca838e06c9ed63e4909c3b46a9fc54a56e05fbb43aef9224e07f2cd3cb48d"
   },
   "status": "judged",
   "text": "6885dd578efd5d54e93f651f32d57ddd1822f7d77dff4f67e7fedd817e19ad95"
  },
  "9.1": {
   "judged_in": "0.11.2",
   "parts": {
    "readme:commands": "29609224fc7f83e9417137a3b34054a6eb1872d1867d972a55daec09c10cb3d3",
    "usage": "2ea18ad8b61b886568cb453015f3a4002748fa5764660c701f8868add3b849fa"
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
   "judged_in": "0.11.2",
   "parts": {
    "readme:commands": "29609224fc7f83e9417137a3b34054a6eb1872d1867d972a55daec09c10cb3d3",
    "usage": "2ea18ad8b61b886568cb453015f3a4002748fa5764660c701f8868add3b849fa"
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
   "judged_in": "0.11.2",
   "parts": {
    "readme:commands": "29609224fc7f83e9417137a3b34054a6eb1872d1867d972a55daec09c10cb3d3",
    "usage": "2ea18ad8b61b886568cb453015f3a4002748fa5764660c701f8868add3b849fa"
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
    "lock:related": "af0744677b487b48d9bac70fcc25dbd47332a7464101a45e0e275228938cb71b",
    "readme:related": "cf3b22805dfa18c96aee93a06ea9833372c6dca31ce7e0c06d52c40e1b6b33ca"
   },
   "status": "judged",
   "text": "1e7dea5f62a02feebee889e972d98a4aca988963d4452a5e8a1792c82b834ca6"
  }
 },
 "version": 1
}
```
