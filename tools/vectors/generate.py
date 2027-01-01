#!/usr/bin/env python3
"""Generate testdata/ from sources independent of pubrel.

Nothing here calls pubrel or a crate it uses. Expected values come from:

- Semantic Versioning 2.0.0 (https://semver.org/spec/v2.0.0.html): the grammar,
  by the regular expression its FAQ publishes, and which part each kind of
  change increments and resets (items 6 to 8);
- Cargo's caret requirements (https://doc.rust-lang.org/cargo/reference/
  specifying-dependencies.html), for which versions a release below 1.0.0 is
  compatible with. Each bump is checked here against the table they give;
- Python's own TOML and JSON readers (tomllib, json), for manifests, change
  files and corpus.lock;
- RFC 8949's core deterministic encoding, written out below, for signed
  objects in the shape publet's specification gives them (Section 4).

Every case names its source. The vectors are committed; this script documents
and reproduces them. Run from the repository root: tools/vectors/generate.py
"""

import json
import re
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SEMVER = "Semantic Versioning 2.0.0"
CARGO = "the Cargo book, Specifying Dependencies, caret requirements"


def write(name, data):
    path = ROOT / "testdata" / name
    path.parent.mkdir(exist_ok=True)
    path.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    print(f"wrote {path.relative_to(ROOT)}")


# --- Versions ---------------------------------------------------------------

# The expression semver.org's FAQ gives, with its named groups.
GRAMMAR = re.compile(
    r"^(?P<major>0|[1-9]\d*)\.(?P<minor>0|[1-9]\d*)\.(?P<patch>0|[1-9]\d*)"
    r"(?:-(?P<prerelease>(?:0|[1-9]\d*|\d*[a-zA-Z-][0-9a-zA-Z-]*)"
    r"(?:\.(?:0|[1-9]\d*|\d*[a-zA-Z-][0-9a-zA-Z-]*))*))?"
    r"(?:\+(?P<buildmetadata>[0-9a-zA-Z-]+(?:\.[0-9a-zA-Z-]+)*))?$", re.ASCII)

TEXTS = [
    "0.0.4", "1.2.3", "10.20.30", "1.0.0", "2.0.0", "1.1.7", "0.1.0", "18446744073709551615.0.0",
    "1.1.2-prerelease+meta", "1.1.2+meta", "1.0.0-alpha", "1.0.0-alpha.1", "1.0.0-0A.is.legal",
    "1.0.0-rc.1+build.1", "2.0.0+build.1848", "1.0.0--",
    "1", "1.2", "1.2.3.4", "1.2.3-", "1.2.3+", "1.2.3-0123", "1.1.2+.123", "+invalid", "alpha",
    "01.1.1", "1.01.1", "1.1.01", "1.2.3.DEV", "1.2-SNAPSHOT", "v1.2.3", "-1.0.0", "1..3", "1.2.x",
    "1.2.3-\u00e9", "\u0661.2.3", "",
]


def texts():
    """A release is MAJOR.MINOR.PATCH alone: what the grammar admits, less
    what it reads as a pre-release or as build metadata."""
    for text in TEXTS:
        found = GRAMMAR.match(text)
        plain = found and not found["prerelease"] and not found["buildmetadata"]
        yield {"text": text, "source": f"{SEMVER}, the FAQ's regular expression",
               "semver": bool(found),
               "release": [found[p] for p in ("major", "minor", "patch")] if plain else None}


def caret(version):
    """`^version` as the Cargo book defines it: no update may change the
    leftmost part that is not zero. The bounds: at least, and below."""
    major, minor, patch = version
    if major:
        return version, (major + 1, 0, 0)
    if minor:
        return version, (0, minor + 1, 0)
    return version, (0, 0, patch + 1)


# The book's own examples, which hold this reading of the rule to it.
for text, below in {"1.2.3": (2, 0, 0), "0.2.3": (0, 3, 0), "0.0.3": (0, 0, 4)}.items():
    assert caret(tuple(map(int, text.split("."))))[1] == below, text

# What Semantic Versioning calls each category of change, and the item that
# says what it increments.
MEANS = {"changed": ("incompatible", 8), "removed": ("incompatible", 8), "added": ("feature", 7),
         "fixed": ("fix", 6), "security": ("fix", 6)}


def bumped(version, categories):
    major, minor, patch = version
    kinds = {MEANS[c][0]: MEANS[c][1] for c in categories if c != "internal"}
    worst = next(k for k in ("incompatible", "feature", "fix") if k in kinds)
    if major:
        after = {"incompatible": (major + 1, 0, 0), "feature": (major, minor + 1, 0),
                 "fix": (major, minor, patch + 1)}[worst]
        source = f"{SEMVER}, item {kinds[worst]}"
    else:
        # Semantic Versioning leaves 0.y.z open (item 4); Cargo does not.
        after = (0, minor + 1, 0) if worst == "incompatible" else (0, minor, patch + 1)
        source = f"{SEMVER}, item 4, read as {CARGO}"
    low, below = caret(version)
    assert after > low and (after < below) == (worst != "incompatible"), (version, categories, after)
    return after, worst != "incompatible", source


PREVIOUS = ["0.1.0", "0.1.9", "0.3.1", "0.9.9", "0.10.0", "1.0.0", "1.4.2", "1.9.9", "2.0.10", "10.20.30"]
CHANGES = [["changed"], ["removed"], ["added"], ["fixed"], ["security"], ["fixed", "added"],
           ["added", "removed"], ["security", "changed", "added"], ["internal", "fixed"],
           ["internal", "removed"]]


def bumps():
    for previous in PREVIOUS:
        for categories in CHANGES:
            after, compatible, source = bumped(tuple(map(int, previous.split("."))), categories)
            yield {"previous": previous, "categories": categories, "next": ".".join(map(str, after)),
                   "compatible": compatible, "source": source}


# --- The files pubrel reads -------------------------------------------------

MANIFESTS = [
    ("cargo-package", 'a plain table', '[package]\nname = "a"\nversion = "1.2.3"\n'),
    ("cargo-package", 'a dependency\'s version comes first',
     '[dependencies.b]\nversion = "9.9.9"\n\n[package]\nname = "a"\nversion = "0.3.1" # the release\n'),
    ("cargo-package", 'an inline table', 'package = { name = "a", version = "0.4.0" }\n'),
    ("cargo-package", 'dotted keys', 'package.name = "a"\npackage."version" = \'2.0.10\'\n'),
    ("cargo-package", 'escapes in a basic string', '[package]\nversion = "\\u0031.2.\\U00000033"\n'),
    ("cargo-package", 'a commented-out version above', '[package]\n# version = "9.9.9"\nversion = "1.0.0"\n'),
    ("cargo-package", 'version in a multi-line string',
     '[package]\ndescription = """\nversion = "9.9.9"\n"""\nversion = "1.0.1"\n'),
    ("cargo-package", 'no version', '[package]\nname = "a"\n'),
    ("cargo-package", 'a number, not a string', '[package]\nversion = 1.2\n'),
    ("cargo-package", 'inherited from the workspace', '[package]\nversion.workspace = true\n'),
    ("cargo-package", 'the key twice', '[package]\nversion = "1.0.0"\nversion = "1.0.1"\n'),
    ("cargo-workspace", 'the workspace\'s, not the package\'s',
     '[package]\nversion = "9.9.9"\n\n[workspace.package]\nversion = "0.6.2"\n'),
    ("pyproject", 'the project\'s, not a tool\'s',
     '[tool.x]\nversion = "9.9.9"\n\n[project]\nname = "a"\nversion = "0.86.0"\n'),
    ("pyproject", 'dynamic', '[project]\nname = "a"\ndynamic = ["version"]\n'),
    ("npm", 'top level, after a nested one',
     '{"engines": {"version": "9.9.9"}, "name": "a", "version": "3.1.4"}\n'),
    ("npm", 'escapes in a string', '{"version": "\\u0031.2.3"}\n'),
    ("npm", 'nested only', '{"config": {"version": "1.0.0"}}\n'),
    ("npm", 'a trailing comma', '{"version": "1.0.0",}\n'),
]
WHERE = {"cargo-package": ("package",), "cargo-workspace": ("workspace", "package"),
         "pyproject": ("project",), "npm": ()}


def manifests():
    for kind, name, text in MANIFESTS:
        reader, source = (json.loads, "Python's json") if kind == "npm" else (tomllib.loads, "Python's tomllib")
        try:
            found = reader(text)
            for key in (*WHERE[kind], "version"):
                found = found[key]
        except (ValueError, KeyError):
            found = None
        yield {"kind": kind, "name": name, "source": source, "text": text,
               "version": found if isinstance(found, str) else None}


CHANGE_FILES = [
    '{"category": "fixed", "change": "A tab\\tand a \\"quote\\""}',
    '{\n  "change": "\\u00e9 and \\ud83d\\ude80",\n  "category": "added"\n}\n',
    '{"category": "security", "change": "x", "calculated": {"category": "internal", "change": "y"}}',
    '{"category": "fixed", "change": "first", "change": "last"}',
]
LOCKS = [
    ('{"publets": [{"slug": "pkg.a", "cid": "pub:sha2-256:aa"}, {"slug": "pkg.a#identity", "cid": "pub:sha2-256:bb"}]}',
     ["pkg.a", "pkg.a#identity", "pkg", "pkg.b"]),
    ('{"publets": [{"cid": "pub:sha2-384:cc", "deps": ["pkg.b"], "slug": "pkg.\\u0061"}], "corpus": {"cid": "no"}}',
     ["pkg.a", "pkg.b"]),
]


def changes():
    for text in CHANGE_FILES:
        row = json.loads(text)
        yield {"source": "Python's json", "text": text, "category": row["category"], "change": row["change"]}


def locks():
    for text, slugs in LOCKS:
        rows = {row["slug"]: row["cid"] for row in json.loads(text)["publets"]}
        yield {"source": "Python's json", "text": text, "cids": {slug: rows.get(slug) for slug in slugs}}


def cbor(value):
    """RFC 8949 Section 4.2.1, for the types an object here holds: shortest
    lengths, and text keys by their bytes (publet's Section 4.1 order)."""
    def head(major, n):
        for size, code in ((0, n), (1, 24), (2, 25), (4, 26)):
            if (n < 24) if not size else (n < 256 ** size):
                return bytes([major << 5 | code]) + (n.to_bytes(size, "big") if size else b"")
        raise ValueError(n)
    if isinstance(value, int):
        return head(0, value)
    if isinstance(value, bytes):
        return head(2, len(value)) + value
    if isinstance(value, str):
        data = value.encode()
        return head(3, len(data)) + data
    if isinstance(value, list):
        return head(4, len(value)) + b"".join(map(cbor, value))
    pairs = sorted((key.encode(), item) for key, item in value.items())
    return head(5, len(pairs)) + b"".join(cbor(key.decode()) + cbor(item) for key, item in pairs)


# RFC 8949, Appendix A: the encoder above, held to the RFC's own examples.
for example, encoded in ((23, "17"), (24, "1818"), (1000, "1903e8"), (1000000, "1a000f4240"),
                         (b"\x01\x02\x03\x04", "4401020304"), ("\u00fc", "62c3bc"), ([1, [2, 3]], "8201820203"),
                         ({"a": 1, "b": [2, 3]}, "a26161016162820203")):
    assert cbor(example).hex() == encoded, example

AUTHOR = "pub:sha2-256:" + "a" * 52
OBJECTS = [
    ("a claim", "claim.prose", {"content": "pubrel 0.1.0 was released.", "class": "archival"}),
    ("a claim longer than 255 bytes", "claim.prose", {"content": "\u00e9" * 200}),
    ("a claim with no content", "claim.prose", {"class": "archival"}),
    ("a relation that has a content", "claim.relation", {"content": "no claim's prose"}),
    ("a signature", "sig", {"alg": "ed25519", "purpose": "authored", "target": AUTHOR, "value": bytes(64)}),
]


def objects():
    source = "RFC 8949 Section 4.2.1, over the object shape of publet's specification, Section 4"
    for name, kind, body in OBJECTS:
        data = cbor({"pub": "1", "type": kind, "created": "2026-10-05T00:00:00Z", "author": AUTHOR, "body": body})
        yield {"name": name, "source": source, "hex": data.hex(), "kind": kind, "purpose": body.get("purpose"),
               "content": body.get("content") if kind == "claim.prose" else None}
    yield {"name": "cut short", "source": source, "hex": data[:-1].hex(), "kind": None, "purpose": None,
           "content": None}


write("versions.json", {
    "description": "Which text is a release version, and the version each set of changes makes of the last.",
    "texts": list(texts()), "bumps": list(bumps())})
write("files.json", {
    "description": "What the files pubrel reads say: manifests, change files, corpus.lock and signed objects.",
    "manifests": list(manifests()), "changes": list(changes()), "locks": list(locks()), "objects": list(objects())})
