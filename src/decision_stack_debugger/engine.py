"""Core decision-stack-debugger engine, JSONL journal, and OSS license verifier."""
from __future__ import annotations

import json
from collections.abc import Mapping, Sequence
from pathlib import Path
from typing import Any

from .rust_core import (
    reframe_solomon_distance_raw,
    scan_kahneman_biases_raw,
    unwind_decision_trace_raw,
    verify_popper_falsifiers_raw,
)


def unwind_decision_trace(
    frames: Sequence[Mapping[str, Any]],
    *,
    failed_outcome: str | None = None,
    invalidated_assumptions: Sequence[str] | None = None,
    backend: str = "auto",
) -> dict[str, Any]:
    """Unwind dependent decision frames and pinpoint root-cause premise."""
    return unwind_decision_trace_raw(
        frames,
        failed_outcome=failed_outcome,
        invalidated_assumptions=invalidated_assumptions,
        backend=backend,
    )


def verify_popper_falsifiers(
    *,
    decision_id: str = "unnamed-decision",
    claim: str = "",
    falsifiers: Sequence[Mapping[str, Any]] = (),
    min_falsifiers: int = 3,
    backend: str = "auto",
) -> dict[str, Any]:
    """Gate decision commit unless >=3 concrete failure conditions and pre-mortem mitigations exist."""
    return verify_popper_falsifiers_raw(
        decision_id=decision_id,
        claim=claim,
        falsifiers=falsifiers,
        min_falsifiers=min_falsifiers,
        backend=backend,
    )


def scan_kahneman_biases(
    text: str,
    *,
    estimates: Mapping[str, Any] | None = None,
    backend: str = "auto",
) -> dict[str, Any]:
    """Detect sunk-cost, anchoring, planning-fallacy, and confirmation-bias signals."""
    return scan_kahneman_biases_raw(text, estimates=estimates, backend=backend)


def reframe_solomon_distance(
    statement: str,
    *,
    actor_name: str = "the decision-maker",
    decision_id: str = "dec-001",
    outcome_horizon: str = "6 months",
    journal_path: Path | None = None,
    backend: str = "auto",
) -> dict[str, Any]:
    """Apply 3rd-person Solomon's-paradox advisor transform and optionally append to JSONL journal."""
    result = reframe_solomon_distance_raw(
        statement,
        actor_name=actor_name,
        decision_id=decision_id,
        outcome_horizon=outcome_horizon,
        backend=backend,
    )
    if journal_path is not None:
        journal_path.parent.mkdir(parents=True, exist_ok=True)
        with journal_path.open("a", encoding="utf-8") as fh:
            fh.write(result["jsonl_line"] + "\n")
        result["journal_written"] = str(journal_path)
    return result


def read_decision_journal(journal_path: Path) -> dict[str, Any]:
    """Read and summarize a structured JSONL decision journal."""
    if not journal_path.is_file():
        return {"path": str(journal_path), "entry_count": 0, "entries": []}
    entries: list[dict[str, Any]] = []
    for line in journal_path.read_text(encoding="utf-8").splitlines():
        raw = line.strip()
        if not raw:
            continue
        parsed = json.loads(raw)
        if isinstance(parsed, dict):
            entries.append(parsed)
    return {
        "path": str(journal_path),
        "entry_count": len(entries),
        "entries": entries,
    }


def audit_decision_bundle(bundle: Mapping[str, Any], *, backend: str = "auto") -> dict[str, Any]:
    """Run all 4 decision-stack checks over a composite decision bundle."""
    frames = bundle.get("frames", [])
    failed_outcome = bundle.get("failed_outcome")
    invalidated = bundle.get("invalidated_assumptions")
    unwind_res = unwind_decision_trace(
        frames,
        failed_outcome=failed_outcome,
        invalidated_assumptions=invalidated,
        backend=backend,
    )

    popper_res = verify_popper_falsifiers(
        decision_id=str(bundle.get("decision_id", "unnamed-decision")),
        claim=str(bundle.get("claim", "")),
        falsifiers=bundle.get("falsifiers", ()),
        min_falsifiers=int(bundle.get("min_falsifiers", 3)),
        backend=backend,
    )

    bias_res = scan_kahneman_biases(
        str(bundle.get("rationale", bundle.get("claim", ""))),
        estimates=bundle.get("estimates"),
        backend=backend,
    )

    reframe_res = reframe_solomon_distance(
        str(bundle.get("statement", bundle.get("claim", ""))),
        actor_name=str(bundle.get("actor_name", "the decision-maker")),
        decision_id=str(bundle.get("decision_id", "unnamed-decision")),
        outcome_horizon=str(bundle.get("outcome_horizon", "6 months")),
        backend=backend,
    )

    overall_ready = (
        unwind_res["status"] == "intact"
        and popper_res["commit_allowed"] is True
        and bias_res["bias_count"] <= 1
    )

    return {
        "decision_id": popper_res["decision_id"],
        "overall_ready": overall_ready,
        "unwind": unwind_res,
        "popper": popper_res,
        "biases": bias_res,
        "solomon": reframe_res,
    }


def verify_license_token(token: str | None = None) -> dict[str, Any]:
    """Verify OSS Apache-2.0 distribution metadata."""
    return {
        "valid": True,
        "tier": "oss",
        "license": "Apache-2.0",
        "notice_required": True,
        "token_supplied": bool(token),
    }
