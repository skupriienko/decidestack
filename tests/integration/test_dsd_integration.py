"""Integration tests for CLI (9 commands), MCP server (8 tools), and Rust worker."""

from __future__ import annotations

import json
from pathlib import Path

from decidestack import cli, using_rust_backend
from decidestack.mcp_server import PROTOCOL_VERSION, TOOLS, handle_rpc_request


def test_rust_worker_binary_is_available() -> None:
    assert using_rust_backend() is True


def test_cli_all_commands(tmp_path: Path, capsys: object) -> None:
    stack_file = tmp_path / "stack.json"
    stack_file.write_text(
        json.dumps(
            {
                "frames": [{"frame_id": "f1", "decision": "Cache", "assumptions": ["Low latency"]}],
                "invalidated_assumptions": ["Low latency"],
            }
        ),
        encoding="utf-8",
    )
    assert cli.main(["unwind", str(stack_file), "--json"]) == 0

    fals_file = tmp_path / "falsifiers.json"
    fals_file.write_text(
        json.dumps(
            {
                "decision_id": "d1",
                "claim": "Use queue",
                "falsifiers": [
                    {"condition": "Latency > 50ms", "mitigation": "Fallback to direct call"},
                    {"condition": "Queue full > 90%", "mitigation": "Shed non-critical load"},
                    {"condition": "DLQ rate > 1%", "mitigation": "Page on-call engineer"},
                ],
            }
        ),
        encoding="utf-8",
    )
    assert cli.main(["falsifiers", str(fals_file), "--json"]) == 0

    bias_file = tmp_path / "bias.json"
    bias_file.write_text(json.dumps({"text": "We already invested too much."}), encoding="utf-8")
    assert cli.main(["biases", str(bias_file), "--json"]) == 0

    jpath = tmp_path / "journal.jsonl"
    assert cli.main(["reframe", "I should ship my code.", "--journal", str(jpath), "--json"]) == 0
    assert cli.main(["journal-read", str(jpath), "--json"]) == 0

    audit_file = tmp_path / "audit.json"
    audit_file.write_text(
        json.dumps(
            {
                "decision_id": "d1",
                "claim": "Use queue",
                "rationale": "Simple and bounded.",
                "statement": "I want to use a queue.",
                "frames": [{"frame_id": "f1", "decision": "Use queue", "assumptions": ["OK"]}],
                "falsifiers": [
                    {"condition": "Latency > 50ms", "mitigation": "Fallback to direct call"},
                    {"condition": "Queue full > 90%", "mitigation": "Shed non-critical load"},
                    {"condition": "DLQ rate > 1%", "mitigation": "Page on-call engineer"},
                ],
            }
        ),
        encoding="utf-8",
    )
    assert cli.main(["audit", str(audit_file), "--json"]) == 0
    assert cli.main(["verify-license", "--json"]) == 0
    assert cli.main(["benchmark", "--iterations", "5", "--json"]) == 0


def test_mcp_initialize_and_eight_tools(tmp_path: Path) -> None:
    init_resp = handle_rpc_request({"jsonrpc": "2.0", "id": 1, "method": "initialize"})
    assert init_resp is not None
    assert init_resp["result"]["protocolVersion"] == PROTOCOL_VERSION

    list_resp = handle_rpc_request({"jsonrpc": "2.0", "id": 2, "method": "tools/list"})
    assert list_resp is not None
    assert len(list_resp["result"]["tools"]) == 8
    assert len(TOOLS) == 8

    jpath = tmp_path / "mcp_journal.jsonl"
    calls = [
        (
            "dsd_unwind_trace",
            {"frames": [{"frame_id": "f1", "decision": "A", "assumptions": ["x"]}]},
        ),
        ("dsd_verify_falsifiers", {"claim": "Ship", "falsifiers": []}),
        ("dsd_scan_biases", {"text": "No bias here."}),
        ("dsd_reframe_solomon", {"statement": "I will test this.", "journal_path": str(jpath)}),
        ("dsd_read_journal", {"journal_path": str(jpath)}),
        ("dsd_audit_decision", {"bundle": {"claim": "Ship", "frames": [], "falsifiers": []}}),
        ("dsd_verify_license", {}),
        ("dsd_benchmark", {"iterations": 5}),
    ]
    for idx, (tool_name, args) in enumerate(calls, start=10):
        resp = handle_rpc_request(
            {
                "jsonrpc": "2.0",
                "id": idx,
                "method": "tools/call",
                "params": {"name": tool_name, "arguments": args},
            }
        )
        assert resp is not None
        assert resp["result"]["isError"] is False
