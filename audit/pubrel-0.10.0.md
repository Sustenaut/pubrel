---
package: pubrel
version: 0.10.0
standard: 45390b67d5e4cbf27491f4de7ea4a2ca013482e4ebc474978fd5a1d49c65e163
blocking: 0
date: 2026-12-18
auditor: rust-crate-quality
commit: 165a670d954b7328dc787ac93c999948c3cd5bac
last-release: v0.9.7
---

# Quality audit: pubrel 0.10.0

Prepared by `pubrules audit prepare` at `e25a1df`, against the Rust crate standard named above, and judged at the same commit. `e25a1df` is branch `claude/pubrel-base-trust`: main at v0.9.7 (`aa8b70a`), plus two commits. pubrel is a command-line tool (binary only), so section 9 applies. 0.10.0 is the version to release (`pubrel next --package pubrel`), after `v0.9.7`.

Every rule a machine can decide is decided below, each finding with its file and line. The nine rules that need judgement were read against the code and docs at `e25a1df` and `git diff v0.9.7..HEAD`. Four more carry their verdict from 0.9.7, since nothing they depend on changed.

What changed since `v0.9.7`, answering 0.9.7's findings 16 and 17:
- **`release.json` from the base.** `check` refuses a release pull request whose `release.json` differs from the base's by any byte (`releases_here` and `same_release_json`, `src/main.rs:518-538`). So the keys, `require-approver` and the security checks that `check` applies are the base's. `tag` still reads main's.
- **A strict `require-approver`.** `record::keys_and_approver` (`src/record.rs:85`) refuses a value that is not `true` or `false`, naming the package. The top's `true` applies to every package. A package may set `true` under a top that leaves it unset or `false`, and its `false` under the top's `true` is refused.
- **The approval is signed.** `record_parts` (`src/main.rs:588`) adds `security` whenever the lock records a security claim of the release it publishes (`record::current_security`, `src/record.rs:577`, whose content starts "`<name> <version> passed`"). `record::approved_by` reads through `current_security` too.
- **A release's own security claim.** `part_cid` (`src/main.rs:612`) takes the security part from `record::current_security`, so a release that declares checks cannot pass on an earlier release's claim.
- **Tests and docs.** A unit test, four `security.feature` scenarios, and a new step, "main gets the same release.json", in five older scenarios. The README and `SECURITY.md` describe each change. Two change rows are `changed` (the stricter `require-approver` and the refusal of a release pull request that changes `release.json`) and two are `security`, so the release is 0.10.0.

This change set was first judged at `340a3fa` as 0.9.8, with two findings that blocked the release. Both were fixed in `e25a1df`, before release (see Sections met):
- a release that declares security checks passed `check` and `tag` with an earlier release's security claim. The code now refuses it, and a new scenario shows the refusal;
- `SECURITY.md` said a typo could not turn `require-approver` off, and a misspelt field name did. `SECURITY.md` and the README now say a misspelt field name is ignored.

**Judged again after `ee072d9`, for pubrel#160** ("prepare: a short branch name and title for a release of many packages; drive pub 0.7"), at `eead0f6`. `pubrules audit --check` lists 25 inputs of eight judged rules that it changed: §3.2, §3.3, §3.4, §5.5, §9.2, §9.4, §9.7 and §10.1. Each of those rules carries a note. The carried rules' inputs (`usage`, `readme:commands`, `readme:related`, `lock:related`) did not change. What it adds:
- `unfinished::release_branch` shortens a branch name that would pass 255 bytes to `release/<first tag>+<n>-more-<hash>`, and `release_title` shortens the pull request title past 256 characters.
- The claim commit and the release commit name every tag on a `Release tags:` line. `open_releases` reads a shortened branch's tags from its tip's line, and counts the branch open for every package when it cannot.
- `PUB_REQUIRED` admits `pub` below 0.8.0, where it stopped below 0.7.0.

`open_releases` still fails closed, and a forged `Release tags:` line can do no more than deleting the branch already could (§9.4). Nothing in #160 gets around `check` or `tag`. Two of its doc claims are false, and they block the release (findings 17 and 18). `pubrel next --package pubrel` still gives 0.10.0.

Nothing blocks the release. Judging again for pubrel#160 found two findings that blocked (17 and 18, both false docs); both are fixed in this branch (see Sections met). This file should be committed with the release's changes.

## Blocks a release

None. Findings 17 and 18, found when judging again for pubrel#160, are fixed in this branch before release: see Sections met.

## Falls short of the standard

1. **§7.1, the changelog and the GitHub release show security rows that pubrel has not verified** (`src/record.rs:803-847`, `src/main.rs:1498-1503`).
   - `record::releases` builds each release's security rows, the approval among them, from every `claim.prose` object in `objects/` whose content, split on whitespace, reads "`<name> <version> passed`". It does not ask which claim the lock records, or whether it is signed. `record::section` prints the rows in `CHANGELOG.md`, and `tag` prints them in the GitHub release (`notes`).
   - `current_security` matches the exact prefix instead. So a locked claim that reads "demo  0.1.2 passed …", with two spaces, is not current. With no checks declared, it is not verified and names no approver to `check`, yet the changelog lists its `approved_by`. With checks declared, `check` now refuses it (`part_cid`).
   - An extra security object for the same version also passes `check`, whether a release pull request adds it or `pub` exports it again from an earlier attempt (see `exported_cleanly`). `withdraw::strays` looks only for release records that name another commit. Which object's rows are shown depends on `read_dir` order.
   - `check` and `tag` decide correctly. What a reader sees may not be what they checked. Taking the rows of the release being tagged from `current_security`, and refusing in `check_release` an added security claim other than the locked one, would close it. Found by reading, not by a run. `e25a1df` does not change `record::releases`.
2. **§4.1 fuzz targets** (`src/published.rs:136`). `read_object` reads outside input, and no fuzz target reaches it, as far as calls can be followed. The same holds for `require_signed`, `record::approved_by`, `record::approver_in` and `record::current_security`, which reads the security claim's content. `release_json.rs` reaches the stricter `require-approver` parsing through `Config::parse_all`. Carried forward from 0.9.7, finding 2.
3. **§3.4 and §9.7, a `// covers:` comment that is not true** (`src/record.rs:1122`). It says `require_pub`, with no module path. The test under it checks `PUB_REQUIRED` and never calls `require_pub`. It should read `record::PUB_REQUIRED`. The other 57 comments name items in their own module that the test exercises, including the one this release adds. The two that pubrel#160 adds are true too (§3.4). Carried forward from 0.9.7, finding 3.
4. **§3.2 property tests** (`Cargo.toml`). proptest is not a dev-dependency. The cases with an invariant to state are the bump arithmetic (`version::next`) and `ready::canonical` (a plan hashes the same whatever order its keys are written in). Carried forward from 0.9.7, finding 4.
19. **§9.2, two docs #160 left behind** (`src/unfinished.rs:169-171`, `:249-251`).
    - `open_releases` says "A branch is done when every tag its name carries (`release/<tag>[+<tag>...]`) is on `origin`". For a shortened name, the tags now come from its tip's `Release tags:` line. With no such line, the branch is open to every package, and only the comment inside the function says so.
    - `claim` says the claim commit names "its token, pid and time". It now names every tag too. That line is what `ready` reads.

## Worth considering

5. **§9.8 Related tools** (`README.md:593`). crates.io has `release-plz` 0.5.0 as of 2026-12-18, and the row says 0.3.170. Re-check the row at 0.5.0.
6. **§9.8 Related tools** (`README.md:594`). crates.io has `knope` 0.24.0 as of 2026-12-18, and the row says 0.23.0. Re-check the row at 0.24.0.
7. **§9.8 Related tools** (`README.md:595`). crates.io has `cargo-release` 1.1.7 as of 2026-12-18, and the row says 1.1.6. Re-check the row at 1.1.7.
8. **§9.8 Related tools** (`README.md:601`). crates.io has `cargo-semver-checks` 0.52.0 as of 2026-12-18, and the row says 0.51.0. Re-check the row at 0.52.0. The CI example in the README names the same version.
9. **§9.8 Related tools** (`README.md:604`). The row names `toml_edit` 0.22, which `Cargo.lock` holds, and says why pubrel stays there. Its "0.25.21 is out (crates.io, 2026-12-16)" is a patch behind: crates.io has 0.25.22+spec-1.1.0. The reason still holds. The date and version could be brought up to date when the row is next touched. Carried forward from 0.9.7, finding 9.
10. **§3.3 oracles** (`src/version.rs`). `version::next` is checked only against hand-written expected versions. `semver` is already a dependency, and its `VersionReq` "^0.3.1" is Cargo's own reading of a compatible bump. A test could ask it whether each bump `next` makes is compatible. This is under the declared RS-TEST-01 exception, so not a gap yet. Carried forward from 0.9.7, finding 10.
11. **§9.2 module docs**. 53 private items have no docs (`clippy::missing_docs_in_private_items`), the same count as v0.9.7. Every module opens with a `//!` doc, and every item this release adds is documented, `part_cid` among them. `record::approved_by`'s summary (`src/record.rs:890-892` since pubrel#160) still says `None` "if there is no such claim or row", and it also returns `None` when the claim cannot be read. Its last line is 104 characters, where the new text was spliced in. Carried forward from 0.9.7, finding 11, with the long line added.
12. **§10.1 writing**. The machine lists 50 sentences that join two ideas with a semicolon, one more than at v0.9.7. `SECURITY.md`'s require-approver paragraph no longer has one: it is now four sentences. The exceptions in the new text:
    - `SECURITY.md:39` is an unwrapped line of 125 characters, where the new sentence was spliced in.
    - The README's new parenthetical (`README.md:287-288`) puts a second idea inside the sentence on what the value must be. `SECURITY.md` gives it a sentence of its own.

    The README's other new paragraphs (`README.md:284-294`, `:305-309`) keep one idea to a sentence. The 0.9.7 items still stand:
    - `README.md:280` still says "security record" where `SECURITY.md` and the code say "security claim".
    - `README.md:247-250` carries three ideas in one sentence.
    - The `require_pub` doc (`src/record.rs`) is one sentence of some 80 words.
    - The `Config::keys` and `trusted_keys` docs each join two ideas with a semicolon.
    - "the engine" and "the cut Job" are named without saying what they are.

    Carried forward from 0.9.7, finding 12, with the new items added.
13. **§7.1 `SECURITY.md`** does not mention `pubrel publish`. The README describes its four refusals, and they guard against putting unsigned bytes under a version that crates.io accepts only once. A line under "What pubrel checks for you" would put them where a reporter looks. Carried forward from 0.9.7, finding 13.
14. **§7.1 `require-approver` names an approver, and does not prove an approval** (`src/security.rs:160-207`, `README.md:290-292`). `Approval::from` checks the four values' form only. Nothing in pubrel asks GitHub whether the login approved anything. So the holder of an enrolled key can cut a release on a laptop with `--approved-by` and their own login, and `check` and `tag` accept it, signed by their own key. The README says so. What the approval's URL, plan and commit prove still rests on the review of the release pull request. Carried forward from 0.9.7, finding 14.
15. **§9.4 one scenario depends on the `pub` installed** (`tests/features/verify.feature`, "The signer is the ML-DSA-87 key enrolled for a login"). It passes only if `pub` makes an ML-DSA-87 key, which needs `pub` 0.6. `record.rs` still admits `pub` 0.5. A precondition step that states the `pub` version would make a failure on `pub` 0.5 say why. Carried forward from 0.9.7, finding 15.
16. **§7.1 what the `release.json` comparison covers** (`src/main.rs:460-462`, `:518-538`).
    - **A release `check` does not see.** It finds a release through the branch's `release.json`. A pull request that adds a package's release to the lock and also drops that package from `release.json`, or changes its `package`, is not a release to `check`, so its `release.json` change passes. Nothing is tagged then: `tag` reads main's `release.json`, which no longer names the package. A later pull request that names it again is reviewed, and `tag` then verifies the release against it. So this stalls a release and signs none. Comparing `release.json` whenever a lock row changes, with the packages read from the base's `release.json`, would make "`check` refuses one that does" hold here too. Found by reading, not by a run.
    - **Only `release.json` is compared.** Once `check` finds a release, it does not refuse other files the pull request changes (`src/main.rs:463-476`). That includes `.github/workflows/release.yml`, which decides how `check` runs on that pull request. The review is the guard there, as for any workflow change.
    - **Line endings.** The comparison is byte for byte, between the working tree and `git show`. A checkout that converts line endings (`core.autocrlf` on Windows) would fail every release pull request. That fails closed, and CI checks out on Linux.
    - **Unknown fields.** `Config::from_json` ignores fields it does not know, so `"require-aprover": true` leaves the setting off. `SECURITY.md:59-61` and `README.md:287-288` now say so. Refusing unknown fields of `release.json` would close it, and that is a code change for a person to decide.
20. **§9.4, the new scenario does not show that `ready` reads the `Release tags:` line** (`tests/features/multi.feature:96-112`). Both packages in it are in the shortened release. If `release_tags` read nothing, `open_releases` would count the branch open for every package, and `ready --all` would print the same two lines. Two scenarios would show the line is read. In one, a package left out of the shortened release is still ready. In the other, a shortened release whose tags are all on `origin` is done.
21. **§10.1, the new text.**
    - `release_branch`'s doc (`src/unfinished.rs:79-83`) is one sentence of some 70 words.
    - It says two different releases "never share a branch". The hash is cut to 48 bits, so that is very unlikely, not impossible. A collision would fail closed: the claim's empty lease refuses the second prepare.
    - The `fixed` change row joins two ideas with a semicolon.
    - The README's "(0.1 to 0.7)" and the doc's "pubrel reads either" are also covered by finding 18. "Either" no longer fits a list of seven releases.
    - `MAX_REF` (255 bytes, `refs/heads/` included) and `MAX_TITLE` (256 characters) are stated as GitHub's limits. They are unverified here. The pull request reports the push failing at about 600 bytes.

## Judged rules

<!-- rule 3.2 judged -->
### §3.2 Property tests

Verdict: falls short, finding 4. `Cargo.toml` still has no dev-dependencies, so there is no proptest. This release's new tests are examples with fixed inputs:
- `require_approver_is_strict_and_the_top_true_binds_every_package`: a table of top and entry values, and three values that are not booleans;
- four `security.feature` scenarios.

A table suits the strict-boolean rule, which has a handful of cases. It is not an invariant over random sizes. Not blocking: the fuzz targets already run the version arithmetic and `release.json` parsing on random input.
**Judged again after `ee072d9`, for pubrel#160.** The new tests are fixed examples again: two unit tests (`a_release_branch_name_fits_in_a_ref`, `a_release_title_fits_on_github`), the widened table in `the_releases_of_pub_it_drives_are_from_0_1_up_to_0_7`, and one `multi.feature` scenario. `release_branch` has invariants a property test could state over random tag lists: the name always fits in a ref, `shortened` recognises every name it shortens and no name it leaves whole, and different lists give different names. The unit test checks each of these at three sizes. `Cargo.toml` still has no dev-dependencies. Verdict unchanged, finding 4.

<!-- /rule -->

<!-- rule 3.3 judged -->
### §3.3 Oracles

Verdict: worth considering, finding 10. No established crate implements pubrel's rule for which bump a category needs. The part that has an independent statement is compatibility under Cargo's `^` rule, and `semver::VersionReq` implements that. No oracle is in the tests now, and RS-TEST-01's exception says so. This release adds no algorithm another crate implements. Reading `release.json` from the base, the strict boolean and which security claim is current are pubrel's own policy.
**Judged again after `ee072d9`, for pubrel#160.** The tests that changed check pubrel's own naming and the range of `pub` it admits. No other crate implements either. Verdict unchanged, finding 10.

<!-- /rule -->

<!-- rule 3.4 judged -->
### §3.4 Every test says what it covers

Verdict: falls short, finding 3. There are 58 `// covers:` comments, one more than at v0.9.7. I read the new one against its test:
- **`src/record.rs:1333`, `record::keys_and_approver`** (`require_approver_is_strict_and_the_top_true_binds_every_package`). The test calls `Config::parse_all`, which reaches `keys_and_approver` through `from_json` for each entry. It asserts that the top's `true` binds both packages, and that an entry's `true` stands alone under an unset or `false` top. It asserts that an entry's `false` under the top's `true` is refused, naming `b`. It asserts that a string, a number and `null` are refused at the top and in an entry. The claim holds.

The test covers only the branch for a repository that lists packages. The scenario "require-approver is true or false, nothing else" covers a repository's only package, where the entry is the top (`std::ptr::eq`). `releases_here`, `same_release_json`, `current_security` and `part_cid` have no `// covers:` comment, and the scenarios cover them (see §9.4). `src/record.rs:1122` still says `require_pub`, and its test still checks only `PUB_REQUIRED`. The other comments were judged at v0.9.7, and their tests have not changed.

**Judged again after `ee072d9`, for pubrel#160.** There are 60 `// covers:` comments, two more. I read both against their tests:
- **`src/unfinished.rs:943`, `unfinished::release_branch, unfinished::shortened`.** The test calls both. It checks a full name for two tags, a shortened name for 27 that fits in a ref and keeps the first tag, a different name for 28, and the fallback when the first tag is 250 bytes long. It also checks that `shortened` refuses `v0.7.0+algo-more-v1.0.0`. The claim holds.
- **`src/unfinished.rs:970`, `unfinished::release_title`.** The test calls it for one tag and for 27. The claim holds.

The test under `unfinished::remote_tags, unfinished::released` (`:921`) now passes tag lists to `released`, and still exercises both. `tags_line` and `release_tags` have no comment. The new scenario reaches them, but finding 20 notes that it would pass without `release_tags`. `src/record.rs:1122` still says `require_pub`, over a test renamed `…_up_to_0_7` that still checks only `PUB_REQUIRED`. Verdict unchanged, finding 3.

What the machine found:
- `src/api.rs:142`: // covers: api::allowed
- `src/api.rs:152`: // covers: api::recorded
- `src/jsdelivr.rs:134`: // covers: jsdelivr::urls
- `src/jsdelivr.rs:150`: // covers: jsdelivr::urls
- `src/manifest.rs:404`: // covers: manifest::write, manifest::read
- 58 `// covers:` comments in all; spot-check that each test exercises what it claims
<!-- /rule -->

<!-- rule 5.5 judged -->
### §5.5 The README is short and different from the crate docs

Verdict: met. The README has what the rule asks for:
- a Documentation line that says what the docs cover (`README.md:13`);
- Usage (`Using it`);
- an example (the commands under it);
- Minimum Rust version;
- Security, which points to `SECURITY.md` and says how to report.

It is long, not short, because a binary-only crate has no crate docs and section 9.1 makes the README carry them. I read the new text against the code at `e25a1df`:
- **True:** with `require-approver`, `prepare` refuses to cut without `--approved-by` (`approval_fits`), and `check` and `tag` refuse a release whose security claim names no approver (`approver_of`).
- **True:** it must be `true` or `false`, and it needs `keys` when it is on. Set at the top, it applies to every package, and no package may set it `false`. A package may set it `true` on its own. `keys_and_approver` does each, and the unit test shows it. A misspelt field name is ignored (`README.md:287-288`), as `Config::from_json` does.
- **True for `check` and `tag`:** the security claim that names the approver must be signed. `record_parts` adds it whenever it is the current release's, and `approved_by` reads no other claim. Finding 1 notes that the changelog reads more widely.
- **True:** `check` refuses a release pull request that changes `release.json`, and `tag` reads main's. Finding 16 notes how a pull request can avoid being seen as a release.
- **True now:** "`check` and `tag` refuse a release whose record is missing or unsigned" (`README.md:414-415`). At `340a3fa` it was false from a package's second release on. `part_cid` now takes the security part from `current_security` in `check_release`, `tag_one` and `exported_cleanly`, so an earlier release's claim does not count. The new scenario "A release cut without its declared checks fails check, though an earlier release passed them" shows it.
**Judged again after `ee072d9`, for pubrel#160.** The README's one change is `README.md:616`: `pub` "(0.1 to 0.7)", where it said 0.6. No released `pub` 0.7 exists, which is finding 18. `README.md:349-350` still gives the branch as the tags joined by `+`, and a release of many packages now gets a shortened name. That is finding 17. Both block. `README.md:31`'s `release/vX.Y.Z`, for one package, still holds, since one tag is shortened only when it passes 236 bytes (255, less `refs/heads/release/`). Verdict: blocks, findings 17 and 18.

<!-- /rule -->

<!-- rule 7.1 judged -->
### §7.1 `SECURITY.md`

Verdict: falls short, finding 1, with findings 13, 14 and 16. `SECURITY.md` says how to report privately, what `check`, `tag` and `prepare` verify, what CI runs and on which events, and what fuzzing found. I read its changed paragraphs against the code at `e25a1df`:
- **`SECURITY.md:30-32`**, "So must its `security` claim when `release.json` declares security checks or the release records an approver". True: the claim must now be the release's own (`part_cid`), so an earlier release's claim does not stand in for it.
- **`SECURITY.md:37-39`**, "`check` refuses a release pull request that changes `release.json` at all". This is true for a pull request that `check` sees as a release (finding 16). With several packages, a release of one and a change to another's entry is refused, since the whole file is compared. "Checked against … security checks its base holds" is now true from a package's second release on as well.
- **`SECURITY.md:58-62`**. The value is strict, and a package's `false` under the top's `true` is refused. "A misspelt field name is not caught: pubrel ignores fields of `release.json` it does not know" is true: `Config::from_json` reads only the fields it names. "The claim that names the approver is signature-checked" is true for `check` and `tag` (finding 1 covers the changelog).

I looked for ways around the new logic:
- Every place that verifies a release's parts takes the security part through `part_cid`: `check_release` (`src/main.rs:665`), `exported_cleanly` (`:1394`) and `tag_one` (`:1592`). Those are the only callers of `record_parts` and of `published::require_signed`. `publish` verifies no signatures, which finding 13 is about.
- `record_parts` asks for `security` when checks are declared or a current claim exists. `part_cid` then finds the current claim or refuses with `missing_part`'s "declares security checks, but the release of … records none". So the two agree.
- A claim worded otherwise, an earlier release's claim kept in the lock, or one that names another version is not current to `current_security`. `check` then refuses the release when it declares checks. When it declares none, `approved_by` reads no approver, so such a claim cannot narrow or widen whose keys count, and `require-approver` refuses the release.

**Judged again after `e25a1df`, for pubrel#157** (`f910949`, "Release from a label"), which changed `.github/workflows/ci.yml`:
- The `rust-ci.yml` pin moves from pubrules v0.64.1 to v0.64.2. `rust-ci.yml` itself is unchanged between those tags, so every check `SECURITY.md` says CI runs, and on which events, still holds.
- A new `label-release` job calls pubrules' `release.yml@v0.64.2` on a push to `main` after `ci` and `release` pass, with `contents: read`, `id-token: write` and `pull-requests: write`. That is a second way to cut a release, which `SECURITY.md` did not name. Its statements stay true: releases are still cut only from `main`, and `check` and `tag` verify a release however it was cut. `SECURITY.md` now has a "How a release is cut" paragraph that names both ways, as `release.yml`'s own header describes the label route: `pubrel ready` and a plan comment with no secret, approval by package-release-squad in the `release-pubrel` environment, and a cut by the convergence engine signed with the approver's key. Verdict unchanged.

The machine matched 12 checks, all run from `.github/workflows/ci.yml`. The fuzz paragraph still says the package publet's objects are not fuzzed (finding 2). The document still lacks `pubrel publish` (finding 13).

What the machine found:
- `SECURITY.md:83`: cargo deny, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:87`: cargo vet, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:96`: OSV-Scanner, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:97`: dependency review, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:101`: the 32-bit and big-endian tests, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:103`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:105`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:106`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:108`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:114`: cargo deny, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:114`: cargo vet, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:122`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
<!-- /rule -->

<!-- rule 9.2 judged -->
### §9.2 Module docs still matter

Verdict: worth considering, finding 11. `main.rs` and each of the 11 modules open with a `//!` doc that says what it does and why. Each item this release adds has a doc that says what it does and why:
- `releases_here`, `same_release_json` and `part_cid` in `main.rs`;
- `record::current_security`.

The updated docs of `record_parts`, `keys_and_approver` and `approved_by` match the code. `Config::read_all`'s `# Errors` (`src/record.rs:128-139`), which `parse_all`'s refers to, now lists every refusal of `require-approver`: a value that is not `true` or `false`, a package's `false` under the top's `true`, and a value set without `keys`. That answers the 0.9.8 judgement's finding 5. The exception is `approved_by`'s summary (finding 11). `pubrules audit prepare` ran the clippy lint at `e25a1df` and counted 53 undocumented private items, as at v0.9.7.

**Judged again after `ee072d9`, for pubrel#160.** Each new item has a doc that says what it does and why: `MAX_REF`, `release_branch`, `MAX_TITLE`, `release_title`, `TAGS_LINE`, `tags_line`, `shortened` and `release_tags`. Each doc matches the code, except as finding 21 notes. `released` has a new doc, and so does `record.rs`'s module doc. Two older docs were not brought up to date: `open_releases` and `claim` (finding 19). `require_pub`'s doc describes an unreleased `pub` 0.7.0 as done (finding 18). The clippy lint at `eead0f6` still counts 53 undocumented private items. Verdict: falls short, findings 19 and 18 added to 11.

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

Verdict: met, with finding 15. The Gherkin suite runs the built binary. This release adds four scenarios to `security.feature`:
- **"An approved release whose approval record lost its signature fails check".** With no checks declared, it removes the security claim's signatures, and `check` fails with "has no valid signature by". This covers `current_security` in `record_parts`.
- **"A release pull request may not change release.json".** It cuts an approved release, then enrols the key for another login on the branch only, and `check` fails with the new refusal.
- **"require-approver is true or false, nothing else".** The string `"true"` at the top of a repository's only package is refused, naming the package.
- **"A release cut without its declared checks fails check, though an earlier release passed them".** It releases 0.1.1 with a declared check, drops the check on main (the new step "release.json declares no security checks"), cuts 0.1.2, restores the check and gives main the same `release.json`. `check` fails with "declares security checks, but the release of demo records none". These are the steps of the probe that showed the 0.9.8 judgement's first blocker, where `check` succeeded at `340a3fa`.

Five older scenarios gain the step "main gets the same release.json". I read it (`tests/steps/test_pubrel.py`): it commits the branch's `release.json` to main and pushes it. So those scenarios still test what they did, against a base that holds the same rules. Not covered by a scenario: a package's `false` under the top's `true` (the unit test covers it), a release of one package with a change to another's entry, and `tag` refusing an earlier release's claim (it shares `part_cid` with `check`).

`make -k check` at `e25a1df`, against `pub` 0.6.1, passes 160 scenarios and 61 unit tests.

**Judged again after `ee072d9`, for pubrel#160.** `multi.feature` gains "A release whose branch name would be too long for GitHub gets a short one". `prepare --all` with two 120-character tag prefixes pushes a shortened branch and opens a pull request with a shortened title. `ready --all` then names that branch for both packages. Its steps (`tests/steps/test_pubrel.py:1298-1333`) check the ref length and the `+1-more-<12 hex>` suffix, and that origin holds the branch. Finding 20 notes what it does not tell apart.

I read `open_releases` for a way to miss an open release or cut two at once:
- Only `ready` calls it (`src/main.rs:930`), and `ready` is what the label route runs before the engine cuts. `prepare` relies on the claim's empty lease, and `check` and `tag` read nothing from a branch name.
- A shortened name is one whose last `+` part is `<digits>-more-<12 hex>` (`src/unfinished.rs:138-148`). Every name `release_branch` shortens has that form, and the unit test checks it. A full name of that form, from a tag that happens to end so, is read through its tip's line. Since #160, claim and release commits always carry that line (`src/main.rs:1260-1265`, `src/unfinished.rs:265-268`).
- Some tips have no `Release tags:` line: a merge of main into the release branch, a hand-made commit, or a branch cut before 0.10.0. A fetch can also fail. In each case `release_tags` returns `None`, and the branch is open for every package (`:198-206`). That fails closed: `ready` refuses until the release is merged or withdrawn.
- To forge a line takes push access to the release branch on `origin`. A forged line can make `ready` skip that branch for a package, and the same person can already delete the branch, which `ready` then cannot see. So #160 adds no way past `ready`. A release with the same tags gets the same name, and the lease refuses a second claim. A 48-bit hash collision would give the same name too, and also be refused. Two releases with different tag sets rely on `ready`, as they did before #160.
- No security check depends on any of this: `check` and `tag` verify signatures however the branch was named.

The `pub` 0.7 widening is not backed by a run here. No `pub` 0.7 binary exists under `/home/david/git/scratch`: the `pub` binaries there are 0.6.0, 0.6.1, 0.5.1 and unreleased builds after 0.2.1 to 0.5.1. So `make functional` ran only against `pub` 0.6.1 (finding 18). `make -k check` at `eead0f6` against `pub` 0.6.1 passes 161 scenarios and 63 unit tests. Verdict: met, with findings 15 and 20.

What the machine found:
- tests/features has 17 feature files
<!-- /rule -->

<!-- rule 9.7 judged -->
### §9.7 `// covers:` comments

Verdict: falls short, finding 3. The comments that name module-private items do so by module path, as the rule asks. That includes this release's `record::keys_and_approver`. The exception is still `src/record.rs:1122`, which gives `require_pub` and no module. There is no `TESTING.md` or doc-coverage guard, and a binary needs neither.
**Judged again after `ee072d9`, for pubrel#160.** The two new comments name `unfinished::release_branch`, `unfinished::shortened` and `unfinished::release_title` by module path, as the rule asks, and both are true (§3.4). `src/record.rs:1122` still gives `require_pub` with no module. Verdict unchanged, finding 3.

<!-- /rule -->

<!-- rule 10.1 judged -->
### §10.1 Writing

Verdict: worth considering, finding 12. The machine lists 50 sentences with a semicolon, one more than at v0.9.7. Most are clauses that qualify the one before. I read the text this release adds:
- the README's require-approver sentences and its paragraph on release pull requests and `release.json`;
- `SECURITY.md`'s three changed paragraphs;
- the docs of `releases_here`, `same_release_json`, `record_parts`, `part_cid`, `keys_and_approver`, `current_security`, `approved_by` and `Config::read_all`'s `# Errors`;
- the new error messages.

They name the field, function and command exactly, and have no "simply" or "just". The exceptions are in finding 12. The two claims the 0.9.8 judgement found false are now true (see Sections met).

**Judged again after `ee072d9`, for pubrel#160.** I read the new docs in `src/unfinished.rs` and `src/record.rs`, the README's changed line and the two change rows. They name the limits, the line and the functions exactly, with no "simply" or "just". The exceptions:
- The claims about `pub` 0.7.0 describe a planned release as done (finding 18, which blocks).
- `release_branch`'s long sentence, its "never", and the `fixed` row's semicolon are finding 21.
- `require_pub`'s doc is now longer still (finding 12).

Verdict: worth considering, findings 12 and 21, and finding 18 blocks.

What the machine found:
- `README.md:53`: two ideas joined by a semicolon
- `README.md:165`: two ideas joined by a semicolon
- `README.md:197`: two ideas joined by a semicolon
- `README.md:254`: two ideas joined by a semicolon
- `README.md:364`: two ideas joined by a semicolon
- `README.md:459`: two ideas joined by a semicolon
- `README.md:466`: two ideas joined by a semicolon
- `README.md:469`: two ideas joined by a semicolon
- `SECURITY.md:47`: two ideas joined by a semicolon
- `src/api.rs:43`: two ideas joined by a semicolon
- `src/jsdelivr.rs:98`: two ideas joined by a semicolon
- `src/main.rs:7`: two ideas joined by a semicolon
- `src/main.rs:1471`: two ideas joined by a semicolon
- `src/manifest.rs:147`: two ideas joined by a semicolon
- `src/manifest.rs:258`: two ideas joined by a semicolon
- `src/published.rs:7`: two ideas joined by a semicolon
- `src/published.rs:57`: two ideas joined by a semicolon
- `src/published.rs:277`: two ideas joined by a semicolon
- `src/published.rs:306`: two ideas joined by a semicolon
- `src/published.rs:321`: two ideas joined by a semicolon
- and 30 more
<!-- /rule -->

## Carried from 0.9.7

<!-- rule 9.1 carried -->
### §9.1 Its documentation is its README and its `--help` (carried from 0.9.7, as judged for 0.9.5)

Verdict: met at `101d547`; at `4e1b6e8` it blocked a release (see Sections met). The README opens with what pubrel is for and its central commands (`Using it`). It has the commands table, "Why pubrel", "Related tools", "Installation", "Versioning" and "Minimum Rust version". `--help` names 12 commands and `--version`. The README's table has a row for each, including `signer LOGIN`, which #144 adds to both with the same meaning. The flags in the help text are the ones in the README. What fails is the README's account of `key` at `README.md:237-241`, which #144's new section contradicts.

What the machine found:
- `README.md`: sections pubrel | Using it | Unreleased changes: one file each | Commands | The rules | Withdrawing a release | Where a prepare works, and one that does not finish | release.json | Keys enrolled by login | Releasing several packages at once | Served through jsDelivr | Security checks | Approval | Ready to re
- the usage text names 12 command(s) and 13 flag(s); the README names each

Neither the rule's words nor what it depends on (`usage`, `readme:commands`) changed since 0.9.5.

Neither the rule's words nor what it depends on (`usage`, `readme:commands`) changed since 0.9.6.

Neither the rule's words nor what it depends on (`usage`, `readme:commands`) changed since 0.9.7.
<!-- /rule -->

<!-- rule 9.3 carried -->
### §9.3 Its versioned interface is what users depend on (carried from 0.9.7, as judged for 0.9.5)

Verdict: met. The README's "Versioning" section names the interface: commands and flags (the commands table), exit codes (0 or 1), the output meant for scripts, and the files and workflow it reads. Since v0.9.4 the interface gains the `signer` command, whose output is one key identifier on stdout, meant for scripts. `release.json` gains the `keys` field. #143 makes a `sig` object with no `alg` fail to verify. Each is recorded as `added`, and none removes or changes a command, flag or field a user relied on. A `release.json` without `keys` reads and verifies as before. So 0.9.5 is right. `signer` exits 1 with a message on stderr when a login has no ML-DSA-87 key or more than one, which is the documented rule.

What the machine found:
- since v0.9.4: commands added `signer`, removed none; flags added none, removed none

Neither the rule's words nor what it depends on (`usage`, `readme:commands`) changed since 0.9.5.

Neither the rule's words nor what it depends on (`usage`, `readme:commands`) changed since 0.9.6.

Neither the rule's words nor what it depends on (`usage`, `readme:commands`) changed since 0.9.7.
<!-- /rule -->

<!-- rule 9.5 carried -->
### §9.5 Its usage text is documentation (carried from 0.9.7, as judged for 0.9.5)

Verdict: met. `pubrel --help` exits 0 and prints 47 lines to stdout and nothing to stderr. Against v0.9.4 it gains only the three lines for `signer LOGIN`: "the one ML-DSA-87 key release.json enrols for a GitHub login under `keys`: what an approved release is signed with". The README's row says the same and adds when it fails. `pubrel signer` with no login prints "usage: pubrel signer LOGIN" and exits 1.

Neither the rule's words nor what it depends on (`usage`, `readme:commands`) changed since 0.9.5.

Neither the rule's words nor what it depends on (`usage`, `readme:commands`) changed since 0.9.6.

Neither the rule's words nor what it depends on (`usage`, `readme:commands`) changed since 0.9.7.
<!-- /rule -->

<!-- rule 9.8 carried -->
### §9.8 Related tools (carried from 0.9.7, as judged for 0.9.5)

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
<!-- /rule -->

## Sections met

- **Fixed before release, after `eead0f6` (findings 17 and 18, blocking, from the judgement for pubrel#160).**
  - 17: the README now says when a release branch's name is shortened, what it becomes (`release/<first tag>+<n>-more-<hash>`), the short title, and that the release's commits name every tag on a `Release tags:` line, which `ready` reads.
  - 18: the change row, `require_pub`'s doc and the README now say pub 0.7 is admitted ahead of its release, on pubrel#160's run against publet main's `pub`, and that 0.6.1 is the latest released. Whether to admit an unreleased minor version at all is a person's decision; the text is now true.
  What the findings said:
  17. **§5.5, the README names a release branch that pubrel no longer always makes** (`README.md:349-350`). It says "The branch is `release/` and the tags joined by `+`". Since pubrel#160, a release whose joined name would pass 255 bytes is cut on `release/<first tag>+<n>-more-<hash>` (`src/unfinished.rs:87-109`), with the title "Release <first tag> and <n> more" (`:117-124`). The new scenario at `tests/features/multi.feature:96` shows exactly that. publet's 27-package release, the case #160 was made for, is one of them. The README says nothing of the short name, the short title, or the `Release tags:` line that `ready` reads to find the release still open. Fix, in the README only: say when the name is shortened, what it then is, and that both commits name every tag on a `Release tags:` line, which `ready` reads.
  18. **§10.1 and §9.2, `pub` 0.7.0 is described as released and tested, and it is neither** (`corpus/publets/pkg.pubrel/unreleased/20261218T143001Z-drives-pub-0-7.json`, `src/record.rs:684-695`, `README.md:616`).
      - The change row says "pub 0.7.0 changes only its command line …, and the suite passes against it". `require_pub`'s doc says the same, ending "as its suite passing against each confirms". The README says pubrel drives "a released `pub` (0.1 to 0.7)".
      - There is no `pub` 0.7.0. On 2026-12-18, `git ls-remote --tags` on Sustenaut/publet lists `v0.6.0` and `v0.6.1` and no 0.7 tag. publet-cli's manifest on publet's main (`8d33cfb`, `porcelain/Cargo.toml`) says 0.6.1. Its unreleased rows hold one `changed` row, the command-line rules, and three `internal` rows. So what 0.7.0 will change is planned, not done, and more could land before it is cut.
      - The suite has not run against a released 0.7. pubrel's CI installs `pub` v0.6.1 (`.github/workflows/ci.yml:102`). The pull request says the suite passed against publet main's `pub`, wrapped to report 0.7.0. That run is unverified here. It is also not the release the row names.
      - `require_pub`'s own doc says "A later minor version is admitted once the suite passes against it". Admitting `<0.8.0` now goes against that.
      - Not a way around a security check: `check` and `tag` verify signatures with `publet-core` and never run `pub`. What is at stake is `prepare` driving a `pub` nobody has tested with it.
      - Fix, either way: release `pub` 0.7.0 first, run `make functional PUB_BIN_DIR=<its bin>`, and keep the text. Or keep the range and reword the row and the doc to what was run, naming the publet commit. Or leave the range at `<0.7.0` until 0.7.0 is out. Choosing between these is a decision for a person.
- **The 0.9.8 judgement's finding 1, fixed before release.** A release that declares security checks no longer passes `check` or `tag` with an earlier release's security claim. `part_cid` (`src/main.rs:612-619`) takes the security part from `record::current_security` in all three places that verify a release's parts: `check_release`, `exported_cleanly` and `tag_one`. No other path verifies them. The new scenario "A release cut without its declared checks fails check, though an earlier release passed them" passes. The README's "`check` and `tag` refuse a release whose record is missing or unsigned" and `SECURITY.md:30-32` are now true.
- **The 0.9.8 judgement's finding 2, fixed before release.** `SECURITY.md:58-61` no longer says a typo cannot turn `require-approver` off. It says the value is strict, that a package may not set it `false` under the top's `true`, and that a misspelt field name is not caught. `README.md:287-288` says the same. Both match `Config::from_json`. Refusing unknown fields is finding 16, for a person to decide.
- **The 0.9.8 judgement's finding 4, answered.** The rows for the stricter `require-approver` and for refusing a release pull request that changes `release.json` are now `changed`, as the README's Versioning section (`README.md:628-650`) asks of a change to a file pubrel reads. A new `security` row records the fix to finding 1. `pubrel next --package pubrel` gives 0.10.0.
- **The 0.9.8 judgement's finding 5, answered.** `Config::read_all`'s `# Errors` (`src/record.rs:128-139`) lists the two refusals this release adds.
- **0.9.7's findings 16 and 17, answered.** `check` reads `require-approver`, with the keys and the security checks, from the base's `release.json`, since a release pull request may not change it. A value that is not a boolean is refused, and so is a package's `false` under the top's `true`. `record_parts` verifies the security claim whenever it is the current release's, so a package with no checks declared has its approval verified. `approved_by` reads only that claim. A misspelt field name is documented as ignored.
- **§9.1, §9.3 and §9.5:** carried from 0.9.7 (above). This release adds no command or flag and changes no usage text. Its changes to how `release.json` is read are recorded as `changed`.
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
| `make -k check PUB_BIN_DIR=…/pub-0.6.1/bin` (review, at `e25a1df`) | exit 0: `sync-check`, `fmt-check`, `lint`, `test` (61 unit tests), `doc`, `functional` (160 of 160 scenarios), `publish-check` (of the manifest's 0.9.7, which `prepare` bumps), `supply-chain-check`, `vet` and `deny` all pass |
| `pubrel next --package pubrel` (review, at `e25a1df`) | 0.10.0 |
| `make -k check PUB_BIN_DIR=…/pub-0.6.1/bin` (review, at `eead0f6`, after pubrel#160) | exit 0: `sync-check`, `fmt-check`, `lint`, `test` (63 unit tests), `doc`, `functional` (161 of 161 scenarios), `publish-check`, `supply-chain-check`, `vet` and `deny` all pass |
| `cargo clippy -p pubrel -- -W clippy::missing_docs_in_private_items` (at `eead0f6`) | 53 undocumented private item(s) |
| `cargo build --release`, then `pubrel next --package pubrel` (at `eead0f6`) | 0.10.0 |
| `git ls-remote --tags` on Sustenaut/publet (2026-12-18) | `v0.6.0`, `v0.6.1`; no 0.7 tag |

## Checks not run

- **`make fuzz-smoke`:** CI runs it on the release pull request.
- **`make vectors-check`:** pubrel has no test vectors, under the RS-TEST-01 exception.
- **The docs.rs build and `cargo test --doc`:** pubrel is binary only, so docs.rs renders no pages for it and it has no doctests (§9.1, §9.2).
- **Findings 1 and 16 end to end:** a run would need a hand-built claim object, or a release pull request that renames its package. Both rest on reading `record::releases`, `withdraw::strays`, `releases_here` and `tag_one`.
- **`make functional` against `pub` 0.7:** no `pub` 0.7 binary exists under `/home/david/git/scratch`, and publet has released no 0.7.0 (finding 18).
- **The suite against publet main's `pub` wrapped to report 0.7.0,** which pubrel#160's description reports: not re-run here.
- **GitHub's 255-byte ref and 256-character title limits:** unverified (finding 21).
- **`tag` refusing an earlier release's claim, end to end:** no scenario runs it. It rests on reading `tag_one`, which calls the same `part_cid` as `check_release`.

## Scopes

What each judged rule's verdict depends on, hashed by `pubrules audit prepare` at the commit audited: the next release carries each verdict whose rule and scope are unchanged, and `pubrules audit --check` refuses this report if any changes before the release. Do not edit it.

```json pubrules-audit-scopes
{
 "commit": "165a670d954b7328dc787ac93c999948c3cd5bac",
 "files": {
  "each:docs": {
   "README.md": "f0a67b90c32d260cf3632be0a486a11618745ce84ae624e83654b6e74be1dc63",
   "SECURITY.md": "e79d766afa20434f122950391fc5aa7c1d790dacc1e7713bd4db19e14b716603"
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
   "tests/features/security.feature": "5a64a2390c1ee5389316b2d122bf615ad4909052fdef1fd617151c3d4f89c4c7",
   "tests/features/summary.feature": "134cbf5f4eba46830c9d81a6a9dbb938a2ebcedc5b673eba73c4b16a262cc1ae",
   "tests/features/tag.feature": "ef538cf8d497b66ad82cf989a131d1a7b9470629d0b4c3abb3d5bc82513d21d6",
   "tests/features/unfinished.feature": "fba93f636dc78c9d01f5f86d66ebed8b9a14125248a55f4534cb803eec2201b3",
   "tests/features/verify.feature": "fb61305739d4a784d67e8811b5801ac182b14afce75f84ec817e195aa5f53d79",
   "tests/features/withdraw.feature": "29c8539cef5931de45365fcaef9bd999310f2894fc5b8d32556a4aef2e6c0e89"
  },
  "each:sources": {
   "src/api.rs": "174d716591dd0e5decb619949578d88289dd413df5e2dfd78bceeeab33d375dd",
   "src/jsdelivr.rs": "36d518694f0128c76a894da4bca5a873a2fff39d340557f35b18958726bbb0eb",
   "src/main.rs": "dfdd358aa05f40fddf577cd1e003670ae827a58d5377ff4d36a4342efdb538ba",
   "src/manifest.rs": "ccdd7e2353b20c0607fb4acd5efee7048fd77aa783e3c8bfa15b194e5ee0d87a",
   "src/order.rs": "c1637b740efca8f6632769546fcdf80b4e6195f7c4fa872d0b879531357c38e8",
   "src/published.rs": "cd3e187283f3e62fe9428ce658911c1c0f553af81c452620049efe618d1619f4",
   "src/ready.rs": "f3fcc3ff6b0ac05d8d7d1037de31d128f212eb7c4cadd7f5fea8e4eb3fac9395",
   "src/record.rs": "d99df31f0b1a5eac9d34069ba204b17660da0cf1bc61aac117043362e2452f73",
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
   "parts": {
    "manifest:dev-dependencies": "de602b621975225ce108f16075ceaba8cefc28f08125acdc115e36aa3479ebbb",
    "tests": "993e855b485dfad56b1bf3622bb897df7cf732c9b49e9216ec80f2782d8fbf2e"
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
    "readme": "f0a67b90c32d260cf3632be0a486a11618745ce84ae624e83654b6e74be1dc63"
   },
   "status": "judged",
   "text": "bcc459163f8cd1d3eb1351cd664a8eda29d5cb1b0603ea5066da3f1ab7b97f98"
  },
  "7.1": {
   "parts": {
    "manifest:dependencies": "dfc2bb4deaee4352d581edae7c72d6462cd8a5d4d171c98eaec6c7af67c0022a",
    "release-json:security": "f07cd03df12c887532c69b9cc8c0f616c00cb337a30ebcbcbc212fab61f99155",
    "security": "baa50b5ee0309240e95d6deb2e95961955f427db66d6658fbea76186e37389a1",
    "workflows": "5871df388f002fd7dcdd6e165d725b5959685e8d891d627b9dffff13012e1e89"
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
