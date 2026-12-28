# `decidestack` Architecture

## Overview

`decidestack` is a zero-dependency decision-debugging toolkit (`dependencies = []`, Python 3.10+) designed to stop high-stakes architectural and product bets from resting on unchallenged premises. It treats reasoning chains like executable stack traces: unwinding causal dependency trees (`unwind_decision_trace`), enforcing **Popperian falsifiers** (`verify_popper_falsifiers`), scanning rationale for **Kahneman cognitive biases** (`scan_kahneman_biases`), applying 3rd-person **Solomon's-Paradox psychological distance** (`reframe_solomon_distance`), and maintaining auditable JSONL decision journals (`read_decision_journal`, `audit_decision_bundle`).

The runtime ships both canonical (`decidestack`, `decidestack-mcp`) and legacy (`decision-stack-debugger`, `decision-stack-debugger-mcp`) console entrypoints, a 9-subcommand CLI, a 7-tool stdio JSON-RPC 2.0 MCP server (`MCP 2026-07-28`), and a Pure Safe Rust (`#![forbid(unsafe_code)]`) worker (`decision-stack-worker`) with exact pure-Python fallback parity.

## Dual-Plane System Architecture

```text
  Decision Trace / Rationale Text / Falsifiers / JSONL Journal
                                |
                                v
  +------------------------------------------------------------------+
  |    Public Surface: CLI (decidestack) | Python SDK | MCP (7 tools)|
  |  audit | benchmark | biases | falsifiers | journal-read |        |
  |  reframe | unwind | verify-license | mcp                         |
  +-------------------------------+----------------------------------+
                                  |
                                  v
  +------------------------------------------------------------------+
  |      Core Decision Debugger (engine.py + rust_core/)             |
  |  unwind_decision_trace()     |  verify_popper_falsifiers()       |
  |  scan_kahneman_biases()      |  reframe_solomon_distance()       |
  |  read_decision_journal()     |  audit_decision_bundle()          |
  +-------------------------------+----------------------------------+
                                  |
                +-----------------+-----------------+
                v                                   v
  [decision-stack-worker (Rust)]         [Pure-Python Fallback]
  (#![forbid(unsafe_code)])              (exact parity)
                +-----------------+-----------------+
                                  v
          Structured JSON Audit Report & Exit Code (0 / 1)
```

## Module & Symbol Responsibilities

| Path / Component | Key Symbols | Responsibility |
| :--- | :--- | :--- |
| `src/decidestack/engine.py` | `unwind_decision_trace()`, `verify_popper_falsifiers()`, `scan_kahneman_biases()`, `reframe_solomon_distance()`, `read_decision_journal()`, `audit_decision_bundle()` | Orchestrates decision-tree unwinding, Popperian falsification checks, Kahneman bias detection, Solomon's-Paradox reframing, and JSONL journal auditing. |
| `rust/` (`decision_stack_core`) | `decision-stack-worker` | `#![forbid(unsafe_code)]` Rust worker accelerating hot-path bias scanning, trace unwinding, and bundle auditing with exact Python parity. |
| `src/decidestack/cli.py` | `decidestack` / `decision-stack-debugger` (`9` subcommands) | Deterministic CLI with `--json` output (`audit`, `benchmark`, `biases`, `falsifiers`, `journal-read`, `mcp`, `reframe`, `unwind`, `verify-license`). |
| `src/decidestack/mcp_server.py` | `decidestack-mcp` / `decision-stack-debugger-mcp` (`7` tools) | Exposes `dsd_unwind_trace`, `dsd_verify_falsifiers`, `dsd_scan_biases`, `dsd_reframe_solomon`, `dsd_read_journal`, `dsd_audit_decision`, and `dsd_benchmark` over stdio JSON-RPC 2.0. |
| `examples/quickstart.py` | Runnable smoke check | Demonstrates bias scanning and Popperian falsifier validation end to end. |

## Core Decision-Debugging Primitives

1. **Decision Stack Unwinder (`unwind_decision_trace`):** Walks causal assumption chains from a proposed action back to root premises, exposing fragile or invalidated dependencies.
2. **Popperian Falsifier Gate (`verify_popper_falsifiers`):** Verifies that claims carry concrete, testable disconfirmation criteria before committing engineering effort.
3. **Kahneman Bias Scanner (`scan_kahneman_biases`):** Flags sunk-cost, anchoring, planning-fallacy, and confirmation-bias signals in written rationale text.
4. **Solomon's-Paradox Reframer (`reframe_solomon_distance`):** Shifts first-person framing to third-person perspective to reduce egocentric bias.
5. **Auditable JSONL Journal (`read_decision_journal`, `audit_decision_bundle`):** Persists and audits structured decision bundles locally without a database.

## AIAG-VDA FMEA Table

| Failure Mode | Potential Effect | Severity | Cause | Occurrence | Detection | Mitigation |
| :--- | :--- | :---: | :--- | :---: | :--- | :--- |
| Unfalsifiable architecture proposal | Team commits to uncheckable bet | 8 | Missing disconfirmation criteria | 4 | `verify_popper_falsifiers()` | Fail closed in `audit` when no falsifier is declared |
| Sunk-cost or anchoring bias in rationale | Continued investment in flawed path | 9 | Emotional attachment to prior effort | 4 | `scan_kahneman_biases()` | Flag bias signals and pair with `reframe_solomon_distance()` |
| Hidden invalidated root premise | Downstream decision silently collapses | 9 | Flat prose obscures dependency tree | 3 | `unwind_decision_trace()` | Expose full root-to-leaf causal assumption stack |
| Rust worker binary unavailable | CLI failure on Python-only install | 4 | Installed without Cargo build | 4 | Fallback router | Transparent 1:1 pure-Python fallback |
| Corrupted JSONL decision journal | Audit replay failure | 6 | Partial/manual file edit | 2 | `read_decision_journal()` | Validate records line by line with explicit error reports |

## Operational Boundaries & Non-Goals

- **Not Runtime Exception Tracing / APM:** Debugs human and agent decision assumptions, not live stack frames in production services.
- **Not Customer Review Sentiment Analysis:** Bias scanning targets engineering/product rationale, not consumer opinion mining.
- **Not a Full Numeric MCDA Solver:** Use **`scikit-criteria`**, **`pyDecision`**, or **`pyMCDM`** when ranking alternatives numerically with AHP or TOPSIS.

## Verification Strategy

- `pytest -q` (with `-W error` and Hypothesis property tests) validates all decision primitives and fallback parity.
- `ruff check .` (`line-length = 100`) and `mypy` enforce code hygiene and type safety (`py.typed`).
- `decidestack benchmark` confirms deterministic throughput and worker parity.

## Compatibility & Runtime Matrix

| Environment | Support | Notes |
| :--- | :--- | :--- |
| Python 3.10–3.13 | Primary | Zero third-party runtime dependencies (`dependencies = []`) |
| Rust Core (`decision_stack_core`) | Optional | `#![forbid(unsafe_code)]` worker (`decision-stack-worker`) |
| CLI (`decidestack`) | Supported | 9 deterministic subcommands + legacy alias |
| MCP (`decidestack-mcp`) | Supported | 7 stdio JSON-RPC 2.0 tools (`MCP 2026-07-28`) |

## Additional Implementation & Safety Notes

- **Dual Entrypoints:** Both `decidestack` and legacy `decision-stack-debugger` resolve identically to `decidestack.cli:main`.
- **Zero External Telemetry:** Every trace unwind, falsifier check, bias scan, and journal read executes 100% locally.
- **Apache-2.0 License:** Permissive open-source licensing (`LICENSE`, `NOTICE`) suitable for enterprise and research integration.
- **Clean Packaging:** Pure Python standard library (`dependencies = []`) eliminates heavyweight scientific or ML installs.
- **Deterministic JSON:** Outputs remain stable and diff-friendly for Git-tracked Architecture Decision Records (ADRs).
- **Clear Separation of Concerns:** Keep `decidestack` for premise/bias auditing, numeric MCDA libraries for weighted ranking, and `adr-tools` for long-term Markdown ADR archival.
- **Composable MCP Design:** All 7 `dsd_*` tools run over bounded stdio JSON-RPC 2.0 without background HTTP servers.
- **Cross-Platform Execution:** Works identically on Linux, macOS, and Windows workstations and CI runners.
- **Fast Cold Start:** Completes single-decision audits in milliseconds with zero daemon warm-up.
- **Strict Non-Goals:** Keeps live APM tracing, sentiment analysis, and numeric LP/MILP optimization strictly out of scope.
- **Auditability:** Local JSONL journals preserve structured rationale history without requiring an external database.
- **Zero C/C++ External Deps:** Optional Rust worker uses `#![forbid(unsafe_code)]` with zero network listeners.
- **Input Validation:** Rejects malformed JSON traces and invalid falsifier schemas with clear diagnostic messages.
- **Modular Layout:** Keeps engine logic (`engine.py`), CLI (`cli.py`), MCP (`mcp_server.py`), and Rust parity (`rust_core/`) cleanly decoupled.
- **CI Integration:** Works out of the box with `pytest -q`, `ruff check .`, and `mypy`.
- **Reproducible Decision Audits:** Identical inputs always yield identical bias flags and stack-unwind traces.
- **Privacy by Design:** Proprietary strategy docs and architecture bets never leave the local workstation.
- **Typed Interfaces:** Ships `py.typed` across all public functions and CLI/MCP payloads.
- **Lightweight Install:** `pip install -e .` requires zero scientific or ML runtime dependencies.
- **Backward Compatibility:** Maintains legacy `decision-stack-debugger` and `decision-stack-debugger-mcp` aliases alongside `decidestack`.
- **Deterministic Exit Codes:** Fails closed on policy violations so CI/CD gates stay enforceable.
- **License Clarity:** Apache-2.0 (`LICENSE`, `NOTICE`) applies cleanly across code and documentation.
