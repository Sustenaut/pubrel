Feature: a release names an audit that can be found on main, and a good one is not refused
  An audit names the commit it judged. Its author may rebase before it
  lands, main may move under it, and the nightly moves version pins, all
  before `pubrel prepare` reads it. release-flow.qnt models those steps in
  every order, under the rules as they were and as they are proposed:

  - "today": nothing checks that the audit's commit is on main, and moved
    version pins make an audit stale.
  - "fix387": the audit's commit must be an ancestor of HEAD
    (Sustenaut/pubrules#387).
  - "bothFixes": and version pins no longer count
    (Sustenaut/pubrules#405).
  - "squash": both fixes, but pull requests land squashed.

  Each search is of every state the model can reach, not a sample.

  Scenario Outline: under both fixes, <property> holds in every order
    When every run of "release-flow" under "bothFixes" is searched for one that breaks "<property>"
    Then there is no such run

    Examples:
      | property              |
      | auditedOnMain         |
      | refusesOnlyRealChange |

  Scenario Outline: the search finds what each missing rule lets happen
    When every run of "release-flow" under "<rules>" is searched for one that breaks "<property>"
    Then there is such a run
    And it goes through "<steps>"

    Examples: an audit whose commit a rebase replaced is released
      | rules | property      | steps                         |
      | today | auditedOnMain | judge, rebase, land, prepare |

    Examples: a pin that moved refuses a release nothing else changed
      | rules  | property              | steps                         |
      | today  | refusesOnlyRealChange | judge, nightly, prepare       |
      | fix387 | refusesOnlyRealChange | judge, land, nightly, prepare |

    Examples: a squash replaces the audited commit, so every audit is refused
      | rules  | property              | steps                |
      | squash | refusesOnlyRealChange | judge, land, prepare |

  Scenario: requiring the audited commit on main is enough to keep a replaced one out
    When every run of "release-flow" under "fix387" is searched for one that breaks "auditedOnMain"
    Then there is no such run

  Scenario: an audit judged again after its rebase is released
    When every run of "release-flow" under "bothFixes" is searched for one that breaks "nothingRescopedReleased"
    Then there is such a run
    And it goes through "judge, rebase, rescope, land, prepare"

  Scenario: the rules that hold still let a release happen
    When every run of "release-flow" under "bothFixes" is searched for one that breaks "nothingReleased"
    Then there is such a run
    And it goes through "judge, land, prepare"
