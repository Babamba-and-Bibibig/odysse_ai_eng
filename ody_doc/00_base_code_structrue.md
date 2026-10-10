# Ody architecture and ownership

## Basic structure

Ody is the development workflow system; `ody` is its executable. Codex is the external host that runs agents/tools and calls hooks. The five ownership areas are Ody, the evidence database, Ody documentation, the product, and product documentation. Seven Rust crates implement these responsibilities; documentation systems are not extra crates.

| Area | Responsibility and location |
| --- | --- |
| Ody | Workflow rules, hook integration, delegation/return/judgment contracts, recovery, and reporting; `apps/ody-bootstrap/`, `systems/work-cycle/`, `systems/project-system/`, `systems/report-frontend/`. |
| Database | Durable canonical evidence, Project History, and raw observations; `systems/evidence-db/` and the user's local `.xavi/` databases. |
| Ody documentation | Root startup/workflow/closeout instructions and `ody_doc/`. |
| Product | Independently buildable/maintainable user product under the separate `project/` Git repository. |
| Product documentation | That product's goals, design, changes, verification, maintenance, and handoff, inside the product. |

Hooks, the workflow, and report serving are Ody internals. Reports and verification execution records belong to Ody even when they describe a product. Do not copy Ody internals into `project/` to bypass access restrictions. In maintenance, do not inspect/run/modify the active product or use child agents. In a job cycle, keep program work within the approved product root and use only existing Ody control/report commands.

The AI decides meaning, scope, and acceptance. Ody validates deterministic contracts and records the actual submitted/observed facts. A stored observation does not grant execution authority. Raw source evidence remains authoritative over derived prose and HTML.

| Crate | Responsibility |
| --- | --- |
| `ody-domain` | Workflow states, evidence, history, reports, and invariants |
| `ody-application` | Use cases, ports, current operations, delegation, recovery, closure |
| `ody-project-system` | Codex input/return parsing and hook/association adapters |
| `ody-evidence-db` | SQLite implementations of canonical, history, and raw-evidence ports |
| `ody-report-frontend` | Deterministic report serialization/rendering and fixed web assets |
| `ody-report-runtime` | Workflow read adapters, publication storage, and HTTP serving |
| `ody-bootstrap` | CLI/hook entry points and concrete composition |

Dependencies point from outer adapters to application ports/use cases to domain rules. SQL, file I/O, and transactions belong to database adapters. The root Cargo workspace builds the seven crates. The application shell connects the concrete adapters.

### Data authority and operation

Each job cycle's canonical database preserves append-only sources, actions, before/after states, and hashes; replay derives current state. Project History preserves durable ordering of projects, sessions, job cycles, segments, publications, and terminal events, with exact links. Raw trace stores actual observations and source/call relationships without becoming stage-transition authority. Saved short-term-memory files are aids, not a replacement for canonical state or real returns.

One session may participate in multiple job cycles; one job cycle may span sessions. A segment represents an actual handoff, not a new user task. Use durable sequence and exact record links, not timestamps/folder names, to establish order. Preserve original session/turn identity on replay and attribute late results to their original attempts.

The normal flow is user input → prompt hook/admission → canonical request and current operation → explicit root plan/judgment → protected commands → Stage 4–9 delegation and actual return review → report publication → Stage 10 FinalClose → actual root Stop/history binding → explicit user termination and detachment. These are distinct events and receipts.

Initial installation creates user-local `.xavi/` state and `.codex/` hook configuration. They are not source assets. The legacy storage/gate names remain compatibility contracts. `start.command` checks required tools, source files, and output paths, then runs `cargo build --release --locked` on the user's computer before using the existing setup-plan/setup/status paths. Users must prepare Rust 1.88 or later and required OS tools, including a C compiler. The launcher does not supply or automatically install prebuilt executables or toolchains. A failed build leaves installation settings unchanged; the launcher does not import the publisher's identity or DB. Installation receipts, stable gates, payload updates, and actual host loading are different boundaries.

## Details to read when relevant

| Change area | Direct source |
| --- | --- |
| Current operations and permitted choices | `systems/work-cycle/application/src/services/next_operation_service.rs` and its directory; `apps/ody-bootstrap/src/next_operation_renderer.rs` |
| Formal instructions/returns/recovery | `systems/work-cycle/domain/src/canonical_delegation.rs`, `canonical_interruption.rs`, `canonical_recovery/`; application delegation/recovery services |
| Hooks, authority, scope, and actual notices | `systems/project-system/src/codex_hook.rs`, `codex_hook/`; `apps/ody-bootstrap/src/codex_hook_entrypoint.rs` and its directory |
| Local installation and updates | `start.command`, `distribution/preserve.py`, `systems/project-system/src/project_codex_hooks.rs` |
| Evidence and durable history | `systems/evidence-db/src/canonical_evidence/`, `project_history/`, `development_trace/`, `factory.rs` |
| Report preparation and raw-evidence access | `apps/ody-bootstrap/src/project_report_entrypoint/`; runtime `project_cycle_catalog_reader/` and `project_report_runtime.rs` |
| HTML rendering | `systems/report-frontend/src/renderer/`, `systems/report-frontend/web/` |

Canonical, history, raw trace, publication files, and association state are separate durable resources. Preserve commit order, exact readback, and idempotent replay; never treat them as an implicit single transaction or rerun uncertain execution because a later receipt failed.

The reporter supplies derived explanations. Structured file changes, review findings, verification matrices, exact source references, and original evidence remain independently accessible. A publication, server readiness, HTTP response, and successful browser rendering are different claims. Provider token totals are separately observed read-only information and do not control publication or closure.

Known structural limits remain: project-name authority is not unified across every manual/automatic path; provider-neutral integration is incomplete; some outer adapters instantiate concrete DB factories; some presentation types retain technical and historical naming. These observations do not authorize a refactor. Before changes, read [protected behavior](05_read_before_path_that.md) and register the relevant Case.
