Feature: A release is checked against the key the repository names
  `release.json` names the key a release must be signed by. check and tag
  read the package publet and verify its signatures themselves, so CI
  needs no `pub`; only cutting a release, which signs, does.

  Background:
    Given a scratch directory
    And the program under test is "pubrel"
    And a cargo package released at version "0.1.0"

  @rule:pubrel.published.signed
  Rule: Where release.json names a key, a release passes check and is tagged only with that key's signature

    Scenario: A signed release passes check without pub
      When a branch records "added" "a feature" and is released
      And pub is not available
      And I run "pubrel check origin/main"
      Then it succeeds
      And it prints "release 0.1.1"

    Scenario: A signed release is tagged without pub
      When pub is not available
      And I run "pubrel tag"
      Then it succeeds
      And the tag "v0.1.0" exists and names the package publet

    Scenario: A release with no signature by the named key fails check
      When a branch records "added" "a feature" and is released
      And the release's signatures are removed
      And I run "pubrel check origin/main"
      Then it fails
      And stderr mentions "has no valid signature by"

    Scenario: A release with no signature by the named key is not tagged
      When the release's signatures are removed
      And I run "pubrel tag"
      Then it fails
      And stderr mentions "has no valid signature by"
      And no tag exists

    Scenario: A key that is not a key fails
      When a branch records "added" "a feature" and is released
      And release.json names the identity claim as its key
      And main gets the same release.json
      And I run "pubrel check origin/main"
      Then it fails
      And stderr mentions "is not an mldsa87 or ed25519 key"

    Scenario: Without a named key, the release passes with a warning
      When a branch records "added" "a feature" and is released
      And release.json names no key
      And main gets the same release.json
      And I run "pubrel check origin/main"
      Then it succeeds
      And stderr mentions "names no `key`"

    Scenario: A release signed by a key enrolled by login passes check
      Given release.json enrols its key for "octo-cat"
      When a branch records "added" "a feature" and is released
      And I run "pubrel check origin/main"
      Then it succeeds
      And it prints "release 0.1.1"

    Scenario: A release signed by no enrolled key fails check, naming them
      Given release.json enrols its key for "octo-cat"
      When a branch records "added" "a feature" and is released
      And the release's signatures are removed
      And I run "pubrel check origin/main"
      Then it fails
      And stderr mentions "the key release.json names"

  @rule:pubrel.published.unaltered
  Rule: A release record altered after it was published fails check

    Scenario: A release record altered after publishing fails
      When a branch records "added" "a feature" and is released
      And the published identity claim is altered
      And I run "pubrel check origin/main"
      Then it fails
      And stderr mentions "identifier mismatch"

  @rule:pubrel.published.retired-key
  Rule: A key that was rotated to the one release.json names signs no new release

    Scenario: A release by the retired key fails check, though the new key has released since
      Given the release key is rotated, and release.json on main names the new one
      And it is released again with "fixed" "one"
      And the retired key signs what the corpus publishes
      When a branch records "fixed" "two" and is released
      And I run "pubrel check origin/main"
      Then it fails
      And stderr mentions "a key a rotation retired signs no new release"

    Scenario: A release by the retired key is not tagged
      Given the release key is rotated, and release.json on main names the new one
      And it is released again with "fixed" "one"
      And the retired key signs what the corpus publishes
      And it is released again with "fixed" "two"
      When I run "pubrel tag"
      Then it fails
      And stderr mentions "a key a rotation retired signs no new release"
      And no tag exists

    Scenario: A release by the new key passes check
      Given the release key is rotated, and release.json on main names the new one
      When a branch records "fixed" "one" and is released
      And I run "pubrel check origin/main"
      Then it succeeds
      And it prints "release 0.1.1"

  @rule:pubrel.published.signer
  Rule: A login's signer is the ML-DSA-87 key release.json enrols for it

    Scenario: The signer is the ML-DSA-87 key enrolled for a login
      Given release.json enrols its key for "octo-cat"
      When I run "pubrel signer Octo-Cat"
      Then it succeeds
      And it prints the key release.json enrolled

    Scenario: A login with no enrolled key has no signer
      Given release.json enrols its key for "octo-cat"
      When I run "pubrel signer mona"
      Then it fails
      And stderr mentions "release.json enrols no key for mona"
