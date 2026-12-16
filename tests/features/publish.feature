Feature: A crate is published only from its release's tag
  A registry such as crates.io takes a version once, so `pubrel publish`
  runs `cargo publish` only from a clean checkout whose HEAD is the commit
  the manifest version's tag names, of a version the package publet
  records as released: the bytes published are the bytes the signed
  release describes.

  Background:
    Given a scratch directory
    And the program under test is "pubrel"

  Scenario: A released, tagged crate is published from its tag
    Given a cargo package released at version "0.1.0"
    And the tag "v0.1.0" already exists
    And a stand-in "cargo"
    When I run "pubrel publish"
    Then it succeeds
    And it prints "demo 0.1.0 from v0.1.0"
    And "cargo" was run with "publish --locked --manifest-path Cargo.toml"

  Scenario: A dry run is cargo's dry run
    Given a cargo package released at version "0.1.0"
    And the tag "v0.1.0" already exists
    And a stand-in "cargo"
    When I run "pubrel publish --dry-run"
    Then it succeeds
    And "cargo" was run with "publish --locked --manifest-path Cargo.toml --dry-run"

  Scenario: A commit after the tag is not published
    Given a cargo package released at version "0.1.0"
    And the tag "v0.1.0" already exists
    And the unreleased changes "fixed" pushed to main
    And a stand-in "cargo"
    When I run "pubrel publish"
    Then it fails
    And stderr mentions "git switch --detach v0.1.0"
    And "cargo" was not run

  Scenario: A tag only this clone holds is not published
    Given a cargo package released at version "0.1.0"
    And the tag "v0.1.0" exists here and not on origin
    And a stand-in "cargo"
    When I run "pubrel publish"
    Then it fails
    And stderr mentions "origin has no tag v0.1.0"
    And "cargo" was not run

  Scenario: A version with no tag is not published
    Given a cargo package released at version "0.1.0"
    And a stand-in "cargo"
    When I run "pubrel publish"
    Then it fails
    And stderr mentions "there is no tag v0.1.0 here"
    And "cargo" was not run

  Scenario: A checkout with changes git does not hold is not published
    Given a cargo package released at version "0.1.0"
    And the tag "v0.1.0" already exists
    And the unreleased changes "fixed"
    And a stand-in "cargo"
    When I run "pubrel publish"
    Then it fails
    And stderr mentions "changes git does not hold"
    And "cargo" was not run

  Scenario: A version never released is not published
    Given a released-never cargo package at version "0.1.0"
    And the tag "v0.1.0" already exists
    And a stand-in "cargo"
    When I run "pubrel publish"
    Then it fails
    And stderr mentions "is not a published release"
    And "cargo" was not run

  Scenario: Only a cargo-package is published
    Given a cargo-workspace package released at version "0.1.0"
    And a stand-in "cargo"
    When I run "pubrel publish"
    Then it fails
    And stderr mentions "publishes one crate"
    And "cargo" was not run

  Scenario: A release refreshes fuzz/Cargo.lock with the other locks
    Given a cargo package released at version "0.1.0"
    And a fuzz workspace that depends on the crate, with its own Cargo.lock
    And the unreleased changes "fixed" pushed to main
    When I run "pubrel prepare"
    Then it succeeds
    When the release branch is merged into main
    Then fuzz/Cargo.lock records "demo" at "0.1.1"
