# decision-stack-debugger

Zero-dependency decision stack tracer, Popperian falsifier gate, Kahneman cognitive bias scanner, and Solomon's-paradox 3rd-person reframer with a Pure Safe Rust core (`#![forbid(unsafe_code)]`), Python fallback parity, 9-command CLI, and stdio MCP server (`protocolVersion: 2026-07-28`).

## Core Capabilities

1. **Decision Stack Unwinding (`unwind_decision_trace`)**: Models decisions and assumptions as call-stack frames; given a failed outcome or invalidated assumption, unwinds dependent frames and pinpoints the root-cause premise and blast radius.
2. **Popperian Falsifier Gate (`verify_popper_falsifiers`)**: Blocks decision commit unless at least 3 concrete failure conditions and pre-mortem mitigations are provided.
3. **Kahneman Bias Scanner (`scan_kahneman_biases`)**: Detects `sunk_cost`, `anchoring`, `planning_fallacy`, and `confirmation_bias` signals from decision rationale and numeric estimates.
4. **Solomon's Distance Reframer (`reframe_solomon_distance`)**: Applies a 3rd-person advisor transform and emits a structured JSONL decision journal entry.

## Architecture

- **Pure Safe Rust Worker (`rust/`)**: `decision-stack-worker` with `#![forbid(unsafe_code)]` and zero external crates.
- **Python Package (`src/decision_stack_debugger/`)**: Exact fallback parity (`DSD_DISABLE_RUST=1` forces pure Python), 9-command CLI (`cli.py`), and 8-tool stdio JSON-RPC 2.0 MCP server (`mcp_server.py`, 4 MiB line guard).
- **5-Tier Tests (`tests/`)**: `unit`, `property`, `mutation`, `fuzz`, and `integration`.

## Quickstart

```bash
cargo build --release --manifest-path rust/Cargo.toml
decision-stack-debugger benchmark --iterations 100
decision-stack-debugger mcp
```

## License

Apache-2.0. See [LICENSE](LICENSE) and [NOTICE](NOTICE).
