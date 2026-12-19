"""Runnable quickstart for decidestack: unwind decision stacks and scan for biases."""

from __future__ import annotations

import json

from decidestack import (
    reframe_solomon_distance,
    scan_kahneman_biases,
    unwind_decision_trace,
    verify_popper_falsifiers,
)


def main() -> None:
    frames = [
        {"id": "f1", "assumption": "single-region-latency-ok", "depends_on": []},
        {"id": "f2", "assumption": "cache-hit-rate-95pct", "depends_on": ["f1"]},
        {"id": "f3", "assumption": "no-read-replicas-needed", "depends_on": ["f2"]},
    ]
    trace = unwind_decision_trace(
        frames,
        failed_outcome="p99-latency-spike",
        invalidated_assumptions=["single-region-latency-ok"],
    )
    print("Unwind trace:", json.dumps(trace, indent=2))

    falsifiers = verify_popper_falsifiers(
        decision_id="adr-019",
        claim="Consolidate onto a single primary database.",
        falsifiers=[
            {"condition": "p99 write latency > 50ms", "mitigation": "partition hot tenants"},
            {"condition": "failover RTO > 60s", "mitigation": "promote warm standby"},
            {"condition": "wal lag > 500MB", "mitigation": "throttle batch backfills"},
        ],
    )
    print("Popper falsifiers:", json.dumps(falsifiers, indent=2))

    biases = scan_kahneman_biases("We already spent 6 months on this, so we must ship it.")
    print("Kahneman biases:", json.dumps(biases, indent=2))

    reframed = reframe_solomon_distance(
        "I am confident our migration will finish on Friday with zero downtime.",
        actor_name="the platform team",
        decision_id="adr-019",
    )
    print("Solomon reframe:", json.dumps(reframed, indent=2))


if __name__ == "__main__":
    main()
