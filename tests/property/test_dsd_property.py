"""Property-based tests (Hypothesis) for invariants and Rust/Python parity."""

from __future__ import annotations

from hypothesis import given, settings
from hypothesis import strategies as st

from decidestack import (
    reframe_solomon_distance,
    scan_kahneman_biases,
    unwind_decision_trace,
    using_rust_backend,
    verify_popper_falsifiers,
)


@given(
    n_frames=st.integers(min_value=0, max_value=8),
    invalidate_first=st.booleans(),
)
@settings(max_examples=30)
def test_unwind_invariants_and_parity(n_frames: int, invalidate_first: bool) -> None:
    frames = [
        {
            "frame_id": f"f{i}",
            "decision": f"Step {i}",
            "assumptions": [f"premise-{i}"],
            "depends_on": [f"f{i - 1}"] if i > 0 else [],
        }
        for i in range(n_frames)
    ]
    inv = ["premise-0"] if (invalidate_first and n_frames > 0) else []
    py_res = unwind_decision_trace(frames, invalidated_assumptions=inv, backend="python")
    assert py_res["total_frames"] == n_frames
    assert py_res["unwound_count"] + len(py_res["surviving_frames"]) == n_frames
    assert 0.0 <= py_res["blast_radius"] <= 1.0
    if using_rust_backend():
        rs_res = unwind_decision_trace(frames, invalidated_assumptions=inv, backend="rust")
        assert rs_res == py_res


@given(
    valid_n=st.integers(min_value=0, max_value=5),
    invalid_n=st.integers(min_value=0, max_value=3),
)
@settings(max_examples=25)
def test_popper_gate_invariants_and_parity(valid_n: int, invalid_n: int) -> None:
    falsifiers = [
        {"condition": f"Latency exceeds {10 + i}ms", "mitigation": f"Rollback module {i} now"}
        for i in range(valid_n)
    ] + [{"condition": "tbd", "mitigation": "none"} for _ in range(invalid_n)]

    py_res = verify_popper_falsifiers(
        decision_id="prop-1",
        claim="Deploy routing change",
        falsifiers=falsifiers,
        backend="python",
    )
    assert py_res["commit_allowed"] is (valid_n >= 3)
    assert 0.0 <= py_res["falsifiability_score"] <= 1.0
    if using_rust_backend():
        rs_res = verify_popper_falsifiers(
            decision_id="prop-1",
            claim="Deploy routing change",
            falsifiers=falsifiers,
            backend="rust",
        )
        assert rs_res == py_res


@given(
    text=st.text(
        alphabet=st.characters(min_codepoint=32, max_codepoint=126), min_size=0, max_size=120
    )
)
@settings(max_examples=30)
def test_bias_and_solomon_parity(text: str) -> None:
    py_bias = scan_kahneman_biases(text, backend="python")
    assert 0 <= py_bias["bias_count"] <= 4
    assert py_bias["risk_score"] == py_bias["bias_count"] / 4.0
    py_sol = reframe_solomon_distance(text, actor_name="Bob", backend="python")
    if using_rust_backend():
        assert scan_kahneman_biases(text, backend="rust") == py_bias
        assert reframe_solomon_distance(text, actor_name="Bob", backend="rust") == py_sol
