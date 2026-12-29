Feature: The changes of a branch are calculated from what it moved
  `pubrel propose BASE` asks pubdep what the branch moved in each crate and
  works out the changes to record. What the code can't say is a question
  with a name, for the author to answer. A calculated change never claims
  less than what happened, and never more.

  The pubdep and the cargo-semver-checks here are stand-ins that say what a
  scenario tells them to, in the words of the real ones.

  Background:
    Given a scratch directory
    And the program under test is "pubrel"

  @rule:pubrel.propose.names
  Rule: A name is calculated as new, gone or changed only when it is so since the base and since the last release

    Scenario: A name that came is added
      Given a cargo crate released and tagged at "0.1.0", whose API is checked
      And pubdep says what moved:
        | since    | crate | code | lost | gained                                       |
        | the base | demo  | own  |      | pub struct demo::Reach; pub demo::Reach::x: u8 |
        | v0.1.0   | demo  | own  |      | pub struct demo::Reach; pub demo::Reach::x: u8 |
      When a branch changes "src/lib.rs"
      And I run "pubrel propose origin/main"
      Then it succeeds
      And it prints "calculated added: Adds `Reach`"
      And "cargo-semver-checks" was run with "semver-checks check-release --package demo --baseline-rev v0.1.0 --release-type minor"

    Scenario: A name that went is removed, with its impls
      Given a cargo crate released and tagged at "0.1.0", whose API is checked
      And the API breaks
      And pubdep says what moved:
        | since    | crate | code | lost                                                             | gained |
        | the base | demo  | own  | pub struct demo::Reach; impl core::fmt::Debug for demo::Reach |        |
        | v0.1.0   | demo  | own  | pub struct demo::Reach; impl core::fmt::Debug for demo::Reach |        |
      When a branch changes "src/lib.rs"
      And I run "pubrel propose origin/main"
      Then it succeeds
      And it prints "calculated removed: Removes `Reach`"
      And it does not print "Debug"

    Scenario: A name with another signature is changed, not added
      Given a cargo crate released and tagged at "0.1.0", whose API is checked
      And the API breaks
      And pubdep says what moved:
        | since    | crate | code | lost                  | gained                 |
        | the base | demo  | own  | pub fn demo::reach()  | pub fn demo::reach(u8) |
        | v0.1.0   | demo  | own  | pub fn demo::reach()  | pub fn demo::reach(u8) |
      When a branch changes "src/lib.rs"
      And I run "pubrel propose origin/main"
      Then it succeeds
      And it prints "calculated changed: `reach` was `pub fn demo::reach()` and is `pub fn demo::reach(u8)`"
      And it does not print "Adds"

    Scenario Outline: A method of a generic type is named as the method, not the type
      Given a cargo crate released and tagged at "0.1.0", whose API is checked
      And pubdep says what moved:
        | since    | crate | code | lost   | gained   |
        | the base | demo  | own  | <lost> | <gained> |
        | v0.1.0   | demo  | own  | <lost> | <gained> |
      When a branch changes "src/lib.rs"
      And I run "pubrel propose origin/main"
      Then it succeeds
      And it prints "<said>"
      And it does not print "`Shut`"

      Examples:
        | lost                                   | gained                                   | said                                  |
        |                                        | pub fn demo::Shut<demo::Far>::len(&self) | calculated added: Adds `Shut::len`    |
        | pub fn demo::Shut<demo::Far>::f(&self) |                                          | calculated removed: Removes `Shut::f` |
        | pub fn demo::Shut<demo::Far>::f(&self) | pub fn demo::Shut<demo::Far>::g(&self)   | calculated added: Adds `Shut::g`      |

    Scenario: A name that main added already is not added again
      Given a cargo crate released and tagged at "0.1.0", whose API is checked
      And main has "added" "Adds `reach`" waiting for release
      And pubdep says what moved:
        | since    | crate | code | lost                 | gained                 |
        | the base | demo  | own  | pub fn demo::reach() | pub fn demo::reach(u8) |
        | v0.1.0   | demo  | own  |                      | pub fn demo::reach(u8) |
      When a branch changes "src/lib.rs"
      And I run "pubrel propose origin/main"
      Then it succeeds
      And it does not print "Adds"
      And it prints "asks code:"

    Scenario: A new variant that breaks its users is changed, not added
      Given a cargo crate released and tagged at "0.1.0", whose API is checked
      And the API breaks
      And pubdep says what moved:
        | since    | crate | code | lost                       | gained                |
        | the base | demo  | own  | new: pub demo::Refusal::Late | pub demo::Refusal::Late |
        | v0.1.0   | demo  | own  | new: pub demo::Refusal::Late | pub demo::Refusal::Late |
      When a branch changes "src/lib.rs"
      And I run "pubrel propose origin/main"
      Then it succeeds
      And it prints "calculated changed: `Refusal` has a new item, `pub demo::Refusal::Late`"
      And it does not print "Adds"

    Scenario: A name that no release had is not removed
      Given a cargo crate released and tagged at "0.1.0", whose API is checked
      And pubdep says what moved:
        | since    | crate | code | lost                   | gained |
        | the base | demo  | own  | pub struct demo::Reach |        |
        | v0.1.0   | demo  | own  |                        |        |
      When a branch changes "src/lib.rs"
      And I run "pubrel propose origin/main"
      Then it succeeds
      And it does not print "Removes"
      And it prints "asks code:"

    Scenario: A change waiting for release that names what went is asked about
      Given a cargo crate released and tagged at "0.1.0", whose API is checked
      And main has "added" "Adds `Reach`" waiting for release
      And pubdep says what moved:
        | since    | crate | code | lost                   | gained |
        | the base | demo  | own  | pub struct demo::Reach |        |
        | v0.1.0   | demo  | own  |                        |        |
      When a branch changes "src/lib.rs"
      And I run "pubrel propose origin/main"
      Then it succeeds
      And it prints "it says `Reach` was added, which this branch takes away before any release"

    Scenario: A change waiting for release that says what came back was removed is asked about
      Given a cargo crate released and tagged at "0.1.0", whose API is checked
      And main has "removed" "Removes `Reach`" waiting for release
      And pubdep says what moved:
        | since    | crate | code | lost | gained                 |
        | the base | demo  | own  |      | pub struct demo::Reach |
        | v0.1.0   | demo  | own  |      |                        |
      When a branch changes "src/lib.rs"
      And I run "pubrel propose origin/main"
      Then it succeeds
      And it does not print "Adds"
      And it prints "it says `Reach` was removed, which this branch brings back before any release"

    Scenario: A crate that was never released settles no name
      Given a released-never cargo package at version "0.1.0"
      And pubdep says what moved:
        | since    | crate | code | lost | gained                 |
        | the base | demo  | own  |      | pub struct demo::Reach |
      When a branch changes "src/lib.rs"
      And I run "pubrel propose origin/main"
      Then it succeeds
      And it prints "asks names: its interface moved, and that can't be compared with its last release (it has no release yet): `Reach`"

  @rule:pubrel.propose.code
  Rule: Code that moved is asked about, whatever names are settled beside it

    Scenario: A new name does not settle the code beside it
      Given a cargo crate released and tagged at "0.1.0", whose API is checked
      And pubdep says what moved:
        | since    | crate | code | lost | gained                                         |
        | the base | demo  | own  |      | pub fn demo::reach(); impl demo::Far for demo::S |
        | v0.1.0   | demo  | own  |      | pub fn demo::reach(); impl demo::Far for demo::S |
      When a branch changes "src/lib.rs"
      And I run "pubrel propose origin/main"
      Then it succeeds
      And it prints "calculated added: Adds `reach`"
      And it prints "asks code: its other code may have moved too, and nothing above says so; it has a new `impl demo::Far for demo::S`"

    Scenario: Code that no name or rule speaks of
      Given a cargo crate released and tagged at "0.1.0", whose API is checked
      And pubdep says what moved:
        | since    | crate | code |
        | the base | demo  | own  |
      When a branch changes "src/lib.rs"
      And I run "pubrel propose origin/main"
      Then it succeeds
      And it prints "asks code: its own code moved, and no rule describes what it does otherwise"
      And it prints "answer with: pubrel add --answers code CATEGORY 'WHAT IT DOES NOW'"
      And it prints "the category is internal only if it does all that it did, and no more"

    Scenario: A rule that moved with the code is asked about, by its sentence
      Given a cargo crate released and tagged at "0.1.0", whose API is checked
      And pubdep says what moved:
        | since    | crate | code | rule                                         |
        | the base | demo  | own  | added demo.reach: A reach is never negative |
      When a branch changes "src/lib.rs"
      And I run "pubrel propose origin/main"
      Then it succeeds
      And it prints "asks rule:demo.reach: a new rule came with the code: A reach is never negative"
      And it prints "for example: pubrel add --answers rule:demo.reach added 'A reach is never negative'"

  @rule:pubrel.propose.shown-with
  Rule: A rule's suggested note says what proves it, or with --links which answers it was shown with, and no more

    Scenario: The note names the scenarios, and the question what each ran on
      Given a cargo crate released and tagged at "0.1.0", whose API is checked
      And pubdep says what moved, and of the rule's answers:
        """
        {"known": "shown", "answers": [
          {"scenario": "The office gives a rate", "replays": {"cassette": "a/1.json", "source": "recorded", "at": "2026-12-02T10:00:00Z"}},
          {"scenario": "The office gives a rate", "replays": {"cassette": "a/2.json", "source": "recorded", "at": "2026-12-02T11:00:00Z"}},
          {"scenario": "The old office", "replays": {"cassette": "b.json", "source": "written"}},
          {"scenario": "The office is busy", "replays": {"cassette": "a/1.json", "source": "recorded", "at": "2026-12-02T10:00:00Z"},
           "faults": [{"on": "tax-office", "effect": "status 503", "nth": "first"}, {"on": "gh", "effect": "exit 1", "nth": "2"}]}]}
        """
      When a branch changes "src/lib.rs"
      And I run "pubrel propose origin/main --links"
      Then it succeeds
      And it prints "tested on: The office gives a rate (recorded 2026-12-02)"
      And it prints "tested on: The old office (written by hand)"
      And it prints "tested on: The office is busy (recorded 2026-12-02; status 503 from tax-office, on the first call; exit 1 from gh, on call 2)"
      And it prints "added 'A rate is used as the office gives it. Partly proved, for these answers: The office gives a rate; The old office; The office is busy'"

    Scenario Outline: The fault "<effect>" is said in words
      Given a cargo crate released and tagged at "0.1.0", whose API is checked
      And pubdep says what moved, and of the rule's answers:
        """
        {"known": "shown", "answers": [{"scenario": "Down", "faults": [{"on": "gh", "effect": "<effect>"<nth>}]}]}
        """
      When a branch changes "src/lib.rs"
      And I run "pubrel propose origin/main --links"
      Then it succeeds
      And it prints "tested on: Down (<words>)"

      Examples:
        | effect        | nth               | words                                |
        | no-answer     |                  | no answer from gh                    |
        | slow 86400    |                  | a slow answer from gh                |
        | malformed     |                  | an answer from gh that can't be read |
        | timeout       |                  | gh did not finish in time            |
        | not-installed |                  | gh not installed                     |
        | status 404    | , "nth": "after 3" | status 404 from gh, after call 3     |

    Scenario: As JSON a question has what each scenario ran on
      Given a cargo crate released and tagged at "0.1.0", whose API is checked
      And pubdep says what moved, and of the rule's answers:
        """
        {"known": "shown", "answers": [{"scenario": "Down", "faults": [{"on": "gh", "effect": "timeout"}]}]}
        """
      When a branch changes "src/lib.rs"
      And I run "pubrel propose origin/main --links --json"
      Then it succeeds
      And the JSON it prints has "packages.0.questions.0.tested.0.scenario" equal to "Down"
      And the JSON it prints has "packages.0.questions.0.tested.0.on.0" equal to "gh did not finish in time"

    Scenario Outline: Nothing is said of <what>
      Given a cargo crate released and tagged at "0.1.0", whose API is checked
      And pubdep says what moved, and of the rule's answers:
        """
        {"moved": "<moved>", "known": "<known>", "answers": <answers>}
        """
      When a branch changes "src/lib.rs"
      And I run "pubrel propose origin/main --links"
      Then it succeeds
      And it prints "<category> 'A rate is used as the office gives it'"
      And it does not print "tested on"

      Examples:
        | what                                 | moved | known  | category | answers                                                                       |
        | a rule whose scenarios name none     | added | shown  | added    | []                                                                            |
        | a rule that went                     | gone  | shown  | changed  | [{"scenario": "Down", "faults": [{"on": "tax-office", "effect": "no-answer"}]}] |

    Scenario Outline: The note names what holds the rule, which is <known>
      Given a cargo crate released and tagged at "0.1.0", whose API is checked
      And pubdep says what moved, and of the rule's answers:
        """
        {"known": "<known>", "by": ["rate_kept", "rate_whole"],
         "answers": [{"scenario": "Down", "faults": [{"on": "tax-office", "effect": "no-answer"}]}]}
        """
      When a branch changes "src/lib.rs"
      And I run "pubrel propose origin/main --links"
      Then it succeeds
      And it prints "added 'A rate is used as the office gives it. <held>: `rate_kept` and `rate_whole`'"
      And it does not print "tested on"

      Examples:
        | known   | held                      |
        | proved  | Proved of a model in Lean |
        | checked | Checked in a Quint model  |

    Scenario: What a proof takes for granted is said with it
      Given a cargo crate released and tagged at "0.1.0", whose API is checked
      And pubdep says what moved, and of the rule's answers:
        """
        {"known": "proved", "by": ["rate_kept"], "assumes": "the office answers as it did when its answers were recorded.", "answers": []}
        """
      When a branch changes "src/lib.rs"
      And I run "pubrel propose origin/main --links"
      Then it succeeds
      And it prints "Proved of a model in Lean: `rate_kept`, assuming that the office answers as it did when its answers were recorded'"

    Scenario: A proof that states something else is for a person to read
      Given a cargo crate released and tagged at "0.1.0", whose API is checked
      And pubdep says what moved, and of the rule's answers:
        """
        {"moved": "changed", "known": "proved", "by": ["rate_kept"], "restated": ["rate_kept"], "answers": []}
        """
      When a branch changes "src/lib.rs"
      And I run "pubrel propose origin/main --links"
      Then it succeeds
      And it prints "a rule changed with the code: A rate is used as the office gives it (`rate_kept` states something else than it did: read whether that is less)"

    Scenario: A rule that lost its proof is for a person to read
      Given a cargo crate released and tagged at "0.1.0", whose API is checked
      And pubdep says what moved, and of the rule's answers:
        """
        {"moved": "changed", "known": "shown", "by": [], "dropped": ["rate_kept"], "answers": []}
        """
      When a branch changes "src/lib.rs"
      And I run "pubrel propose origin/main --links"
      Then it succeeds
      And it prints "a rule changed with the code: A rate is used as the office gives it (`rate_kept` no longer proves or checks it: read whether anything else does)"

    Scenario: A rule can lose one proof while the other states something else
      Given a cargo crate released and tagged at "0.1.0", whose API is checked
      And pubdep says what moved, and of the rule's answers:
        """
        {"moved": "changed", "known": "proved", "by": ["rate_kept"], "restated": ["rate_kept"], "dropped": ["rate_once", "rate_whole"], "answers": []}
        """
      When a branch changes "src/lib.rs"
      And I run "pubrel propose origin/main --links"
      Then it succeeds
      And it prints "(`rate_kept` states something else than it did: read whether that is less; `rate_once` and `rate_whole` no longer prove or check it: read whether anything else does)"

  @rule:pubrel.propose.api-checked
  Rule: A library's names are settled only when its public API was checked at the level they claim

    Scenario: The check finds more than the names say
      Given a cargo crate released and tagged at "0.1.0", whose API is checked
      And the API breaks
      And pubdep says what moved:
        | since    | crate | code | lost | gained               |
        | the base | demo  | own  |      | pub fn demo::reach() |
        | v0.1.0   | demo  | own  |      | pub fn demo::reach() |
      When a branch changes "src/lib.rs"
      And I run "pubrel propose origin/main"
      Then it succeeds
      And it does not print "calculated"
      And it prints "asks names:added: Adds `reach`: not settled, since demo's public API changed more than its recorded changes allow"

    Scenario: A library whose API is not checked
      Given a cargo package released at version "0.1.0"
      And pubdep says what moved:
        | since    | crate | code | lost | gained               |
        | the base | demo  | own  |      | pub fn demo::reach() |
        | v0.1.0   | demo  | own  |      | pub fn demo::reach() |
      When a branch changes "src/lib.rs"
      And I run "pubrel propose origin/main"
      Then it succeeds
      And it does not print "calculated"
      And it prints "not settled, since release.json doesn't set `semver-checks` for it"

  @rule:pubrel.propose.quiet
  Rule: A change is calculated as internal only when nothing it touches changes what a user runs

    Scenario: Only tests changed
      Given a cargo crate released and tagged at "0.1.0", whose API is checked
      And release.json counts "tests/" as code
      And pubdep says nothing moved
      When a branch changes "tests/reach.rs"
      And I run "pubrel propose origin/main"
      Then it succeeds
      And it prints "calculated internal: Changes no code: `tests/reach.rs`"
      And no question is asked

    Scenario Outline: A manifest is read by its keys, not its layout
      Given a cargo crate released and tagged at "0.1.0", whose API is checked
      And pubdep says nothing moved
      When a branch starts
      And "Cargo.toml" has "[package]" replaced by "<now>"
      And I run "pubrel propose origin/main"
      Then it succeeds
      And it prints "<said>"

      Examples:
        | now                                  | said                                                                         |
        | # why\n[package]                     | calculated internal: Changes no code: `Cargo.toml`                           |
        | [features]\nfar = []\n[package]      | asks file:Cargo.toml: Cargo.toml (features.far) changed, and pubdep doesn't read it |
        | [package]\nrust-version = "1.90"     | asks file:Cargo.toml: Cargo.toml (package.rust-version) changed, and pubdep doesn't read it |

    Scenario Outline: A file is quiet by its folder only outside src
      Given a cargo crate released and tagged at "0.1.0", whose API is checked
      And release.json counts "examples/" as code
      And pubdep says nothing moved
      When a branch changes "<file>"
      And I run "pubrel propose origin/main"
      Then it succeeds
      And it prints "<said>"

      Examples:
        | file                      | said                                                           |
        | examples/default.json     | calculated internal: Changes no code: `examples/default.json`  |
        | src/examples/default.json | asks file:src/examples/default.json:                           |

    Scenario Outline: <what>
      Given a cargo crate released and tagged at "0.1.0", whose API is checked
      And release.json counts "GUIDE.md" as code
      And "src/lib.rs" on main begins with "<code>"
      And "<before>" on main begins with "A page."
      And pubdep says nothing moved
      When a branch changes "GUIDE.md"
      And I run "pubrel propose origin/main"
      Then it succeeds
      And it prints "<said first> <said>"

      Examples:
        | what                            | before   | code                                          | said first          | said                             |
        | A page that reads otherwise     | GUIDE.md | // GUIDE.md says how                           | calculated internal: | Changes no code: `GUIDE.md`     |
        | A page that is the crate's docs | GUIDE.md | #![doc = include_str!("../GUIDE.md")]         | calculated internal: | Changes no code: `GUIDE.md`     |
        | A page whose examples are tests | GUIDE.md | #[cfg(doctest)]\n#[doc = include_str!("../GUIDE.md")]\nstruct P; | calculated internal: | Changes no code: `GUIDE.md` |
        | A page a type is described by   | GUIDE.md | #[doc = include_str!("../GUIDE.md")]\nstruct P; | asks                | file:GUIDE.md: GUIDE.md changed |
        | A page the program prints       | GUIDE.md | const G: &str = include_str!("../GUIDE.md");  | asks                | file:GUIDE.md: GUIDE.md changed |
        | A page that came                | OTHER.md | // GUIDE.md says how                           | asks                | file:GUIDE.md: GUIDE.md changed |

    Scenario: A page that another crate of the workspace takes in
      Given a workspace of crates whose "demo" and "demo-algo" are released at version "0.1.0"
      And release.json counts "crates/core/GUIDE.md" as code
      And "crates/core/GUIDE.md" on main begins with "A page."
      And "crates/algo/src/lib.rs" on main begins with "pub const G: &str = include_str!("../../core/GUIDE.md");"
      And pubdep says nothing moved
      When a branch changes "crates/core/GUIDE.md"
      And I run "pubrel propose origin/main --json"
      Then it succeeds
      And "demo" is asked "file:crates/core/GUIDE.md" alone

    Scenario: Only comments moved in the code
      Given a cargo crate released and tagged at "0.1.0", whose API is checked
      And pubdep says nothing moved
      When a branch changes "src/lib.rs"
      And I run "pubrel propose origin/main"
      Then it succeeds
      And it prints "calculated internal: Changes no code: `src/lib.rs`"
      And it does not print "asks"

    Scenario: A source is asked about where the workspace leaves its crate out, as pubdep does not compare it
      Given a workspace of crates whose "demo" and "demo-algo" are released at version "0.1.0"
      And "demo-cli" is a third crate, which uses "demo-algo" too
      And "crates/demo-cli/Cargo.toml" on main has "algo.workspace = true" replaced by "# none"
      And "Cargo.toml" on main has "[workspace]" replaced by "[workspace]\nexclude = ['crates/demo-cli']"
      And pubdep says nothing moved
      When a branch changes "crates/demo-cli/src/lib.rs"
      And I run "pubrel propose origin/main --json"
      Then it succeeds
      And "demo-cli" is asked "file:crates/demo-cli/src/lib.rs" alone

    Scenario: A source is asked about beside a Python package, which is all that pubdep compares there
      Given a workspace of crates whose "demo" and "demo-algo" are released at version "0.1.0"
      And "demo-cli" is a third crate, which uses "demo-algo" too
      And "crates/demo-cli/Cargo.toml" on main has "algo.workspace = true" replaced by "# none"
      And "pyproject.toml" on main begins with "[project]\nname = 'demo'"
      And pubdep says nothing moved
      When a branch changes "crates/demo-cli/src/lib.rs"
      And I run "pubrel propose origin/main --json"
      Then it succeeds
      And "demo-cli" is asked "file:crates/demo-cli/src/lib.rs" alone

    Scenario: A page is settled beside a source whose removal is not staged
      Given a cargo crate released and tagged at "0.1.0", whose API is checked
      And release.json counts "GUIDE.md" as code
      And "GUIDE.md" on main begins with "A page."
      And "tools.rs" on main begins with "// GUIDE.md says how"
      And pubdep says nothing moved
      When a branch changes "GUIDE.md"
      And "tools.rs" is deleted and not staged
      And I run "pubrel propose origin/main"
      Then it succeeds
      And it prints "calculated internal: Changes no code: `GUIDE.md`"

    Scenario Outline: The workspace's manifest is read by its keys, whatever the crate's include says
      Given a workspace of crates whose "demo" and "demo-algo" are released at version "0.1.0"
      And "crates/core/Cargo.toml" on main has "[package]" replaced by "[package]\ninclude = ['/src/**/*.rs']\nrust-version.workspace = true"
      And "Cargo.toml" on main has "[workspace]" replaced by "[workspace.package]\nrust-version = '1.88'\n[profile.release]\noverflow-checks = true\n[workspace]"
      And release.json counts "<code>" as code
      And pubdep says nothing moved
      When a branch starts
      And "Cargo.toml" has "<old>" replaced by "<new>"
      And I run "pubrel propose origin/main --json"
      Then it succeeds
      And "demo" is asked <asked>
      And "demo-algo" is asked nothing

      Examples:
        | code         | old    | new   | asked                   |
        | Cargo.toml   | true   | false | "file:Cargo.toml" alone |
        | crates/core/ | true   | false | nothing                 |
        | crates/core/ | 1.88   | 1.90  | "file:Cargo.toml" alone |

    Scenario: A rule's sentence changed and no code did
      Given a cargo crate released and tagged at "0.1.0", whose API is checked
      And pubdep says what moved:
        | since    | crate | code | rule                                           |
        | the base | demo  | same | changed demo.reach: A reach is never negative |
      And release.json counts "tests/" as code
      When a branch changes "tests/reach.feature"
      And I run "pubrel propose origin/main"
      Then it succeeds
      And it does not print "calculated"
      And it prints "asks rule:demo.reach: a rule changed, and no code moved: A reach is never negative"

  @rule:pubrel.propose.below
  Rule: A program takes over what was put right in a crate it is built with. Anything else there is asked about, and for a library only a break

    Scenario: A fix below a program
      Given a workspace of crates whose "demo" and "demo-algo" are released at version "0.1.0"
      And "demo" is a program
      And pubdep says what moved:
        | since    | crate     | code  |
        | the base | demo      | below |
        | the base | demo-algo | own   |
      When a branch changes "crates/algo/src/lib.rs"
      And I run "pubrel add --package demo-algo --answers code fixed 'an overflow'"
      And I run "pubrel propose origin/main"
      Then it succeeds
      And it prints "calculated fixed: From demo-algo: an overflow"
      And no question is asked

    Scenario Outline: A library's users get the crate below by its own version, unless it broke
      Given a workspace of crates whose "demo" and "demo-algo" are released at version "0.1.0"
      And pubdep says what moved:
        | since    | crate     | code  |
        | the base | demo      | below |
        | the base | demo-algo | own   |
      When a branch changes "crates/algo/src/lib.rs"
      And I run "pubrel add --package demo-algo --answers code <category> 'the reach'"
      And I run "pubrel propose origin/main --json"
      Then it succeeds
      And "demo" is asked <asked>

      Examples:
        | category | asked                   |
        | fixed    | nothing                 |
        | changed  | "below:demo-algo" alone |

    Scenario: A library that builds a program too takes over a fix below it
      Given a workspace of crates whose "demo" and "demo-algo" are released at version "0.1.0"
      And "crates/core/Cargo.toml" on main has "[package]" replaced by "[[bin]]\nname = 'demo'\npath = 'src/lib.rs'\n[package]"
      And pubdep says what moved:
        | since    | crate     | code  |
        | the base | demo      | below |
        | the base | demo-algo | own   |
      When a branch changes "crates/algo/src/lib.rs"
      And I run "pubrel add --package demo-algo --answers code fixed 'an overflow'"
      And I run "pubrel propose origin/main"
      Then it succeeds
      And it prints "calculated fixed: From demo-algo: an overflow"

    Scenario: A crate below with an open question is asked about too
      Given a workspace of crates whose "demo" and "demo-algo" are released at version "0.1.0"
      And "demo" is a program
      And pubdep says what moved:
        | since    | crate     | code  |
        | the base | demo      | below |
        | the base | demo-algo | own   |
      When a branch changes "crates/algo/src/lib.rs"
      And I run "pubrel propose origin/main"
      Then it succeeds
      And it prints "asks below:demo-algo: demo-algo moved, and a question about it is open: answer that one first"

    Scenario: A program is built with another version of a dependency
      Given a cargo crate released and tagged at "0.1.0", whose API is checked
      And "demo" is a program
      And "demo" uses "serde", at "1.0.1" in Cargo.lock on main
      And pubdep says what moved:
        | since    | crate | code  |
        | the base | demo  | below |
      When a branch starts
      And "Cargo.lock" has "1.0.1" replaced by "1.0.2"
      And I run "pubrel propose origin/main"
      Then it succeeds
      And it prints "asks below:dependencies: dependencies from outside moved: serde 1.0.1 → 1.0.2"

    Scenario: What moved below two programs is asked once, and answered once for both
      Given a workspace of crates whose "demo" and "demo-algo" are released at version "0.1.0"
      And "demo" is a program
      And "demo-algo" is a program
      And "demo" and "demo-algo" each use "serde", at "1.0.1" in Cargo.lock on main
      And pubdep says what moved:
        | since    | crate     | code  |
        | the base | demo      | below |
        | the base | demo-algo | below |
      When a branch starts
      And "Cargo.lock" has "1.0.1" replaced by "1.0.2"
      And I run "pubrel propose origin/main"
      Then it succeeds
      And it prints:
        """
        demo-algo, demo:
          asks below:dependencies: dependencies from outside moved: serde 1.0.1 → 1.0.2
            for example: pubrel add --package demo-algo,demo --answers below:dependencies internal 'Uses serde 1.0.1 → 1.0.2'
            a package with another answer gets it alone, with its own --package
        """
      When I run "pubrel add --package demo-algo,demo --answers below:dependencies internal 'Uses serde 1.0.2'"
      And I run "pubrel propose origin/main"
      Then it succeeds
      And it prints:
        """
        demo-algo:
          written internal: Uses serde 1.0.2
        demo:
          written internal: Uses serde 1.0.2
        """

    Scenario: A break below two libraries is asked of each, as each re-exports what it does
      Given a workspace of crates whose "demo" and "demo-algo" are released at version "0.1.0"
      And "demo-far" is a third crate, which uses "demo-algo" too
      And pubdep says what moved:
        | since    | crate     | code  |
        | the base | demo      | below |
        | the base | demo-far  | below |
        | the base | demo-algo | own   |
      When a branch changes "crates/algo/src/lib.rs"
      And I run "pubrel add --package demo-algo --answers code changed 'the reach'"
      And I run "pubrel propose origin/main"
      Then it succeeds
      And it prints "pubrel add --package demo --answers below:demo-algo"
      And it prints "pubrel add --package demo-far --answers below:demo-algo"

    Scenario: An open question below two libraries is one thing for both to wait for
      Given a workspace of crates whose "demo" and "demo-algo" are released at version "0.1.0"
      And "demo-far" is a third crate, which uses "demo-algo" too
      And pubdep says what moved:
        | since    | crate     | code  |
        | the base | demo      | below |
        | the base | demo-far  | below |
        | the base | demo-algo | own   |
      When a branch changes "crates/algo/src/lib.rs"
      And I run "pubrel propose origin/main"
      Then it succeeds
      And it prints:
        """
        demo-algo:
          asks code: its own code moved, and no rule describes what it does otherwise
            answer with: pubrel add --package demo-algo --answers code CATEGORY 'WHAT IT DOES NOW'
            the category is internal only if it does all that it did, and no more
        demo, demo-far:
          asks below:demo-algo: demo-algo moved, and a question about it is open: answer that one first, as this one may close with it
        """

    Scenario: Two packages asked the same about their own code are each asked
      Given a workspace of crates whose "demo" and "demo-algo" are released at version "0.1.0"
      And pubdep says what moved:
        | since    | crate     | code |
        | the base | demo      | own  |
        | the base | demo-algo | own  |
      When a branch changes "crates/algo/src/lib.rs"
      And I run "pubrel propose origin/main"
      Then it succeeds
      And it prints "pubrel add --package demo-algo --answers code"
      And it prints "pubrel add --package demo --answers code"
      And it does not print "demo-algo, demo:"

    Scenario Outline: A library's users have a lock of their own, so only the version it asks for reaches them
      Given a cargo crate released and tagged at "0.1.0", whose API is checked
      And "demo" uses "serde", at "1.0.1" in Cargo.lock on main
      And pubdep says what moved:
        | since    | crate | code  |
        | the base | demo  | below |
      When a branch starts
      And "<file>" has "<old>" replaced by "<new>"
      And I run "pubrel propose origin/main --json"
      Then it succeeds
      And "demo" is asked <asked>

      Examples:
        | file       | old           | new           | asked                      |
        | Cargo.lock | 1.0.1         | 1.0.2         | nothing                    |
        | Cargo.toml | serde = "1"   | serde = "1.0.2" | "below:dependencies" alone |

  @rule:pubrel.propose.answers
  Rule: A question stays open until a change this branch records answers it by name

    Scenario: A change that names no question leaves it open
      Given a cargo crate released and tagged at "0.1.0", whose API is checked
      And pubdep says what moved:
        | since    | crate | code |
        | the base | demo  | own  |
      When a branch changes "src/lib.rs" and records "fixed" "an overflow"
      And I run "pubrel propose origin/main"
      Then it succeeds
      And it prints "written fixed: an overflow"
      And it prints "asks code:"

    Scenario: A change can answer several
      Given a cargo crate released and tagged at "0.1.0", whose API is checked
      And pubdep says what moved:
        | since    | crate | code | rule                                         |
        | the base | demo  | own  | added demo.reach: A reach is never negative |
      When a branch changes "src/lib.rs"
      And I run "pubrel add --answers rule:demo.reach,code fixed 'a negative reach'"
      And I run "pubrel propose origin/main"
      Then it succeeds
      And no question is asked

  @rule:pubrel.propose.write
  Rule: --write records the calculated changes once, and leaves what a person wrote as it is

    Scenario: What is calculated is recorded, and a question is not
      Given a cargo crate released and tagged at "0.1.0", whose API is checked
      And pubdep says what moved:
        | since    | crate | code | lost | gained               |
        | the base | demo  | own  |      | pub fn demo::reach() |
        | v0.1.0   | demo  | own  |      | pub fn demo::reach() |
      When a branch changes "src/lib.rs" and records "fixed" "an overflow"
      And I run "pubrel propose origin/main --write"
      And I run "pubrel propose origin/main --write"
      Then it succeeds
      And the unreleased changes are:
        | category | change       |
        | added    | Adds `reach` |
        | fixed    | an overflow  |

    Scenario: What is no longer so is replaced, or taken away
      Given a cargo crate released and tagged at "0.1.0", whose API is checked
      And pubdep says what moved:
        | since    | crate | code | lost | gained               |
        | the base | demo  | own  |      | pub fn demo::reach() |
        | v0.1.0   | demo  | own  |      | pub fn demo::reach() |
      When a branch changes "src/lib.rs"
      And I run "pubrel propose origin/main --write"
      And pubdep now says what moved:
        | since    | crate | code | lost | gained             |
        | the base | demo  | own  |      | pub fn demo::far() |
        | v0.1.0   | demo  | own  |      | pub fn demo::far() |
      And I run "pubrel propose origin/main --write"
      Then the unreleased changes are:
        | category | change     |
        | added    | Adds `far` |
      When pubdep now says what moved:
        | since    | crate | code |
        | the base | demo  | own  |
      And I run "pubrel propose origin/main --write"
      Then the unreleased list is empty

    Scenario: A calculated change that a person rewrote is theirs
      Given a cargo crate released and tagged at "0.1.0", whose API is checked
      And pubdep says what moved:
        | since    | crate | code | lost | gained               |
        | the base | demo  | own  |      | pub fn demo::reach() |
        | v0.1.0   | demo  | own  |      | pub fn demo::reach() |
      When a branch changes "src/lib.rs"
      And I run "pubrel propose origin/main --write"
      And the change recorded as "Adds `reach`" is rewritten as "Says how far it reaches"
      And I run "pubrel propose origin/main --write"
      Then the unreleased changes are:
        | category | change                  |
        | added    | Says how far it reaches |
      And it prints "written added: Says how far it reaches"
      When pubdep now says what moved:
        | since    | crate | code | lost | gained                                   |
        | the base | demo  | own  |      | pub fn demo::reach(); pub fn demo::far() |
        | v0.1.0   | demo  | own  |      | pub fn demo::reach(); pub fn demo::far() |
      And I run "pubrel propose origin/main --write"
      Then it prints "asks names:added: Adds `far` and `reach`: more moved since the calculated note was rewritten"
      And the unreleased changes are:
        | category | change                  |
        | added    | Says how far it reaches |

  Scenario: Nothing moved
    Given a cargo crate released and tagged at "0.1.0", whose API is checked
    And pubdep says nothing moved
    When I run "pubrel propose origin/main"
    Then it succeeds
    And it prints:
      """
      nothing to record
      """

  Scenario: A package that is no cargo package of its own is not calculated
    Given a pyproject package released at version "0.1.0"
    When a branch changes "src/demo/__init__.py"
    And I run "pubrel propose origin/main"
    Then it succeeds
    And it prints "demo: not calculated, as it is no cargo package of its own"

  Scenario: pubdep's own failure is reported
    Given a cargo crate released and tagged at "0.1.0", whose API is checked
    And a stand-in "pubdep" that fails, saying "cargo could not build it"
    When a branch changes "src/lib.rs"
    And I run "pubrel propose origin/main"
    Then it fails
    And stderr mentions "cargo could not build it"

  Scenario: A pubdep too old to name what an interface gained is refused
    Given a cargo crate released and tagged at "0.1.0", whose API is checked
    And a stand-in "pubdep" that prints:
      """
      [{"cublet": "demo", "code": "own", "contract": false, "lost": []}]
      """
    When a branch changes "src/lib.rs"
    And I run "pubrel propose origin/main"
    Then it fails
    And stderr mentions "no `gained`; is pubdep too old?"
