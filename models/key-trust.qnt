// pubrel's trust rule for release keys. "old" was rotated to "new"; someone still holds "old".
module keys {
  const RULE: str  // "chain": any key the rotation chain reaches (0.9.5)
                   // "later": old counts if the branch holds a later release signed by its successor (pubrel#148)
                   // "direct": only a key release.json on main names (pubrel#150)
  type Release = { version: int, by: str }
  var trusted: str            // what release.json on main names
  var published: Set[Release] // signed release objects anyone can copy
  var accepted: Set[Release]  // cuts pubrel accepted
  var last: int               // the newest version accepted, 0 for none
  var bad: bool               // a cut by a retired key was accepted

  action init = all { trusted' = "old", published' = Set(), accepted' = Set(), last' = 0, bad' = false }
  action rotate = all { trusted == "old", trusted' = "new",
    published' = published, accepted' = accepted, last' = last, bad' = bad }

  def ok(cut, corpus) = or {
    cut.by == trusted,
    RULE == "chain" and cut.by == "old",
    RULE == "later" and cut.by == "old" and corpus.exists(r => r.by == "new" and r.version > cut.version) }

  // Anyone builds a branch: it holds any published objects, and a cut signed by a key they hold.
  // `new` signs test objects at any version on its own branches, and they are public.
  action sign = { nondet v = 1.to(4).oneOf()
    all { trusted == "new", published' = published.union(Set({ version: v, by: "new" })),
      trusted' = trusted, accepted' = accepted, last' = last, bad' = bad } }
  action cut = { nondet by = Set("old", "new").oneOf()
    nondet corpus = published.powerset().oneOf()
    val r = { version: last + 1, by: by }
    all { r.version <= 4, ok(r, corpus), accepted' = accepted.union(Set(r)), last' = r.version, published' = published.union(Set(r)),
      bad' = or { bad, by != trusted }, trusted' = trusted } }
  action step = any { rotate, sign, cut }
  // @rule:pubrel.published.retired-key
  // No key but the one release.json names has had a release accepted.
  val noRetiredKey = not(bad)
  // Broken on purpose: the new key can sign a release at all.
  val newKeyNeverAccepted = accepted.forall(r => r.by != "new")
}
module chain  { import keys(RULE="chain").* }
module later  { import keys(RULE="later").* }
module direct { import keys(RULE="direct").* }
