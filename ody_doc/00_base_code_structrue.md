# Ody architecture and ownership

**Purpose and use:** Map current Ody code structure, data authority, caller/consumer relationships and change locations. Read the basic structure at startup and relevant details before changes; update it when actual structure changes. Document 01 owns goals, 02/03/history own incidents and execution results, and 05 owns protective conditions.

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

The AI decides meaning, scope, and acceptance. Ody validates deterministic contracts and records the actual submitted/observed facts. A stored observation does not grant execution authority. Raw source evidence remains authoritative over derived prose and HTML. Stored agent statements and judgments establish what was submitted, distinct from actual tool observations, check results and formal acceptance. Matching originals, hashes and lineage establishes identity and integrity, not the correctness of a judgment.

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

## Details to read when relevant

Read only the basic structure above at startup. Read the relevant sections below for the affected change; [05](05_read_before_path_that.md) owns protective purposes and conditions.

### Data authority and operation

Each job cycle's canonical database preserves append-only sources, actions, before/after states, and hashes; replay derives current state. Project History preserves durable ordering of projects, sessions, job cycles, segments, publications, and terminal events, with exact links. Raw trace stores actual observations and source/call relationships without becoming stage-transition authority. Saved short-term-memory files are aids, not a replacement for canonical state or real returns.

One session may participate in multiple job cycles; one job cycle may span sessions. A segment represents an actual handoff, not a new user task. Use durable sequence and exact record links, not timestamps/folder names, to establish order. Preserve original session/turn identity on replay and attribute late results to their original attempts.

The normal flow is user input → prompt hook/admission and actual project starter consumption → canonical request/current operation → explicit root plan/judgment → protected commands → Stage 4–9 delegation and actual return review → report publication → required project documentation closeout → Stage 10 FinalClose/frozen delivery → actual root Stop → History kind 7/8 binding → automatic detachment. No extra end marker is required. Under the [fatal-error exception](01_full_implementation_plan.md), the actual current formal root Stop preserves unfinished work and failure evidence through failure termination, required project closeout, History binding and detachment. These remain distinct events and receipts; ordinary waits, recoverable errors and timeout alone do not authorize abandonment.

Initial installation creates user-local `.xavi/` state and `.codex/` hook configuration. They are not source assets. The legacy storage/gate names remain compatibility contracts. `start.command` checks required tools, source files, and output paths, then runs `cargo build --release --locked` on the user's computer before using the existing setup-plan/setup/status paths. Users must prepare Rust 1.88 or later and required OS tools, including a C compiler. The launcher does not supply or automatically install prebuilt executables or toolchains. A failed build leaves installation settings unchanged; the launcher does not import the publisher's identity or DB. Installation receipts, stable gates, payload updates, and actual host loading are different boundaries.

The recipient-facing root `ody` is an updater built with the Python standard library. By default, `./ody update` updates only Ody source and package configuration, preserving the entire project and Ody Markdown documents. Only explicit `-project_doc` or `-ody_doc` options reset their selected default documents to barebone templates after backup. The updater owns official same-language remote and manifest validation, selected-file application, private backups, interruption recovery, and formal payload refresh for an existing installation. It does not call an AI model, perform first installation, or initialize a project. Follow [05-16](05_read_before_path_that.md#guard-05-16-update) for selection boundaries and safeguards, and [release privacy screening](05_read_before_path_that.md#guard-05-16-privacy) for value-redacted checks and publication blocking.

Skills and MCP use Codex's native extensions. [skills/link.py](../skills/link.py) links folders containing `skills/<name>/SKILL.md` into standard `.agents/skills/<name>` entries, preserving existing entries and shared-directory links. `start.command` runs it after a successful build. Personal skills, MCP configuration and credentials are excluded from public releases and preserved during updates. See [skill setup](../skills/README.md) and [ody-job-cycle](../skills/ody_skills/SKILL.md). There is no separate loader or registry. Root [starter](../starter.md#documentation-and-startup) and [ender](../ender.md) directly own mandatory Ody startup/closeout; [ody-maintenance-docs](../skills/ody-maintenance-docs/SKILL.md) owns detailed Case cleanup, archival, plan consolidation and reference repair, not product documentation.

During a job cycle, Ody documents are read-only except for the current root's additive, existing-content-preserving problem patches to `ody_doc/03_defects_and_cases.md`. Existing Case edits/deletions/status changes, other Ody documents, history, separate plans, mixed paths and aliases are not exceptions.

`apps/ody-bootstrap/src/codex_hook_entrypoint/project_documents/` connects the product’s nine documents. It delivers starter and cycle-specific consumption receipts at entry, and ender/update confirmation bound to the original intent, owner and input lineage at closeout. `requests` collects per-input closeout/follow-up judgments; `context_delivery` manages delivery receipts at the same reading boundary. The orchestrator judges and updates document contents. FinalClose, Stop, History, detachment and subsequent request delivery remain separate processing after document closeout. [05-19](05_read_before_path_that.md#guard-05-19) owns the conditions for authority, current hashes, redelivery, lost documents and pending requests.

Both normal mode and job cycle mode permit reading stored originals for current, historical and terminal job cycles from Ody DBs in their original locations. Agents may not directly write DBs or sidecars; Ody's formal storage/admission paths own ledger changes. Reading neither resumes a terminal job cycle nor grants current stage or actor execution authority.

`project_shell_command_prefix` is for project program commands. Read common documents, instructions and evidence using supplied absolute paths. Submit official Ody control/capture/seal as standalone commands using the supplied executable/argv. Use actionable `argv`/`argv_bindings` directly; do not confuse them with the full view's separate `inline_input`. Reuse prompt-reference paths, hashes and lengths directly from tool result objects.

The supplied current executable's `assist` commands only select, page, assemble and format-check already-observed JSON. Read [assistance](../skills/ody_skills/references/assistance.md) and [verification selection](../skills/ody_skills/references/verification-selection.md) when relevant. They replace neither semantic judgment, execution approval nor ledger writes. A large hook response's `output read` restores that call's exact Ody response bound to its workspace, session, agent and hashes; it grants no arbitrary temporary-path access and does not replace fresh state queries.

See [tools](../systems/README.md) for code, instructions and state locations. Explicitly enabled Codex public-reset reporting queries at most once per hour during actual root activity, appending one line to `systemMessage` while retaining existing controls, model context and display. It performs no inactive-time queries, resident monitoring or scheduled model calls.

### Change locations and direct consumers

| Change area | Direct source |
| --- | --- |
| Current operations and permitted choices | `systems/work-cycle/application/src/services/next_operation_service.rs` and its directory; `apps/ody-bootstrap/src/next_operation_renderer.rs` |
| Per-check evidence and selective execution | `systems/work-cycle/application/src/services/selective_verification.rs` and `selective_verification/managed.rs`. Validate complete inventory, current approval, direct PASS, change review, later FAIL and execution order, applying the same reuse conditions to Adopt/Execute. Dispatch, current views, judgment/replay and Stage9/HTML consume the same evidence. ReturnProof can block reuse but cannot authorize PASS adoption. See [selective verification and product-verifier integration](verification-reuse.md). |
| Actual verification inputs, execution and returns | `systems/project-system/src/verification_inputs.rs` captures actual dependencies; `apps/ody-bootstrap/src/verification_entrypoint.rs` composes prepare/run/status/result/review-inputs. `selective_verification/managed/execution.rs` validates execution decisions and `VerificationExecution` receipts in the existing canonical DB. Application/domain neither reads files nor starts processes. |
| Input review during an assignment | `selective_verification/managed/input_review.rs` binds the current root, original injection and exact UserBoundary sources through `VerificationInputReview`. Current judgments review new input; historical acceptance validates the prefix immediately before its original judgment. See the [input-review contract](verification-reuse.md#input-review-and-confirmed-no-commit). |
| Shared hook observations | `HookReadPhase` shares a validated immutable snapshot only within an explicit observation interval of one request. Discard it at control routing, root attachment or selection changes; preserve independent raw-closeout, association, admission and execution-time head checks. |
| Legacy/selective-v1 result assembly | `verification result --input-json` and `selective_verification/result.rs` assemble returns from stored injection, strict observations and actual declared-file bytes. They do not execute checks, append canonical records or modify logs; v2 uses actual execution receipts. See [inputs and limitations](verification-reuse.md#result-assembly). |
| Formal attachment of a parent recovery turn | Compare public host lineage, an actual PreToolUse/Stop, the prior formal root and the current head after locking; store and revalidate state-neutral `RootTurnRecovery`. Actual user input and job-cycle-wide document closeout intent take precedence. Attachment is not resumed execution, return review or completion. See [05-03](05_read_before_path_that.md#guard-05-03). |
| Formal instructions/returns/recovery | `systems/work-cycle/domain/src/canonical_delegation.rs`, `canonical_interruption.rs`, `canonical_recovery/`; application delegation/recovery services |
| Hooks, authority, scope, and actual notices | `systems/project-system/src/codex_hook.rs`, `codex_hook/`; `apps/ody-bootstrap/src/codex_hook_entrypoint.rs` and its directory |
| Progress reports and formal delegated waits | `activity_trace/progress_report.rs`, `delegation_control::wait_input`; distinguish new canonical state, undelivered actual results and confirmed actual Post consumption under [05-09](05_read_before_path_that.md#guard-05-09). |
| Local installation and updates | `start.command`, recipient-facing `ody`, `distribution/preserve.py`, `systems/project-system/src/project_codex_hooks.rs` |
| Evidence and durable history | `systems/evidence-db/src/canonical_evidence/`, `project_history/`, `development_trace/`, `factory.rs` |
| Report preparation and raw-evidence access | `apps/ody-bootstrap/src/project_report_entrypoint/`; runtime `project_cycle_catalog_reader/` and `project_report_runtime.rs` |
| HTML rendering | `systems/report-frontend/src/renderer/`, `systems/report-frontend/web/` |

Canonical, history, raw trace, publication files, and association state are separate durable resources. Preserve commit order, exact readback, and idempotent replay; never treat them as an implicit single transaction or rerun uncertain execution because a later receipt failed.

`systems/project-system/src/codex_hook/workspace_scope.rs` and `codex_hook/product_effect.rs` classify read/execution effects for common documents, registered skills and tool paths. They consume the host’s actual cwd, argv and paths alongside the app layer’s current actor/Stage authority. [05-05](05_read_before_path_that.md#guard-05-05) owns exact skill-package, cargo-entry-point, Python-argument and redirect exceptions and rejection boundaries.

Code-change evidence flows through capture/seal entry points in `apps/ody-bootstrap/src/code_evidence_entrypoint.rs` and `systems/work-cycle/application/src/services/code_change_evidence.rs`. The program compares the first before with the actual after and stores `CodeChangeEvidence`; the worker returns reasons and a stored reference. Acceptance, diagnostics, replay and reports consume the stored instruction’s version and the same evidence, with raw diffs available through `code-evidence read`. [05-11](05_read_before_path_that.md#guard-05-11) and [05-15](05_read_before_path_that.md#guard-05-15) own first-original, attempt, return-cutoff, storage-format and historical-supplementation protections. [Code](sub_agent/code/starter.md) and [Correction](sub_agent/correction/starter.md) own the worker sequence.

The reporter supplies derived explanations. Structured file changes, review findings, verification matrices, exact source references, and original evidence remain independently accessible. A publication, server readiness, HTTP response, and successful browser rendering are different claims. Provider token totals are separately observed read-only information and do not control publication or closure.

Generated verification instructions and the required [Test starter](sub_agent/test/starter.md) deliver the common execution contract and link browser details only for approved browser checks. [05-10](05_read_before_path_that.md#guard-05-10) owns common/conditional input and stored-instruction compatibility protections.

Release preparation connects public scope/document correspondence in `distribution/source-policy.json`, input freezing/review/candidate storage in `review_release.py`, translation requests in `review_ai.py`, and source comparison/path transformation/generation in `editions.py`. `review_release.make_payload` uses `document_test_references` to connect expectations in tests that directly read a changed document with its source and both localized bodies. When the actual host input limit is exceeded, `review_ai.review_packets` splits requests while keeping each source and its Korean/English counterparts together. `update_checks.py` performs an actual update from the previous publication to the candidate, then freezes the updater and checks future manifest additions, renames and deletions while preserving user data. The recipient `ody` determines update ownership from the manifest and protected boundaries instead of a filename list. Actual source/language assets and `render_source` output feed candidate checks, resume and prepublication rereads. Public source remains separate from user state. [05-16](05_read_before_path_that.md#guard-05-16) owns original preservation, translation, candidate reuse, automated-check and publication protections; the development repository’s `distribution/README.md` owns publisher operations.

Known structural limits remain: project-name authority is not unified across every manual/automatic path; provider-neutral integration is incomplete; some outer adapters instantiate concrete DB factories; some presentation types retain technical and historical naming. These observations do not authorize a refactor. Before changes, read [protected behavior](05_read_before_path_that.md) and register the relevant Case.
