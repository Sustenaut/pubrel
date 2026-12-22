# Models of the release flow

Two short [Quint](https://quint-lang.org) models of rules that span several
people, branches and repositories, where a test of one program sees only the
order its author thought of. A search visits every state each model can
reach, so an order nobody thought of is found too.

| Model | What it asks |
| --- | --- |
| `release-flow.qnt` | Does a release always name an audit whose commit is on main? Is one refused only when the audited code really changed? |
| `key-trust.qnt` | Can a key `release.json` no longer names sign an accepted release? |

```sh
make models        # needs Node and Java
```

`features/` says what each search must find. Each model holds the rules as
they are, as they were and as they are proposed, so the suite also proves
that the search catches the faults it was written for. A search that finds
nothing under a rule known to be broken fails.

## What the searches found

- **An audit whose commit a rebase replaced is released**, and nothing on
  main has the commit it names. Requiring the commit to be an ancestor of
  HEAD (Sustenaut/pubrules#387) closes it.
- **A moved version pin refuses a release nothing else changed**, with or
  without #387. Leaving pins out of the audit's scope (Sustenaut/pubrules#405)
  closes it.
- **#387 needs pull requests to land as merge commits.** A squash or a rebase
  by GitHub replaces the audited commit, so every audit would then be
  refused. The merge queue merges today; a change of its method must come with
  a change to #387's rule.
- **Both earlier key rules accept the retired key**: pubrel 0.9.5's, and
  #148's, which a branch gets past by copying in a later release its
  successor signed. The rule since #150 does not.

The first two are open in pubrules, which reads the audits, and their fixes
belong there, with these runs as scenarios. The key rule is pubrel's, and
`src/published.rs` tests it.

## What they do not show

A model is a description, and nothing here reads the Rust. When a rule in
`src/published.rs` or in pubrules' `audit --check` changes, change the model
in the same pull request, or in one that follows it.

A search is complete for the sizes the model fixes: seven commits in
`release-flow.qnt`, versions up to four in `key-trust.qnt`.

`key-trust.qnt` lets `release.json` name one key. It can name several, and a
live rotation adds the new key, then drops the old one, which counts until it
is dropped. In the model those two steps are `rotate`.

## For any size

Quint can also hand a model to [Veil](https://github.com/verse-lab/veil), in
Lean, to show that a property holds after any number of steps: true at the
start, and kept by every step from any state it holds in. Both rules that
hold here pass, and still did in copies with the sizes raised to a billion
commits and a million versions:

```sh
node_modules/.bin/quint verify release-flow.qnt --main=bothFixes \
  --backend=veil --inductive-invariant=whole
node_modules/.bin/quint verify key-trust.qnt --main=direct \
  --backend=veil --inductive-invariant=noRetiredKey
```

`whole` is `auditedOnMain` and `refusesOnlyRealChange` with what they need to
be kept by each step. The first run builds Veil, which took over ten minutes
on four cores, so CI runs only the search. The check trusts the solver Veil
asks (cvc5); it is not a proof that Lean's kernel has checked throughout.

## Reading a run

To see the steps that break a property:

```sh
cd models && QUINT_HOME=$PWD/.quint node_modules/.bin/quint verify release-flow.qnt \
  --main=today --invariant=auditedOnMain --backend=tlc
```

`--main` names the rules and `--invariant` the property, both as in the
feature. Quint asks for Apalache by version: when `package.json` moves Quint,
`quint verify --help` names the version, and the Makefile pins it by hash.
`package.json` overrides `tar`: every 7.x release, which Quint asks for, has
open advisories, and Quint uses it only for a download the Makefile makes
itself.
