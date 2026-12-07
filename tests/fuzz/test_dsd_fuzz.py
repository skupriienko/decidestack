"""Fuzz and adversarial input resilience tests."""
from __future__ import annotations

import io
import json

from decision_stack_debugger.mcp_server import MAX_STDIN_LINE_BYTES, run_stdio_server
from decision_stack_debugger.rust_core.fallback import (
    reframe_solomon_distance,
    scan_kahneman_biases,
    unwind_decision_trace,
    verify_popper_falsifiers,
)


def test_fuzz_weird_inputs_never_crash() -> None:
    assert unwind_decision_trace([])["status"] == "intact"
    assert verify_popper_falsifiers(claim="", falsifiers=[{}])["commit_allowed"] is False
    assert scan_kahneman_biases("")["bias_count"] == 0
    assert reframe_solomon_distance("")["reframed_statement"] == ""


def test_mcp_4mib_guard_and_malformed_json() -> None:
    oversized = "x" * (MAX_STDIN_LINE_BYTES + 16) + "\n"
    bad_json = "{not-valid-json\n"
    stdin = io.StringIO(oversized + bad_json)
    stdout = io.StringIO()
    run_stdio_server(stdin=stdin, stdout=stdout)
    lines = [json.loads(line) for line in stdout.getvalue().splitlines() if line.strip()]
    assert len(lines) == 2
    assert lines[0]["error"]["code"] == -32600
    assert lines[1]["error"]["code"] == -32700
