Feature: a key release.json no longer names never signs an accepted release
  A release key was rotated from "old" to "new", and someone still holds
  "old". Anyone may build a branch, with any published object copied into
  its corpus. key-trust.qnt models three rules for whose signature counts:

  - "chain": any key the rotation chain reaches (pubrel 0.9.5).
  - "later": the retired key counts when the branch holds a later release
    signed by its successor (#148).
  - "direct": only a key release.json on main names (#150, the rule now).

  Each search is of every state the model can reach, not a sample.

  Scenario: the rule now keeps the retired key out
    When every run of "key-trust" under "direct" is searched for one that breaks "noRetiredKey"
    Then there is no such run

  Scenario Outline: the search finds the hole in each earlier rule
    When every run of "key-trust" under "<rules>" is searched for one that breaks "noRetiredKey"
    Then there is such a run
    And it goes through "<steps>"

    Examples:
      | rules | steps             |
      | chain | rotate, cut       |
      | later | rotate, sign, cut |

  Scenario: a property that names a rule of pubrel's is one the search shows to hold
    When the properties that name a rule are read from "key-trust"
    Then each is searched in this feature under "direct", and there is no such run

  Scenario: the rule now still accepts the new key's releases
    When every run of "key-trust" under "direct" is searched for one that breaks "newKeyNeverAccepted"
    Then there is such a run
    And it goes through "rotate, cut"
