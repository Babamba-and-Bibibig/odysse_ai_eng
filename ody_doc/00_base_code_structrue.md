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

Hooks, the workflow, and report serving are Ody internals. Reports and verification execution records belong to Ody even when they describe a product. Do not copy Ody internals into `project/` to bypass access restrictions. In normal maintenance, documents, source, listings, and metadata under `project/` may be read, but product writes, execution, testing, builds, installation, and child agents are prohibited. A recorded product path does not grant write or execution authority. Materials outside the root needed for Ody investigation may be read; external writes follow existing host permission procedures. In a job cycle, keep program work within the approved product root and use only existing Ody control/report commands.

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

The normal flow is user input → prompt hook/admission and actual project starter consumption → canonical request/current operation → explicit root plan/judgment → protected commands → Stage 4–9 delegation and actual return review → report publication → required project documentation closeout → Stage 10 FinalClose/frozen delivery → actual root Stop → History kind 7/8 binding → automatic detachment. No extra end marker is required. Under the [fatal-error exception](01_full_implementation_plan.md), the actual current formal root Stop preserves unfinished work and failure evidence through failure termination, required project closeout, History binding and detachment. These remain distinct events and receipts; ordinary waits, recoverable errors and timeout alone do not authorize abandonment.

Initial installation creates user-local `.xavi/` state and `.codex/` hook configuration. They are not source assets. The legacy storage/gate names remain compatibility contracts. `start.command` checks required tools, source files, and output paths, then runs `cargo build --release --locked` on the user's computer before using the existing setup-plan/setup/status paths. Users must prepare Rust 1.88 or later and required OS tools, including a C compiler. The launcher does not supply or automatically install prebuilt executables or toolchains. A failed build leaves installation settings unchanged; the launcher does not import the publisher's identity or DB. Installation receipts, stable gates, payload updates, and actual host loading are different boundaries.

The recipient-facing root `ody` is an updater built with the Python standard library. By default, `./ody update` updates only Ody source and package configuration, preserving the entire project and Ody Markdown documents. Only explicit `-project_doc` or `-ody_doc` options reset their selected default documents to barebone templates after backup. The updater owns official same-language remote and manifest validation, selected-file application, private backups, interruption recovery, and formal payload refresh for an existing installation. It does not call an AI model, perform first installation, or initialize a project. Follow [05-16](05_read_before_path_that.md#guard-05-16-update) for selection boundaries and safeguards, and [release privacy screening](05_read_before_path_that.md#guard-05-16-privacy) for value-redacted checks and publication blocking.

Skills and MCP use Codex's native extensions. [skills/link.py](../skills/link.py) links folders containing `skills/<name>/SKILL.md` into standard `.agents/skills/<name>` entries, preserving existing entries and shared-directory links. `start.command` runs it after a successful build. Personal skills, MCP configuration and credentials are excluded from public releases and preserved during updates. See [skill setup](../skills/README.md) and [ody-job-cycle](../skills/ody_skills/SKILL.md). There is no separate loader or registry. Root [starter](../starter.md#documentation-and-startup) and [ender](../ender.md) directly own mandatory Ody startup/closeout; [ody-maintenance-docs](../skills/ody-maintenance-docs/SKILL.md) owns detailed Case cleanup, archival, plan consolidation and reference repair, not product documentation.

During a job cycle, Ody documents are read-only except for the current root's additive, existing-content-preserving problem patches to `ody_doc/03_defects_and_cases.md`. Existing Case edits/deletions/status changes, other Ody documents, history, separate plans, mixed paths and aliases are not exceptions.

`project_documents` handles the nine exact `project/doc/` documents while the orchestrator judges and writes their substantive contents. Start receipts are cycle-specific; compatible legacy receipts belong only to their original cycle. Closeout preserves original intent/owner/head, delivers current ender contents, checks all nine dispositions/reasons/hashes and actual 02 updates, and records a trace receipt. A changed ender must be consumed again with the exact owner-bound `project-docs status`. Completion is invalidated by later file changes and does not itself commit FinalClose. Real continuations preserve formal handoff, original termination provenance and old-owner revocation. See [05-19](05_read_before_path_that.md#guard-05-19).

Both normal mode and job cycle mode permit reading stored originals for current, historical and terminal job cycles from Ody DBs in their original locations. Agents may not directly write DBs or sidecars; Ody's formal storage/admission paths own ledger changes. Reading neither resumes a terminal job cycle nor grants current stage or actor execution authority.

`project_shell_command_prefix` is for project program commands. Read common documents, instructions and evidence using supplied absolute paths. Submit official Ody control/capture/seal as standalone commands using the supplied executable/argv. Use actionable `argv`/`argv_bindings` directly; do not confuse them with the full view's separate `inline_input`. Reuse prompt-reference paths, hashes and lengths directly from tool result objects.

## Details to read when relevant

| Change area | Direct source |
| --- | --- |
| Current operations and permitted choices | `systems/work-cycle/application/src/services/next_operation_service.rs` and its directory; `apps/ody-bootstrap/src/next_operation_renderer.rs` |
| Per-check evidence and selective execution | `systems/work-cycle/application/src/services/selective_verification.rs` and delegated follow-up return boundaries. Validate the current complete inventory, direct PASS sources, change review, execution order and returns; dispatch, current views, judgment/replay and Stage9/HTML consume the same evidence. Recovery ReturnProof can block reuse but cannot authorize PASS adoption. See [selective verification and product-verifier integration](verification-reuse.md). |
| Formal instructions/returns/recovery | `systems/work-cycle/domain/src/canonical_delegation.rs`, `canonical_interruption.rs`, `canonical_recovery/`; application delegation/recovery services |
| Hooks, authority, scope, and actual notices | `systems/project-system/src/codex_hook.rs`, `codex_hook/`; `apps/ody-bootstrap/src/codex_hook_entrypoint.rs` and its directory |
| Progress reports and formal delegated waits | `activity_trace/progress_report.rs`, `delegation_control::wait_input`; distinguish new canonical state, undelivered actual results and confirmed actual Post consumption under [05-09](05_read_before_path_that.md#guard-05-09). |
| Local installation and updates | `start.command`, recipient-facing `ody`, `distribution/preserve.py`, `systems/project-system/src/project_codex_hooks.rs` |
| Evidence and durable history | `systems/evidence-db/src/canonical_evidence/`, `project_history/`, `development_trace/`, `factory.rs` |
| Report preparation and raw-evidence access | `apps/ody-bootstrap/src/project_report_entrypoint/`; runtime `project_cycle_catalog_reader/` and `project_report_runtime.rs` |
| HTML rendering | `systems/report-frontend/src/renderer/`, `systems/report-frontend/web/` |

Canonical, history, raw trace, publication files, and association state are separate durable resources. Preserve commit order, exact readback, and idempotent replay; never treat them as an implicit single transaction or rerun uncertain execution because a later receipt failed.

The read exception for installed Codex skills uses the actual `SKILL.md` at a registered location and the resolved package boundary. It covers only documents, references, and metadata within that skill, not escaping symlinks, writes, execution, redirects, or search options that follow external links. A symlink for the registered skill folder itself and ordinary searches inside the product retain their existing boundaries.

The exact cargo entry point under host CARGO_HOME or HOME/.cargo/bin is classified as an execution tool, while command-name/argument effects and current actor/Stage authority remain checked. Do not extend the exception to direct rustup calls, arbitrary aliases, or ordinary file reads/writes. Python's valueless leading `-B` before `-c` identifies the same inline command; `-c` after a module, script, or `--` does not open a data exception. Preserve actual-path, cwd, and executable checks.

New Stage 5/7 code-change instructions use `XAVI_STAGE_CODE_CHANGE_SET_CONTRACT_V3`. The current delegate uses the exact capture/seal argv in the actual instruction. Before the first edit, the program retains actual bytes or absence for explicitly selected ProjectRoot-relative files. It computes hashes, change kinds, and full diffs from the first before and actual after, storing state-neutral `CodeChangeEvidence` records. The AI supplies per-file reasons and a short stored reference, not transcribed file bodies or hunks. Repeated capture and same-attempt follow-ups never replace the first before.

Stored instructions select V1/V2/V3 decoding; acceptance, diagnostics, replay, and reporting resolve the same evidence. Validate initial-return binding versus actual follow-up Pre linkage, exact source/hash/order, cycle/attempt, and a seal preceding the return. A later seal does not change an earlier return's cutoff. `code-evidence read` supplies inventory, reasons, and hashes; `--path` supplies actual hunks. Reference formatting or matching hashes do not replace substantive review. Do not infer missing before evidence or authorship of concurrent external edits from the current worktree.

Preserve historical V1/V2 instructions, returns, hashes, and replay. Retain per-file inventory and binary/line-representation limitations; new V3 does not omit diffs because of text size. Stage9 input avoids duplicating snapshot bytes and retains the existing V4 summary contract; the final manifest and progress reads consume the same stored evidence.

Historical omissions may be supplemented separately with `report supplement-code` for a terminal job cycle during unbound Ody maintenance. Validate actual bytes against the exact original return's before/after hashes, atomically add a complete file, and reject overwriting it with different content. Revalidate on read and display actual deleted/added lines separately. Preserve the original limitation, return, judgment, and immutable publication; a missing or mismatched supplement is not republication or success evidence.

The reporter supplies derived explanations. Structured file changes, review findings, verification matrices, exact source references, and original evidence remain independently accessible. A publication, server readiness, HTTP response, and successful browser rendering are different claims. Provider token totals are separately observed read-only information and do not control publication or closure.

Common verification instructions retain first-required-failure stopping, FAIL/UNRUN, permissions, evidence, live review, EOF handling and the prohibition on time expiry. Only when approved work includes browser verification, read `skills/ody_skills/references/browser-verification.md` under BootstrapRoot for preparation, driver, target, capture and connection details. Align automatic instructions with required Test starter reading, and leave stored instructions, hashes and replay materials unchanged.

Translation inputs connect unchanged or partially translated gaps in English Rust candidates to their originals and all usage contexts, as well as collecting changed text. Per-file overrides match whole strings, but common-dictionary fallback uses substring replacement; therefore `preserved` and per-language `null` still require final-language validation. Preserve exact Korean machine contracts, source evidence or fixtures only with `literal_preservations` reasons bound to all usage contexts in `en.preserved.json`, retaining the entire original literal. Re-review exceptions when text or context changes; exempt neither whole files nor everything following a test declaration. Use `render_source` for both gap detection and generation. Retain `validate_outputs` Rust-structure/final-English-literal checks and `check_frontend.cjs` JavaScript structure/language checks during response application, review/resume and prepublication reads of saved candidates. `validate_outputs` passes the actually selected languages to `check_frontend.cjs`, including single-language publication and retries. `check_changed_outputs` runs a release build and `cargo test --locked --workspace` for candidates with changed Rust build inputs. Changes to `review_release.py` require fresh Rust checks even when candidate output is unchanged. Store per-command results for isolated candidates and block readiness at the first failure; reuse only eligible unchanged candidates and exclude the actual product `project/` from the workspace. Passing checks alone proves neither the semantic validity of preservation nor actual notice acceptance on another computer.

Known structural limits remain: project-name authority is not unified across every manual/automatic path; provider-neutral integration is incomplete; some outer adapters instantiate concrete DB factories; some presentation types retain technical and historical naming. These observations do not authorize a refactor. Before changes, read [protected behavior](05_read_before_path_that.md) and register the relevant Case.
