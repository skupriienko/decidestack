# decision-stack-debugger

[![CI](https://github.com/skupriienko/decision-stack-debugger/actions/workflows/ci.yml/badge.svg)](https://github.com/skupriienko/decision-stack-debugger/actions/workflows/ci.yml) ![Python 3.11+](https://img.shields.io/badge/python-3.11%2B-blue.svg) ![Safe Rust](https://img.shields.io/badge/rust-%23!%5Bforbid(unsafe__code)%5D-orange.svg) ![Zero Dependencies](https://img.shields.io/badge/dependencies-0%20runtime-brightgreen.svg) ![MCP 2026-07-28](https://img.shields.io/badge/MCP-2026--07--28-purple.svg) ![License: Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-green.svg) [![Try Live](https://img.shields.io/badge/Try%20Live-skupriienko.github.io%2F%23ai--lab-teal.svg)](https://skupriienko.github.io/#ai-lab)

Zero-dependency decision stack tracer, Popperian falsifier gate, Kahneman cognitive bias scanner, and Solomon's-paradox third-person reframer.

## Why It Exists

High-stakes architectural and product decisions fail when hidden assumptions go unchallenged. `decision-stack-debugger` treats reasoning chains like stack traces—unwinding premises, enforcing falsifiability, and scanning for cognitive distortion.

## First-Principles Architecture

- **Decision Stack Unwinder (`engine.py`, `rust_core`)**: Unwinds causal decision trees (`unwind_decision_trace`) to expose root premises and fragile dependencies.
- **Popperian Falsifier Gate**: Validates that claims carry concrete, testable disconfirmation criteria (`verify_popper_falsifiers`).
- **Kahneman Bias Scanner**: Detects anchoring, sunk-cost, survivorship, and availability heuristics (`scan_kahneman_biases`).
- **Solomon's-Paradox Reframer & JSONL Journal**: Applies 3rd-person psychological distance (`reframe_solomon_distance`) and logs auditable decision bundles (`read_decision_journal`, `audit_decision_bundle`).
- **Pure Safe Rust Core (`decision_stack_core`)**: High-speed Rust worker with exact pure-Python fallback parity.

## Installation

```bash
pip install "git+https://github.com/skupriienko/decision-stack-debugger.git"

# Optional: build the Pure Safe Rust acceleration worker
cargo build --release --manifest-path rust/Cargo.toml
```

## CLI Quickstart

Available subcommands: `audit`, `benchmark`, `biases`, `falsifiers`, `journal-read`, `mcp`, `reframe`, `unwind`, `verify-license`

```bash
decision-stack-debugger --help
decision-stack-debugger unwind --help
```

## Python API Quickstart

```python
from decision_stack_debugger import scan_kahneman_biases, verify_popper_falsifiers

biases = scan_kahneman_biases("We already spent 6 months on this, so we must ship it.")
print(biases)
```

## MCP Server Configuration

Expose this toolkit over stdio JSON-RPC 2.0 (`MCP 2026-07-28`) via `decision-stack-debugger-mcp`.

Available MCP tools: `dsd_unwind_trace`, `dsd_verify_falsifiers`, `dsd_scan_biases`, `dsd_reframe_solomon`, `dsd_read_journal`, `dsd_audit_decision`, `dsd_benchmark`

```json
{
  "mcpServers": {
    "decision-stack-debugger": {
      "command": "decision-stack-debugger-mcp",
      "args": []
    }
  }
}
```

## License

Licensed under the **Apache-2.0** License. See [LICENSE](LICENSE) for full details.
