Feature: The release workflow gets the release app's token from an engine
  Where a service holds the release GitHub App's key, .github/workflows/release.yml's job on
  main shows it the run's own OIDC token and is given a token for that repository alone. It
  asks only when `pubrel tag --due` names a tag, and the key, where the job has it, is for the
  day the service gives none.

  Background:
    Given a scratch directory
    And the release workflow asks the engine "https://engine.test", twice at most

  @rule:pubrel.ci.engine-token
  Rule: The engine's token is masked before it is handed on, and no secret is an argument

    Scenario: The engine gives a token
      Given GitHub gives the run an OIDC token
      And the engine answers 201 with {"token": "ghs_one", "expires_at": "2027-01-02T11:00:00Z"}
      When the workflow asks for the token
      Then it succeeds
      And the step's output "token" is "ghs_one"
      And it prints "::add-mask::ghs_one"
      And no program was given "ghs_one", "the-request-token" or "the-oidc-token" as an argument
      And "curl" was run with arguments matching "* https://github.test/oidc?v=1&audience=https://engine.test"

  @rule:pubrel.ci.engine-again
  Rule: An engine that does not answer is asked again, and one that says no is not

    Scenario: An engine that is being deployed gives the token the second time
      Given GitHub gives the run an OIDC token
      And the engine answers 503 with {"refused": "journal-refused"}
      And then the engine answers 201 with {"token": "ghs_two"}
      When the workflow asks for the token
      Then it succeeds
      And the step's output "token" is "ghs_two"

    Scenario: An engine that cannot be reached is asked again, then nothing is tagged
      Given GitHub gives the run an OIDC token
      And the engine cannot be reached
      When the workflow asks for the token
      Then it fails
      And the engine was asked 2 times
      And it prints "Nothing is tagged"

    Scenario: An engine that refuses is asked once, and its reason is said
      Given GitHub gives the run an OIDC token
      And the engine answers 403 with {"refused": "not-a-release-repository"}
      When the workflow asks for the token
      Then it fails
      And the engine was asked 1 times
      And it prints "HTTP 403, not-a-release-repository"
      And the step has no output

    Scenario: A run that GitHub gives no OIDC token asks the engine nothing
      Given GitHub gives the run no OIDC token
      When the workflow asks for the token
      Then it fails
      And the engine was asked 0 times
      And it prints "GitHub gave no OIDC token"

    Scenario: An answer that is no JSON is a failure like another
      Given GitHub gives the run an OIDC token
      And the engine answers 502 with <html>
      When the workflow asks for the token
      Then it fails
      And it prints "HTTP 502, no reason"

  @rule:pubrel.ci.engine-key
  Rule: Where the job has the release app's key, an engine that gives no token stops no release

    Scenario Outline: The key is used in the engine's place, with a warning
      Given GitHub gives the run an OIDC token
      And the engine answers <status> with {"refused": "<reason>"}
      And the job has the release app's key
      When the workflow asks for the token
      Then it succeeds
      And the step has no output
      And it prints "::warning title=The engine gave no token::HTTP <status>, <reason>."

      Examples:
        | status | reason                   |
        | 503    | no-release-key           |
        | 403    | not-a-release-repository |

  @rule:pubrel.ci.due
  Rule: A tag is made for each package that can have one, though another package cannot

    Scenario Outline: What is due decides whether a token is asked for
      Given `pubrel tag --due` prints "<tags>" and exits <code>
      When the workflow looks what is due
      Then it <ends>
      And the step has <output>

      Examples:
        | tags   | code | ends     | output                    |
        | v0.1.0 | 0    | succeeds | the output "any" as "true" |
        | v0.1.0 | 1    | succeeds | the output "any" as "true" |
        |        | 0    | succeeds | no output                 |
        |        | 1    | fails    | no output                 |

  @rule:pubrel.ci.two-jobs
  Rule: The job a pull request runs may only read

    Scenario: Only the job for a push to main may write or ask for an OIDC token
      When I read the release workflow's jobs
      Then "release" runs on everything but a push to main, and may only read contents
      And "tag" runs on a push to main alone, and may write contents and ask for an OIDC token
      And "release" is given no secret
