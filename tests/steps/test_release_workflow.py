"""The release workflow's own shell: the step that asks an engine for the release app's token is
run as GitHub runs it, with stand-ins for what it reaches."""

from __future__ import annotations

import json
import re
import textwrap
from pathlib import Path

from pytest_bdd import given, parsers, scenarios, then, when

from pubtest.steps.programs import run_command
from pubtest.steps.standins import standins

scenarios("../features/release-workflow.feature")

WORKFLOW = Path(__file__).resolve().parents[2] / ".github" / "workflows" / "release.yml"
ASK = "Ask the engine for the release app's token"
DUE = "What is due to be tagged"
OIDC = "https://github.test/oidc?v=1"


class Engine:
    """What the step is told, and what the two services it asks answer."""

    def __init__(self, ctx, directory: Path, tmp: Path) -> None:
        self.ctx, self.directory = ctx, directory
        self.standins = standins(ctx, tmp)
        self.oidc: dict = {"args": f"*{OIDC}*", "stdout": json.dumps({"value": "the-oidc-token"})}
        self.engine: list[dict] = []
        self.output = directory / "output"

    def install(self) -> None:
        self.output.touch()
        self.standins.add_turns("curl", [self.oidc, *self.engine])

    def asked(self) -> list[list[str]]:
        return [args for args in self.runs() if any("/release-tokens" in a for a in args)]

    def runs(self) -> list[list[str]]:
        return [json.loads(line)["args"] for line in self.standins.log.read_text().splitlines()]


def job(name: str) -> str:
    """One job's text in the workflow."""
    jobs = WORKFLOW.read_text().split("\njobs:\n", 1)[1]
    return re.search(rf"^  {name}:\n(.*?)(?=^  \w+:\n|\Z)", jobs, re.M | re.S).group(1)


def script(step: str) -> str:
    """The shell a step of the workflow runs."""
    text = job("tag").split(f"- name: {step}\n", 1)[1]
    return textwrap.dedent(re.search(r"^ {8}run: \|\n((?: {10}.*\n|\n)+)", text, re.M).group(1))


@given(parsers.parse('the release workflow asks the engine "{url}", twice at most'), target_fixture="engine")
def asks_engine(pubtest_ctx, monkeypatch, tmp_path, url: str) -> Engine:
    engine = Engine(pubtest_ctx, Path(pubtest_ctx.directory), tmp_path)
    for name, value in {"ENGINE": url, "ATTEMPTS": "2", "PAUSE": "0", "HAS_KEY": "false",
                        "GITHUB_OUTPUT": str(engine.output), "ACTIONS_ID_TOKEN_REQUEST_URL": OIDC,
                        "ACTIONS_ID_TOKEN_REQUEST_TOKEN": "the-request-token"}.items():
        monkeypatch.setenv(name, value)
    return engine


@given("GitHub gives the run an OIDC token")
def gives_oidc(engine: Engine) -> None:
    pass  # as Engine starts


@given("GitHub gives the run no OIDC token")
def gives_no_oidc(engine: Engine) -> None:
    engine.oidc = {"args": f"*{OIDC}*", "exit": 22, "stderr": "curl: (22) 403\n"}


@given(parsers.re(r"(?:then )?the engine answers (?P<status>\d{3}) with (?P<body>.+)"))
def engine_answers(engine: Engine, status: str, body: str) -> None:
    engine.engine.append({"args": "*/release-tokens", "stdout": f"{body}\n{status}"})


@given("the engine cannot be reached")
def engine_gone(engine: Engine) -> None:
    engine.engine.append({"args": "*/release-tokens", "exit": 7, "stderr": "curl: (7) no route\n"})


@given("the job has the release app's key")
def has_key(monkeypatch) -> None:
    monkeypatch.setenv("HAS_KEY", "true")


@given(parsers.re(r'`pubrel tag --due` prints "(?P<tags>[^"]*)" and exits (?P<code>\d)'))
def due_prints(engine: Engine, tags: str, code: str) -> None:
    engine.standins.add("pubrel", out=f"{tags}\n" if tags else "", code=int(code))


def run_step(ctx, engine: Engine, step: str) -> None:
    engine.install()
    (engine.directory / "step.sh").write_text(script(step))
    run_command(ctx, "bash -e step.sh", None)


@when("the workflow asks for the token")
def workflow_asks(pubtest_ctx, engine: Engine) -> None:
    run_step(pubtest_ctx, engine, ASK)


@when("the workflow looks what is due")
def workflow_looks(pubtest_ctx, engine: Engine) -> None:
    run_step(pubtest_ctx, engine, DUE)


@then(parsers.parse('the step has the output "{name}" as "{value}"'))
def has_output(engine: Engine, name: str, value: str) -> None:
    output_is(engine, name, value)


@then(parsers.parse('the step\'s output "{name}" is "{value}"'))
def output_is(engine: Engine, name: str, value: str) -> None:
    assert engine.output.read_text() == f"{name}={value}\n"


@then("the step has no output")
def no_output(engine: Engine) -> None:
    assert engine.output.read_text() == ""


@then(parsers.parse('no program was given "{one}", "{two}" or "{three}" as an argument'))
def not_an_argument(engine: Engine, one: str, two: str, three: str) -> None:
    said = json.dumps(engine.runs())
    assert engine.runs() and not [s for s in (one, two, three) if s in said], said


@then(parsers.parse("the engine was asked {count:d} times"))
def asked_times(engine: Engine, count: int) -> None:
    assert len(engine.asked()) == count, engine.runs()


@when("I read the release workflow's jobs", target_fixture="jobs")
def read_jobs() -> dict[str, str]:
    return {name: job(name) for name in ("release", "tag")}


ON_MAIN = "github.event_name == 'push' && github.ref == 'refs/heads/main'"


def rights(text: str) -> list[str]:
    return re.search(r"^    permissions:\n((?:      .+\n)+)", text, re.M).group(1).split("\n")[:-1]


@then('"release" runs on everything but a push to main, and may only read contents')
def release_reads(jobs: dict[str, str]) -> None:
    assert f"    if: ${{{{ !({ON_MAIN}) }}}}\n" in jobs["release"]
    assert rights(jobs["release"]) == ["      contents: read"]


@then('"tag" runs on a push to main alone, and may write contents and ask for an OIDC token')
def tag_writes(jobs: dict[str, str]) -> None:
    assert f"    if: ${{{{ {ON_MAIN} }}}}\n" in jobs["tag"]
    assert rights(jobs["tag"]) == ["      contents: write", "      id-token: write"]


@then('"release" is given no secret')
def release_no_secret(jobs: dict[str, str]) -> None:
    assert "secrets." not in jobs["release"] and "secrets." in jobs["tag"]
