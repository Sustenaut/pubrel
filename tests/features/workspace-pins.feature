Feature: A workspace that is no package pins each crate it releases
  A repository may release every crate as a cargo-package of its own,
  with a root Cargo.toml that is only the workspace: it pins each crate in
  `[workspace.dependencies]`, and the crates depend on each other through
  it. Releasing a crate moves its pin to the new version, so the workspace
  still resolves after a breaking release, and the crates published with
  it declare the version whose API they use.

  Background:
    Given a scratch directory
    And the program under test is "pubrel"
    And a workspace of crates whose "demo" and "demo-algo" are released at version "0.1.0"
    And the workspace has a Cargo.lock

  Scenario: A compatible release raises the crate's pin
    When "demo-algo" records "fixed" "an overflow" and is released
    Then "crates/algo/Cargo.toml" states "0.1.1"
    And the workspace pins "crates/algo" at "0.1.1"
    And the workspace pins "crates/core" at "0.1.0"
    And Cargo.lock records "demo-algo" at "0.1.1"

  Scenario: A breaking release moves the pin, so the crates that depend on it still resolve
    Given "demo-algo" records "changed" "sort takes a slice" on main
    And "demo" records "fixed" "a crash" on main
    When I run "pubrel prepare --all"
    Then it succeeds
    And it prints "releasing demo-algo 0.1.0 -> 0.2.0"
    And it prints "releasing demo 0.1.0 -> 0.1.1"
    And the workspace pins "crates/algo" at "0.2.0"
    And the workspace pins "crates/core" at "0.1.1"
    And Cargo.lock records "demo-algo" at "0.2.0"
    And Cargo.lock records "demo" at "0.1.1"
