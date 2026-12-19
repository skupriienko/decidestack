"""Unit tests for decidestack."""

from __future__ import annotations

from pathlib import Path

from decidestack import (
    audit_decision_bundle,
    read_decision_journal,
    reframe_solomon_distance,
    scan_kahneman_biases,
    unwind_decision_trace,
    verify_license_token,
    verify_popper_falsifiers,
)


def test_unwind_decision_trace_pinpoints_root_cause() -> None:
    frames = [
        {
            "frame_id": "f1",
            "decision": "Adopt Redis",
            "assumptions": ["Redis p99 < 2ms"],
            "depends_on": [],
        },
        {
            "frame_id": "f2",
            "decision": "Drop DB replica",
            "assumptions": ["Cache 90%"],
            "depends_on": ["f1"],
        },
        {
            "frame_id": "f3",
            "decision": "Keep CDN",
            "assumptions": ["CDN healthy"],
            "depends_on": [],
        },
    ]
    res = unwind_decision_trace(
        frames, invalidated_assumptions=["Redis p99 < 2ms"], backend="python"
    )
    assert res["status"] == "unwound"
    assert res["unwound_count"] == 2
    assert res["unwound_frames"] == ["f2", "f1"]
    assert res["surviving_frames"] == ["f3"]
    assert res["root_cause_frame_id"] == "f1"
    assert res["root_cause_premise"] == "Redis p99 < 2ms"


def test_verify_popper_falsifiers_blocks_under_three() -> None:
    blocked = verify_popper_falsifiers(
        decision_id="d-01",
        claim="Adopt zero-downtime schema migration",
        falsifiers=[
            {"condition": "Lock wait > 500ms", "mitigation": "Abort DDL and restore snapshot"},
            {"condition": "Replication lag > 5s", "mitigation": "Pause backfill worker"},
        ],
        backend="python",
    )
    assert blocked["commit_allowed"] is False
    assert blocked["status"] == "blocked"
    assert blocked["missing_count"] == 1

    approved = verify_popper_falsifiers(
        decision_id="d-01",
        claim="Adopt zero-downtime schema migration",
        falsifiers=[
            {"condition": "Lock wait > 500ms", "mitigation": "Abort DDL and restore snapshot"},
            {"condition": "Replication lag > 5s", "mitigation": "Pause backfill worker"},
            {"condition": "Error rate > 0.5%", "mitigation": "Route traffic to standby"},
        ],
        backend="python",
    )
    assert approved["commit_allowed"] is True
    assert approved["status"] == "approved"
    assert approved["falsifiability_score"] == 1.0


def test_scan_kahneman_biases_detects_all_four() -> None:
    text = (
        "We already invested too much and are sticking with the initial estimate. "
        "Assuming no delays, this proves we were right."
    )
    res = scan_kahneman_biases(text, backend="python")
    assert res["bias_count"] == 4
    assert res["risk_level"] == "critical"
    assert set(res["detected_biases"]) == {
        "anchoring",
        "confirmation_bias",
        "planning_fallacy",
        "sunk_cost",
    }


def test_reframe_solomon_distance_and_journal(tmp_path: Path) -> None:
    jpath = tmp_path / "journal.jsonl"
    res = reframe_solomon_distance(
        "I think my proposal will succeed if we ship it.",
        actor_name="Alice",
        decision_id="dec-42",
        outcome_horizon="12 months",
        journal_path=jpath,
        backend="python",
    )
    assert "Alice" in res["reframed_statement"]
    assert "the team" in res["reframed_statement"]
    assert "Alice's" in res["reframed_statement"]
    journal = read_decision_journal(jpath)
    assert journal["entry_count"] == 1
    assert journal["entries"][0]["decision_id"] == "dec-42"


def test_audit_and_license() -> None:
    bundle = {
        "decision_id": "dec-99",
        "claim": "Switch to event-sourced ledger",
        "rationale": "Clean architecture with explicit rollback.",
        "statement": "I want to switch to an event-sourced ledger.",
        "frames": [
            {
                "frame_id": "f1",
                "decision": "Use append log",
                "assumptions": ["Disk IOPS sufficient"],
            }
        ],
        "falsifiers": [
            {"condition": "Replay time > 10m", "mitigation": "Add hourly snapshots"},
            {"condition": "Storage growth > 2TB/mo", "mitigation": "Enable zstd compaction"},
            {"condition": "Consumer lag > 1000", "mitigation": "Scale partition workers"},
        ],
    }
    audit = audit_decision_bundle(bundle, backend="python")
    assert audit["overall_ready"] is True
    lic = verify_license_token()
    assert lic["valid"] is True
    assert lic["license"] == "Apache-2.0"
