"""Rust-first dispatch layer with exact pure-Python fallback parity."""

from __future__ import annotations

import time
from collections.abc import Mapping, Sequence
from typing import Any

from . import fallback
from .worker import call_worker, find_worker_binary


def using_rust_backend() -> bool:
    return find_worker_binary() is not None


def _dispatch(op: str, payload: dict[str, Any], backend: str) -> dict[str, Any] | None:
    if backend == "python":
        return None
    if backend in ("auto", "rust"):
        res = call_worker(op, payload)
        if res is not None:
            return res
        if backend == "rust":
            raise RuntimeError("Rust worker binary 'decision-stack-worker' is unavailable")
        return None
    raise ValueError(f"Unknown backend {backend!r}; expected 'auto', 'rust', or 'python'.")


def ping_raw(*, backend: str = "auto") -> dict[str, Any]:
    res = _dispatch("ping", {}, backend)
    return res if res is not None else fallback.ping()


def unwind_decision_trace_raw(
    frames: Sequence[Any],
    *,
    failed_outcome: str | None = None,
    invalidated_assumptions: Sequence[str] | None = None,
    backend: str = "auto",
) -> dict[str, Any]:
    norm_frames = [dict(f) for f in frames]
    payload: dict[str, Any] = {"frames": norm_frames}
    if failed_outcome is not None:
        payload["failed_outcome"] = failed_outcome
    if invalidated_assumptions is not None:
        payload["invalidated_assumptions"] = [str(a) for a in invalidated_assumptions]
    res = _dispatch("unwind_decision_trace", payload, backend)
    return (
        res
        if res is not None
        else fallback.unwind_decision_trace(
            norm_frames,
            failed_outcome=failed_outcome,
            invalidated_assumptions=invalidated_assumptions,
        )
    )


def verify_popper_falsifiers_raw(
    *,
    decision_id: str = "unnamed-decision",
    claim: str = "",
    falsifiers: Sequence[Any] = (),
    min_falsifiers: int = 3,
    backend: str = "auto",
) -> dict[str, Any]:
    norm_f = [dict(f) if isinstance(f, Mapping) else f for f in falsifiers]
    payload: dict[str, Any] = {
        "decision_id": decision_id,
        "claim": claim,
        "falsifiers": norm_f,
        "min_falsifiers": int(min_falsifiers),
    }
    res = _dispatch("verify_popper_falsifiers", payload, backend)
    return (
        res
        if res is not None
        else fallback.verify_popper_falsifiers(
            decision_id=decision_id,
            claim=claim,
            falsifiers=norm_f,
            min_falsifiers=min_falsifiers,
        )
    )


def scan_kahneman_biases_raw(
    text: str,
    *,
    estimates: Mapping[str, Any] | None = None,
    backend: str = "auto",
) -> dict[str, Any]:
    payload: dict[str, Any] = {"text": text}
    if estimates is not None:
        payload["estimates"] = dict(estimates)
    res = _dispatch("scan_kahneman_biases", payload, backend)
    return res if res is not None else fallback.scan_kahneman_biases(text, estimates=estimates)


def reframe_solomon_distance_raw(
    statement: str,
    *,
    actor_name: str = "the decision-maker",
    decision_id: str = "dec-001",
    outcome_horizon: str = "6 months",
    backend: str = "auto",
) -> dict[str, Any]:
    payload: dict[str, Any] = {
        "statement": statement,
        "actor_name": actor_name,
        "decision_id": decision_id,
        "outcome_horizon": outcome_horizon,
    }
    res = _dispatch("reframe_solomon_distance", payload, backend)
    return (
        res
        if res is not None
        else fallback.reframe_solomon_distance(
            statement,
            actor_name=actor_name,
            decision_id=decision_id,
            outcome_horizon=outcome_horizon,
        )
    )


def benchmark_backends(iterations: int = 200) -> dict[str, Any]:
    iters = max(1, min(int(iterations), 5000))
    frames = [
        {
            "frame_id": "f1",
            "decision": "Adopt cache",
            "assumptions": ["Redis < 2ms"],
            "depends_on": [],
        },
        {
            "frame_id": "f2",
            "decision": "Drop replica",
            "assumptions": ["Cache 90%"],
            "depends_on": ["f1"],
        },
    ]
    falsifiers = [
        {"condition": "Latency > 50ms", "mitigation": "Rollback to DB replica"},
        {"condition": "Error rate > 1%", "mitigation": "Enable circuit breaker"},
        {"condition": "Memory > 85%", "mitigation": "Evict cold keys immediately"},
    ]
    text = "We already invested 6 months and are sticking with the initial estimate assuming no delays."
    stmt = "I believe my architecture will hold if we ship today."

    t0 = time.perf_counter()
    for _ in range(iters):
        fallback.unwind_decision_trace(frames, invalidated_assumptions=["Redis < 2ms"])
        fallback.verify_popper_falsifiers(
            decision_id="d1", claim="Ship cache", falsifiers=falsifiers
        )
        fallback.scan_kahneman_biases(text)
        fallback.reframe_solomon_distance(stmt, actor_name="Alice")
    py_us = ((time.perf_counter() - t0) / iters) * 1_000_000.0

    rust_avail = using_rust_backend()
    rust_us: float | None = None
    if rust_avail:
        r_iters = min(iters, 100)
        t1 = time.perf_counter()
        for _ in range(r_iters):
            unwind_decision_trace_raw(
                frames, invalidated_assumptions=["Redis < 2ms"], backend="rust"
            )
            verify_popper_falsifiers_raw(
                decision_id="d1", claim="Ship cache", falsifiers=falsifiers, backend="rust"
            )
            scan_kahneman_biases_raw(text, backend="rust")
            reframe_solomon_distance_raw(stmt, actor_name="Alice", backend="rust")
        rust_us = ((time.perf_counter() - t1) / r_iters) * 1_000_000.0

    return {
        "iterations": iters,
        "rust_available": rust_avail,
        "python_us_per_iter": round(py_us, 2),
        "rust_us_per_iter": round(rust_us, 2) if rust_us is not None else None,
        "backend_active": "rust" if rust_avail else "python",
    }
