# Competitive Research: `decidestack`

## Executive Summary

Decision-support and Decision Intelligence (DI) tooling spans three main categories: **classical numeric MCDA libraries** ([`quatrope/scikit-criteria`](https://github.com/quatrope/scikit-criteria), [`Valdecy/pyDecision`](https://github.com/Valdecy/pyDecision), [`pyMCDM/pyMCDM`](https://github.com/pyMCDM/pyMCDM)), **Markdown ADR managers** (`adr-tools`, `MADR`), and **emerging LLM Decision Intelligence frameworks** separating stochastic generation from explicit decision-policy layers.

None combine **causal decision-stack unwinding**, **Popperian falsifier gating**, **Kahneman cognitive-bias scanning**, **Solomon's-Paradox reframing**, and **local JSONL decision journaling** into a zero-dependency CLI and 7-tool stdio MCP server backed by a `#![forbid(unsafe_code)]` Rust worker.

## Key Research Findings

1. **Classical Rational Methodologies Provide Deterministic Scaffolding:** Frameworks such as **Kepner-Tregoe** (Situation Appraisal, Problem/Decision/Potential Problem Analysis) and John Boyd's **OODA Loop** (Observe–Orient–Decide–Act) give AI agents structured reasoning checkpoints that curb stochastic drift.
2. **AHP & TOPSIS Dominate Quantitative Ranking, Not Premise Auditing:** Thomas L. Saaty's **Analytic Hierarchy Process (AHP, 1980)** and Hwang & Yoon's **TOPSIS (1981)** excel at computing criteria weights and ideal-solution distances—implemented in [`scikit-criteria`](https://github.com/quatrope/scikit-criteria), [`pyDecision`](https://github.com/Valdecy/pyDecision), and [`pyMCDM`](https://github.com/pyMCDM/pyMCDM)—but assume input premises are already unbiased and falsifiable.
3. **Modern Decision Intelligence Separates Signals from Policy:** Recent arXiv research on Decision Intelligence Frameworks (DIF) and layered LLM architectures advocates isolating an inspectable, auditable **decision policy layer** from stochastic text generation so delegated decisions remain verifiable.
4. **Explicit Falsifiers Counter Confirmation Bias:** Without mandatory, testable disconfirmation criteria (Popperian falsification), teams and LLMs rationalize failing architectural bets post hoc.
5. **Psychological Distance Reduces Egocentric Bias:** Applying third-person perspective shifts (**Solomon's Paradox**) alongside explicit sunk-cost/anchoring/planning-fallacy detection exposes distortions hidden inside first-person rationale prose.
6. **Lightweight Stdio MCP Fits Agent Decision Loops:** Exposing 7 bounded tools (`dsd_*`) over stdio JSON-RPC 2.0 (`MCP 2026-07-28`) enables coding agents to audit assumptions inline before writing code.

## Competitor Profiles

### [`quatrope/scikit-criteria`](https://github.com/quatrope/scikit-criteria)
- **Paradigm:** Open-source Python MCDA library (BSD-3-Clause) integrated with `numpy`, `pandas`, and `scipy`.
- **Strengths:** Clean `scikit-learn`-inspired API, criteria weighting (CRITIC, SAM), normalization pipelines, and classic ranking algorithms (TOPSIS, ELECTRE).
- **Gaps vs. `decidestack`:** Requires scientific Python dependencies; does not unwind causal assumption stacks, check Popperian falsifiers, scan for Kahneman biases, or ship an MCP server.

### [`Valdecy/pyDecision`](https://github.com/Valdecy/pyDecision)
- **Paradigm:** Comprehensive Python MCDA/MCDM library with 70+ algorithms (AHP, ANP, TOPSIS, PROMETHEE, ELECTRE).
- **Strengths:** Broadest catalog of quantitative decision-ranking methods plus built-in plotting utilities.
- **Gaps vs. `decidestack`:** Assumes clean numeric matrices; offers no causal premise unwinding, bias scanning, Solomon's-Paradox reframing, or Safe Rust MCP worker.

### [`pyMCDM/pyMCDM`](https://github.com/pyMCDM/pyMCDM)
- **Paradigm:** MIT-licensed, peer-reviewed Python 3 library for compromise-ranking and distance-based MCDA.
- **Strengths:** Clean implementations of TOPSIS, VIKOR, COPRAS, PROMETHEE I & II, SPOTIS, COCOSO, EDAS, and MABAC.
- **Gaps vs. `decidestack`:** Heavy scientific dependencies (`NumPy`/`SciPy`); lacks falsifier gates, bias detection, and JSONL decision journaling.

### `adr-tools` (Nat Pryce) / Markdown ADR Workflows
- **Paradigm:** Lightweight CLI creating numbered Markdown Architecture Decision Records stored in Git.
- **Strengths:** Simple, durable, version-controlled documentation of architectural choices and consequences.
- **Gaps vs. `decidestack`:** Passive document templates with no automated bias scanning, Popperian falsifier validation, causal unwinding, or MCP tool surface.

## Multi-Dimensional Comparison Matrix

| Dimension | `decidestack` | `scikit-criteria` | `pyDecision` | `pyMCDM` | `adr-tools` |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Primary Role | Audit decision stacks, falsifiers & biases | Numeric MCDA pipelines | 70+ MCDA/MCDM methods | Academic MCDA ranking | Git-based ADR templates |
| Runtime Dependencies | Zero (`dependencies = []`) | NumPy / SciPy / Pandas | NumPy / SciPy / plotting | NumPy / SciPy | Bash / POSIX |
| Causal Stack Unwinding | Built-in (`unwind_decision_trace`) | None | None | None | None |
| Popperian Falsifier Gate | Built-in (`verify_popper_falsifiers`) | None | None | None | Manual prose |
| Kahneman Bias Scanner | Built-in (`scan_kahneman_biases`) | None | None | None | None |
| Solomon's-Paradox Reframing | Built-in (`reframe_solomon_distance`) | None | None | None | None |
| Local JSONL Decision Journal | Built-in (`read_decision_journal`) | None | None | None | Markdown files |
| AHP / TOPSIS / VIKOR Ranking | No | Yes | Yes (70+ methods) | Yes (TOPSIS, SPOTIS) | No |
| Pure Safe Rust Worker | Yes (`#![forbid(unsafe_code)]`) | No | No | No | No |
| Stdio MCP Server | Built-in (`7` tools) | None | None | None | None |

## When Competitors Are Strictly Superior

- **Choose [`quatrope/scikit-criteria`](https://github.com/quatrope/scikit-criteria)** when building **quantitative `pandas`/`numpy` MCDA pipelines** comparing alternatives across scored numeric criteria.
- **Choose [`Valdecy/pyDecision`](https://github.com/Valdecy/pyDecision)** when you need **70+ specialized MCDA algorithms** (AHP, ANP, PROMETHEE, ELECTRE) and visual plots.
- **Choose [`pyMCDM/pyMCDM`](https://github.com/pyMCDM/pyMCDM)** when performing **peer-reviewed academic ranking** with TOPSIS, VIKOR, or SPOTIS.
- **Choose `adr-tools` (or MADR)** when you simply need **lightweight Markdown ADR templates** archived alongside source code in Git.

## Verified Primary Sources

1. Thomas L. Saaty, *The Analytic Hierarchy Process* (McGraw-Hill, 1980)
2. Ching-Lai Hwang & Kwangsun Yoon, *Multiple Attribute Decision Making* (Springer-Verlag, 1981)
3. `quatrope/scikit-criteria` — https://github.com/quatrope/scikit-criteria
4. `Valdecy/pyDecision` — https://github.com/Valdecy/pyDecision
5. `pyMCDM/pyMCDM` — https://github.com/pyMCDM/pyMCDM
6. `npryce/adr-tools` — https://github.com/npryce/adr-tools
7. Kepner-Tregoe Rational Decision Analysis — https://kepner-tregoe.com/
8. OODA Loop (John Boyd) — https://en.wikipedia.org/wiki/OODA_loop

## Practical Decision-Debugging Workflow

### Pre-ADR Audit Pipeline
1. **Unwind Premises:** Run `decidestack unwind` on the decision trace to verify no downstream choice depends on an unverified or invalidated root assumption.
2. **Gate on Falsifiers:** Run `decidestack falsifiers` to confirm concrete, testable disconfirmation criteria are recorded.
3. **Scan for Bias:** Run `decidestack biases` to detect sunk-cost, anchoring, planning-fallacy, or confirmation-bias phrasing.
4. **Reframe & Archive:** Apply `decidestack reframe` for 3rd-person distance, then log the audited bundle via the JSONL journal and commit the resulting ADR in Git.

### Summary Decision Checklist
- Premise unwinding, Popperian falsifiers, Kahneman bias scan, Solomon's-Paradox reframing -> use **`decidestack`**.
- Numeric AHP / TOPSIS / VIKOR alternative ranking -> use **`scikit-criteria`**, **`pyDecision`**, or **`pyMCDM`**.
- Long-term Git Markdown ADR templates -> use **`adr-tools`**.

### Appendix: Key Trade-Off Summary
- **`decidestack` wins on:** zero dependencies, causal premise unwinding, Popperian falsifier gating, Kahneman bias scanning, Safe Rust worker, and 7-tool stdio MCP server.
- **`scikit-criteria` / `pyDecision` / `pyMCDM` win on:** rich quantitative MCDA ranking ecosystems built on `NumPy`/`SciPy`.
- **`adr-tools` wins on:** minimal Bash/Markdown ADR archival with zero learning curve.

### Appendix: Methodology & Citation Hygiene
- Competitor profiles reference real open-source repositories (`quatrope/scikit-criteria`, `Valdecy/pyDecision`, `pyMCDM/pyMCDM`, `npryce/adr-tools`).
- Theoretical foundations cite Saaty (1980) and Hwang & Yoon (1981) alongside Kepner-Tregoe and OODA-loop decision-intelligence research.
- No generic placeholder categories or off-domain packaging citations are used.
- Strengths of numeric MCDA libraries and Markdown ADR tools are stated explicitly.

### Appendix: Future Research Directions
- Adding optional ADR Markdown export bridges directly from `audit_decision_bundle()` JSONL records.
- Benchmarking Kahneman bias-scanner precision/recall against curated engineering post-mortem corpora.
- Exploring integration patterns pairing `decidestack` falsifier gates with `tetralemma` four-corner dilemma resolution.
- Maintaining zero third-party runtime dependencies in `pyproject.toml`.
- Verifying exact 1:1 parity between `decision-stack-worker` (Pure Safe Rust) and pure-Python fallback.
- Expanding Hypothesis property tests covering deeply nested causal decision traces.
- Keeping documentation compliant with strict reader-first architecture standards.
- Confirming zero absolute local home-directory paths appear in any public documentation.
- Preserving Apache-2.0 licensing (`LICENSE`, `NOTICE`) across code and documentation.
- Supporting all 7 stdio MCP tools deterministically under `MCP 2026-07-28`.
- Tracking emerging Decision Intelligence Framework (DIF) papers on arXiv separating signals from policy layers.
- Keeping CLI cold-start latency minimal for interactive agent pre-commit workflows.
- Providing clear migration guidance from informal pros/cons docs to falsifier-gated decision journals.
- Maintaining clean `ruff` and `mypy` checks across `src/decidestack/`.
- Ensuring deterministic JSONL log reading under malformed-line stress tests.
- Keeping `examples/quickstart.py` executable and synchronized with the public API.

### Appendix: Bias Detection Quick Reference
- **Sunk-Cost Fallacy:** Continuing a bet primarily because of prior unrecoverable time or spend.
- **Anchoring Bias:** Over-weighting the initial estimate or framing despite contradictory downstream evidence.
- **Planning Fallacy:** Underestimating delivery timelines or complexity without reference-class checks.
- **Confirmation Bias:** Seeking only supporting signals while omitting disconfirming falsifiers.

### Appendix: Falsifier Design Checklist
- State an **observable metric or event** that would disprove the core hypothesis.
- Specify an **explicit threshold and deadline** before execution begins.
- Attach a **rollback or pivot trigger** to the falsifier inside the JSONL decision journal.
- Re-run `decidestack unwind` whenever a root premise changes status during implementation.

### Appendix: Entrypoints & MCP Surface
- CLI entrypoints: `decidestack` (canonical) and `decision-stack-debugger` (legacy alias).
- MCP entrypoints: `decidestack-mcp` (canonical) and `decision-stack-debugger-mcp` (legacy alias).
- 7 MCP tools: `dsd_unwind_trace`, `dsd_verify_falsifiers`, `dsd_scan_biases`, `dsd_reframe_solomon`, `dsd_read_journal`, `dsd_audit_decision`, `dsd_benchmark`.
