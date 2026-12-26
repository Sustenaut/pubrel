# A model of whose signature counts

`key-trust.qnt` is a short [Quint](https://quint-lang.org) model of a rule
that spans several people, branches and releases, where a test of one program
sees only the order its author thought of. A search visits every state the
model can reach, so an order nobody thought of is found too.

It asks: can a key `release.json` no longer names sign an accepted release?
Its property `noRetiredKey` checks the rule `pubrel.published.retired-key`.

```sh
make models        # needs Node and Java
```

`features/` says what each search must find. The model holds the rule as it is
and as it was twice before, so the suite also shows that the search catches
the faults it was written for. A search that finds nothing under a rule known
to be broken fails. The steps are pubtest's (its GRAMMAR.md, "Quint models").

The model of an audit's way to a release is in
[pubrules](https://github.com/Sustenaut/pubrules/tree/main/models), beside the
code that reads audits.

## What the searches found

**Both earlier key rules accept the retired key**: pubrel 0.9.5's, and
#148's, which a branch gets past by copying in a later release its successor
signed. The rule since #150 does not.

## What it does not show

A model is a description, and nothing here reads the Rust: `src/published.rs`
has the rule, and its scenarios in `tests/features` test it. When the rule
changes, change the model in the same pull request.

A search is complete for the size the model fixes: versions up to four.

The model lets `release.json` name one key. It can name several, and a live
rotation adds the new key, then drops the old one, which counts until it is
dropped. In the model those two steps are `rotate`.

## For any size

Quint can also hand a model to [Veil](https://github.com/verse-lab/veil), in
Lean, to show that a property holds after any number of steps: true at the
start, and kept by every step from any state it holds in. The rule passes, and
still did in a copy with the size raised to a million versions:

```sh
node_modules/.bin/quint verify key-trust.qnt --main=direct \
  --backend=veil --inductive-invariant=noRetiredKey
```

The first run builds Veil, which took over ten minutes on four cores, so CI
runs only the search. The check trusts the solver Veil asks (cvc5); it is not
a proof that Lean's kernel has checked throughout.

## Reading a run

To see the steps that break a property:

```sh
cd models && QUINT_HOME=$PWD/.quint node_modules/.bin/quint verify key-trust.qnt \
  --main=chain --invariant=noRetiredKey --backend=tlc
```

`--main` names the rule and `--invariant` the property, both as in the
feature. Quint asks for Apalache by version: when `package.json` moves Quint,
`quint verify --help` names the version, and the Makefile pins it by hash.
`package.json` overrides `tar`: every 7.x release, which Quint asks for, has
open advisories, and Quint uses it only for a download the Makefile makes
itself.
