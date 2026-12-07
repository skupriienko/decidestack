"""Mutation-killing boundary tests for decision-stack-debugger."""
from __future__ import annotations

from decision_stack_debugger import (
    scan_kahneman_biases,
    unwind_decision_trace,
    verify_popper_falsifiers,
)


def test_popper_exact_threshold_and_length_boundaries() -> None:
    # 7 chars must fail; 8 chars must pass.
    short = [{"condition": "1234567", "mitigation": "12345678"}] * 3
    res_short = verify_popper_falsifiers(claim="Ship", falsifiers=short, backend="python")
    assert res_short["valid_falsifier_count"] == 0
    assert res_short["commit_allowed"] is False

    exact = [{"condition": "12345678", "mitigation": "12345678"}] * 3
    res_exact = verify_popper_falsifiers(claim="Ship", falsifiers=exact, backend="python")
    assert res_exact["valid_falsifier_count"] == 3
    assert res_exact["commit_allowed"] is True


def test_kahneman_numeric_boundaries() -> None:
    # 0.69 * 100 triggers planning_fallacy; 0.70 * 100 does not.
    trig = scan_kahneman_biases(
        "Neutral plan",
        estimates={"estimated_hours": 69.0, "historical_avg_hours": 100.0},
        backend="python",
    )
    assert "planning_fallacy" in trig["detected_biases"]

    no_trig = scan_kahneman_biases(
        "Neutral plan",
        estimates={"estimated_hours": 70.0, "historical_avg_hours": 100.0},
        backend="python",
    )
    assert "planning_fallacy" not in no_trig["detected_biases"]


def test_unwind_outcome_failed_without_invalidated_assumptions() -> None:
    frames = [
        {"frame_id": "a", "decision": "Init", "assumptions": ["p1"], "outcome": "failed"},
        {"frame_id": "b", "decision": "Next", "assumptions": ["p2"], "depends_on": ["a"]},
    ]
    res = unwind_decision_trace(frames, backend="python")
    assert res["unwound_frames"] == ["b", "a"]
    assert res["root_cause_frame_id"] == "a"
    assert res["blast_radius"] == 1.0
