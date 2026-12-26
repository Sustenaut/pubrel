"""Steps for the models' features: search a Quint model, and read what was found.

`quint verify --backend=tlc` visits every state the model can reach, so "no
such run" is about all of them. Quint exits 1 both for a run that breaks the
property and for a model it cannot read, so each answer is taken from the line
that states it, and anything else fails with what Quint printed.
"""

from __future__ import annotations

import os
import re
import socket
import subprocess
from pathlib import Path

import pytest
from pytest_bdd import parsers, scenarios, then, when

HERE = Path(__file__).parent
QUINT = HERE / "node_modules" / ".bin" / "quint"
# Seconds: each search takes about ten, most of it starting up.
LIMIT = 300

scenarios("release-flow.feature")
scenarios("key-trust.feature")


def _free_port() -> int:
    """A port for this search's Apalache, so searches can run side by side."""
    with socket.socket() as probe:
        probe.bind(("", 0))
        return probe.getsockname()[1]


@pytest.fixture
def search() -> dict[str, str]:
    """What the scenario's search printed, and whether a run was found."""
    return {}


@when(parsers.parse('every run of "{model}" under "{rules}" is searched for one that breaks "{prop}"'))
def _search(search: dict, tmp_path: Path, model: str, rules: str, prop: str) -> None:
    done = subprocess.run(
        [str(QUINT), "verify", str(HERE / f"{model}.qnt"), f"--main={rules}",
         f"--invariant={prop}", "--backend=tlc",
         f"--server-endpoint=localhost:{_free_port()}"],
        cwd=tmp_path, env={**os.environ, "QUINT_HOME": str(HERE / ".quint")},
        capture_output=True, text=True, timeout=LIMIT, check=False)
    printed = done.stdout + done.stderr
    held = done.returncode == 0 and "[ok] No violation found" in printed
    # Without "0 states left on queue" the search stopped early and proves nothing.
    if held:
        assert re.search(r"\b0 states left on queue", printed), f"the search did not finish:\n{printed}"
    broken = done.returncode == 1 and "[violation] Found an issue" in printed
    assert held or broken, f"quint gave no answer (exit {done.returncode}):\n{printed}"
    search.update(printed=printed, found=broken, rules=rules)


@when(parsers.parse('the properties that name a rule are read from "{model}"'), target_fixture="named")
def _named(model: str) -> tuple[str, list[str]]:
    """The model, and each `val` whose comment has a rule's id (pubdep's README, "Proofs")."""
    text = (HERE / f"{model}.qnt").read_text(encoding="utf-8")
    named = re.findall(r"^[ ]*// @rule:\S+\n(?:[ ]*//.*\n)*[ ]*val (\w+)", text, re.M)
    assert len(named) == text.count("@rule:") > 0, f"{model}.qnt names a rule where no val follows"
    return model, named


@then(parsers.parse('each is searched in this feature under "{rules}", and there is no such run'))
def _each_searched(named: tuple[str, list[str]], rules: str) -> None:
    """A claim nothing searches, or that fails under the rules in force, would say too much."""
    model, properties = named
    feature = (HERE / "features" / f"{model}.feature").read_text(encoding="utf-8")
    for prop in properties:
        searched = (f'When every run of "{model}" under "{rules}" is searched for one that breaks "{prop}"\n'
                    "    Then there is no such run\n")
        assert searched in feature, f"no scenario shows that {prop} holds under {rules}"


@then("there is no such run")
def _none(search: dict) -> None:
    assert not search["found"], f"this run breaks it:\n{search['printed']}"


@then("there is such a run")
def _some(search: dict) -> None:
    assert search["found"], f"no run breaks it:\n{search['printed']}"


@then(parsers.parse('it goes through "{steps}"'))
def _through(search: dict, steps: str) -> None:
    """The run takes these steps in this order; it may take others between."""
    taken = re.findall(rf"^State \d+: <{search['rules']}_[a-z]+_(\w+) line", search["printed"], re.M)
    left = iter(taken)
    assert all(step in left for step in steps.split(", ")), f"the run took {', '.join(taken)}"
