Feature: A release carries a signed record of its security checks
  release.json may declare security checks -- commands such as `cargo deny
  check` -- and facts to keep beside them. `prepare` runs them before it
  releases anything and records what ran as a `security` claim in the
  package publet, signed with the release. A failing check stops the
  release; check and tag refuse a release whose record is missing or
  unsigned.

  Background:
    Given a scratch directory
    And the program under test is "pubrel"
    And a cargo package released at version "0.1.0"

  @rule:pubrel.security.recorded
  Rule: The declared checks run before a release, which records what they said

    Scenario: The checks run, and the release records them
      Given release.json declares the security check "advisories" that prints "advisories ok" with tool "cargo-deny 9.9.9"
      And release.json declares the security fact "advisory database" that prints "abc1234"
      And the unreleased changes "fixed" pushed to main
      When I run "pubrel prepare"
      Then it succeeds
      And the published security record lists the check "advisories" with "advisories ok" from "cargo-deny 9.9.9"
      And the published security record lists the fact "advisory database" as "abc1234"
      And CHANGELOG.md has "advisories: `printf 'checking\nadvisories ok\n'` (cargo-deny 9.9.9) -- advisories ok" under "### Security checks"

    Scenario: A warning on stderr does not stand in for the check's summary
      Given release.json declares the security check "advisories" that prints "advisories ok" and warns "duplicate entries for crate syn"
      And the unreleased changes "fixed" pushed to main
      When I run "pubrel prepare"
      Then it succeeds
      And the published security record lists the check "advisories" with "advisories ok" from "cargo-deny 9.9.9"

    Scenario: The changelog shows a release's own security record, not an abandoned attempt's
      Given release.json declares the security check "advisories" that prints "advisories ok" with tool "cargo-deny 9.9.9"
      And the unreleased changes "fixed" pushed to main
      And a release is cut and its branch abandoned as "abandoned"
      And main moves on with "fixed" "a second fix"
      And pubrel "withdraw abandoned" has run
      And release.json declares the security check "licences" that prints "licences ok" with tool "cargo-deny 9.9.9"
      When the release is cut again
      And the abandoned branch's objects are added to the release branch
      And I run "pubrel changelog"
      Then it succeeds
      And CHANGELOG.md has "licences: `printf 'checking\nlicences ok\n'` (cargo-deny 9.9.9) -- licences ok" under "### Security checks"

  @rule:pubrel.security.stops
  Rule: A check that fails, or whose tool is not the pinned one, stops the release before anything changes

    Scenario: A failing check stops the release before anything changes
      Given release.json declares the security check "advisories" that fails
      And the unreleased changes "fixed" pushed to main
      When I run "pubrel prepare"
      Then it fails
      And stderr mentions "security check `advisories` failed, so nothing is released"
      And stderr mentions "RUSTSEC-0000-0000"
      And the manifest states "0.1.0"
      And the unreleased list holds "fixed" "a fixed change"

    Scenario: A check does not run a stale tool from .venv
      Given release.json declares the security check "quality audit current" that runs ".venv/bin/pubrules audit --check"
      And tests/requirements.lock pins pubrules "0.15.2" and .venv has pubrules "0.9.1"
      And the unreleased changes "fixed" pushed to main
      When I run "pubrel prepare"
      Then it fails
      And stderr mentions ".venv has pubrules 0.9.1, but tests/requirements.lock pins 0.15.2: run `make venv`"
      And the manifest states "0.1.0"

    Scenario: A fact is not read with a stale tool from .venv
      Given release.json declares the security fact "built files" that runs ".venv/bin/pubrules derived --sums"
      And tests/requirements.lock pins pubrules "0.15.2" and .venv has pubrules "0.9.1"
      And the unreleased changes "fixed" pushed to main
      When I run "pubrel prepare"
      Then it fails
      And stderr mentions ".venv has pubrules 0.9.1, but tests/requirements.lock pins 0.15.2: run `make venv`"
      And the manifest states "0.1.0"

    Scenario Outline: What a release is signed with is not given to its checks and facts
      Given release.json declares the security fact "seen" that runs "echo saw ${<variable>:-nothing}"
      And the unreleased changes "fixed" pushed to main
      And the environment sets "<variable>" to "a-secret"
      When I run "pubrel ready --json"
      Then it succeeds
      And the JSON it prints has "results.0.result" equal to "saw nothing"

      Examples:
        | variable      |
        | PUB_SIGNER    |
        | RELEASE_TOKEN |

  @rule:pubrel.record.one-release
  Rule: A release branch holds one release record, of the version it releases

    Scenario: A release branch that adds a release record of its own version fails check
      Given it is released again with "fixed" "one"
      When a branch records "fixed" "two" and is released
      And the release branch adds a release record of the same version and commit, reached by a supersedes edge from the release
      And I run "pubrel check origin/main"
      Then it fails
      And stderr mentions "supersedes 2 claims"

    Scenario: A release whose lock names a release record of another version fails check
      Given it is released again with "fixed" "one"
      When a branch records "fixed" "two" and is released
      And the release branch's lock names the release record its release supersedes
      And I run "pubrel check origin/main"
      Then it fails
      And stderr mentions "states 0.1.1, not 0.1.2"

  @rule:pubrel.checks-declared
  Rule: A release that records none of the checks release.json declares fails check

    Scenario: A release cut without its declared checks fails check, though an earlier release passed them
      Given release.json declares the security check "advisories" that prints "advisories ok" with tool "cargo-deny 9.9.9"
      And it is released again with "fixed" "one"
      And release.json declares no security checks
      When a branch records "fixed" "two" and is released
      And release.json now declares the security check "advisories" that prints "advisories ok" with tool "cargo-deny 9.9.9"
      And main gets the same release.json
      And I run "pubrel check origin/main"
      Then it fails
      And stderr mentions "declares security checks, but the release of demo records none"

    Scenario: A release cut without its declared checks fails check
      When a branch records "fixed" "an overflow" and is released
      And release.json now declares the security check "advisories" that prints "advisories ok" with tool "cargo-deny 9.9.9"
      And main gets the same release.json
      And I run "pubrel check origin/main"
      Then it fails
      And stderr mentions "declares security checks, but the release of demo records none"

  @rule:pubrel.published.record-signed
  Rule: A release whose security record lost its signature fails check

    Scenario: A release whose security record lost its signature fails check
      Given release.json declares the security check "advisories" that prints "advisories ok" with tool "cargo-deny 9.9.9"
      When a branch records "fixed" "an overflow" and is released
      And the security record's signatures are removed
      And I run "pubrel check origin/main"
      Then it fails
      And stderr mentions "has no valid signature by"

    Scenario: An approved release whose approval record lost its signature fails check
      Given release.json enrols its key for "octo-cat"
      And the unreleased changes "fixed" pushed to main
      And the plan pubrel ready prints is approved, its SHA-256 and commit set in the environment
      When I run "pubrel prepare --approved-by octo-cat --approval https://github.com/o/r/pull/7"
      And the security record's signatures are removed
      And I run "pubrel check origin/main"
      Then it fails
      And stderr mentions "has no valid signature by"

  @rule:pubrel.security.approval
  Rule: A release records who approved it, where, which plan and from which commit, or that nobody did

    Scenario: A release approved in CI records who approved it, where, and what
      Given release.json declares the security check "advisories" that prints "advisories ok" with tool "cargo-deny 9.9.9"
      And the unreleased changes "fixed" pushed to main
      And the plan pubrel ready prints is approved, its SHA-256 and commit set in the environment
      When I run "pubrel prepare --approved-by octo-cat --approval https://github.com/o/r/pull/7"
      Then it succeeds
      And the published security record lists the approval "approved_by" as "octo-cat"
      And the published security record lists the approval "approval" as "https://github.com/o/r/pull/7"
      And the published security record lists the approval of the plan and commit approved
      And the published security record lists the approval "cut_sha" as main's commit
      And the published security record lists the check "advisories" with "advisories ok" from "cargo-deny 9.9.9"
      And CHANGELOG.md has "approved_by: octo-cat" under "### Security checks"

    Scenario: The approval may come from the environment alone, and holds over a commit that changes nothing
      Given the unreleased changes "fixed" pushed to main
      And the plan pubrel ready prints is approved, its SHA-256 and commit set in the environment
      And the environment sets "PUBREL_APPROVED_BY" to "octo-cat"
      And the environment sets "PUBREL_APPROVAL" to "https://github.com/o/r/pull/7"
      And an empty commit is pushed to main
      When I run "pubrel prepare"
      Then it succeeds
      And the published security record lists the approval "approved_by" as "octo-cat"
      And the published security record lists the approval "cut_sha" as main's commit

    Scenario: A release cut on a laptop records no approval
      Given release.json declares the security check "advisories" that prints "advisories ok" with tool "cargo-deny 9.9.9"
      And the unreleased changes "fixed" pushed to main
      When I run "pubrel prepare"
      Then it succeeds
      And the published security record lists no approval

    Scenario: An approval needs all four of who, where, what and from which commit
      Given the unreleased changes "fixed" pushed to main
      When I run "pubrel prepare --approved-by octo-cat --approval https://github.com/o/r/pull/7"
      Then it fails
      And stderr mentions "a release's approval needs all of --approved-by, --approval, --approved-plan and --approved-sha"
      And stderr mentions "missing --approved-plan, --approved-sha"
      And the manifest states "0.1.0"

  @rule:pubrel.approval-current
  Rule: A change that landed after the approval stops the release

    Scenario: A change that landed after the approval stops the release
      Given the unreleased changes "fixed" pushed to main
      And the plan pubrel ready prints is approved, its SHA-256 and commit set in the environment
      And main moves on with "added" "a change nobody approved"
      When I run "pubrel prepare --approved-by octo-cat --approval https://github.com/o/r/pull/7"
      Then it fails
      And stderr mentions "new changes landed after approval"
      And the manifest states "0.1.0"
      And origin has no branch "release/v0.1.1"

  @rule:pubrel.published.approver-key
  Rule: An approved release is signed by a key enrolled for its approver

    Scenario: An approved release is signed by a key enrolled for its approver
      Given release.json enrols its key for "octo-cat"
      And the unreleased changes "fixed" pushed to main
      And the plan pubrel ready prints is approved, its SHA-256 and commit set in the environment
      When I run "pubrel prepare --approved-by Octo-Cat --approval https://github.com/o/r/pull/7"
      Then it succeeds
      And the published security record lists the approval "approved_by" as "Octo-Cat"

    Scenario: A release approved by one login and signed by another's key fails check
      Given release.json enrols its key for "octo-cat"
      And the unreleased changes "fixed" pushed to main
      And the plan pubrel ready prints is approved, its SHA-256 and commit set in the environment
      When I run "pubrel prepare --approved-by octo-cat --approval https://github.com/o/r/pull/7"
      And release.json enrols that key for "mona" instead
      And main gets the same release.json
      And I run "pubrel check origin/main"
      Then it fails
      And stderr mentions "approved by octo-cat, and release.json enrols no key for octo-cat"

    Scenario: An approver whose key is not the corpus's author stops the release
      Given release.json enrols its key for "mona"
      And the unreleased changes "fixed" pushed to main
      And the plan pubrel ready prints is approved, its SHA-256 and commit set in the environment
      When I run "pubrel prepare --approved-by octo-cat --approval https://github.com/o/r/pull/7"
      Then it fails
      And stderr mentions "octo-cat approved this release, but the corpus signs as"
      And the manifest states "0.1.0"
      And origin has no branch "release/v0.1.1"

  @rule:pubrel.record.require-approver
  Rule: Where release.json requires an approver, a release without one is not cut and fails check

    Scenario: With require-approver, a release without an approver is not cut
      Given release.json enrols its key for "octo-cat"
      And release.json requires an approver
      And the unreleased changes "fixed" pushed to main
      When I run "pubrel prepare"
      Then it fails
      And stderr mentions "so a release needs `--approved-by LOGIN`"
      And the manifest states "0.1.0"
      And origin has no branch "release/v0.1.1"

    Scenario: With require-approver, a release that records no approver fails check
      Given release.json enrols its key for "octo-cat"
      And the unreleased changes "fixed" pushed to main
      When I run "pubrel prepare"
      And release.json requires an approver
      And main gets the same release.json
      And I run "pubrel check origin/main"
      Then it fails
      And stderr mentions "records no approver; cut it with `pubrel prepare --approved-by LOGIN`"

    Scenario: With require-approver, an approved release passes check
      Given release.json enrols its key for "octo-cat"
      And release.json requires an approver
      And the unreleased changes "fixed" pushed to main
      And the plan pubrel ready prints is approved, its SHA-256 and commit set in the environment
      When I run "pubrel prepare --approved-by octo-cat --approval https://github.com/o/r/pull/7"
      And I run "pubrel check origin/main"
      Then it succeeds

    Scenario: require-approver is true or false, nothing else
      Given release.json enrols its key for "octo-cat"
      And release.json sets require-approver to the JSON "true"
      When I run "pubrel next"
      Then it fails
      And stderr mentions "demo: `require-approver` at the top of release.json must be true or false, not \"true\""

  @rule:pubrel.release-json-fixed
  Rule: A release pull request may not change release.json

    Scenario: A release pull request may not change release.json
      Given release.json enrols its key for "octo-cat"
      And release.json requires an approver
      And the unreleased changes "fixed" pushed to main
      And the plan pubrel ready prints is approved, its SHA-256 and commit set in the environment
      When I run "pubrel prepare --approved-by octo-cat --approval https://github.com/o/r/pull/7"
      And release.json enrols that key for "mona" instead
      And I run "pubrel check origin/main"
      Then it fails
      And stderr mentions "a release pull request may not change release.json"
