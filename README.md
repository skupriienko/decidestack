# decidestack

![Version](https://img.shields.io/badge/version-1.0.1-blue.svg) [![CI](https://github.com/skupriienko/decidestack/actions/workflows/ci.yml/badge.svg)](https://github.com/skupriienko/decidestack/actions/workflows/ci.yml) ![Python 3.11+](https://img.shields.io/badge/python-3.11%2B-blue.svg) ![Safe Rust](https://img.shields.io/badge/rust-%23!%5Bforbid(unsafe__code)%5D-orange.svg) ![Zero Dependencies](https://img.shields.io/badge/dependencies-0%20runtime-brightgreen.svg) ![MCP 2026-07-28](https://img.shields.io/badge/MCP-2026--07--28-purple.svg) ![License: Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-green.svg) [![Try Live](https://img.shields.io/badge/Try%20Live-skupriienko.github.io%2F%23ai--lab-teal.svg)](https://skupriienko.github.io/#ai-lab)

> Stop making high-stakes architecture bets on unchallenged assumptions — unwind decision stacks, enforce Popperian falsifiers, and scan for cognitive biases.

## The Problem: Unchallenged Assumptions in Architecture Bets

High-stakes architectural and product decisions rarely fail because of syntax errors — they fail because a downstream choice quietly depends on an invalidated root assumption, nobody wrote down what would falsify the plan, or sunk-cost framing distorted the trade-off. `decidestack` treats reasoning chains like stack traces: unwinding dependencies, gating on concrete falsifiers, and scanning rationale for bias.

## Installation

```bash
pip install "git+https://github.com/skupriienko/decidestack.git"

# Optional: build the Pure Safe Rust acceleration worker
cargo build --release --manifest-path rust/Cargo.toml
```

## Quickstart

Available subcommands: `audit`, `benchmark`, `biases`, `falsifiers`, `journal-read`, `mcp`, `reframe`, `unwind`, `verify-license`

```bash
decidestack --help
decidestack unwind --help
```

## Python API Quickstart

```python
from decidestack import scan_kahneman_biases, verify_popper_falsifiers

biases = scan_kahneman_biases("We already spent 6 months on this, so we must ship it.")
print(biases)
```

See [`examples/quickstart.py`](examples/quickstart.py) for a runnable end-to-end example and [`docs/spec.md`](docs/spec.md) for the specification.

## MCP Server Configuration

Expose this toolkit over stdio JSON-RPC 2.0 (`MCP 2026-07-28`) via `decidestack-mcp`.

Available MCP tools: `dsd_unwind_trace`, `dsd_verify_falsifiers`, `dsd_scan_biases`, `dsd_reframe_solomon`, `dsd_read_journal`, `dsd_audit_decision`, `dsd_benchmark`

```json
{
  "mcpServers": {
    "decidestack": {
      "command": "decidestack-mcp",
      "args": []
    }
  }
}
```

## Technical Architecture & Specialist Reference

- **Decision Stack Unwinder (`engine.py`, `rust_core`)**: Unwinds causal decision trees (`unwind_decision_trace`) to expose root premises and fragile dependencies.
- **Popperian Falsifier Gate**: Validates that claims carry concrete, testable disconfirmation criteria (`verify_popper_falsifiers`).
- **Kahneman Bias Scanner**: Detects sunk-cost, anchoring, planning-fallacy, and confirmation-bias signals (`scan_kahneman_biases`).
- **Solomon's-Paradox Reframer & JSONL Journal**: Applies 3rd-person psychological distance (`reframe_solomon_distance`) and logs auditable decision bundles (`read_decision_journal`, `audit_decision_bundle`).
- **Pure Safe Rust Core (`decision_stack_core`)**: `#![forbid(unsafe_code)]` Rust worker (`decision-stack-worker`) with exact pure-Python fallback parity.

## Competitive Comparison Matrix


| Capability | Ad-Hoc Scripts / Prompts | General Agent Frameworks | `decidestack` |
| :--- | :--- | :--- | :--- |
| Deterministic Offline Execution | Inconsistent | Often non-deterministic | Yes (local-first, repeatable) |
| Runtime Dependencies | Varies | Heavy SDK / LLM stacks | Zero external runtime deps |
| CI/CD Exit-Code Gate | Manual | Custom glue required | Built-in CLI + JSON output |
| Stdio MCP Integration | None | Adapter required | Native stdio JSON-RPC |
| Auditability & Spec Traceability | Low | Opaque | Explicit rules & FMEA docs |


## When NOT to Use

- Runtime application exception tracing or APM — `decidestack` debugs decision assumptions, not live stack frames in production services.
- Automated sentiment analysis on customer reviews — bias scanning targets engineering/product decision rationale.
- Decisions without explicit assumptions or falsifiable outcomes.

## Maintainer

Serhii Kupriienko (@skupriienko) — https://github.com/skupriienko · https://skupriienko.github.io/

## License

Licensed under **Apache-2.0** License. See [LICENSE](LICENSE) for full terms.
