Feature: CI tags what was published, and only that
  On main, a manifest version the package publet records as released gets
  a tag naming the package publet, and a GitHub release.

  Background:
    Given a scratch directory
    And the program under test is "pubrel"

  @rule:pubrel.tag-published
  Rule: A version is tagged once, and only when the package publet records it as released

    Scenario: A published release is tagged and released
      Given a cargo package released at version "0.1.0"
      When I run "pubrel tag"
      Then it succeeds
      And the tag "v0.1.0" exists and names the package publet
      And "gh" was run with arguments matching "release create v0.1.0 *"

    Scenario: An existing tag is left alone
      Given a cargo package released at version "0.1.0"
      And the tag "v0.1.0" already exists
      When I run "pubrel tag"
      Then it succeeds
      And it prints "already exists"

    Scenario: An unpublished version is not tagged
      Given a released-never cargo package at version "0.1.0"
      When I run "pubrel tag"
      Then it succeeds
      And it prints "not a published release"
      And no tag exists

  @rule:pubrel.tag-due
  Rule: What is due to be tagged can be asked without tagging it, and fails where tagging would

    Scenario: A published release without its tag is due
      Given a cargo package released at version "0.1.0"
      When I run "pubrel tag --due"
      Then it succeeds
      And it prints:
        """
        v0.1.0
        """
      And no tag exists
      And "gh" was not run

    Scenario: A release that is tagged is not due
      Given a cargo package released at version "0.1.0"
      And the tag "v0.1.0" already exists
      When I run "pubrel tag --due"
      Then it succeeds
      And stdout is empty

    Scenario: An unpublished version is not due
      Given a released-never cargo package at version "0.1.0"
      When I run "pubrel tag --due"
      Then it succeeds
      And stdout is empty

    Scenario: What tagging would refuse is not said to be due
      Given a cargo package released at version "0.1.0"
      And main moved on since the release, changing a workflow file
      And this checkout holds main's head alone
      When I run "pubrel tag --due"
      Then it fails
      And stderr mentions "fetch-depth: 0"
      And stdout is empty

  @rule:pubrel.tag-commit
  Rule: The tag is at the commit that released the version, or is not made

    Scenario: A later run on main tags the commit that released it, not main's head
      Given a cargo package released at version "0.1.0"
      And main moved on since the release, changing a workflow file
      When I run "pubrel tag"
      Then it succeeds
      And the tag "v0.1.0" names the commit that released it

    Scenario: In GitHub Actions the tag is made with GitHub's API, at the commit that released it
      Given a cargo package released at version "0.1.0"
      And main moved on since the release, changing a workflow file
      And the environment sets "GITHUB_REPOSITORY" to "owner/demo"
      And GitHub makes tag objects
      When I run "pubrel tag"
      Then it succeeds
      And GitHub was asked for the tag object "v0.1.0" at the commit that released it, then its ref
      And no tag was pushed to origin

    Scenario: GitHub not making the tag object leaves the release untagged, and says so
      Given a cargo package released at version "0.1.0"
      And the environment sets "GITHUB_REPOSITORY" to "owner/demo"
      When I run "pubrel tag"
      Then it fails
      And stderr mentions "GitHub answered no tag object for v0.1.0"
      And "gh" was not run with arguments matching "release create *"

    Scenario: A checkout without the release's history is not tagged
      Given a cargo package released at version "0.1.0"
      And main moved on since the release, changing a workflow file
      And this checkout holds main's head alone
      When I run "pubrel tag"
      Then it fails
      And stderr mentions "fetch-depth: 0"

  @rule:pubrel.release-notes
  Rule: Release notes say how to install that release

    Scenario: Release notes say how to install that release
      Given a cargo package released at version "0.1.0"
      And release.json says a release installs with "cargo install --locked demo --version {version} # from {tag}"
      And the unreleased changes "fixed" pushed to main
      When I run "pubrel prepare"
      Then it succeeds
      And "gh" was run with arguments matching "pr create * --body *cargo install --locked demo --version 0.1.1 # from v0.1.1*"

  @rule:pubrel.jsdelivr.refreshed
  Rule: A release served through jsDelivr is refreshed there after it is made, and failing to is a warning

    Scenario: A release served through jsDelivr is warmed and its ranges purged
      Given a cargo package released at version "0.1.0"
      And release.json serves "app/app.js" through jsDelivr
      And the environment sets "GITHUB_REPOSITORY" to "owner/demo"
      And GitHub makes tag objects
      And a stand-in "curl"
      When I run "pubrel tag"
      Then it succeeds
      And it prints "jsDelivr: warmed 1 and purged 3 URLs for v0.1.0"
      And "curl" was run with arguments matching "* https://cdn.jsdelivr.net/gh/owner/demo@v0.1.0/app/app.js"
      And "curl" was run with arguments matching "* https://purge.jsdelivr.net/gh/owner/demo@0/app/app.js"
      And "curl" was run with arguments matching "* https://purge.jsdelivr.net/gh/owner/demo@0.1/app/app.js"

    Scenario: A jsDelivr failure is a warning, after the release is made
      Given a cargo package released at version "0.1.0"
      And release.json serves "app/app.js" through jsDelivr
      And the environment sets "GITHUB_REPOSITORY" to "owner/demo"
      And GitHub makes tag objects
      And a stand-in "curl" that fails, saying "curl: (22) failed"
      When I run "pubrel tag"
      Then it succeeds
      And GitHub was asked for the tag object "v0.1.0" at the commit that released it, then its ref
      And stderr mentions "warning: jsDelivr"

  @rule:pubrel.record.jsdelivr-files
  Rule: A jsDelivr file outside the repository is refused

    Scenario: A jsDelivr file outside the repository is refused
      Given a cargo package released at version "0.1.0"
      And release.json serves "../secrets" through jsDelivr
      When I run "pubrel tag"
      Then it fails
      And stderr mentions "`jsdelivr` needs `files`"
