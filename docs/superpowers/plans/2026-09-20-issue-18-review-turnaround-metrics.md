# Analyze pull and merge request turnaround Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Produce deterministic provider-independent review and approval evidence without treating incomplete timelines as zero.

**Architecture:** Consume the neutral request/event/coverage model from #20 in pure review-metric calculations. Expose advisory review evidence through one report model used by CLI, JSON, HTML and the dashboard, with per-metric eligibility and exclusions.

**Tech Stack:** Rust, Git/libgit2, tree-sitter, serde; React/TypeScript and pnpm where the dashboard is affected; GitLab CI.

**Spec:** [GitLab issue #18](https://lab.frogg.it/Edouard_Mangel/barad-dur/-/work_items/18), captured in full at the end of this document. Read the scope/disposition decisions and the captured requirements together.

**Planning baseline:** `bda34960078858d55cad50b66aa3518f9a11097e` on `origin/main`, inspected 2026-09-20. Proposed interfaces are design decisions; code snippets are implementation guidance, not proof of a passing build. This MR adds the plan only and does not close the implementation issue.

## Global constraints

- Pure calculations receive evidence and a captured reference time; commands own I/O.
- Preserve functional Rust conventions and use `pnpm` for dashboard work.
- File exclusions remain in CLI flags and `.baraddurignore`, with CLI > ignore file > built-in defaults.
- Rust owns the report contract; regenerate TypeScript and the serialization fixture after wire changes, never hand-edit generated files.
- P0 records actual probe output or explicitly labels a claim `unverified`; P1 enumerates every affected call site; P2 requires the full corpus and an audit before implementation merge.
- Keep intentional baseline changes in a separate reviewed commit. A Safe audit failure blocks merging.
- This document is a plan. The commands and test assertions below are future work unless explicitly recorded as observed evidence.

---

## Dependencies and metric policy

Implement after #20 provides `RequestEvidence`, `RequestRecord`, `RequestEvent` and per-stream coverage. Use the exact producer types from that implementation; this plan specifies calculations, not a second provider model. Neither network I/O nor provider-specific payload fields belong in metrics.

Use UTC timestamps and half-open analysis window [start, end). Count merged requests by merge timestamp in the window. Open/closed-unmerged requests appear as contextual backlog counts, not completed-turnaround samples.

| Metric | Definition and eligibility |
|---|---|
| Turnaround | Merge time minus first ready-for-review timestamp; non-draft creation is ready only when draft history is complete |
| First review | First non-author submitted review after ready; ordinary comments do not count as formal reviews |
| Review cycles | Initial ready cycle plus each complete changes-requested → subsequent submitted review round; collapse repeated same-round events by stable event ID/order |
| Approval | Distinct non-author approvals still valid at merge; revoked/dismissed approvals are excluded, current approval state alone cannot establish historical approval |
| Rework | Commits pushed after the first formal review and before merge, with counts and known round association; no fabricated lines-of-code proxy |

Reopened requests remain one request. Turnaround includes closed/reopened intervals and subsequent draft intervals; display those durations separately when the timeline supports them. First draft-ready time remains the start. For incomplete or inconsistent timelines, exclude only affected metrics and state the reason. Median durations use seconds, including a half-second midpoint where needed; no SLA score is introduced.

## P0 evidence

```text
src/remote/github.rs: fetch_meta -> GitHubMeta (stars/description/language/visibility/open_issues)
src/analysis/mod.rs: calculate consumes pre-acquired evidence
src/scorer.rs: report enrichment is downstream of calculation
```

No PR/MR metrics pipeline exists in the inspected base. Provider history completeness and exact event mappings remain `unverified` until #20's adapter fixtures demonstrate them. Missing event capability is a modeled outcome, not a reason to approximate durations.

## Invariants this feature introduces

- All calculations are pure functions of normalized evidence, the explicit window and reference time.
- Incomplete/unavailable and measured zero are distinct for every metric.
- Each request contributes at most one completed-turnaround sample.
- Author self-reviews, duplicate events and revoked approvals cannot inflate metrics.
- Provider identity affects provenance, never the formulas.
- Every aggregate exposes sample count, excluded count/reasons and per-request evidence.

## File map

Create `src/metrics/reviews/{mod,timeline,turnaround,approval,rework}.rs`, `tests/review_metrics_walking_skeleton.rs`, `tests/fixtures/reviews/`, `dashboard/src/components/ReviewsView.tsx` and its tests, `src/renderer/templates/reviews.js`. Modify `src/metrics/mod.rs`, `src/analysis/mod.rs`, `src/analysis/result.rs`, command/report/renderer modules and contract/decoder.

### Task 1: Define timeline eligibility and deterministic durations

**Interfaces:** proposed `ReviewMetric<T> { value: Option<T>, included: usize, excluded: BTreeMap<String, usize> }`; `ReviewAnalysis` holds these metrics and per-request evidence. `compute_reviews(&RequestEvidence, &TimeWindow) -> ReviewAnalysis`.

- [ ] Add normalized fixtures for non-draft, draft-ready, repeated drafts, reopened, simultaneous timestamps, negative timestamps, missing ready/merge and incomplete streams. Test the same fixture labeled GitHub and GitLab yields equal calculations.
- [ ] Build each timeline by sorting timestamp plus stable event ID, deduplicating ID, and validating state transitions. Preserve invalid events in diagnostics; do not clamp negative durations to zero.
- [ ] Use a nullable duration primitive with exact tests:

```rust
fn elapsed_seconds(start: Option<i64>, end: Option<i64>) -> Option<i64> {
    let (start, end) = (start?, end?);
    end.checked_sub(start).filter(|duration| *duration >= 0)
}
assert_eq!(elapsed_seconds(Some(100), Some(130)), Some(30));
assert_eq!(elapsed_seconds(Some(130), Some(100)), None);
assert_eq!(elapsed_seconds(None, Some(130)), None);
```

- [ ] Require completeness before assigning ready time or a first review; build denominators from eligible requests only. Run `cargo test --locked metrics::reviews` before/after implementation.
- [ ] Commit `feat(reviews): calculate eligible turnaround evidence`.

### Task 2: Compute rounds, approvals and rework

**Interfaces:** extend the same `ReviewAnalysis`; share one normalized timeline pass.

- [ ] Add a complete fixture: ready at 100, changes-requested at 120, push at 130, approval at 140, dismissed at 150, new approval at 160, merge at 180. Require turnaround 80s, first review 20s, two cycles, one valid reviewer approval and one post-review push.
- [ ] Add two reviewers, author approval, duplicate review delivery, dismissal, reopened intervals and partial push history. Repeated approval from one reviewer is not a second approving person. Approval coverage unavailable means null, not zero approvals.
- [ ] Implement event folds that track the current reviewer decision and round, invalidate dismissed/revoked decisions, and count only push events with complete observation within the review interval.
- [ ] Test input-order permutations and exact window-boundary membership. Run fixtures and commit `feat(reviews): expose approval rounds and observed rework`.

### Task 3: Publish advisory evidence across outputs

**Interfaces:** optional report `reviews: Option<ReviewAnalysis>`; no contribution to overall score or existing gate thresholds.

- [ ] Acquire #20 evidence only on explicit review-data opt-in, pass it into the pure calculation boundary, and attach results downstream in report enrichment.
- [ ] Render medians with units, sample/exclusion counts and drill-down timelines. Label missing provider capabilities and distinguish no matching requests from unavailable acquisition.
- [ ] Add CLI/JSON integration tests and HTML/dashboard fixture tests with the same expected numbers. Preserve legacy reports that lack the new section.
- [ ] Regenerate contract and fixture, run full validation/P2, and document all table definitions above. Commit `feat(report): show review throughput and approval evidence`.

## Acceptance mapping

Deterministic turnaround/approval → Tasks 1–2. Draft/reopen/repeated/incomplete semantics → timeline fixtures. CLI/machine output and provider-neutral HTML/dashboard → Task 3. #20's coverage model is a hard dependency for implementation, but this plan MR is independent.

## Implementation validation and handoff

- [ ] Run the targeted checks: `cargo test --locked --test review_metrics_walking_skeleton`.
- [ ] For Rust changes, run `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets --all-features -- -D warnings`, and `RUSTFLAGS="-D warnings" cargo test --locked --all-features --no-fail-fast`. A library-only run is not completion evidence.
- [ ] Regenerate with `make report-contract-generate` and `make report-contract-fixture`, then run `make report-contract-check`, `pnpm -C dashboard check` and `make report-smoke`.
- [ ] Run `make field-test` and `make field-audit` before implementation merge; inspect the full local corpus, including private entries. CI's public subset alone is insufficient.
- [ ] Record a P1 invariant-to-call-site table and actual command outputs in the implementation review. Resolve every minor by fixing it, corpus-testing it, or explicitly retiring it with rationale.
- [ ] Review mutation-gate results for code changes; if capacity requires a local campaign, follow the repository's documented evidence policy.
- [ ] Keep the issue open until the implementation acceptance evidence is complete. Roll back a defective implementation by reverting its commits; preserve archived history/cache recovery artifacts.
- [ ] Do not execute this implementation as part of the planning MR.

## Captured issue specification

Source: [#18: [Roadmap] Analyze pull/merge request turnaround and approval patterns](https://lab.frogg.it/Edouard_Mangel/barad-dur/-/work_items/18). Issue text last updated 2026-09-20T10:19:32.314+02:00. Snapshot captured 2026-09-20; implementation should check for later clarifications.

> ## Context
>
> Roadmap item: PR/merge request analysis. The project should explain review throughput and approval behaviour using repository pull/merge request data.
>
> Difficulty: High. This depends on provider API integration and requires explicit semantics for drafts, reopened requests, repeated reviews, missing timestamps, and incomplete data.
>
> ## Scope
>
> - Define trustworthy turnaround, review-cycle, approval, and rework metrics.
> - Handle drafts, reopened requests, repeated review rounds, and incomplete provider data explicitly.
> - Expose the evidence behind each metric in the CLI, JSON, and HTML/dashboard outputs.
> - Keep unavailable or incomplete data distinguishable from zero.
>
> ## Acceptance criteria
>
> - A repository with representative pull/merge request history produces deterministic turnaround and approval metrics.
> - Draft, reopened, repeated-review, and incomplete-data cases follow documented rules.
> - CLI and machine-readable output expose the metrics and their evidence.
> - HTML/dashboard output presents the same values without hardcoded provider-specific assumptions.
> - Tests cover provider-independent calculations and fixture-based edge cases.
>
> ## Dependencies
>
> - GitHub/GitLab API integration for pull/merge request data.
>
> ## References
>
> - README.md, Roadmap
> - docs/plans/2026-09-11-roadmap-difficulty.md
