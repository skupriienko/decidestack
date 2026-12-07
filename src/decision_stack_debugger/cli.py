"""Command-line interface for decision-stack-debugger (9 subcommands)."""
from __future__ import annotations

import argparse
import json
from pathlib import Path
from typing import Any

from .engine import (
    audit_decision_bundle,
    read_decision_journal,
    reframe_solomon_distance,
    scan_kahneman_biases,
    unwind_decision_trace,
    verify_license_token,
    verify_popper_falsifiers,
)
from .rust_core import benchmark_backends


def _read_json_input(path: Path) -> Any:
    return json.loads(path.read_text(encoding="utf-8"))


def _emit(data: Any, *, as_json: bool = True) -> None:
    if as_json:
        print(json.dumps(data, indent=2))
    else:
        for k, v in data.items():
            print(f"{k}: {v}")


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(
        prog="decision-stack-debugger",
        description="Decision stack unwinder, Popperian falsifier gate, Kahneman bias scanner, and Solomon reframer.",
    )
    sub = parser.add_subparsers(dest="command", required=True)

    p_unwind = sub.add_parser("unwind", help="Unwind dependent decision frames from JSON")
    p_unwind.add_argument("input_json", type=Path)
    p_unwind.add_argument("--json", action="store_true")

    p_fals = sub.add_parser("falsifiers", help="Verify Popperian falsifiers and pre-mortem mitigations")
    p_fals.add_argument("input_json", type=Path)
    p_fals.add_argument("--min-falsifiers", type=int, default=3)
    p_fals.add_argument("--json", action="store_true")

    p_bias = sub.add_parser("biases", help="Scan text/JSON for Kahneman cognitive bias signals")
    p_bias.add_argument("input_json", type=Path)
    p_bias.add_argument("--json", action="store_true")

    p_ref = sub.add_parser("reframe", help="Apply 3rd-person Solomon's-paradox advisor reframing")
    p_ref.add_argument("statement", type=str)
    p_ref.add_argument("--actor", default="the decision-maker")
    p_ref.add_argument("--decision-id", default="dec-001")
    p_ref.add_argument("--horizon", default="6 months")
    p_ref.add_argument("--journal", type=Path, default=None)
    p_ref.add_argument("--json", action="store_true")

    p_audit = sub.add_parser("audit", help="Run full 4-check decision bundle audit from JSON")
    p_audit.add_argument("input_json", type=Path)
    p_audit.add_argument("--json", action="store_true")

    p_jread = sub.add_parser("journal-read", help="Read and summarize a JSONL decision journal")
    p_jread.add_argument("journal_path", type=Path)
    p_jread.add_argument("--json", action="store_true")

    p_lic = sub.add_parser("verify-license", help="Verify OSS Apache-2.0 license status")
    p_lic.add_argument("--token", default=None)
    p_lic.add_argument("--json", action="store_true")

    p_bench = sub.add_parser("benchmark", help="Benchmark Python fallback vs Pure Safe Rust worker")
    p_bench.add_argument("--iterations", type=int, default=200)
    p_bench.add_argument("--json", action="store_true")

    sub.add_parser("mcp", help="Run stdio JSON-RPC 2.0 MCP server (2026-07-28)")

    args = parser.parse_args(argv)
    if args.command == "unwind":
        payload = _read_json_input(args.input_json)
        frames = payload["frames"] if isinstance(payload, dict) else payload
        failed_outcome = payload.get("failed_outcome") if isinstance(payload, dict) else None
        invalidated = payload.get("invalidated_assumptions") if isinstance(payload, dict) else None
        _emit(
            unwind_decision_trace(
                frames,
                failed_outcome=failed_outcome,
                invalidated_assumptions=invalidated,
            ),
            as_json=True,
        )
        return 0
    if args.command == "falsifiers":
        payload = _read_json_input(args.input_json)
        _emit(
            verify_popper_falsifiers(
                decision_id=str(payload.get("decision_id", "unnamed-decision")),
                claim=str(payload.get("claim", "")),
                falsifiers=payload.get("falsifiers", ()),
                min_falsifiers=int(payload.get("min_falsifiers", args.min_falsifiers)),
            ),
            as_json=True,
        )
        return 0
    if args.command == "biases":
        payload = _read_json_input(args.input_json)
        text = payload["text"] if isinstance(payload, dict) else str(payload)
        estimates = payload.get("estimates") if isinstance(payload, dict) else None
        _emit(scan_kahneman_biases(text, estimates=estimates), as_json=True)
        return 0
    if args.command == "reframe":
        _emit(
            reframe_solomon_distance(
                args.statement,
                actor_name=args.actor,
                decision_id=args.decision_id,
                outcome_horizon=args.horizon,
                journal_path=args.journal,
            ),
            as_json=True,
        )
        return 0
    if args.command == "audit":
        payload = _read_json_input(args.input_json)
        _emit(audit_decision_bundle(payload), as_json=True)
        return 0
    if args.command == "journal-read":
        _emit(read_decision_journal(args.journal_path), as_json=True)
        return 0
    if args.command == "verify-license":
        _emit(verify_license_token(args.token), as_json=True)
        return 0
    if args.command == "benchmark":
        _emit(benchmark_backends(args.iterations), as_json=True)
        return 0
    if args.command == "mcp":
        from .mcp_server import run_stdio_server

        run_stdio_server()
        return 0
    return 1


if __name__ == "__main__":
    raise SystemExit(main())
