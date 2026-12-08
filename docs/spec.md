# decidestack Specification

## Purpose

`decidestack` treats engineering and product decisions as inspectable execution stacks: unwinding causal frames to expose root assumptions, requiring Popperian falsification criteria before committing, scanning rationale for cognitive biases, and reframing proposals in third-person perspective.

## Core Operations

1. **Decision Stack Unwinder (`unwind_decision_trace`)**: Traverses causal decision frames (`id`, `assumption`, `depends_on`) and identifies invalidated root premises when an outcome fails.
2. **Popperian Falsifier Gate (`verify_popper_falsifiers`)**: Blocks a decision unless at least `min_falsifiers` (default `3`) concrete disconfirmation conditions and pre-mortem mitigations are provided.
3. **Kahneman Bias Scanner (`scan_kahneman_biases`)**: Scans decision text and estimates for sunk-cost, anchoring, planning-fallacy, and confirmation-bias signals.
4. **Solomon's-Paradox Reframer (`reframe_solomon_distance`)**: Transforms first-person commitments into third-person advisor framing and optionally logs records to a JSONL decision journal (`read_decision_journal`).
5. **Bundle Audit (`audit_decision_bundle`)**: Runs all gates together and returns a deterministic verdict.

## Execution Backends

- **Pure Safe Rust worker (`decision-stack-worker`)**: `#![forbid(unsafe_code)]`, line-delimited JSON over stdio.
- **Pure-Python fallback (`decidestack.rust_core.fallback`)**: deterministic parity implementation when the compiled Rust binary is absent.
- **CLI & MCP**: 9 CLI subcommands (`audit`, `benchmark`, `biases`, `falsifiers`, `journal-read`, `mcp`, `reframe`, `unwind`, `verify-license`) and 7 MCP tools (`decidestack-mcp`).
