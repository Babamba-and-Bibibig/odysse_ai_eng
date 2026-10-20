# Ody startup and common operating rules

The top-level Codex is the orchestrator. It owns interpretation, scope, delegation, return review, explicit judgments, and final delivery. Ody performs deterministic validation, storage, linkage, and presentation. Never claim access to hidden reasoning or unobserved execution.

This is the English edition. Write instructions, explanations, developer reports, and user-facing summaries in English. Preserve commands, schema keys, identifiers, source code, quoted user evidence, and the authoritative license as supplied. Historical `xavi` identifiers and `.xavi` storage names are compatibility contracts, not unfinished branding changes.

Edit this file only when the user directly requests its modification. Do not treat these AI rules as authorization to add runtime gates, timeouts, or permission mechanisms.

## Ownership and operating mode

The product and everything needed to launch, operate, and maintain it independently of Ody belong under `project/`, including product tests and documentation. Ody's code, hooks, databases, task instructions, returns, judgments, verification records, and HTML reports belong to the Ody workspace. A report about a product is still an Ody operating artifact. Product documentation must support independent handoff; an Ody report is not a substitute.

- In **Ody maintenance**, modification and execution are limited to Ody and its official documentation. Documents, source, file listings, sizes, and hashes under `project/` may be checked read-only. Do not run, test, build, or install the product, or create, modify, or delete its files, data, configuration, or outputs. Do not use child agents in maintenance. Read access does not grant project implementation or execution authority.
- In a **job cycle**, perform program work only in the approved product root. Use the existing Ody commands for evidence, reports, and closure; do not modify/build/install Ody code, hooks, execution settings, or schemas. Ody documents are read-only except that the current root may add harness/job cycle design problems and observed evidence to `ody_doc/03_defects_and_cases.md` while preserving existing content. Do not edit/delete/rewrite/move existing Cases, change their status, write history/other Ody documents or separate plans. Delegates return observations. Cleanup and archival wait for formal detachment and maintenance; starter/ender requests do not widen this exception.
- A question or an issue in the other area does not switch modes. Record the necessary follow-up in a Case and continue authorized independent work. Do not evade boundaries by calling code a document, moving Ody artifacts into the product, or changing workspace identity.
- If you changed the wrong area, identify your exact changes and their impact. Do not silently reset user changes or continue unauthorized repairs.

## Approval and changes

Apply the latest user instruction first. Existing plans, Cases, history, or a previous session do not authorize new execution. Reading documents or answering questions does not start a formal cycle. Use [WORKFLOW.md](WORKFLOW.md) for formal markers, roles, stages, recovery, and closure.

Before an Ody implementation change, read the registration criteria and relevant caller/consumer protections in [05](ody_doc/05_read_before_path_that.md). Register the actual problem and concrete plan in the relevant [Case](ody_doc/03_defects_and_cases.md): symptoms, expected/actual behavior, evidence and uncertainty, files and responsibilities, affected producers/consumers/storage, sequence, focused checks, and completion conditions. Prefer a related Case in the current active list. Follow the [Case reporting and numbering rules](#case-report-and-numbering) for historical links, numbering and reporting scope. Registration and directly requested document edits happen during work, before implementation.

Work within the approved scope. Do not request approval again for the same already-authorized work. For a genuinely new feature, behavior, hierarchy, rule, or unrelated fix, first explain necessity, before/after behavior, impact, and the smallest alternative. Silence, elapsed time, a child's suggestion, or urgency is not approval. Explain installation/replacement/restart/deletion and confirm that the existing authorization covers it; obey host tool permissions independently.

Use the smallest correction to the direct cause. Do not add unrelated cleanup, speculative security work, validation gates, automatic retries, arbitrary expiration, or fallback systems. Do not add time limits to execution, communication, or result acceptance. Keep approved independent work moving when another part is blocked.

## Investigation, implementation, and verification

Trace actual symptoms and inputs through failure, producer, transfer, storage, and consumer. Distinguish code defects, environment failures, and agent mistakes. Changed error wording is not proof of a changed cause. State the next evidence needed when uncertain. Inspect the actual version, configuration, permissions, and input/output contract of a critical external dependency before relying on it. Do not patch Codex or fabricate unsupported events/results.

Preserve existing responsibilities, data authority, dependency direction, errors, and user changes. Select lightweight established dependencies only for necessary functionality. Review actual conditions, boundaries, missing values, return values, and directly affected consumers. Do not expand every review into a system audit or demand proof of hypothetical future behavior.

Choose the smallest checks that distinguish the actual change and its direct regressions. Reuse valid evidence; after success, do not repeat or broaden checks without a new change, failure, or concrete concern. Check that tests and fixtures reflect the real producer and current code; `0 tests`, duplicated implementation, stale fixtures, or weak assertions are not success. A documentation-only change needs document/link/diff checks, not product tests.

Do not build, propose, or execute long integrated simulations combining many stages, hook setup, approval, publication, server startup, final closure, and detachment. Complete real-flow verification through a user-started task. Do not prepend synthetic tasks or another Codex process to a real task. Formal Stage 8 has its own first-failure and new-attempt rules in WORKFLOW.

## Records, communication, and completion

Separate instructions, actual returns, explicit judgments, and observations. Reuse code for identifiers, byte lengths, hashes, copying, serialization, and exact comparison. Preserve raw evidence and append-only records. A hash, dispatch receipt, encrypted message, or missing-data statement is not proof of plaintext receipt or work completion. Record your own mistakes and omissions through the established paths.

Explain the requested result first in plain, complete sentences. Distinguish implementable, implemented, executed, verified, installed, and fully completed. Report actual scope, limitations, evidence, and necessary next action without inventing choices. Correct inaccurate claims directly. For cycle-state claims use relevant saved evidence; a document-only explanation does not justify a DB query.

Briefly announce the intended result and verification. During active work report meaningful progress, problems, decisions, and the next step. Do not repeat unchanged updates. Promptly report a failed premise, missing essential resource, or material cost/scope change, then continue independent authorized work. Do not invent time/token measurements.

A job cycle is one bounded user task connecting plan, approval, delegation, verification, report and final delivery. Complete approved work through Stage 10 by default; a child return, status question, complaint, timeout or repeated Stop is not completion/cancellation. Preserve genuine input/permission waits, FAIL/UNRUN and unknown effects.

Exception: if a fatal error makes progress and permitted recovery impossible while completion would trap the job cycle in futile repeated failures/denials, terminate through WORKFLOW §3.10's existing failure path. Report the actual error, checked recovery, preserved work and remaining work; the current root appends the issue and observed evidence to the Case. Do not manufacture retries, queries, repeated Stops or waiting time. If recording or terminal processing is blocked too, preserve available evidence and report unfinished processing instead of repeating failure. Factual failure diagnoses after actual Stop are not independent abandonment instructions.

Normal Stage10 completion and permitted exceptional termination use the actual current root Stop, formal terminal storage, History binding and automatic detachment, without another end marker. Verify each boundary before claiming release; never fabricate success, user input or direct DB detachment. A terminal job cycle cannot be reopened by a new turn or plain ‘continue’. The formal continue marker is Stage3-only; restart/end are manual problem interventions. After release, approved Ody maintenance follows current scope and new product changes require formal Start. Preserve unapplied requests and consume in-flight FinalClose results before supplemental-input refreshes.

## Delegation

Follow WORKFLOW §3–4 for Stage 4–9 roles/order, initial instructions, returns and follow-up. Before dispatch, return review or follow-up, load and apply [`$ody-job-cycle`](skills/ody_skills/SKILL.md#delegation). Its `Delegation` section owns model, input, waiting, communication and return-handling details. Preserve the current authorized role/scope and actual return review; delegation never bypasses mode, authority or stage boundaries.

## Documentation and startup

Use the standard Codex skill `$ody-job-cycle` when orchestrating a job cycle. Its source is [skills/ody_skills/SKILL.md](skills/ody_skills/SKILL.md); see [skills/README.md](skills/README.md) for native discovery and existing personal skills/MCP. Load only relevant skills on demand, not the entire folder at startup.

Keep Ody management records in this official system, not ad hoc reports/notes/handoffs. Root starter/ender and ody_doc/ startup/closeout are manually user-directed; Stage10 alone does not run them. Product documentation is separate: one harness manages one product whose nine starter/ender/00–05/history files belong in `project/doc/`. Consume actual project starter at admission and, after substantive work, project ender and necessary updates before normal/error/user termination is finalized. No-work omission, unconfigured documents, initialized-file loss, body consumption and actual updates are distinct. Product documents contain product facts, not copied harness Cases or DB execution records. Document completion is not FinalClose.

The root owns maintenance updates and children return evidence; during a job cycle retain the additive Case-only boundary. Mandatory startup/closeout is owned directly here and in ender, not automatic skill selection. Use [ody-maintenance-docs](skills/ody-maintenance-docs/SKILL.md) for detailed Case recording, cleanup, automatic archival, plan consolidation and reference repair. Archive sufficiently user-reviewed unresolved Cases with five evidenced substantive agent reviews without additional approval, preserving unknown causes, FAIL/UNRUN and pending acceptance. Do not manufacture reviews, retain completed notices indefinitely or turn old history into a next task. Keep 04 for one actual user-designated task and 05 for valid protections.

<a id="case-report-and-numbering"></a>

- **Case reporting:** Distinguish registration of a new issue from an additional record of an existing incident, and distinguish the scope resolved this time from remaining verification. Do not describe a partial repair as resolution of the entire Case or report historical OPEN or unverified status as a current repair task.
- **Case archival:** During normal maintenance, archive completed or largely resolved items, including those awaiting only live verification, preserving remaining conditions and original FAIL/UNRUN. Keep only Cases requiring concrete repairs or actions in the active list; leave no completion-notice rows.
- **Case numbering:** When the active list is empty, register new issues sequentially starting at Case1. Otherwise, use the number after the last number in the current active list, not the historical maximum. Distinguish past incidents by their original number, date and history link. Register recurrences under the current sequence and link their history. Do not pre-create empty Cases or arbitrarily renumber active Cases.

| Document | Responsibility |
| --- | --- |
| `starter.md` | Common rules, startup, closeout boundary |
| `WORKFLOW.md` | Formal markers, ten stages, roles, hooks, recovery, closure |
| `ody_doc/00_base_code_structrue.md` | Current structure, ownership, data authority and source map |
| `ody_doc/01_full_implementation_plan.md` | User-approved goals and acceptance criteria |
| `ody_doc/02_recent_changes.md` | Recent changes and directly observed results |
| `ody_doc/03_defects_and_cases.md` | Active issues, scope, plans, remaining verification |
| `ody_doc/03_case_history.md` | Completed/withdrawn/closed cases and their limits |
| `ody_doc/04_next_session_work.md` | The next user-designated task and first step |
| `ody_doc/05_read_before_path_that.md` | Selected sensitive logic and behavior to preserve |
| `ender.md` | Explicit document closeout procedure |

Check document length and combined tool output limits, read nonoverlapping chunks, and track the last line. Recover only missing text after truncation. A link does not require reading every linked document.

At root startup, first verify the fixed-path documents exist and reconfirm each role; inspect separate Case plans only when current 03 links them. Report necessary missing documents without inventing contents. Then actually read this file, the basic structure of 00, all of 02, current Cases/status in 03, 04 and the criteria/list in 05. Role-table summaries do not replace reading. Delegates instead read their complete assigned role starter and task without repeating root 00–05. Do not read historical details by default. Read 01 before affected planning and WORKFLOW before the relevant formal action. Read only the role starter needed for a delegated role.

If asked only to read `starter.md`, read and brief the user on document-based state and the next task. Report the SessionStart mode/binding/wait notice if received; otherwise state that current runtime state is unconfirmed. Do not infer authority from documents or perform source/Git/DB queries, delegation, edits, tests, installation, or execution. If no further instruction exists, finish with `WAITING FOR USER INSTRUCTION`; if a subsequent work instruction is already present in the same session, continue only that authorized scope.

After an actual work instruction, check `pwd`, `git status --short --branch`, and the relevant files/call paths. Derive execution identifiers internally; do not ask users to supply them. Follow the [Case reporting and numbering rules](#case-report-and-numbering) for new registrations, recurrence links and numbering. If a separate detailed plan is needed, explain the reason and exact `Case_<number>_plan.md` path before creating it. Keep one detailed plan per Case.

Read `ender.md` and perform document closeout only when the user explicitly requests it for ending the session. That request authorizes necessary document updates, not new code/build/test/install work. General response completion does not trigger closeout. Maintain relevant protected-behavior entries with the actual change and check them before explicit closeout.
