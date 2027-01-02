Feature: The changelog is a view of the package publet
  CHANGELOG.md is generated from the published release records, newest
  first, and never edited by hand.

  Background:
    Given a scratch directory
    And the program under test is "pubrel"

  Scenario: Releases appear newest first
    Given a cargo package released at version "0.1.0"
    And it is released again with "added" "a later feature"
    When I run "pubrel changelog"
    Then it succeeds
    And CHANGELOG.md lists "0.1.1" before "0.1.0"
    And CHANGELOG.md has "a later feature" under "### Added"

  @rule:pubrel.changelog-is-the-record
  Rule: A release's changelog says what its signed record says

    Scenario: A release whose changelog was edited fails check
      Given a cargo package released at version "0.1.0"
      When a branch records "added" "a feature" and is released
      And "CHANGELOG.md" has "a feature" replaced by "another feature"
      And I run "pubrel check origin/main"
      Then it fails
      And stderr mentions "CHANGELOG.md is not what the package publet gives"

    Scenario: A release without its changelog fails check
      Given a cargo package released at version "0.1.0"
      When a branch records "added" "a feature" and is released
      And "CHANGELOG.md" is deleted and not staged
      And I run "pubrel check origin/main"
      Then it fails
      And stderr mentions "Run `pubrel changelog` and commit the file"
