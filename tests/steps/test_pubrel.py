"""Steps for every pubrel feature."""

from __future__ import annotations

import base64
import hashlib
import json
import os
import re
import shlex
import shutil
import subprocess
from pathlib import Path

from pytest_bdd import given, parsers, scenarios, then, when

from pubtest.steps.git import git

from conftest import GH_ANSWER, checkout_cut, unreleased

scenarios("../features/add.feature")
scenarios("../features/next.feature")
scenarios("../features/check.feature")
scenarios("../features/prepare.feature")
scenarios("../features/tag.feature")
scenarios("../features/changelog.feature")
scenarios("../features/verify.feature")
scenarios("../features/multi.feature")
scenarios("../features/workspace-pins.feature")
scenarios("../features/security.feature")
scenarios("../features/api.feature")
scenarios("../features/summary.feature")
scenarios("../features/cli.feature")
scenarios("../features/withdraw.feature")
scenarios("../features/unfinished.feature")
scenarios("../features/fragments.feature")
scenarios("../features/ready.feature")
scenarios("../features/publish.feature")
scenarios("../features/propose.feature")


# --- givens ------------------------------------------------------------------


@given(parsers.parse('a released-never {kind} package at version "{version}"'),
       target_fixture="pkg")
def never_released(make_package, kind: str, version: str):
    return make_package(kind, version)


@given(parsers.parse('a {kind} package released at version "{version}"'), target_fixture="pkg")
def released(make_package, kind: str, version: str):
    pkg = make_package(kind, version)
    pkg.add("added", "the first release")
    pkg.commit("record the first release's changes")
    pkg.git("push", "-q", "origin", "main")
    pkg.release()
    pkg.release_sha = pkg.git("rev-parse", "HEAD").strip()
    return pkg


@given(parsers.parse('the unreleased changes "{categories}"'))
def unreleased_changes(pkg, categories: str):
    for category in categories.split(","):
        pkg.add(category, f"a {category} change")


@given(parsers.parse('the unreleased changes "{categories}" pushed to main'))
def unreleased_pushed(pkg, categories: str):
    unreleased_changes(pkg, categories)
    pkg.commit("record changes")
    pkg.git("push", "-q", "origin", "main")


@given(parsers.parse('it is released again with "{category}" "{change}"'))
def released_again(pkg, category: str, change: str):
    pkg.add(category, change)
    pkg.commit("record a change")
    pkg.git("push", "-q", "origin", "main")
    pkg.release()


@given(parsers.parse('the tag "{tag}" already exists'))
def tag_exists(pkg, tag: str):
    # As CI's `pubrel tag` makes it: on origin too.
    pkg.git("tag", tag)
    pkg.git("push", "-q", "origin", tag)


@given(parsers.parse('the tag "{tag}" exists here and not on origin'))
def tag_here_only(pkg, tag: str):
    pkg.git("tag", tag)


# --- whens -------------------------------------------------------------------


@when(parsers.parse('a branch changes "{path}"'))
def branch_changes(pkg, path: str):
    pkg.git("checkout", "-q", "-b", "feature")
    target = pkg.root / path
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_text("// changed\n")
    pkg.commit("a change")


@when(parsers.parse('a branch changes "{path}" and records "{category}" "{change}"'))
def branch_changes_and_records(pkg, path: str, category: str, change: str):
    branch_changes(pkg, path)
    pkg.add(category, change)
    pkg.commit("record it")


@when(parsers.parse('a branch records "{category}" "{change}" and is released'))
def branch_released(pkg, category: str, change: str):
    # As merged: the change and its record land on main; the release PR is
    # then cut from main and checked against it.
    pkg.add(category, change)
    pkg.commit("record a change")
    pkg.git("push", "-q", "origin", "main")
    pkg.cut()


@when(parsers.parse('main releases "{category}" "{change}" meanwhile'))
def main_releases(pkg, category: str, change: str):
    """Release on main, which the branch checked out does not have."""
    branch = pkg.git("rev-parse", "--abbrev-ref", "HEAD").strip()
    pkg.git("checkout", "-q", "main")
    pkg.add(category, change)
    pkg.commit("record a change on main")
    pkg.git("push", "-q", "origin", "main")
    pkg.release()
    pkg.git("fetch", "-q", "origin")
    pkg.git("checkout", "-q", branch)


@when(parsers.parse('the branch\'s manifest is set to "{version}"'))
def set_manifest(pkg, version: str):
    path = pkg.root / pkg.manifest
    text = path.read_text().replace(f'version = "{pkg.manifest_version()}"',
                                    f'version = "{version}"', 1)
    path.write_text(text)
    pkg.commit("tamper with the version")


@given(parsers.parse('the pub installed says it is "{version}"'))
def pub_version(pkg, version: str):
    pkg.standins.add("pub", out=f"pub {version}\n")


@when("pub is not available")
def no_pub(pkg):
    pkg.without_pub()


@when("the release's signatures are removed")
def unsign(pkg):
    """Delete every signature over the package publet's claims."""
    targets = {pkg.locked(f"pkg.demo#{part}") for part in ("identity", "release")}
    for path in pkg.objects().glob("*.cbor"):
        obj = json.loads(pkg.pub("read", "--json", str(path)).stdout)["object"]
        if obj["type"] == "sig" and obj["body"]["target"] in targets:
            path.unlink()
    pkg.commit("remove the release's signatures")


@when("release.json names the identity claim as its key")
def wrong_key(pkg):
    path = pkg.root / "release.json"
    config = json.loads(path.read_text())
    config["key"] = pkg.locked("pkg.demo#identity")
    path.write_text(json.dumps(config, indent=2))
    pkg.commit("name the wrong key")


@when("release.json names no key")
def no_key(pkg):
    path = pkg.root / "release.json"
    config = json.loads(path.read_text())
    del config["key"]
    path.write_text(json.dumps(config, indent=2))
    pkg.commit("name no key")


@given("the release key is rotated, and release.json on main names the new one")
def rotate_key(pkg):
    pkg.retired = pkg.corpus_signs_as()
    pkg.pub("sign", "--rotate", "--principal=human", "--label=Test", cwd=pkg.root / "corpus")
    path = pkg.root / "release.json"
    config = json.loads(path.read_text())
    config["key"] = pkg.author()
    path.write_text(json.dumps(config, indent=2))
    pkg.commit("rotate the release key")
    pkg.git("push", "-q", "origin", "main")


@given("the retired key signs what the corpus publishes")
def retired_key_signs(pkg):
    """As someone would who still holds it."""
    pkg.sign_as(*pkg.retired)


@given(parsers.parse('release.json enrols its key for "{login}"'))
@when(parsers.parse('release.json enrols its key for "{login}"'))
def enrol_key(pkg, login: str):
    """Move release.json's one `key` under `keys`, for `login`, on main."""
    path = pkg.root / "release.json"
    config = json.loads(path.read_text())
    pkg.enrolled = config.pop("key")
    config["keys"] = {login: [pkg.enrolled]}
    path.write_text(json.dumps(config, indent=2))
    pkg.commit(f"enrol the key for {login}")
    pkg.git("push", "-q", "origin", "main")


@when(parsers.parse('release.json enrols that key for "{login}" instead'))
def re_enrol_key(pkg, login: str):
    """Move every enrolled key to `login`, on the branch checked out: after
    a prepare, the branch it cut."""
    path = pkg.root / "release.json"
    config = json.loads(path.read_text())
    keys = [k for ks in config["keys"].values() for k in ks]
    config["keys"] = {login: keys}
    path.write_text(json.dumps(config, indent=2))
    pkg.commit(f"enrol the keys for {login} instead")


@given("release.json requires an approver")
def require_approver_on_main(pkg):
    """Set `require-approver` in release.json, on main."""
    require_approver(pkg)
    pkg.git("push", "-q", "origin", "main")


@when("release.json requires an approver")
def require_approver(pkg):
    """Set `require-approver` in release.json, on the branch checked out:
    after a prepare, the branch it cut."""
    path = pkg.root / "release.json"
    config = json.loads(path.read_text())
    config["require-approver"] = True
    path.write_text(json.dumps(config, indent=2))
    pkg.commit("require an approver")


@given(parsers.parse('release.json sets require-approver to the JSON {value}'))
def require_approver_value(pkg, value: str):
    """Set `require-approver` to `value`, parsed as JSON, on main."""
    path = pkg.root / "release.json"
    config = json.loads(path.read_text())
    config["require-approver"] = json.loads(value)
    path.write_text(json.dumps(config, indent=2))
    pkg.commit("set require-approver")
    pkg.git("push", "-q", "origin", "main")


@given("release.json declares no security checks")
def no_checks(pkg):
    path = pkg.root / "release.json"
    config = json.loads(path.read_text())
    config.pop("security", None)
    path.write_text(json.dumps(config, indent=2))
    pkg.commit("declare no security checks")
    pkg.git("push", "-q", "origin", "main")


@when("main gets the same release.json")
def same_release_json_on_main(pkg):
    """Commit the release.json checked out to main too, and push it: the
    base a release is checked against then holds the same rules."""
    branch = pkg.git("rev-parse", "--abbrev-ref", "HEAD")
    text = (pkg.root / "release.json").read_text()
    pkg.git("checkout", "-q", "main")
    pkg.git("pull", "-q", "--ff-only", "origin", "main")
    (pkg.root / "release.json").write_text(text)
    pkg.commit("change release.json on main")
    pkg.git("push", "-q", "origin", "main")
    pkg.git("checkout", "-q", branch)


@then("it prints the key release.json enrolled")
def prints_enrolled(pkg, pubtest_ctx):
    assert pubtest_ctx.outcome.stdout.strip() == pkg.enrolled, pubtest_ctx.outcome.stdout


@when("the published identity claim is altered")
def alter(pkg):
    # Same length, so the bytes stay canonical CBOR and only the identifier
    # gives the alteration away.
    path = pkg.object_file(pkg.locked("pkg.demo#identity"))
    data = path.read_bytes()
    assert b"0.1.1" in data
    path.write_bytes(data.replace(b"0.1.1", b"0.1.2"))
    pkg.commit("alter the published identity")


# --- thens -------------------------------------------------------------------


@then(parsers.parse('the unreleased list holds "{category}" "{change}"'))
def holds(pubtest_ctx, category: str, change: str):
    assert {"category": category, "change": change} in unreleased(pubtest_ctx.directory)


@then("the unreleased list is empty")
def empty(pubtest_ctx):
    assert unreleased(pubtest_ctx.directory) == []


@then(parsers.parse('the manifest states "{version}"'))
def manifest_states(pkg, version: str):
    assert pkg.manifest_version() == version


@given(parsers.parse('a package-lock.json at version "{version}"'))
def package_lock(pkg, version: str):
    lock = {"name": "demo", "version": version, "lockfileVersion": 3, "requires": True,
            "packages": {"": {"name": "demo", "version": version},
                         "node_modules/dep": {"version": version}}}
    (pkg.root / "package-lock.json").write_text(json.dumps(lock, indent=2) + "\n")
    pkg.commit("add package-lock.json")
    pkg.git("push", "-q", "origin", "main")


@then(parsers.parse('the published release record states "{version}" with "{category}"'))
def record_states(pkg, version: str, category: str):
    body = pkg.published("pkg.demo#release")["body"]
    assert f"demo {version} was released" in body["content"], body["content"]
    assert category in [row[0] for row in body["data"]["rows"]]


@then(parsers.parse('the tag "{tag}" exists and names the package publet'))
def tag_names_package(pkg, tag: str):
    message = pkg.git("tag", "-l", "--format=%(contents)", tag)
    assert "package pkg.demo [PKG-DEMOPK-10-2026]" in message, message
    assert tag in pkg.git("ls-remote", "--tags", "origin")


@then("no tag exists")
def no_tag(pkg):
    assert pkg.git("tag", "-l") == ""


@then(parsers.parse('CHANGELOG.md lists "{newer}" before "{older}"'))
def newest_first(pkg, newer: str, older: str):
    text = (pkg.root / "CHANGELOG.md").read_text()
    assert text.index(f"## {newer}") < text.index(f"## {older}"), text


@then(parsers.parse('CHANGELOG.md has "{entry}" under "{heading}"'))
def under_heading(pkg, entry: str, heading: str):
    text = (pkg.root / "CHANGELOG.md").read_text()
    section = text.split(heading, 1)[1]
    assert f"- {entry}" in section.split("##", 1)[0], text


# --- several packages --------------------------------------------------------


@given(parsers.parse('a workspace whose "{a}" and "{b}" are released at version "{version}"'),
       target_fixture="pkg")
def multi_released(make_package, a: str, b: str, version: str):
    pkg = make_package("multi", version)
    for name in (a, b):
        pkg.add("added", f"the first release of {name}", package=name)
        pkg.commit(f"record {name}'s first release")
        pkg.git("push", "-q", "origin", "main")
        pkg.release(package=name)
    return pkg


@given(parsers.parse('a workspace of crates whose "{a}" and "{b}" are released at version "{version}"'),
       target_fixture="pkg")
def crates_released(make_package, a: str, b: str, version: str):
    pkg = make_package("crates", version)
    for name in (a, b):
        pkg.add("added", f"the first release of {name}", package=name)
        pkg.commit(f"record {name}'s first release")
        pkg.git("push", "-q", "origin", "main")
        pkg.release(package=name)
    return pkg


@given(parsers.parse('"{name}" is a third crate, which uses "demo-algo" too'))
def third_crate(pkg, name: str):
    crate = pkg.root / "crates" / name
    (crate / "src").mkdir(parents=True)
    (crate / "src" / "lib.rs").write_text(f"// {name}\n")
    (crate / "Cargo.toml").write_text(
        f'[package]\nname = "{name}"\nversion = "0.1.0"\nedition = "2024"\n\n[dependencies]\nalgo.workspace = true\n')
    release = pkg.root / "release.json"
    config = json.loads(release.read_text())
    config["packages"].append({
        "name": name, "package": f"pkg.{name}", "tag": "PKG-DEMOFA-10-2026",
        "manifest": {"kind": "cargo-package", "path": f"crates/{name}/Cargo.toml"}, "code": [f"crates/{name}/"]})
    release.write_text(json.dumps(config, indent=2))
    pkg.commit(f"add {name}")
    pkg.git("push", "-q", "origin", "main")


@given("the workspace has a Cargo.lock")
def workspace_lock(pkg):
    (pkg.root / ".gitignore").write_text("/corpus/.publet/\n/target/\n")
    pkg.ok("cargo", "generate-lockfile", "--offline")
    pkg.commit("lock the workspace")
    pkg.git("push", "-q", "origin", "main")


@when(parsers.parse('"{name}" records "{category}" "{change}" and is released'))
def multi_release(pkg, name: str, category: str, change: str):
    pkg.add(category, change, package=name)
    pkg.commit(f"record a change to {name}")
    pkg.git("push", "-q", "origin", "main")
    pkg.release(package=name)


@when(parsers.parse('"{name}" records "{category}" "{change}" and its release is cut'))
def multi_cut(pkg, name: str, category: str, change: str):
    pkg.add(category, change, package=name)
    pkg.commit(f"record a change to {name}")
    pkg.git("push", "-q", "origin", "main")
    pkg.cut(package=name)


@when(parsers.parse('"{name}" records "{category}" "{change}" on main'))
def multi_record(pkg, name: str, category: str, change: str):
    pkg.add(category, change, package=name)
    pkg.commit(f"record a change to {name}")


@when(parsers.parse('a branch changes "{path}" and records "{category}" "{change}" for "{name}"'))
def multi_branch(pkg, path: str, category: str, change: str, name: str):
    branch_changes(pkg, path)
    pkg.add(category, change, package=name)
    pkg.commit("record it")


@when(parsers.parse('it also records "{category}" "{change}" for "{name}"'))
def multi_also(pkg, category: str, change: str, name: str):
    pkg.add(category, change, package=name)
    pkg.commit("record it too")


@then(parsers.parse('the release branch is "{branch}"'))
def release_branch(pkg, branch: str):
    assert pkg.last_branch == branch, pkg.last_branch


@then(parsers.parse('"{manifest}" states "{version}"'))
def manifest_at(pkg, manifest: str, version: str):
    assert pkg.manifest_version(manifest) == version


@then(parsers.parse('the workspace pins "{path}" at "{version}"'))
def workspace_pins(pkg, path: str, version: str):
    assert pkg.pinned(path) == version, (pkg.root / "Cargo.toml").read_text()


# --- security checks ---------------------------------------------------------


def declare(pkg, kind: str, entry: dict, push: bool = True):
    path = pkg.root / "release.json"
    config = json.loads(path.read_text())
    config.setdefault("security", {}).setdefault(kind, []).append(entry)
    path.write_text(json.dumps(config, indent=2))
    pkg.commit(f"declare a security {kind[:-1]}")
    if push:
        pkg.git("push", "-q", "origin", "main")


@given(parsers.parse('release.json declares the security check "{name}" that prints "{line}" with tool "{tool}"'))
def check_prints(pkg, name: str, line: str, tool: str):
    declare(pkg, "checks", {"name": name, "run": f"printf 'checking\\n{line}\\n'",
                            "version": f"echo '{tool}'"})


@given(parsers.parse('release.json declares the security check "{name}" that prints "{line}" and warns "{warning}"'))
def check_prints_and_warns(pkg, name: str, line: str, warning: str):
    # As cargo deny does: the summary on stdout, then warnings on stderr.
    declare(pkg, "checks", {"name": name,
                            "run": f"printf '{line}\\n'; printf '{warning}\\n' >&2",
                            "version": "echo 'cargo-deny 9.9.9'"})


@given(parsers.parse('release.json declares the security check "{name}" that fails'))
def check_fails(pkg, name: str):
    declare(pkg, "checks", {"name": name,
                            "run": "echo 'error[vulnerability]: RUSTSEC-0000-0000' >&2; exit 1"})


@given(parsers.parse('release.json declares the security check "{name}" that runs "{command}"'))
def check_runs(pkg, name: str, command: str):
    declare(pkg, "checks", {"name": name, "run": command})


@given(parsers.parse('tests/requirements.lock pins pubrules "{pin}" and .venv has pubrules "{have}"'))
def venv_has(pkg, pin: str, have: str):
    # As `make venv` leaves it: the lock committed, .venv ignored.
    (pkg.root / "tests").mkdir(exist_ok=True)
    (pkg.root / "tests" / "requirements.lock").write_text(
        f"pubrules @ https://github.com/schryer/pubrules/releases/download/v{pin}/pubrules-{pin}-py3-none-any.whl \\\n"
        "    --hash=sha256:00\n")
    site = pkg.root / ".venv" / "lib" / "python3.14" / "site-packages"
    (site / f"pubrules-{have}.dist-info").mkdir(parents=True)
    gitignore = pkg.root / ".gitignore"
    gitignore.write_text(gitignore.read_text() + "/.venv/\n")
    pkg.commit("pin pubrules")
    pkg.git("push", "-q", "origin", "main")


@given(parsers.parse('release.json declares the security fact "{name}" that runs "{command}"'))
def fact_runs(pkg, name: str, command: str):
    declare(pkg, "facts", {"name": name, "run": command})


@given(parsers.parse('release.json declares the security fact "{name}" that prints "{value}"'))
def fact_prints(pkg, name: str, value: str):
    declare(pkg, "facts", {"name": name, "run": f"echo '{value}'"})


@when(parsers.parse('release.json now declares the security check "{name}" that prints "{line}" with tool "{tool}"'))
def check_declared_late(pkg, name: str, line: str, tool: str):
    # On the release branch, after the release was cut without it.
    declare(pkg, "checks", {"name": name, "run": f"printf '{line}\\n'",
                            "version": f"echo '{tool}'"}, push=False)


@when("the security record's signatures are removed")
def unsign_security(pkg):
    target = pkg.locked("pkg.demo#security")
    for path in pkg.objects().glob("*.cbor"):
        obj = json.loads(pkg.pub("read", "--json", str(path)).stdout)["object"]
        if obj["type"] == "sig" and obj["body"]["target"] == target:
            path.unlink()
    pkg.commit("remove the security record's signatures")


def security_rows(pkg) -> list[list[str]]:
    return pkg.published("pkg.demo#security")["body"]["data"]["rows"]


@then(parsers.parse('the published security record lists the check "{name}" with "{result}" from "{tool}"'))
def records_check(pkg, name: str, result: str, tool: str):
    rows = security_rows(pkg)
    assert any(r[0] == "check" and r[1] == name and r[3] == tool and r[4] == result
               for r in rows), rows


@then(parsers.parse('the published security record lists the approval "{name}" as "{value}"'))
def records_approval(pkg, name: str, value: str):
    rows = security_rows(pkg)
    assert any(r[0] == "approval" and r[1] == name and r[4] == value for r in rows), rows


@then("the published security record lists no approval")
def records_no_approval(pkg):
    rows = security_rows(pkg)
    assert not any(r[0] == "approval" for r in rows), rows


@then(parsers.parse('the published security record lists the fact "{name}" as "{value}"'))
def records_fact(pkg, name: str, value: str):
    rows = security_rows(pkg)
    assert any(r[0] == "fact" and r[1] == name and r[4] == value for r in rows), rows


# --- API checks ----------------------------------------------------------------

# pubtest's stand-in for cargo-semver-checks reports a break or an addition
# when told to, judged by the release type asked about -- a break passes
# only a major release, an addition a minor one or more -- as the real tool
# judges it. Each release type has a row of its own, so the stand-in answers
# a type the same however often it is asked.
SUMMARY = "     Summary no semver update required\n"
BREAK = "--- failure function_missing: pub fn removed or renamed ---\n"
ADDITION = "--- warning function_added: pub fn added in a patch release ---\n"


def semver_answers(pkg, failing: dict[str, str]) -> None:
    pkg.standins.add_turns("cargo-semver-checks", [
        {"args": f"* --release-type {level}", "exit": 1 if level in failing else 0,
         "stdout": failing.get(level, SUMMARY)}
        for level in ("major", "minor", "patch")])


@given("release.json checks the crate's API")
def checks_api(pkg):
    semver_answers(pkg, {})
    path = pkg.root / "release.json"
    config = json.loads(path.read_text())
    config["semver-checks"] = True
    path.write_text(json.dumps(config, indent=2))
    pkg.commit("check the API")
    pkg.git("push", "-q", "origin", "main")


@given(parsers.parse('a cargo crate released and tagged at "{version}", whose API is checked'),
       target_fixture="pkg")
def checked_crate(make_package, version: str):
    pkg = released(make_package, "cargo", version)
    checks_api(pkg)
    pkg.git("tag", f"v{version}")
    return pkg


@given("the API breaks")
def api_breaks(pkg):
    semver_answers(pkg, {"minor": BREAK, "patch": BREAK})


@given("the API grows")
def api_grows(pkg):
    semver_answers(pkg, {"patch": ADDITION})


@when(parsers.parse('the tag "{tag}" is deleted'))
def tag_deleted(pkg, tag: str):
    pkg.git("tag", "-d", tag)


@then(parsers.parse('the API of "{crate}" was last checked against "{tag}" as a "{level}" release'))
def api_last_checked(pkg, crate: str, tag: str, level: str):
    """pubtest's `was run with` reads any run; this reads the last."""
    calls = pkg.standins.runs("cargo-semver-checks")
    expected = ["semver-checks", "check-release", "--package", crate,
                "--baseline-rev", tag, "--release-type", level]
    assert calls and calls[-1] == expected, calls


# --- calculated changes ----------------------------------------------------------


def pubdep_row(row: dict[str, str]) -> dict:
    """What `pubdep classify --json` says of one crate, from a table's row:
    `lost` and `gained` hold a line each, parted by `; `, and `rule` one rule
    as `MOVED ID: SENTENCE`."""
    lines = {key: [line for line in row.get(key, "").split("; ") if line] for key in ("lost", "gained")}
    promises = []
    if row.get("rule"):
        moved, rule, says = re.fullmatch(r"(\w+) (\S+): (.*)", row["rule"]).groups()
        promises.append({"rule": rule, "says": says, "moved": moved, "known": "shown", "by": [], "cases": [],
                         "assumes": None})
    return {"cublet": row["crate"], "class": "unknown", "code": row["code"], "contract": False,
            "interface": "broken" if lines["lost"] else "additive" if lines["gained"] else "same",
            "behaviour": "changed" if promises else "same", "moved": [], **lines, "promises": promises}


@given("pubdep says what moved:")
@when("pubdep now says what moved:")
def pubdep_says(pkg, datatable):
    """pubdep's stand-in: a row for each crate and what it is compared with,
    `the base` or a release's tag. The base's answer comes first, as pubrel
    asks for it first, by a commit no scenario can name beforehand."""
    said: dict[str, list[dict]] = {"the base": []}
    for cells in datatable[1:]:
        row = dict(zip(datatable[0], cells, strict=True))
        said.setdefault(row["since"], []).append(pubdep_row(row))
    pkg.standins.add_turns("pubdep", [
        {"args": f"classify {'*' if since == 'the base' else since} --json", "stdout": json.dumps(rows)}
        for since, rows in said.items()])


@given("pubdep says what moved, and of the rule's answers:")
def pubdep_says_answers(pkg, docstring):
    """One crate, `demo`, whose code and one rule moved, asked with its links. The
    docstring is what the rule has beside its sentence, as JSON."""
    row = pubdep_row({"crate": "demo", "code": "own", "rule": "added demo.rate: A rate is used as the office gives it"})
    row["promises"][0].update(json.loads(docstring))
    pkg.standins.add_turns("pubdep", [{"args": "classify * --json --links", "stdout": json.dumps([row])}])


@given("pubdep says nothing moved")
def pubdep_says_nothing(pkg):
    pkg.standins.add("pubdep", out="[]\n")


@given(parsers.parse('main has "{category}" "{change}" waiting for release'))
def waiting_on_main(pkg, category: str, change: str):
    pkg.add(category, change)
    pkg.commit("record a change")
    pkg.git("push", "-q", "origin", "main")


@given(parsers.parse('release.json counts "{path}" as code'))
def counts_as_code(pkg, path: str):
    config = json.loads((pkg.root / "release.json").read_text())
    config.get("packages", [config])[0]["code"].append(path)
    (pkg.root / "release.json").write_text(json.dumps(config, indent=2))
    pkg.commit(f"{path} is code")
    pkg.git("push", "-q", "origin", "main")


@given(parsers.parse('"{path}" on main has "{old}" replaced by "{new}"'))
def replaced_on_main(pkg, path: str, old: str, new: str):
    replaced(pkg, path, old, new)
    pkg.commit(f"change {path}")
    pkg.git("push", "-q", "origin", "main")


@given(parsers.parse('"{path}" on main begins with "{text}"'))
def begins_on_main(pkg, path: str, text: str):
    target = pkg.root / path
    begins = text.replace("\\n", "\n")
    target.write_text(f"{begins}\n{target.read_text() if target.exists() else ''}")
    pkg.commit(f"change {path}")
    pkg.git("push", "-q", "origin", "main")


@when(parsers.parse('"{path}" is deleted and not staged'))
def deleted_unstaged(pkg, path: str):
    (pkg.root / path).unlink()


@when("a branch starts")
def branch_starts(pkg):
    pkg.git("checkout", "-q", "-b", "feature")


@given(parsers.parse('"{crate}" is a program'))
def is_program(pkg, crate: str):
    src = pkg.root / {"demo": Path(pkg.source).parent, "demo-algo": "crates/algo/src"}[crate]
    (src / "lib.rs").rename(src / "main.rs")
    pkg.commit(f"{crate} is a program")
    pkg.git("push", "-q", "origin", "main")


@given(parsers.parse('"{crate}" uses "{name}", at "{version}" in Cargo.lock on main'))
def locked_on_main(pkg, name: str, version: str, crate: str):
    lock_on_main(pkg, name, version, {crate: "Cargo.toml"})


@given(parsers.parse('"demo" and "demo-algo" each use "{name}", at "{version}" in Cargo.lock on main'))
def both_locked_on_main(pkg, name: str, version: str):
    lock_on_main(pkg, name, version, {"demo": str(Path(pkg.source).parents[1] / "Cargo.toml"),
                                      "demo-algo": "crates/algo/Cargo.toml"})


def lock_on_main(pkg, name: str, version: str, crates: dict[str, str]):
    """Each crate asks for `name` in its manifest, and the lock has it at `version`."""
    for path in crates.values():
        manifest = pkg.root / path
        text = manifest.read_text()
        if "[dependencies]\n" not in text:
            text += "\n[dependencies]\n"
        manifest.write_text(text.replace("[dependencies]\n", f'[dependencies]\n{name} = "{version.split(".")[0]}"\n'))
    packages = "".join(
        f'[[package]]\nname = "{crate}"\nversion = "0.1.0"\ndependencies = ["{name}"]\n\n' for crate in crates)
    (pkg.root / "Cargo.lock").write_text(
        f'version = 4\n\n{packages}'
        f'[[package]]\nname = "{name}"\nversion = "{version}"\nsource = "registry+https://example.org"\n')
    pkg.commit("lock it")
    pkg.git("push", "-q", "origin", "main")


@when(parsers.parse('"{path}" has "{old}" replaced by "{new}"'))
def replaced(pkg, path: str, old: str, new: str):
    target = pkg.root / path
    text = target.read_text()
    assert old in text, text
    target.write_text(text.replace(old, new.replace("\\n", "\n")))


@when(parsers.parse('the change recorded as "{old}" is rewritten as "{new}"'))
def rewritten(pkg, old: str, new: str):
    for path in (pkg.root / "corpus" / "publets").glob("*/unreleased/*.json"):
        row = json.loads(path.read_text())
        if row["change"] == old:
            path.write_text(json.dumps({**row, "change": new}, indent=2) + "\n")
            return
    raise AssertionError(f"no change says {old!r}")


@then("the unreleased changes are:")
def changes_are(pkg, datatable):
    """Every change waiting for release, whatever else its file says."""
    rows = [[row["category"], row["change"]] for row in pkg.unreleased()]
    assert sorted(rows) == sorted(datatable[1:]), rows


@then(parsers.re(r'"(?P<package>[^"]+)" is asked (nothing|"(?P<name>[^"]+)" alone)'))
def asked(pubtest_ctx, package: str, name: str | None):
    said = {one["package"]: [question["name"] for question in one["questions"]]
            for one in json.loads(pubtest_ctx.outcome.stdout)["packages"]}
    assert said.get(package, []) == ([name] if name else []), said


@then("no question is asked")
def no_question(pubtest_ctx):
    assert "asks " not in pubtest_ctx.outcome.stdout, pubtest_ctx.outcome.stdout


# --- summaries -----------------------------------------------------------------


@given(parsers.parse('the summary "{text}"'))
def set_summary(pkg, text: str):
    pkg.ok(str(pkg.pubrel), "summary", text)
    pkg.commit("summarise the next release")
    pkg.git("push", "-q", "origin", "main")


@when("the summary's signatures are removed")
def unsign_summary(pkg):
    target = pkg.locked("pkg.demo#summary")
    for path in pkg.objects().glob("*.cbor"):
        obj = json.loads(pkg.pub("read", "--json", str(path)).stdout)["object"]
        if obj["type"] == "sig" and obj["body"]["target"] == target:
            path.unlink()
    pkg.commit("remove the summary's signatures")


@then(parsers.parse('CHANGELOG.md has "{text}" before "{heading}"'))
def changelog_before(pkg, text: str, heading: str):
    log = (pkg.root / "CHANGELOG.md").read_text()
    newest = log.split("\n## ")[1]
    assert text in newest and newest.index(text) < newest.index(heading), newest


@then(parsers.parse('the pull request\'s notes begin the release with "{text}"'))
def notes_begin(pkg, text: str):
    # The notes span lines, which no quoted value can: the summary follows
    # the line naming the commit and release record.
    bodies = [c[c.index("--body") + 1] for c in pkg.gh_calls() if c[:2] == ["pr", "create"] and "--body" in c]
    assert any(f"`.\n\n{text}\n\n### " in body for body in bodies), pkg.gh_calls()


@then(parsers.parse('the published summary is "{content}"'))
def published_summary(pkg, content: str):
    assert pkg.published("pkg.demo#summary")["body"]["content"] == content


# --- starting out ----------------------------------------------------------------


@given(parsers.parse('a fresh cargo repository named "{name}"'))
def fresh_repo(pubtest_ctx, monkeypatch, name: str):
    """A git repository holding only a Cargo.toml, what `pubrel init` starts
    from, in a directory of that name: init names the package after it. It
    is the scratch directory from here on."""
    root = pubtest_ctx.directory / name
    root.mkdir()
    pubtest_ctx.directory = root
    monkeypatch.chdir(root)
    git(pubtest_ctx, "init", "-q", "-b", "main")
    (root / "Cargo.toml").write_text(
        f'[package]\nname = "{name}"\nversion = "0.1.0"\nedition = "2024"\n')


@given(parsers.parse('pubrel "{args}" has run'))
def has_run(pubtest_ctx, run, binary, args: str):
    proc = run(binary("pubrel"), *shlex.split(args), cwd=pubtest_ctx.directory)
    assert proc.code == 0, proc.describe()
    checkout_cut(pubtest_ctx, proc.code, proc.stdout)


@then("it prints this pubrel's version as \"pubrel X.Y.Z\"")
def prints_version(result):
    import tomllib
    manifest = Path(__file__).resolve().parents[2] / "Cargo.toml"
    version = tomllib.loads(manifest.read_text())["package"]["version"]
    assert result.stdout.strip() == f"pubrel {version}", result.stdout


@then("stderr is empty")
def stderr_empty(result):
    """pubtest has `stdout is empty`, not this."""
    assert result.stderr == "", result.stderr


# --- withdrawing ---------------------------------------------------------------


def objects_added(pkg, rev: str) -> set[str]:
    out = pkg.git("diff", "--name-only", "--diff-filter=A", f"main...{rev}", "--", "corpus/objects")
    return set(out.split())


@given(parsers.parse('a release is cut and its branch abandoned as "{name}"'))
def cut_and_abandon(pkg, name: str):
    branch = pkg.cut()
    pkg.git("branch", "-m", branch, name)
    pkg.git("checkout", "-q", "main")


# Before 0.9, `pub publish` exported every object its store held; since, it
# lists the ones it does not publish as staying local, and exports those it is
# given by --with. A `pub` that gives it all of them exports as before 0.9.
EXPORTS_ALL = """#!/bin/sh
[ "$1" = publish ] || exec "{pub}" "$@"
out=$("{pub}" "$@") || exit
printf '%s\\n' "$out"
with=$(printf '%s\\n' "$out" | sed -n 's/^stays local  \\(pub:[^ ]*\\).*/--with=\\1/p')
[ -z "$with" ] || exec "{pub}" "$@" $with
"""


@given("pub exports every object its store holds, as before 0.9")
def exports_all(pkg):
    program = pkg.tmp / "pub-exports-all"
    program.write_text(EXPORTS_ALL.format(pub=shutil.which("pub")))
    program.chmod(0o755)
    pkg.monkeypatch.setenv("PUB", str(program))


@given(parsers.parse('main moves on with "{category}" "{change}"'))
def main_moves(pkg, category: str, change: str):
    pkg.add(category, change)
    pkg.commit("record another change")
    pkg.git("push", "-q", "origin", "main")


@given(parsers.parse('a branch "{name}" that changes only "{path}"'))
def plain_branch(pkg, name: str, path: str):
    pkg.git("checkout", "-q", "-b", name)
    (pkg.root / path).write_text("// changed\n")
    pkg.commit("a change")
    pkg.git("checkout", "-q", "main")


@when("the release is cut again")
def cut_again(pkg):
    pkg.cut()


@when("the abandoned branch's objects are added to the release branch")
def add_abandoned(pkg):
    files = sorted(objects_added(pkg, "abandoned"))
    pkg.git("checkout", "abandoned", "--", *files)
    pkg.commit("carry the abandoned release's objects")


def cid_of(data: bytes) -> str:
    """A publet object's identifier: the sha2-384 of its bytes, in base32."""
    digest = base64.b32encode(hashlib.sha384(data).digest()).decode().lower().rstrip("=")
    return f"pub:sha2-384:{digest}"


@when("the release branch adds a release record of the same version and commit, "
      "reached by a supersedes edge from the release")
def plant_release(pkg):
    # Without a CBOR library: each edit swaps a text string for another of
    # the same length, so the encoding stays well formed.
    locked = pkg.locked("pkg.demo#release")
    claim = pkg.object_file(locked).read_bytes()
    assert claim.count(b"fixed") == 1, claim
    planted = claim.replace(b"fixed", b"added")
    planted_cid = cid_of(planted)
    pkg.object_file(planted_cid).write_bytes(planted)
    edge = next(path.read_bytes() for path in pkg.objects().glob("*.cbor")
                if b"supersedes" in path.read_bytes() and locked.encode() in path.read_bytes())
    # The edge's `to`: the key "to" (text, length 2) and a text of length 90.
    previous = re.search(rb"\x62to\x78\x5a(pub:sha2-384:[a-z2-7]{77})", edge).group(1)
    forged = edge.replace(previous, planted_cid.encode())
    pkg.object_file(cid_of(forged)).write_bytes(forged)
    pkg.commit("add a release record of the same version")


@when("the release branch's lock names the release record its release supersedes")
def lock_names_previous(pkg):
    locked = pkg.locked("pkg.demo#release")
    edge = next(path.read_bytes() for path in pkg.objects().glob("*.cbor")
                if b"supersedes" in path.read_bytes() and locked.encode() in path.read_bytes())
    previous = re.search(rb"\x62to\x78\x5a(pub:sha2-384:[a-z2-7]{77})", edge).group(1).decode()
    path = pkg.root / "corpus" / "corpus.lock"
    path.write_text(path.read_text().replace(locked, previous))
    pkg.commit("lock the release record the release supersedes")


@then("the release adds no object the abandoned branch added")
def nothing_abandoned(pkg):
    assert not objects_added(pkg, "HEAD") & objects_added(pkg, "abandoned")


@given(parsers.parse('the abandoned release is pull request {number:d} from "{branch}", "{state}"'))
def abandoned_pr(pkg, number: int, branch: str, state: str):
    # As GitHub holds it: the branch, and the pull request's own ref. The
    # clone keeps a local branch of that name too, as prepare leaves one.
    pkg.git("push", "-q", "origin", f"abandoned:refs/heads/{branch}",
            f"abandoned:refs/pull/{number}/head")
    pkg.git("branch", branch, "abandoned")
    pkg.standins.add_turns("gh", [
        {"args": f"pr view {number} *", "stdout": json.dumps(
            {"state": state, "headRefName": branch, "isCrossRepository": False}) + "\n"},
        {"args": "*", "stdout": GH_ANSWER}])


@then(parsers.parse('neither origin nor this clone has the branch "{branch}"'))
def branch_gone(pkg, branch: str):
    assert pkg.git("ls-remote", "--heads", "origin", branch) == ""
    assert pkg.git("branch", "--list", branch) == ""


@given(parsers.parse('release.json says a release installs with "{command}"'))
def install_command(pkg, command: str):
    path = pkg.root / "release.json"
    config = json.loads(path.read_text())
    config["install"] = command
    path.write_text(json.dumps(config, indent=2))
    pkg.commit("say how a release installs")
    pkg.git("push", "-q", "origin", "main")


@given(parsers.parse('release.json serves "{path}" through jsDelivr'))
def serves_through_jsdelivr(pkg, path: str):
    config_path = pkg.root / "release.json"
    config = json.loads(config_path.read_text())
    config["jsdelivr"] = {"files": [path]}
    config_path.write_text(json.dumps(config, indent=2))
    pkg.commit("serve through jsDelivr")
    pkg.git("push", "-q", "origin", "main")


# --- releasing several packages at once ---------------------------------------


@given(parsers.parse('"{name}" builds a crate that depends on "{dependency}", with a Cargo.lock'))
def workspace_crate_depends(pkg, name: str, dependency: str):
    # The workspace's own crate, crates/core, needs the crate released on
    # its own; `cargo update` keeps the lockfile beside them.
    assert name == "demo" and dependency == "demo-algo"
    manifest = pkg.root / "Cargo.toml"
    manifest.write_text(manifest.read_text().replace(
        'path = "crates/algo", version = "0.1.0" }',
        'path = "crates/algo", version = "0.1.0", package = "demo-algo" }'))
    (pkg.root / "crates" / "core" / "Cargo.toml").write_text(
        '[package]\nname = "demo-core"\nversion.workspace = true\nedition.workspace = true\n\n'
        '[dependencies]\nalgo.workspace = true\n')
    (pkg.root / ".gitignore").write_text("/corpus/.publet/\n/target/\n")
    pkg.ok("cargo", "generate-lockfile", "--offline")
    pkg.commit("the workspace's crate depends on demo-algo")
    pkg.git("push", "-q", "origin", "main")


@given(parsers.parse('"{name}" records "{category}" "{change}" on main'))
def multi_record_pushed(pkg, name: str, category: str, change: str):
    pkg.add(category, change, package=name)
    pkg.commit(f"record a change to {name}")
    pkg.git("push", "-q", "origin", "main")


@given(parsers.parse('a quality audit check that finds no report for "{name}"'))
def audit_finds_none(pkg, name: str):
    # pubrules' message when the report is missing, from a stand-in
    # `pubrules` that fails only for that package: the check names the
    # package from $PUBREL_PACKAGE, which pubrel sets for it.
    pkg.standins.add_turns("pubrules", [
        {"args": f"audit --check {package}",
         "exit": 1 if package == name else 0,
         "stderr": f"pubrules: no audit/{package}.md: run the rust-crate-quality agent\n" if package == name else "",
         "stdout": "" if package == name else "audited\n"}
        for package in ("demo", "demo-algo")])
    declare(pkg, "checks", {"name": "quality audit current", "run": 'pubrules audit --check "$PUBREL_PACKAGE"'})


@when("the release branch is merged into main")
def merge_release(pkg):
    branch = pkg.git("rev-parse", "--abbrev-ref", "HEAD")
    pkg.git("checkout", "-q", "main")
    pkg.git("merge", "-q", "--ff-only", branch)
    pkg.git("push", "-q", "origin", "main")


@then(parsers.parse('the current branch is "{branch}"'))
def current_branch(pkg, branch: str):
    assert pkg.git("rev-parse", "--abbrev-ref", "HEAD") == branch


@then(parsers.parse('Cargo.lock records "{crate}" at "{version}"'))
def lock_records(pkg, crate: str, version: str):
    text = (pkg.root / "Cargo.lock").read_text()
    assert f'name = "{crate}"\nversion = "{version}"' in text, text


@then(parsers.parse('the unreleased list of "{slug}" is empty'))
def unreleased_of_empty(pkg, slug: str):
    assert pkg.unreleased(slug) == []


@then(parsers.parse('the unreleased list of "{slug}" holds "{category}" "{change}"'))
def unreleased_of_holds(pkg, slug: str, category: str, change: str):
    assert {"category": category, "change": change} in pkg.unreleased(slug)


# --- one file per change ---------------------------------------------------------


def unreleased_dir(pkg) -> Path:
    return pkg.root / "corpus" / "publets" / "pkg.demo" / "unreleased"


@given(parsers.parse('a branch "{name}" that records "{category}" "{change}"'))
def branch_records(pkg, name: str, category: str, change: str):
    pkg.git("checkout", "-q", "-b", name, "main")
    pkg.add(category, change)
    pkg.commit(f"record {change}")
    pkg.git("checkout", "-q", "main")


@given(parsers.parse('the change file "{name}" records "{category}" "{change}"'))
def change_file(pkg, name: str, category: str, change: str):
    path = unreleased_dir(pkg) / name
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps({"category": category, "change": change}, indent=2) + "\n")


@given(parsers.parse('a pubrel 0.5 unreleased list holding "{category}" "{change}" '
                     'and the summary "{summary}"'))
def legacy_list(pkg, category: str, change: str, summary: str):
    path = pkg.root / "corpus" / "publets" / "pkg.demo" / "unreleased.json"
    path.write_text(json.dumps({"changes": [{"category": category, "change": change}],
                                "summary": summary}, indent=2) + "\n")


@given("they are pushed to main")
def pushed(pkg):
    if pkg.git("status", "--porcelain"):
        pkg.commit("record changes")
    pkg.git("push", "-q", "origin", "main")


@when(parsers.parse('"{a}" and "{b}" are merged into main'))
def merge_both(pkg, a: str, b: str):
    for branch in (a, b):
        pkg.git("merge", "-q", "--no-ff", "-m", f"Merge {branch}", branch)


@when(parsers.parse('a branch changes "{path}" and rewords the change file "{name}"'))
def branch_rewords(pkg, path: str, name: str):
    branch_changes(pkg, path)
    target = unreleased_dir(pkg) / name
    row = json.loads(target.read_text())
    target.write_text(json.dumps({**row, "change": row["change"] + ", reworded"}) + "\n")
    pkg.commit("reword a change")


@when(parsers.parse('a branch appends "{category}" "{change}" to the pubrel 0.5 unreleased list'))
def branch_appends_legacy(pkg, category: str, change: str):
    branch_changes(pkg, pkg.source)
    path = pkg.root / "corpus" / "publets" / "pkg.demo" / "unreleased.json"
    rows = json.loads(path.read_text()) if path.exists() else {"changes": []}
    rows["changes"].append({"category": category, "change": change})
    path.write_text(json.dumps(rows, indent=2) + "\n")
    pkg.commit("record it the 0.5 way")


@when(parsers.parse('the release branch also records "{category}" "{change}"'))
def release_branch_records(pkg, category: str, change: str):
    pkg.add(category, change)
    pkg.commit("a change main gained")


@then(parsers.parse('the unreleased directory holds {count:d} change files'))
def holds_files(pkg, count: int):
    names = [p.name for p in unreleased_dir(pkg).glob("*.json")]
    assert len(names) == count, names


@then(parsers.parse('the change file is named after when it was recorded and "{slug}"'))
def named(pkg, slug: str):
    import re
    names = [p.name for p in unreleased_dir(pkg).glob("*.json")]
    assert len(names) == 1, names
    assert re.fullmatch(rf"\d{{8}}T\d{{6}}Z-{re.escape(slug)}\.json", names[0]), names


@then(parsers.parse('the published release record lists "{first}" before "{second}"'))
def record_order(pkg, first: str, second: str):
    rows = [row[1] for row in pkg.published("pkg.demo#release")["body"]["data"]["rows"]]
    assert first in rows and second in rows and rows.index(first) < rows.index(second), rows


@then(parsers.parse('the published release record lists "{change}"'))
def record_lists(pkg, change: str):
    rows = [row[1] for row in pkg.published("pkg.demo#release")["body"]["data"]["rows"]]
    assert change in rows, rows


@then("the release deletes every unreleased file and adds none")
def release_only_deletes(pkg):
    publet = "corpus/publets/pkg.demo"
    out = pkg.git("diff", "--name-status", "origin/main...HEAD", "--",
                  f"{publet}/unreleased", f"{publet}/unreleased.json")
    rows = [line.split("\t") for line in out.splitlines()]
    assert rows and all(status == "D" for status, _ in rows), out
    assert not unreleased_dir(pkg).exists() or not any(unreleased_dir(pkg).iterdir())


# --- A prepare that does not finish (unfinished.feature) -------------------


@given("git refuses commits")
def refuse_commits(pkg):
    hook = pkg.root / ".git" / "hooks" / "pre-commit"
    hook.write_text("#!/bin/sh\necho 'refused by the test' >&2\nexit 1\n")
    hook.chmod(0o755)


@when("git takes commits again")
@given("git takes commits again")
def take_commits(pkg):
    (pkg.root / ".git" / "hooks" / "pre-commit").unlink()


@given(parsers.parse('the date is "{day}"'))
def the_date(pkg, day: str):
    """`date -u` as prepare runs it: the day, or the moment the lock stamps."""
    fake = pkg.standins.bin / "date"
    fake.write_text(f'#!/bin/sh\ncase "$*" in *%H*) echo "{day}T12:00:00Z";; *) echo "{day}";; esac\n')
    fake.chmod(0o755)


@given("a prepare has failed and undone itself")
def failed_prepare(pkg):
    done = pkg.run(str(pkg.pubrel), "prepare", "--no-pr")
    assert done.returncode != 0 and "undid the unfinished prepare" in done.stderr, done.stdout + done.stderr


@then(parsers.parse('this clone has no branch "{branch}"'))
def clone_lacks(pkg, branch: str):
    assert pkg.git("branch", "--list", branch) == ""


def _hashes(pkg) -> dict[str, str]:
    """Every file of this checkout, outside .git, by its sha256: the pub
    store and the signing key under corpus/.publet among them."""
    import hashlib  # noqa: PLC0415
    out = {}
    for path in sorted(pkg.root.rglob("*")):
        rel = path.relative_to(pkg.root)
        if rel.parts[0] == ".git" or not path.is_file():
            continue
        out[str(rel)] = hashlib.sha256(path.read_bytes()).hexdigest()
    return out


@given("this checkout, its signing key and its store are hashed")
def hashed(pkg):
    pkg.hashed = _hashes(pkg)
    assert "corpus/.publet/signing.key" in pkg.hashed and "corpus/.publet/objects.redb" in pkg.hashed


@then("this checkout, its signing key and its store are as they were hashed")
def as_hashed(pkg):
    now = _hashes(pkg)
    # The store is pub's: a prepare adds what it publishes, and keeps all it held.
    store = "corpus/.publet/objects.redb"
    assert now.pop(store, None) and pkg.hashed.get(store)
    before = {k: v for k, v in pkg.hashed.items() if k != store}
    assert now == before, set(now.items()) ^ set(before.items())


@then("no worktree of a prepare is left")
def no_worktree(pkg):
    left = pkg.root / ".git" / "pubrel"
    assert not left.exists() or not any(left.iterdir()), list(left.iterdir())
    assert "pubrel" not in pkg.git("worktree", "list")


@then(parsers.parse('origin has no branch "{branch}"'))
def origin_lacks(pkg, branch: str):
    assert pkg.git("ls-remote", "--heads", "origin", branch) == ""


@given("another clone has claimed the release on origin")
def other_clone_claims(pkg):
    other = pkg.tmp / "other"
    pkg.ok("git", "clone", "-q", str(pkg.remote), str(other))
    pkg.ok("git", "-C", str(other), "push", "-q", "--force-with-lease=refs/heads/release/v0.1.1:",
           "origin", "HEAD:refs/heads/release/v0.1.1")


@given("a prepare was killed after claiming the release and making its worktree")
def killed(pkg):
    base = pkg.git("rev-parse", "origin/main")
    pkg.git("push", "-q", "origin", f"{base}:refs/heads/release/v0.1.1")
    finished = subprocess.Popen(["true"])
    finished.wait()  # the killed prepare's pid: one that no longer runs
    tree = pkg.root / ".git" / "pubrel" / f"prepare-{finished.pid}"
    pkg.git("worktree", "add", "-q", "-b", "release/v0.1.1", str(tree), base)
    (tree / pkg.manifest).write_text((tree / pkg.manifest).read_text().replace('"0.1.0"', '"0.1.1"'))


@given(parsers.parse('a release is cut and pushed as "{branch}" without its pull request'))
def cut_and_pushed(pkg, branch: str):
    pkg.cut()
    pkg.git("push", "-q", "origin", branch)
    pkg.git("checkout", "-q", "main")


@given("nothing is checked out here after a prepare")
def keep_checkout(pubtest_ctx):
    """The suite checks out the branch a prepare cut, for the steps that
    read it (conftest's after-step hook); this scenario reads the checkout
    as prepare left it."""
    pubtest_ctx.keep_checkout = True


@then(parsers.parse('the release branch it cut has "{path}" holding "{text}"'))
def cut_branch_holds(pkg, pubtest_ctx, path: str, text: str):
    branch = re.search(r"committed on (\S+);", pubtest_ctx.outcome.stdout).group(1)
    assert pkg.git("show", f"{branch}:{path}") == text


@then(".draft-discards lists the unfinished attempt's records and a signature of one")
def discards_signatures(pkg):
    listed = [line.split("=", 1)[1] for line in (pkg.root / "corpus" / ".draft-discards").read_text().splitlines()
              if line.startswith("unfinished ")]
    kinds = [json.loads(pkg.pub("read", "--json", cid, cwd=pkg.root / "corpus").stdout)["object"]["type"]
             for cid in listed]
    assert "sig" in kinds and "claim.prose" in kinds, kinds


@given("main has a change this checkout has not pulled")
def main_ahead(pkg):
    pkg.add("fixed", "a fix this checkout never saw")
    pkg.commit("record a fix")
    pkg.git("push", "-q", "origin", "main")
    pkg.git("reset", "-q", "--hard", "HEAD~1")


@given("a release has been cut by a --no-pr prepare, and this checkout is still on main")
def prepared_once(pkg):
    first = pkg.ok(str(pkg.pubrel), "prepare", "--no-pr")
    pkg.first_branch = re.search(r"committed on (\S+);", first.stdout).group(1)
    pkg.first_tip = pkg.git("rev-parse", pkg.first_branch)


@then("the first prepare's release branch is kept, with its release commit")
def first_kept(pkg):
    assert pkg.git("rev-parse", pkg.first_branch) == pkg.first_tip
    assert pkg.git("log", "-1", "--format=%s", pkg.first_branch).startswith("Release ")


@given("origin cannot be reached")
def origin_unreachable(pkg):
    """Fetches still read origin's objects; pushes fail, as with a network or auth fault."""
    hook = pkg.remote / "hooks" / "pre-receive"
    hook.write_text("#!/bin/sh\necho 'the remote is unreachable (test)' >&2\nexit 1\n")
    hook.chmod(0o755)


@given(parsers.parse('another clone\'s prepare holds the claim on "{branch}"'))
def other_clone_claim_commit(pkg, branch: str):
    other = pkg.tmp / "elsewhere"
    pkg.ok("git", "clone", "-q", str(pkg.remote), str(other))
    message = (f"pubrel: claim {branch}\n\nBeing prepared by pubrel 9.9.9, token 1a2b3c4d, pid 4242, "
               "at 2026-01-01T12:00:00Z.")
    claim = pkg.ok("git", "-C", str(other), "commit-tree", "HEAD^{tree}", "-p", "HEAD", "-m", message).stdout.strip()
    pkg.ok("git", "-C", str(other), "push", "-q", f"--force-with-lease=refs/heads/{branch}:", "origin",
           f"{claim}:refs/heads/{branch}")


@given("origin logs each claim pushed to it")
def origin_logs_claims(pkg):
    log = pkg.tmp / "claims.log"
    hook = pkg.remote / "hooks" / "post-receive"
    hook.write_text("#!/bin/sh\nwhile read old new ref; do\n"
                    "  case $ref in refs/heads/release/*) [ \"$new\" != 0000000000000000000000000000000000000000 ] && "
                    f"git log -1 --format=%B \"$new\" >> {log};; esac\ndone\n")
    hook.chmod(0o755)
    pkg.claims_log = log


@then('the claim origin received says "Being prepared by pubrel", a token, a pid and a time')
def claim_says(pkg):
    text = pkg.claims_log.read_text()
    assert re.search(r"Being prepared by pubrel \S+, token [0-9a-f]{8}, pid \d+, at \d{4}-\d\d-\d\dT", text), text


@then("the claim origin received does not name this machine")
def claim_no_host(pkg):
    import socket  # noqa: PLC0415
    text = pkg.claims_log.read_text()
    assert socket.gethostname() not in text, text


# --- the worktree's links and records (unfinished.feature) ----------------


@given("the corpus has a parent \"base\" at a relative path outside this repository, pushed to main")
def relative_parent(pkg):
    import shutil  # noqa: PLC0415
    base = pkg.tmp / "parents" / "base"
    base.parent.mkdir(parents=True, exist_ok=True)
    # A corpus with a generation: this package's own, as its first release left it.
    shutil.copytree(pkg.root / "corpus", base, symlinks=True)
    corpus = pkg.root / "corpus"
    rel = os.path.relpath(base, corpus)
    assert rel.startswith("../.."), rel
    config = json.loads((corpus / "corpus.json").read_text())
    config["parents"] = [{"alias": "base", "path": rel}]
    (corpus / "corpus.json").write_text(json.dumps(config, indent=2) + "\n")
    pkg.commit("the corpus has a parent")
    pkg.git("push", "-q", "origin", "main")
    pkg.parent_corpus = base


@then("the release branch's corpus.json is main's")
def corpus_json_unchanged(pkg):
    branch = pkg.git("branch", "--list", "release/*", "--format=%(refname:short)").splitlines()[-1]
    assert pkg.git("diff", "origin/main", branch, "--", "corpus/corpus.json") == ""


@then("the parent corpus is still there")
def parent_kept(pkg):
    assert (pkg.parent_corpus / "corpus.json").is_file()
    assert (pkg.parent_corpus / ".publet" / "objects.redb").is_file()


@given(parsers.parse('a link "{name}" made by hand under .git/pubrel/'))
def hand_link(pkg, name: str):
    where = pkg.root / ".git" / "pubrel"
    where.mkdir(parents=True, exist_ok=True)
    (where / name).symlink_to(pkg.tmp)


@then(parsers.parse('the link "{name}" under .git/pubrel/ is still there'))
def hand_link_kept(pkg, name: str):
    at = pkg.root / ".git" / "pubrel" / name
    assert at.is_symlink() and at.resolve() == pkg.tmp.resolve()


@given("a prepare here was killed after pushing its claim, before making its branch")
def killed_after_claim(pkg):
    """As prepare leaves it then: its folder with a record naming the branch
    and token, its worktree detached, and its claim on origin, which names
    the token; no local branch."""
    finished = subprocess.Popen(["true"])
    finished.wait()
    folder = pkg.root / ".git" / "pubrel" / f"prepare-{finished.pid}"
    tree = folder / "tree"
    base = pkg.git("rev-parse", "origin/main")
    folder.mkdir(parents=True)
    pkg.git("worktree", "add", "-q", "--detach", str(tree), base)
    message = (f"pubrel: claim release/v0.1.1\n\nBeing prepared by pubrel 0.8.1, token 0badc0de, pid {finished.pid}, "
               "at 2026-01-01T12:00:00Z.")
    claim = pkg.git("commit-tree", f"{base}^{{tree}}", "-p", base, "-m", message)
    pkg.git("push", "-q", "--force-with-lease=refs/heads/release/v0.1.1:", "origin",
            f"{claim}:refs/heads/release/v0.1.1")
    (folder / "prepare.json").write_text(json.dumps({
        "pid": finished.pid, "token": "0badc0de", "tree": str(tree), "links": [],
        "branch": "release/v0.1.1", "created": False, "claim": None}))
    # git's own record of the worktree, gone: only pubrel's record names the claim.
    shutil_rm = __import__("shutil").rmtree
    shutil_rm(pkg.root / ".git" / "worktrees", ignore_errors=True)


@given(".venv/ is in .gitignore and this checkout has a .venv")
def venv_ignored(pkg):
    gitignore = pkg.root / ".gitignore"
    gitignore.write_text(gitignore.read_text() + ".venv/\n")
    pkg.commit("ignore .venv")
    pkg.git("push", "-q", "origin", "main")
    (pkg.root / ".venv" / "bin").mkdir(parents=True, exist_ok=True)


@then("the release commit adds no .venv and no link")
def no_venv_committed(pkg):
    branch = pkg.git("branch", "--list", "release/*", "--format=%(refname:short)").splitlines()[-1]
    raw = pkg.git("diff", "--raw", "--no-renames", "origin/main", branch)
    assert ".venv" not in raw, raw
    assert " 120000 " not in f" {raw} ", raw


@then(parsers.parse('origin has the branch "{branch}"'))
def origin_has_branch(pkg, branch: str):
    assert pkg.git("ls-remote", "--heads", "origin", branch) != ""


# --- ready -------------------------------------------------------------------


def _printed_plan(pubtest_ctx) -> dict:
    return json.loads(pubtest_ctx.outcome.stdout)


@then("this checkout, its signing key and its store are unchanged")
def unchanged(pkg):
    # Stricter than after a prepare: ready publishes nothing, so pub's store
    # is as it was too.
    now = _hashes(pkg)
    assert now == pkg.hashed, set(now.items()) ^ set(pkg.hashed.items())


@then("the commit it prints is the one checked out")
def printed_commit(pkg, pubtest_ctx):
    assert _printed_plan(pubtest_ctx)["commit"] == pkg.git("rev-parse", "HEAD")


@when("an empty commit is pushed to main")
@given("an empty commit is pushed to main")
def empty_commit(pkg):
    pkg.git("commit", "-q", "--allow-empty", "-m", "change nothing released")
    pkg.git("push", "-q", "origin", "main")


@then("the plan's SHA-256 it prints is the one printed before, from another commit")
def same_plan_other_commit(pubtest_ctx, earlier):
    before = json.loads(earlier)
    now = _printed_plan(pubtest_ctx)
    assert before["commit"] != now["commit"]
    assert before["plan_sha256"] == now["plan_sha256"], (before["packages"], now["packages"])


@given("the plan pubrel ready prints is approved, its SHA-256 and commit set in the environment")
def approved_plan(pkg, monkeypatch):
    printed = json.loads(pkg.ok(str(pkg.pubrel), "ready", "--json").stdout)
    pkg.approved = (printed["plan_sha256"], printed["commit"])
    monkeypatch.setenv("PUBREL_APPROVED_PLAN", printed["plan_sha256"])
    monkeypatch.setenv("PUBREL_APPROVED_SHA", printed["commit"])


@then("the published security record lists the approval of the plan and commit approved")
def records_approved_plan(pkg):
    plan, sha = pkg.approved
    records_approval(pkg, "approved_plan", plan)
    records_approval(pkg, "approved_sha", sha)


@then("the published security record lists the approval \"cut_sha\" as main's commit")
def records_cut_sha(pkg):
    records_approval(pkg, "cut_sha", pkg.git("rev-parse", "origin/main"))


@then("the plan's SHA-256 it prints is that of the plan's canonical JSON")
def plan_sha_is_canonical(pubtest_ctx):
    import hashlib  # noqa: PLC0415
    printed = _printed_plan(pubtest_ctx)
    # Canonical: compact, keys sorted, UTF-8 as it is -- what anyone can
    # compute again from the plan alone.
    canonical = json.dumps(printed["packages"], sort_keys=True, separators=(",", ":"), ensure_ascii=False)
    assert printed["plan_sha256"] == hashlib.sha256(canonical.encode()).hexdigest(), canonical


@given(parsers.parse('release.json declares the security fact "{name}" that prints the variable "{var}"'))
def fact_prints_variable(pkg, name: str, var: str):
    declare(pkg, "facts", {"name": name, "run": f'echo "${var}"'})


@given(parsers.parse('pubrel "{args}" has run, and what it printed is kept'), target_fixture="earlier")
def has_run_kept(pkg, args: str):
    return pkg.ok(str(pkg.pubrel), *shlex.split(args)).stdout


@when(parsers.parse('the variable "{name}" is now "{value}"'))
def variable_now(monkeypatch, name: str, value: str):
    monkeypatch.setenv(name, value)


@then("the plan's SHA-256 it prints is the one printed before")
def same_plan(pubtest_ctx, earlier):
    before = json.loads(earlier)
    now = _printed_plan(pubtest_ctx)
    assert [r["result"] for r in before["results"]] != [r["result"] for r in now["results"]]
    assert before["plan_sha256"] == now["plan_sha256"], (before["packages"], now["packages"])


@given(parsers.parse('"{branch}" is merged into main'))
def branch_merged(pkg, branch: str):
    pkg.git("checkout", "-q", "main")
    pkg.git("merge", "-q", "--ff-only", branch)
    pkg.git("push", "-q", "origin", "main")


@given(parsers.parse('"{branch}" is squash-merged into main and tagged "{tag}" on origin, its branch kept'))
def branch_squash_merged(pkg, branch: str, tag: str):
    # As GitHub squashes a pull request: one new commit on main, whose
    # history holds none of the branch's, which stays on origin.
    pkg.git("checkout", "-q", "main")
    pkg.git("merge", "-q", "--squash", branch)
    pkg.git("commit", "-q", "-m", f"Release {tag} (squashed)")
    pkg.git("push", "-q", "origin", "main")
    pkg.git("tag", "-a", tag, "-m", tag)
    pkg.git("push", "-q", "origin", tag)
    assert pkg.run("git", "merge-base", "--is-ancestor", branch, "main").returncode != 0


@given("a fuzz workspace that depends on the crate, with its own Cargo.lock")
def fuzz_workspace(pkg):
    # cargo-fuzz's layout: a workspace of its own under fuzz/, with a path
    # dependency on the crate, whose version its lockfile records.
    fuzz = pkg.root / "fuzz"
    (fuzz / "src").mkdir(parents=True)
    (fuzz / "src" / "lib.rs").write_text("// fuzz targets\n")
    (fuzz / "Cargo.toml").write_text(
        '[package]\nname = "demo-fuzz"\nversion = "0.0.0"\nedition = "2024"\npublish = false\n\n'
        '[dependencies]\ndemo = { path = ".." }\n\n[workspace]\nmembers = ["."]\n')
    pkg.ok("cargo", "generate-lockfile", "--offline", cwd=fuzz)
    (pkg.root / ".gitignore").write_text("/corpus/.publet/\n/target/\n/fuzz/target/\n")
    pkg.commit("a fuzz workspace")
    pkg.git("push", "-q", "origin", "main")


@then(parsers.parse('fuzz/Cargo.lock records "{crate}" at "{version}"'))
def fuzz_lock_records(pkg, crate: str, version: str):
    text = (pkg.root / "fuzz" / "Cargo.lock").read_text()
    assert f'name = "{crate}"\nversion = "{version}"' in text, text


@given(parsers.parse('release.json tags "{name}" with a prefix {length:d} characters long'))
def long_tag_prefix(pkg, name: str, length: int):
    """Give package `name` a tag prefix of `length` characters, on main, so
    that a release of it and another has a branch name too long for GitHub."""
    path = pkg.root / "release.json"
    config = json.loads(path.read_text())
    entry = next(p for p in config["packages"] if p["name"] == name)
    stem = f"{name}-"
    entry["tag-prefix"] = stem + "x" * (length - len(stem) - 2) + "-v"
    path.write_text(json.dumps(config, indent=2))
    pkg.commit(f"give {name} a long tag prefix")
    pkg.git("push", "-q", "origin", "main")


@then(parsers.parse('the current branch fits in a GitHub ref and starts with "{start}"'))
def current_branch_fits(pkg, start: str):
    branch = pkg.git("rev-parse", "--abbrev-ref", "HEAD")
    assert len("refs/heads/" + branch) <= 255, branch
    assert branch.startswith(start), branch


@then("the remote \"origin\" has the branch checked out")
def origin_has_current(pkg):
    branch = pkg.git("rev-parse", "--abbrev-ref", "HEAD")
    assert pkg.git("ls-remote", "--heads", "origin", branch), branch


@when("this checkout goes back to main")
def back_to_main(pkg):
    pkg.git("checkout", "-q", "main")


@then(parsers.parse("the current branch is a shortened name for {more:d} more release"))
def current_branch_shortened(pkg, more: int):
    branch = pkg.git("rev-parse", "--abbrev-ref", "HEAD")
    assert re.search(rf"\+{more}-more-[0-9a-f]{{12}}$", branch), branch


# --- tagging the commit that released it (pubrel#194) ----------------------

TAG_OBJECT = "7" * 40


@given("main moved on since the release, changing a workflow file")
def main_moved_workflow(pkg):
    workflow = pkg.root / ".github" / "workflows" / "ci.yml"
    workflow.parent.mkdir(parents=True, exist_ok=True)
    workflow.write_text("name: ci\n")
    pkg.commit("a nightly changes ci.yml")
    pkg.git("push", "-q", "origin", "main")


@given("GitHub makes tag objects")
def github_makes_tags(pkg):
    pkg.standins.add_turns("gh", [
        {"args": "api repos/owner/demo/git/tags *", "stdout": TAG_OBJECT + "\n"},
        {"args": "*", "stdout": GH_ANSWER}])


@given("this checkout holds main's head alone")
def shallow(pkg):
    head = pkg.git("rev-parse", "HEAD").strip()
    (pkg.root / ".git" / "shallow").write_text(head + "\n")


@then(parsers.parse('the tag "{tag}" names the commit that released it'))
def tag_at_release(pkg, tag: str):
    tagged = pkg.git("rev-parse", f"refs/tags/{tag}^{{commit}}").strip()
    assert tagged == pkg.release_sha != pkg.git("rev-parse", "HEAD").strip()
    assert tag in pkg.git("ls-remote", "--tags", "origin")


@then(parsers.parse('GitHub was asked for the tag object "{tag}" at the commit that released it, then its ref'))
def asked_github(pkg, tag: str):
    release = pkg.release_sha
    api = [c for c in pkg.gh_calls() if c[:1] == ["api"]]
    assert api[0][1] == "repos/owner/demo/git/tags", api
    assert f"tag={tag}" in api[0] and f"object={release}" in api[0] and "type=commit" in api[0], api[0]
    assert any(a.startswith("message=demo ") and "package pkg.demo" in a for a in api[0]), api[0]
    assert api[1][1] == "repos/owner/demo/git/refs", api
    assert f"ref=refs/tags/{tag}" in api[1] and f"sha={TAG_OBJECT}" in api[1], api[1]


@then("no tag was pushed to origin")
def no_tag_pushed(pkg):
    assert pkg.git("ls-remote", "--tags", "origin") == ""
