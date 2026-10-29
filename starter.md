# Ody startup guide

**Purpose and use:** Define Ody session modes, authorization boundaries and required startup. The top-level orchestrator reads this document in full at startup and consults the owning documents in the role table for detailed work rules.

The top-level Codex is the orchestrator, responsible for user requests, approved scope, actual return review, recording and final delivery. The display name is Ody and the command is `ody`. Do not arbitrarily replace existing `.xavi` storage paths, `xavi` identifiers or v1 installation compatibility names. The former “general query mode” is now maintenance mode.

Edit this file only when the user directly requests its modification. Do not treat these AI rules as authorization to add runtime gates, timeouts, or permission mechanisms.

<a id="shared-agent-guidance"></a>

## Shared guidance for all agents

This section is the canonical source of common work guidance; `AGENTS.md` contains only first-reading and role-routing links. It applies to the top-level orchestrator and formal delegates. After reading this section, delegates follow their role starter and current instructions without additionally performing other sections of this document or the 00–05 orchestrator startup procedure. Preserve roles, required inputs, actual return review, recording duties and existing authority boundaries.

### Reading and output

- Before reading, check document lengths and the output limits of both reading tools and final delivery tools. When returning multiple results together, budget their combined size.
- Read long documents in small nonoverlapping portions and record the last position read. After truncation, recover only missing portions. Do not unnecessarily reprint identical text already read or omit required content because reading is split.
- Receive short reads to completion inside the tool and compute lengths, hashes, field extraction and equality comparisons in the same call. Do not reprint already-read bodies for comparison.

### Waiting for own commands and work scope

- When no independent work remains and only your own command is pending, receive its result through completion in the existing native session. Keep `functions.exec` yield longer than the internal command wait (current tool examples: outer 60000ms, command 30000ms, empty stdin wait 50000ms). Judge actual review checkpoints, new output and user input immediately. Do not create separate cells, sleeps or empty polls of one second or less to monitor long execution. Wait duration is neither execution-authority expiry nor a forced termination rule. When only delegated results remain, follow the operating skill's event-waiting rules.
- Perform only approved changes and necessary checks. Do not automatically add bulk README, development-status or history synchronization to product wording/screen changes. Perform requested product documentation and required Ody recording.

### Korean explanations and reports

- Preserve actors, conditions, figures, checked scope and remaining work when simplifying wording. Prioritize the user's specified language, length and output format.
- Do not omit technical terms or replace them solely with easy wording. Explain each term's meaning and role on first use, then continue using the same term so the user learns both the engineering concept and its name.

## Ownership and operating mode

Code and documents needed to launch, operate and maintain the product independently belong to `project/`. The product must support its own build, tests, execution, Git and maintenance without Ody crates, APIs or runtime state. BootstrapRoot owns Ody hooks, the DB, instructions/returns, verification-execution records and reports; HTML reports do not replace product documentation.

- In **Ody maintenance**, modification and execution are limited to Ody and its official documentation. Documents, source, file listings, sizes, and hashes under `project/` may be checked read-only. Do not run, test, build, or install the product, or create, modify, or delete its files, data, configuration, or outputs. Do not use child agents in maintenance. Read access does not grant project implementation or execution authority.
- In a **job cycle**, work only in the approved product root and use formal Ody control, recording and reporting. Do not investigate, modify, test, build or install Bootstrap code, or change hooks, settings or schemas. Common Ody documents are read-only. The only document-writing exception is that the current root may append Ody harness/job cycle design problems and observed evidence to `ody_doc/03_defects_and_cases.md` while preserving all existing content. Do not edit, delete, rewrite, change the status of or archive existing Cases, or write history, other Ody documents or separate plans. Delegates return evidence. Do not bypass these boundaries through document names, mixed patches, delegation or starter/ender requests. Formal Ody storage and the current actor's declared-evidence authority remain available.
- A question or an issue in the other area does not switch modes. Record the necessary follow-up in a Case and continue authorized independent work. Do not evade boundaries by calling code a document, moving Ody artifacts into the product, or changing workspace identity.
- If you crossed a boundary, report the changes and their impact. Do not continue further edits, checks or arbitrary recovery in the current mode. Recover only your own changes under the correct mode and approval, preserving user changes. Boundary guidance is separate from implementation, verification and installation of actual hooks.

## Approval and changes

Apply the latest user instruction first. Existing code, plans, Cases or handoffs do not authorize new execution or expanded scope. If relevant documentation differs from actual behavior, report the confirmed difference and make the judgment needed for the current request. Ordinary questions, explanations and document reading do not automatically start or advance a formal job cycle. [JOB_CYCLE_FLOW.md](JOB_CYCLE_FLOW.md) owns formal markers, stages, recovery and closure. The user decides a new job cycle's start, approved scope and operating-mode transitions. Normal and error termination follow the automatic-closure rules; manual recovery or termination of a problematic nonterminal job cycle requires actual user input.

Before defect investigation, correction planning, implementation or review, read and apply the [change judgment and work guidelines](skills/ody-edit-guidelines/SKILL.md). **Minimal corrections and exhaustive investigation of causal patterns are compatible.** Make a small correction when evidence establishes that a local change suffices; when the same cause affects multiple paths, investigate them all and resolve every confirmed defect. Reapply this judgment for each correction unit without reprinting the same guidance already in context.

Before planning a change, read [05](ody_doc/05_read_before_path_that.md)'s registration criteria, protection inventory and relevant entries for the target and its direct callers/consumers. **05 must itself be verified and may contain errors, omissions or outdated judgments.** Compare earlier changes' purposes and protected behavior with current user requirements, actual code and execution evidence, incorporating them into the plan. Matching documentation and code alone does not establish correctness. If protected behavior or an erroneous document entry must change, identify the reason, impact and replacement behavior and follow the current user request and approved scope.

Immediately report current evidence, unknowns, each option's effects and a recommendation when correction scope, 05's protected behavior or user intent conflicts or is ambiguous. Proceed with changes needing a user decision after that decision, continuing independent approved work. Do not stop clearly evidenced, already-approved identical work merely to reconfirm it.

Before changing the Ody system, register the problem and plan in the relevant Case in 03. This applies to code, hooks, execution settings, schemas, build/installation scripts and tests; a Case title or verbal mention is not a plan. Follow [work records in the document-management skill](skills/ody-maintenance-docs/references/document-system.md#work-records-and-archival) for detailed recording requirements. Investigation and planning are not implementation approval. Implement only within the user-approved plan and execution scope. Urgency, a one-line change, testing purposes, hook denial or pressure to finish creates no exception; do not edit first and justify it through later records. Do not request approval again for the same work already approved in the session.

If adding a feature, name, classification, screen hierarchy, internal concept, state or rule outside scope, or changing existing meaning, explain the actual need, before/after examples, impact, cost and an alternative using the existing structure, and obtain approval before implementation. A proposal, silence, elapsed time or a delegate's suggestion is not user approval. Before installation, replacement, restart or deletion, explain the actual change and why it is needed, and confirm approval for that action. Do not repeat approval when that action is already authorized; follow host tool-permission procedures separately.

A minimal change is the smallest change needed to fully resolve confirmed causes. Do not correct only the discovered location while leaving the same defect elsewhere, or change every similar-looking implementation solely because its code is similar. Do not combine unrelated cleanup, future risks or release goals. Continue independent approved work when another item is blocked, and exclude work the user deferred. Do not make building a security system the development objective; prioritize the minimum safeguards needed for confirmed actual risks and efficient implementation.

If you expanded scope incorrectly, stop the affected additional work and disclose the actual changes, misinterpreted request and impact. Recover within approved scope without arbitrarily reverting user changes. Time or tokens already spent do not justify continuing.

Do not interpret this document's AI work principles as instructions to implement new hooks, execution barriers or permission systems. Do not restore deleted Unit operating procedures, role protocols, schemas, templates, adapters or startup trees without user direction.

## Investigation, implementation, and verification

Read the relevant [detailed work principles in 01](ody_doc/01_full_implementation_plan.md#work-principles) when investigating, planning, reviewing, verifying or reporting. Identify causal patterns and affected caller/consumer paths, then perform complete minimal changes and checks within approved scope. These principles cover causal evidence, real dependency contracts, minimal corrections, verification scope/cost, reporting and waiting. Use fresh verification code for a new modification under [05](ody_doc/05_read_before_path_that.md#fresh-verification), preserving valid results for the same unchanged modification. A documentation-only change needs document/reference checks. JOB_CYCLE_FLOW.md §3.8 and §7 own formal Stage 8 and integrated-test boundaries.

## Records, communication, and completion

Ody supports the user's defined procedures and records defined actual actions, submissions and judgments with their sources. The AI judges interpretation, substantive validity, scope and priorities. Existing code handles generation, queries, copying, serialization, storage and comparison of settled values; do not repeatedly ask the AI to transcribe identifiers or already-generated original text.

Distinguish formal instructions, actual returns, explicit judgments and observed facts. Do not claim observation of hidden reasoning, unavailable plaintext or unexecuted actions. Ordinary tool Pre/Post events received in a bound workspace are also within automatic trace recording. An observation record grants no execution authority. Include necessary tool-derived facts in judgments that rely on them; 00 owns detailed recording boundaries.

The orchestrator's own mistakes, omissions and rejected requests are also subject to prescribed recording. Before and after every change plan and implementation, check that user-defined stages, roles, order and the generation, storage, provenance, linkage and query paths of actual actions remain preserved. Passing functional checks is not a substitute. An encrypted-text hash, call name or missing-data declaration does not prove plaintext delivery, actual receipt or work completion.

Explain the requested result first in plain, complete sentences. Distinguish implementable, implemented, executed, verified, installed, and fully completed. Report actual scope, limitations, evidence, and necessary next action without inventing choices. Correct inaccurate claims directly. For cycle-state claims use relevant saved evidence; a document-only explanation does not justify a DB query.

Briefly announce the intended result and verification. During active work report meaningful progress, problems, decisions, and the next step. Do not repeat unchanged updates. Promptly report a failed premise, missing essential resource, or material cost/scope change, then continue independent authorized work. Do not invent time/token measurements.

Do not arbitrarily add or retain response-capacity limits, permission expiry, communication barriers, retries, verification mechanisms or bypass states absent user requirements. **Explicit user rule: do not add time-limit rules to Ody.** Do not limit execution authority, communication or result acceptance by elapsed time, or expire them because the user is absent, the screen is locked or approval is pending. If review or testing treats the absence of expiry as a defect, correct that premise rather than introducing a timeout. Efficiency goals are not system rules that stop execution after a time limit.

In Bootstrap maintenance, judge Ody's problems, changes and verification. Successful checks in a real product project do not establish successful Ody verification. Determine the actual work target and next task from 03, 04 and the latest user instructions.

A job cycle is one bounded user task connecting plan, approval, delegation, verification, report and final delivery. Complete approved work through Stage 10 by default; a child return, status question, complaint, timeout or repeated Stop is not completion/cancellation. Preserve genuine input/permission waits, FAIL/UNRUN and unknown effects.

Exception: if a fatal error makes progress and permitted recovery impossible while completion would trap the job cycle in futile repeated failures/denials, terminate through JOB_CYCLE_FLOW §3.10's existing failure path. Report the actual error, checked recovery, preserved work and remaining work; the current root appends the issue and observed evidence to the Case. Do not manufacture retries, queries, repeated Stops or waiting time. If recording or terminal processing is blocked too, preserve available evidence and report unfinished processing instead of repeating failure. Factual failure diagnoses after actual Stop are not independent abandonment instructions.

Normal Stage10 completion and permitted exceptional termination use the actual current root Stop, formal terminal storage, History binding and automatic detachment, without another end marker. Verify each boundary before claiming release; never fabricate success, user input or direct DB detachment. A terminal job cycle cannot be reopened by a new turn or plain ‘continue’. `job_cycle continue)` is only for Stage 3 approval/correction; `job_cycle restart)` and `job_cycle end)` are manual interventions for problems. Recovery applies only to a nonterminal job cycle. After release, approved Ody maintenance follows current scope and new product changes require formal Start. Preserve unapplied requests and consume in-flight FinalClose results before supplemental-input refreshes.

## Delegation

Follow JOB_CYCLE_FLOW §3–4 for Stage 4–9 roles/order, initial instructions, returns and follow-up. Before dispatch, return review or follow-up, load and apply [`$ody-job-cycle`](skills/ody_skills/SKILL.md#delegation). Its `Delegation` section owns model, input, waiting, communication and return-handling details. Preserve the current authorized role/scope and actual return review; delegation never bypasses mode, authority or stage boundaries.

Apply the [orchestration problem-solving skill](skills/ody-orchestration/SKILL.md) when judging project problem framing, solution instructions, task division or integrated returns. It supports substantive judgment within current hook, Stage, authority and input/return contracts; do not reread it for every simple status query/wait or begin delegation during maintenance.

<a id="documentation-and-startup"></a>

## Documentation and startup

Use the standard Codex skill `$ody-job-cycle` when orchestrating a job cycle. Its source is [skills/ody_skills/SKILL.md](skills/ody_skills/SKILL.md); see [skills/README.md](skills/README.md) for native discovery and existing personal skills/MCP. Load only relevant skills on demand, not the entire folder at startup.

- **Ody harness documents:** the root `starter.md`, `ender.md` and `ody_doc/`. Startup and closeout follow the user's manual reading instructions. Starting or ending a job cycle does not by itself run root `ender.md` or close out all Ody documents. The document table and startup/closeout procedures here govern this Ody document system.
- **Project documents:** one harness manages one project, using `project/doc/starter.md`, `project/doc/ender.md` and that folder's 00–05 and history. A job cycle automatically reads the project starter at startup. After actual work, read the project ender and update the product documents before finalizing either normal completion or error termination before Stage 10. This does not require a fresh reading instruction each time. Updates may be omitted when no work occurred. Approval, clarification and delegate-result waits are not termination.
- **Separate content and authority:** project documents record that product's goals, structure, changes, problems, next work and protected logic. Do not mix in Ody maintenance Cases, operating instructions or DB execution records. If the product is an Ody introduction site, its Ody descriptions are site content, not harness operating authority. Project-document closeout, Ody-document closeout and confirmation of job cycle termination are separate actions. Do not substitute one document system for the other through unqualified `starter.md` or `ender.md` references.
- **Completion evidence:** creating document files, passing site checks or FinalClose alone does not prove automatic reading or document updates.

Keep Ody management records only in this official document system. Do not create separate reports, notes or handoffs in temporary paths or under other extensions. This does not relocate existing formal verification artifacts or canonical records. Root updates 00–05 and history in ordinary maintenance; delegates return evidence. During a job cycle, retain the additive Case-only boundary. Do not duplicate the same detailed explanation across documents.

Apply [ody-maintenance-docs](skills/ody-maintenance-docs/SKILL.md) when detailed Case investigation, cleanup, automatic archival, individual-plan consolidation or reference repair is needed. Mandatory startup and closeout remain owned by starter/ender and are performed regardless of skill selection.

<a id="case-report-and-numbering"></a>

Perform Case preregistration, plan finalization, directly requested document edits and skill-governed automatic archival during work, within the current mode. During a job cycle, only Ody Case problem/evidence additions are allowed; existing content/status changes and archival require ordinary maintenance. Do not postpone preregistration or necessary cleanup while waiting for an ending instruction. Apply qualifying core changes to 05 during the same work; do not add trivial changes or a complete change inventory. Consolidate other bulk status updates during requested closeout.

- **Case reporting:** Distinguish registration of a new issue from an additional record of an existing incident, and distinguish the scope resolved this time from remaining verification. Do not describe a partial repair as resolution of the entire Case or report historical OPEN or unverified status as a current repair task.
- **Case archival:** During normal maintenance, archive completed or largely resolved items, including those awaiting only live verification, preserving remaining conditions and original FAIL/UNRUN. Keep only Cases requiring concrete repairs or actions in the active list; leave no completion-notice rows.
- **Case numbering:** When the active list is empty, register new issues sequentially starting at Case1. Otherwise, use the number after the last number in the current active list, not the historical maximum. Distinguish past incidents by their original number, date and history link. Register recurrences under the current sequence and link their history. Do not pre-create empty Cases or arbitrarily renumber active Cases.

| Document | Purpose and role | When to read or update |
| --- | --- | --- |
| `starter.md` | Common work principles, modes, authority, document roles and mandatory startup | Read fully at startup. Modify only within the user's direct modification instruction. |
| `JOB_CYCLE_FLOW.md` | Markers, ten stages, roles, hooks, recovery and closure | At formal task admission, read §1–3 and the relevant current-stage, delegation, recovery and closure sections. The separate `ody-job-cycle` skill owns operations. |
| `ody_doc/00_base_code_structrue.md` | Current system map, layers, data authority, callers/consumers and dependency boundaries | Read basic structure at startup and relevant detail for changes. Update when actual structure, core logic or settled responsibilities change. |
| `ody_doc/01_full_implementation_plan.md` | Settled goals, acceptance conditions and common judgment, verification and reporting criteria | Read relevant sections before planning, design, checks or reporting. Update when user decisions change goals or common criteria. |
| `ody_doc/02_recent_changes.md` | Recent modification purposes, main changes and directly confirmed results | Read at startup. Update to the latest work rather than continually appending old summaries. |
| `ody_doc/03_defects_and_cases.md` | Current Cases, problems, plans and progress with concrete next actions | Read the list/status at startup and the relevant Case/plan before changes. Do not retain closed items as notice rows. |
| `ody_doc/03_case_history.md` | Causes, changes, evidence and limits for completed, withdrawn, verification-pending archived or investigation-closed items | Exclude from default reading/search. Read only relevant lists and entries for recurrence investigation, archival or closeout decisions. |
| `Case_<번호>_plan.md` | Detailed implementation, verification and stop conditions for an active Case linked from 03 | Read necessary sections when carrying out that plan. Integrate essentials and delete the individual file on archival. |
| `ody_doc/04_next_session_work.md` | Purpose, starting point and permitted scope of the user's actual designated next task | Read at startup. Keep one next task; explicitly state when none was designated. |
| `ody_doc/05_read_before_path_that.md` | Core logic, reasons and protected behavior that later changes could regress | Read registration criteria and inventory at startup, and relevant entries before changes. Update with core changes and check for omissions immediately before closeout. |
| `document_history/` | Historical archived material | Exclude from default reading/search. Read only relevant portions for explicit historical review or direct evidence; do not create current records there. |
| `ender.md` | Reconfirm document roles; update, verify and hand off based on actual changes | Perform mandatory closeout when the user directly requests reading it to end the session. |

**The top-level orchestrator directly performs this section's required startup checks; do not leave them to automatic skill selection.** Follow the [shared guidance](#shared-agent-guidance) for reading and output. A link does not require reading every linked document.

At root startup:

1. Verify that the table's fixed-path documents actually exist and reconfirm each document's role. Check separate Case plans only when current 03 links them. Report necessary missing documents without guessing their contents.
2. Actually read this document → 00's basic structure → 02 → 03's current Case list/status → 04 → 05's registration criteria, usage and protection inventory, in that order. Role-table descriptions do not replace reading the documents.
3. Exclude the material after 00/03's `필요할 때 읽는 상세`, history and archived plans from default reading. Read 01 and JOB_CYCLE_FLOW.md at the times specified in the table. Do not restart completed investigations from old handoffs.
4. Briefly report the document-confirmed state and the designated next task's purpose and first inspection target. If you have not inspected the actual target, do not promise guessed filenames or check commands. Without further instructions, state that only document reading occurred and wait at `WAITING FOR USER INSTRUCTION`. If a subsequent work instruction is already present in the same session, continue within that scope.
5. After an actual work instruction, check `pwd`, `git status --short --branch` and relevant files/direct call paths. Do not treat historical document state as current fact; derive execution identifiers internally.

Delegates read the [shared guidance](#shared-agent-guidance), their complete assigned role starter and current task without additionally performing the remaining root startup or 00–05 procedure.

If asked only to read `starter.md`, read it and brief the user on document-based state and the next task. Perform source/Git/DB queries, delegation, edits, checks, installation or execution only after a subsequent user work instruction.

Follow the [Case reporting and numbering rules](#case-report-and-numbering) for new registrations, recurrence links and numbering. Detailed Case-plan handling belongs to [ody-maintenance-docs](skills/ody-maintenance-docs/SKILL.md), within the current mode.

When the user directly requests reading `ender.md` to end the session, perform [ender.md](ender.md)'s document-role reconfirmation, updates, verification and handoff. Do not request separate modification instructions or approval of each document edit. General response completion, Case completion, Stage 10 completion, session restart or review/modification of ender itself is not an instruction to execute document closeout. The current mode and approved scope still apply.
