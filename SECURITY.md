# Security

## Reporting a vulnerability

Report it privately through GitHub:
**[report a vulnerability](https://github.com/Sustenaut/pubrel/security/advisories/new)**
(the repository's Security tab, "Report a vulnerability"). Please don't open
a public issue for it.

Say which version and command are affected, how to reproduce it, and what
an attacker could do. You'll get a reply in the advisory.

## Supported versions

Releases are cut only from `main`: `pubrel prepare` refuses to cut one
from anywhere else. So a fix is released as the next version of pubrel.
Earlier versions get no separate fixes.

## What pubrel checks for you

`pubrel check` and `pubrel tag` read the package publet and verify it with
`publet-core`, without `pub`:

- every object they read must hash to the identifier that names it;
- a release's `identity` and `release` claims must carry a valid signature
  (ML-DSA-87, or legacy Ed25519) by a key `release.json` trusts: every key
  enrolled under `keys`, by GitHub login, or, when it enrols none, the one
  key it names in `key`. When the release names who approved it, only that
  login's keys count (see below).
  So must its `security` claim when `release.json` declares security
  checks or the release records an approver, and its `summary` claim when
  it has one.

On a release pull request, `check` also refuses a changelog that is not
what the package publet gives.

If `release.json` has neither `key` nor `keys`, they print a warning and do
not check signatures. A key is trusted because the repository names it, so a
change to `key` or `keys` is a change to `release.json`, reviewed like any
other. `check` refuses a release pull request that changes `release.json`
at all: a release is checked against the keys, approver rule and security
checks its base holds, and cannot change them for itself. When it enrols `keys`, `prepare --approved-by LOGIN` refuses before
anything changes unless the corpus's author is a key enrolled for that login.

A key counts only while `release.json` trusts it directly. A key reached
only through a rotation -- the newer key's object names it in `rotates`, and
both keys signed that object for the purpose `rotation` (publet spec
Section 10.5) -- never counts. A key still enrolled under `keys` counts even
after another key rotates from it, as during a succession, until a reviewed
pull request removes it; from then on it signs no new release, since
`check` and `tag` verify only the release being cut. Nothing a branch adds to the corpus, such as
a copied later release, changes this. pubrel follows at most 64 rotations,
only to name the key that succeeded the signer when it refuses one.

When `release.json` enrols `keys` and a release's security claim names who
approved it (`approved_by`), `check` and `tag` count only a signature by a
key enrolled for that login, and refuse a claim that names more than one.
A release cut on a laptop records no approver, and any enrolled key counts
for it, unless `release.json` sets `"require-approver": true`: then
`prepare`, `check` and `tag` refuse a release that names no approver. The
setting must be `true` or `false`, and anything else is refused. A package
may not set it `false` under the top's `true`. A misspelt field name is not
caught: pubrel ignores fields of `release.json` it does not know, so review
a change to `release.json` as code. The claim that names the approver is
signature-checked like the identity and release claims.

`pubrel prepare` runs the commands that `release.json`'s `security` section
declares, with `sh -c`, on the machine of whoever cuts the release. Treat
`release.json` as code. `check` and `tag`, which run in CI, do not run those
commands. The commands run without `PUB_SIGNER` and the `RELEASE_TOKEN` it uses, which
a release cut in CI is signed with. That keeps the two from a command that
prints its environment. It does not contain a hostile one.

## What is checked in pubrel itself

**On every pull request, in the merge queue, and on every push to `main`, CI
runs:**

- `cargo fmt --check`;
- `cargo clippy` with the `all` and `pedantic` groups, `unwrap_used`,
  `expect_used` and `panic`, and warnings as errors;
- `cargo doc`, with warnings as errors;
- the unit tests, on Linux, macOS and Windows;
- the Gherkin suite, which runs the built binary against throwaway
  repositories;
- `make vectors-check`: the test vectors are what `tools/vectors/generate.py`
  makes from their independent sources;
- on a pull request, `pubrel check`, through pubrel's own release
  workflow built from the checkout;
- `cargo deny check`: fails on any crate in the dependency tree with a
  RustSec advisory (vulnerable, unmaintained, unsound, or yanked), on a
  licence outside the permissive list, and on any source but crates.io
  (`deny.toml`);
- `cargo vet`: every dependency is covered by an audit imported from
  Mozilla, Google, the Bytecode Alliance, Zcash, ISRG or Embark Studios, by
  a publisher those organisations trust, or by an exemption that records
  the evidence that does exist (`supply-chain/`). publet-core and pubsign
  are trusted as this project's own crates. aws-lc-rs and aws-lc-sys, the
  AWS-LC code that verifies ML-DSA-87 signatures, are trusted through their
  publisher (justsmth) on this project's own decision of 2026-12-14, not on
  an imported audit. curve25519-dalek 5.1.0 is covered by an
  exemption for 5.0.0 and this project's own audit of what changed since;
- OSV-Scanner, against the dependencies in `Cargo.lock`;
- on a pull request, GitHub's dependency review of what it adds.

**In the merge queue and on every push to `main`, CI also runs:**

- the tests on a 32-bit (i686) and a big-endian (s390x) target, under
  emulation, and a build on the minimum Rust version;
- fuzzing of part of what `check` reads from a pull request:
  `release.json`, the unreleased changes, the corpus lock and the manifests,
  with the version arithmetic, and of what `propose` reads of a branch
  (`fuzz/`). Every input that once found a bug
  is replayed first (`fuzz/regressions/`). The package publet's objects,
  which `check` reads and verifies on a release pull request, are covered
  by the Gherkin suite and unit tests, and not fuzzed.

**How a release is cut:** by hand with `pubrel prepare` from `main`, or
from a label. A pull request labelled `release-pubrel` merges, CI passes on
`main`, and the `label-release` job (pubrules' `release.yml`, pinned by
tag) runs `pubrel ready` and comments the plan on the pull request. It
holds no secret. Once a member of package-release-squad approves the
`release-pubrel` environment, the convergence engine checks the approver
and the release is cut and signed with that approver's key. It is cut in a
Job of the engine's own or in the workflow's approved job. In the second case
the key never reaches the runner. The job is given a token for that one
release, and with it the engine signs what the job asks it to sign. The engine
checks the finished commit before it pushes it.
A labelled pull request that records no change gets a comment saying there
is nothing to release, and no approval is asked for.
Either way, `check` and `tag` verify the release as above.

**How a release reaches its users:** `crates.yml` starts when the release is
published, and takes only a tag whose commit is on `main`. It attaches the
packaged `.crate`, then uploads it to crates.io by trusted publishing, so no
registry token is stored. It fails if crates.io's checksum is not the attached
file's. It also attaches an archive of a static Linux binary
(`x86_64-unknown-linux-musl`), with the archive's SHA-256 and a build provenance
attestation of the archive. `gh attestation verify ARCHIVE --repo
Sustenaut/pubrel` checks the archive, not the binary unpacked from it.

**In the package:** [`SUPPLY-CHAIN.md`](SUPPLY-CHAIN.md) lists every crate
pubrel builds, for any target, whether it runs code at build time, and how
it is vouched for. It is generated, and CI fails if it is stale.

**In every release:** `pubrel prepare` runs `cargo deny`, `cargo vet`, the
report's check, and a check that a current quality audit of the release
(`audit/pubrel-X.Y.Z.md`, by `pubrules audit --check`) counts nothing that
blocks it, before cutting a release, and records them as a signed
`security` claim in pubrel's package publet: each command, its tool and
version, and its summary, beside the RustSec database revision and the
audit sets imported. The changelog and the GitHub release list it.

**Fuzzing found** one bug before pubrel was published: bumping a version
whose part to bump was already `u64::MAX` panicked, where it should
refuse. Overflow is checked in pubrel's release builds, so a pull request
could make `check` crash. It is fixed, with a regression test.

**In the code:** `unsafe` is forbidden (`unsafe_code = "forbid"` in
`Cargo.toml`). Release builds keep integer overflow checks
(`overflow-checks = true`).
