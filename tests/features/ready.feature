Feature: ready says what prepare would release, and whether it may
  `pubrel ready` plans the release `prepare` would cut from the commit
  checked out -- each package, the version it moves from and to, its
  changes -- and runs every check `prepare` runs before it signs: the API
  check and the security checks release.json declares, the quality audit
  among them. It takes no key, makes no branch, pushes and publishes
  nothing. It prints the plan, the SHA-256 of its canonical JSON and,
  beside them, the commit it was planned from, and fails with a line per
  reason the release may not be cut, for CI to say on a pull request.

  Background:
    Given a scratch directory
    And the program under test is "pubrel"
    And a cargo package released at version "0.1.0"

  @rule:pubrel.ready.plan
  Rule: ready prints what prepare would release and what each check found, and changes nothing

    Scenario: ready prints the plan and what each check found, and changes nothing
      Given release.json declares the security check "advisories" that prints "advisories ok" with tool "cargo-deny 9.9.9"
      And the unreleased changes "fixed" pushed to main
      And this checkout, its signing key and its store are hashed
      When I run "pubrel ready"
      Then it succeeds
      And it prints a line matching "demo 0.1.0 -> 0.1.1 (v0.1.1) from *"
      And it prints "  fixed: a fixed change"
      And it prints "demo check: advisories: advisories ok"
      And it prints a line matching "plan sha256: *"
      And it prints a line matching "commit: *"
      And this checkout, its signing key and its store are unchanged
      And the current branch is "main"
      And origin has no branch "release/v0.1.1"
      And "gh" was not run

  @rule:pubrel.ready.plan-hash
  Rule: A plan's SHA-256 is the plan's alone, whenever its checks ran and from a commit that changes nothing released too

    Scenario: --json prints the plan, and its SHA-256 is that of the plan's canonical JSON
      Given release.json declares the security check "advisories" that prints "advisories ok" with tool "cargo-deny 9.9.9"
      And the unreleased changes "added,fixed" pushed to main
      When I run "pubrel ready --json"
      Then it succeeds
      And the JSON it prints has "ready" equal to "true"
      And the JSON it prints has "packages.0.from" equal to "0.1.0"
      And the JSON it prints has "packages.0.to" equal to "0.1.1"
      And the JSON it prints has "packages.0.rows.1.category" equal to "fixed"
      And the JSON it prints has "packages.0.checks.0.name" equal to "advisories"
      And the JSON it prints has "results.0.result" equal to "advisories ok"
      And the commit it prints is the one checked out
      And the plan's SHA-256 it prints is that of the plan's canonical JSON

    Scenario: The plan is the same however often the checks run
      Given release.json declares the security fact "advisory database" that prints the variable "ADVISORY_DB"
      And the unreleased changes "fixed" pushed to main
      And the environment sets "ADVISORY_DB" to "abc1234"
      And pubrel "ready --json" has run, and what it printed is kept
      When the variable "ADVISORY_DB" is now "def5678"
      And I run "pubrel ready --json"
      Then it succeeds
      And the plan's SHA-256 it prints is the one printed before

    Scenario: A commit that changes nothing released leaves the plan as it was
      Given the unreleased changes "fixed" pushed to main
      And pubrel "ready --json" has run, and what it printed is kept
      When an empty commit is pushed to main
      And I run "pubrel ready --json"
      Then it succeeds
      And the commit it prints is the one checked out
      And the plan's SHA-256 it prints is the one printed before, from another commit

  @rule:pubrel.ready.reasons
  Rule: ready fails with a line for each reason the release may not be cut

    Scenario: A release already open on origin is not ready
      Given the unreleased changes "fixed" pushed to main
      And a release is cut and pushed as "release/v0.1.1" without its pull request
      When I run "pubrel ready"
      Then it fails
      And stderr has a line matching "not ready: demo has a release open on origin, release/v0.1.1*"

    Scenario: Nothing to release is not ready
      When I run "pubrel ready"
      Then it fails
      And stderr has a line matching "not ready: nothing has changed, so there is nothing to release*"

    Scenario: Every failing check is a line of its own, and nothing is released
      Given release.json declares the security check "advisories" that fails
      And a quality audit check that finds no report for "demo"
      And the unreleased changes "fixed" pushed to main
      When I run "pubrel ready"
      Then it fails
      And stderr has a line matching "not ready: security check `advisories` failed, so nothing is released: *RUSTSEC-0000-0000"
      And stderr has a line matching "not ready: security check `quality audit current` failed, so nothing is released: *"
      And stderr mentions "./pubrules audit prepare --package demo"
      And the manifest states "0.1.0"
      And the unreleased list holds "fixed" "a fixed change"

    Scenario: --json lists each failure, and still exits non-zero
      Given release.json declares the security check "advisories" that fails
      And the unreleased changes "fixed" pushed to main
      When I run "pubrel ready --json"
      Then it fails
      And the JSON it prints has "ready" equal to "false"
      And the JSON it prints has "packages.0.to" equal to "0.1.1"
      And the JSON it prints has "failures.0.reason" equal to "security check `advisories` failed, so nothing is released: error[vulnerability]: RUSTSEC-0000-0000"

    Scenario: Changes git does not hold are not ready: the plan names a commit
      Given the unreleased changes "fixed" pushed to main
      And a file "src/lib.rs" holding "// edited"
      When I run "pubrel ready"
      Then it fails
      And stderr has a line matching "not ready: the checkout has changes git does not hold (src/lib.rs)*"

  @rule:pubrel.unfinished.merged
  Rule: A release merged into main, squashed or not, is not open

    Scenario: A release merged into main is not open
      Given the unreleased changes "fixed" pushed to main
      And a release is cut and pushed as "release/v0.1.1" without its pull request
      And "release/v0.1.1" is merged into main
      And the unreleased changes "added" pushed to main
      When I run "pubrel ready"
      Then it succeeds
      And it prints a line matching "demo 0.1.1 -> 0.1.2 *"

    Scenario: A release merged by squashing, its branch still on origin and its tag there, is not open
      Given the unreleased changes "fixed" pushed to main
      And a release is cut and pushed as "release/v0.1.1" without its pull request
      And "release/v0.1.1" is squash-merged into main and tagged "v0.1.1" on origin, its branch kept
      And the unreleased changes "added" pushed to main
      When I run "pubrel ready"
      Then it succeeds
      And it prints a line matching "demo 0.1.1 -> 0.1.2 *"
      And origin has the branch "release/v0.1.1"
