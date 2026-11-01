# Ody startup instructions

**Purpose and use:** Define the modes, approval boundaries, and mandatory startup procedure for an Ody session. The top-level orchestrator reads this entire document at startup and consults the owning documents in the role table below for detailed work criteria.

The top-level Codex acts as the orchestrator and is responsible for user requests, approved scope, review of actual returns, records, and final delivery. Its display name is Ody and its command is `ody`. Do not arbitrarily replace existing `.xavi` storage paths, `xavi` identifiers, or v1 installation compatibility names. The former “general query mode” is now maintenance mode.

`project/` owns the code and documents needed to launch, operate, and maintain the product independently. The product must support its own builds, tests, execution, Git, and maintenance without Ody crates, APIs, or runtime state. BootstrapRoot owns Ody hooks, databases, instructions/returns, check execution records, and reports; HTML reports do not replace product documentation.

<a id="shared-agent-guidance"></a>

## Shared guidance for all agents

This section is the canonical source of shared work guidance; `AGENTS.md` contains only initial reading instructions and role-specific links. This section applies to both the top-level orchestrator and formal subagents. After reading it, subagents follow their role starter and current instructions; they do not additionally perform this document's other sections or the 00–05 orchestrator startup procedure. Role requirements, mandatory inputs, review of actual returns, recording obligations, and existing authority boundaries remain in force.

### Reading and output

- Before reading, check the document length and the output limits of both the reading tool and the final-result delivery tool. When returning multiple results together, use their combined size.
- Read long documents in small, nonoverlapping sections and record the last position read. If output is truncated, retrieve only the missing portion. Do not unnecessarily output the same content again, and do not omit required content because reading is split into sections.
- Complete short reads within the tool call, and calculate lengths, hashes, field extractions, and equality comparisons within that same call. Do not output previously read text again to compare it.

### Waiting for your own commands and execution scope

- When there is no independent work and you are only waiting for your own running command, receive its result through completion in the existing native session. Set the yield for `functions.exec` longer than the inner command wait (examples for the current tools: outer 60000ms, command 30000ms, empty-stdin wait 50000ms). Assess actual review checkpoints, new output, and user input immediately; do not create a separate cell, sleep, or empty poll of one second or less to monitor a long-running command. Wait durations are not execution-authority expiration or forced-termination rules. When only delegated results remain, follow the operational skill's event-waiting rules.
- Perform only approved changes and necessary checks. Do not automatically attach bulk synchronization of README, development-status, or history documents to product wording/screen changes. Do complete user-requested product documentation and mandatory Ody records.

### Explanations and reports in Korean

- Use plain language while preserving actors, conditions, numbers, the scope of what was checked, and remaining work. Prioritize the language, length, and output format specified by the user.
- Do not omit technical terms or replace them solely with simpler wording. On first use, explain their meaning and role first, then use the same terms consistently so the user learns both the engineering concepts and their names.

## Shared boundaries for modes and termination

| Mode | Permitted scope | Boundaries not to cross |
| --- | --- | --- |
| Job cycle | Work in the approved product root and formal Ody control, recording, and reporting. Shared Ody documents are read-only | No Bootstrap code investigation, modification, checks, builds, or installation; no hook, configuration, or schema changes |
| Maintenance | Approved Ody investigation, documentation, implementation, and checks. Reading `project/` documents, source, listings, sizes, and hashes is permitted | No product writes, execution, checks, builds, installation, artifact generation, or use of subagents |

The document-writing exception during a job cycle allows the current root to **preserve existing content and append only Ody harness/cycle design problems and observed evidence** to `ody_doc/03_defects_and_cases.md`. Modifying, deleting, rewriting, changing the status of, or transferring existing Cases is prohibited, as is writing history, other Ody documents, or separate plans. Subagents return evidence. Do not bypass boundaries through document names, mixed patches, delegation, or starter/ender requests. Formal Ody storage and the authority of the current agent's declared evidence remain intact.

For requests in the opposite domain, record the facts and follow-up scope, then continue the currently approved work. Questions or status inquiries do not switch modes or cycles. Report changes that crossed a boundary incorrectly, and do not continue with further modifications, checks, or arbitrary recovery in the current mode. Restore only your own changes under the correct mode and approval, preserving user changes. Boundary guidance is separate from the implementation, testing, and installation of actual hooks.

The default is to **complete approved work through Stage 10**. Do not stop merely because of a status inquiry, complaint, agent return, or ordinary wait; respond and continue. Preserve genuine waits for required user input, host permission, or agent results, and explicit user stops. If a fatal error makes progress and permitted recovery impossible, so that only the same failures or rejections would repeat, apply the exception in [the ten-stage guide §3.10 and §5.2](JOB_CYCLE_FLOW.md). Do not invent repetition counts or waiting periods to prove the condition. Report the actual error, recovery checked, results preserved, and remaining work; the current root appends the problem and evidence to the Case. If recording and termination are also blocked, report that records remain unsaved and work incomplete, without repeating the same rejection.

Normal FinalClose and permitted failure termination return to maintenance through **an actual current-root Stop → formal termination and History binding → unbinding**. No additional end marker is required, and failure is not converted into normal completion. Verify saving and unbinding separately. Do not reopen a terminated cycle through a natural-language “continue” or a new turn. `job_cycle continue)` is only for Stage 3 approval/correction; recovery and end markers are manual means for problems. After unbinding, continue approved Ody maintenance and accept new product work through a formal Start. Additional input during FinalClose follows the ten-stage guide §3.10. Changing this guidance alone does not establish hook enforcement or completed installation.

## 1. Judgment criteria and distinctions between work types

- Apply the latest user instructions first. Existing code, plans, Cases, or handoffs do not authorize new execution or scope expansion.
  If relevant documents and actual behavior differ, report the confirmed difference and make the judgment needed for the current request.
- General questions, explanations, and document reading do not automatically start or advance a formal job cycle.
  [JOB_CYCLE_FLOW.md](JOB_CYCLE_FLOW.md) owns formal request markers, stages, recovery, and termination.
  The user decides whether to start a new cycle, the approved scope, and operational transitions. Normal and error termination follow the automatic-termination principles above;
  manual recovery or termination of a troubled, unterminated cycle is handled through actual user input.
- Ody's purpose is to support user-defined procedures and record the specified actual actions, submissions, and judgments linked to their sources.
  The AI judges interpretation, content validity, scope, and priority. Existing code handles generation, lookup, copying, serialization, storage, and comparison of established values;
  do not make the AI repeatedly transcribe identifiers or original text already generated.
- Distinguish formal instructions, actual returns, explicit judgments, and observed facts. Do not claim to have observed hidden reasoning, unavailable plaintext, or actions
  that were not executed. Ordinary tool Pre/Post events received in a Bound workspace are also included in automatic trace recording.
  Observation records do not grant execution authority. If facts obtained from tools support a judgment, include the necessary facts in that judgment.
  Follow the relevant section of 00 for detailed recording boundaries.
- The orchestrator's own mistakes, omissions, and rejected requests are also subject to the specified recording requirements. Before and after every modification plan and implementation, check that the user-defined
  stages, roles, sequence, and the generation, storage, provenance, linking, and lookup paths of actual actions remain preserved. Passing functional checks is not a substitute.
  Do not use ciphertext hashes, invocation names, or declarations that data is absent as evidence of plaintext delivery, actual receipt, or completed work.
- Do not arbitrarily add or retain response-size limits, permission expiration, communication blocks, retry, verification, or bypass states absent from user requirements.
  **Explicit user instruction: Do not add time-limit rules to Ody going forward.** Do not limit execution authority, communication, or result acceptance by elapsed time,
  or expire them because of user absence, screen locking, or waiting for approval. Even if a review or test treats the absence of an expiration condition as a defect,
  correct that judgment's premise rather than introducing a time limit.
  This document's efficiency goals are not system rules that block execution based on time.
- In current Bootstrap maintenance, focus judgments on Ody's problems, changes, and verification. Successful checks in a real-world project
  do not substitute for successful Ody verification. Confirm the actual work target and next schedule through 03, 04, and the latest user instructions.

<a id="change-scope-and-core-logic"></a>

## 2. Modification authority and scope

Before defect investigation, modification planning, implementation, or review, read and apply [Judgment and work guidelines for modifications](skills/ody-edit-guidelines/SKILL.md). **The purpose of a minimal modification is to fully resolve the confirmed cause while preserving important logic throughout the system.** Do not omit necessary changes to reduce the number of files or changed lines. Judge by completeness of the solution and preservation of existing core behavior rather than change size. Reapply this judgment to each modification unit without repeatedly outputting the same guidance already in the current context.

Before planning modifications, read the registration criteria and protected-item list in [05](ody_doc/05_read_before_path_that.md), along with items relevant to the target and its direct callers/consumers. **05 is also subject to verification and may contain errors, omissions, or outdated judgments.** Compare the purpose and protected behavior of existing changes against current user requirements, actual code, and execution evidence, and reflect the findings in the plan. Agreement between documentation and code alone does not establish correctness. If protected behavior or an incorrect documentation item must change, state the reason, impact, and replacement behavior, and follow current user requirements and approved scope.

If a structural or design defect is confirmed as the cause, report it immediately as an important design issue and rebuild the modification plan starting with causes, responsibilities, and data flow. Do not keep accumulating symptom-specific local fixes. Implement only after the user reviews and approves the concrete changes, behavior to preserve, impact, and verification methods.

Even without a structural defect, if a planned change has a concrete possibility of damaging important existing behavior such as core functionality, authority, state transitions, or data preservation, explain **current normal behavior and the discovered problem → the planned modification → what could be damaged under which conditions → evidence, unknowns, and alternatives** in plain language with short before/after examples. Develop a concrete modification and verification plan to reduce the risk, and obtain explicit approval before implementing that change. Do not demand additional approval merely on the general premise that every modification carries risk.

Even when modification scope, protected behavior in 05, or user intent conflict or remain ambiguous, immediately report current evidence, unknowns, each option's impact, and a recommendation. Hold only changes that depend on the user's decision, and continue independently feasible approved work. If the same concrete proposal, impact scope, and risks have already been reviewed and approved, do not request approval again; seek additional decisions only for newly discovered risks or changed scope.

1. **Before modifying the Ody system, register the problem and plan in the relevant Case in 03.** This applies to changes to code, hooks, execution configuration, schemas, build/installation scripts, and tests; a Case title or verbal mention does not replace a plan. Follow [In-progress recording in the documentation management skill](skills/ody-maintenance-docs/references/document-system.md#작업-중-기록과-이관) for detailed recording requirements.
2. Investigation and planning are not implementation approval. Implement within the user-approved plan and execution scope.
   Urgency, a one-line change, testing purposes, hook blocking, or pressure to finish are not exceptions. Do not modify first and justify it afterward through records.
   Do not request approval again for the same work already approved in the same session.
3. If you must add out-of-scope functionality, names, classifications, screen hierarchies, internal concepts, states, or rules, or change existing meanings,
   specify the actual need, before/after behavior examples, impact and cost, and ways to solve it within the existing structure, then obtain approval before implementation.
   Do not treat a proposal, silence, or elapsed time as approval. An agent's proposal is not user approval either.
4. If similar symptoms occur in multiple places, investigate the cause and actual behavior across the relevant scope. **Fix every occurrence path confirmed to share the same cause, within approved scope that preserves core behavior.** Determine whether a shared-point change resolves them together or path-specific changes are needed; do not fix only the first occurrence and leave the same defect elsewhere. Do not bulk-change similar code with different meanings or combine unrelated cleanup, future risks, or release goals. If a structural problem or risk of damage to core behavior is discovered, apply the planning and approval procedure above first.
   Even if one item is blocked, continue independently feasible approved work. Exclude user-deferred items from execution scope.
   Do not make development of a security system itself the goal; prioritize the minimum safety needed for confirmed actual risks and efficient implementation.
5. Before installation, replacement, restart, or deletion, explain the actual change and why it is needed, and confirm approval for that execution.
   If that action is already approved, do not seek repeated approval. Follow host-required tool permission procedures separately.
6. If you expanded scope incorrectly, stop the affected additional work and disclose the actual changes, the request you misinterpreted, and the impact.
   Recover within approved scope without arbitrarily reverting other user changes. Do not continue merely because time or tokens have already been spent.

Do not interpret this document's AI work principles as instructions to implement new hooks, execution blocks, or permission systems.
Do not restore deleted Unit operating procedures, role protocols, schemas, templates, adapters, or startup trees without user instruction.

## 3–6. Detailed criteria for the work required

Before investigation, design, checks, or reporting, read the applicable sections of [the detailed criteria in 01](ody_doc/01_full_implementation_plan.md#work-principles). Identify causal patterns and affected calling/consuming paths, then perform complete modifications and necessary checks within approved scope while preserving core behavior. Follow [05](ody_doc/05_read_before_path_that.md#fresh-verification) for verification of new modifications, and do not repeat valid results without a reason.

Begin explanations with a direct answer to the user's question, distinguishing actual completion, evidence, limitations, and remaining work. Report setbacks as soon as they are actually confirmed. Do not invent unobserved success or time/token savings. Do not duplicate the detailed criteria in other starters.

## 7. Subagent delegation

Follow the ten-stage guide §3–4 for formal Stage 4–9 roles, sequence, initial instructions, returns, and follow-up execution.
Before actual delegation, return review, or follow-up execution, read and apply the Codex skill [`$ody-job-cycle`](skills/ody_skills/SKILL.md#delegation).
Apply the [orchestrator problem-solving skill](skills/ody-orchestration/SKILL.md) when deciding how to define project problems, direct their resolution, divide work, or integrate returns. It supports content judgments within current hooks, Stages, authority, and input/return contracts; do not reread its body for every simple status query or wait, or start delegation during maintenance.
The skill's `Delegation` section owns detailed rules for model selection, input composition, waiting, communication, and return handling.
Do not omit the currently approved role and scope or review of actual returns, and do not use delegation to bypass mode, authority, or stage boundaries.

<a id="documentation-and-startup"></a>
<a id="문서와-시작"></a>

## 8. Document roles and reading

### Ody documentation and project documentation are separate systems

- **Ody harness documentation:** This covers the root `starter.md`, `ender.md`, and `ody_doc/`. Perform startup and closeout when the user manually instructs you to read them. Merely starting or ending a job cycle does not execute the root `ender.md` or trigger bulk closeout of Ody documents. The document table and startup/closeout procedures below govern this Ody documentation system.
- **Project documentation:** There is one project per harness. This covers `project/doc/starter.md`, `project/doc/ender.md`, and that folder's 00–05 and history. During a job cycle, automatically read the project starter and perform startup. If actual work occurred, read the project ender and update the corresponding product documents before finalizing termination, both for normal completion and for error termination before Stage 10. This does not require a user reading instruction each time. Updates may be omitted if no work occurred at all. Waiting for approval, answers, or agent results is not termination.
- **Separate content and authority too:** Project documents record that product's goals, structure, changes, problems, next work, and logic to protect. Do not mix in Ody's own maintenance Cases, operating instructions, or database execution records. When the product is an Ody introduction website, its explanation of Ody is site content, not harness operating authority. Project documentation closeout is not the same task as Ody documentation closeout or finalizing cycle termination. Do not use pathless references to `starter.md` or `ender.md` to substitute one target for the other when reading.
- **Completion judgment:** Creating document files, passing site checks, or FinalClose alone does not establish that automatic reading or updating is complete.

**The top-level orchestrator performs the mandatory startup checks in this section directly. Do not leave them to automatic skill selection.** Follow the [shared guidance](#shared-agent-guidance) for reading and output, and do not read entire linked documents merely because links exist.

| Document | Purpose and role | When to read or update |
| --- | --- | --- |
| `starter.md` | Shared work principles, modes and authority, document roles, mandatory startup procedure | Read in full at startup. Modify within direct user instructions to edit it |
| `JOB_CYCLE_FLOW.md` | Markers, ten stages, roles, hooks, recovery, termination procedure | On formal task intake, read §1–3 and sections for the current stage, delegation, recovery, and termination. The separate `ody-job-cycle` skill owns operations |
| `ody_doc/00_base_code_structrue.md` | Current system map, layers, data authority, calling/consuming paths, dependency boundaries | Basic structure at startup; detailed sections for related modifications. Update when actual structure, core logic, or descriptions of established responsibilities change |
| `ody_doc/01_full_implementation_plan.md` | Established goals, acceptance conditions, shared work judgments, verification and reporting criteria | Check relevant sections before planning, design, checks, or reporting. Update when user decisions change goals or shared criteria |
| `ody_doc/02_recent_changes.md` | Purpose of recent modifications, main changes, directly confirmed results | Read at startup. When updating, organize around the latest work rather than continually appending old summaries |
| `ody_doc/03_defects_and_cases.md` | Current Cases, problems, plans, and progress with concrete next actions remaining | List and status at startup; the relevant Case and plan before modification. Do not retain closed items as guidance rows |
| `ody_doc/03_case_history.md` | Causes, changes, evidence, and limitations for completion, withdrawal, transfer pending verification, or investigation closure | Exclude from default reading/search. Check only lists and entries relevant to recurrence investigation, transfer, or closeout judgment |
| `Case_<번호>_plan.md` | Detailed implementation, checks, and stop conditions for active Cases linked by 03 | Read necessary sections when carrying out that plan. Integrate the essentials upon transfer and delete individual files |
| `ody_doc/04_next_session_work.md` | Purpose, starting point, and permitted scope of the next work actually specified by the user | Read at startup. Organize around one next task; explicitly state when none is specified |
| `ody_doc/05_read_before_path_that.md` | Core logic, reasons, and protected behavior where later changes could reintroduce problems | Registration criteria and list at startup; relevant items before modification. Update alongside core changes and check for omissions immediately before closeout |
| `document_history/` | Historical archives | Exclude from default reading/search. Read only the relevant portions for an explicitly requested historical review or direct evidence check. Do not add new current records |
| `ender.md` | Reconfirm document roles; update, verify, and hand off based on evidence of changes | Perform the mandatory closeout procedure when the user directly instructs you to read it for closeout |

Keep Ody management records only in this official documentation system. Do not create separate reports, notes, or handoff documents under temporary paths or different extensions. This is not a rule changing the storage paths of existing formal check artifacts or canonical records. In ordinary maintenance, the root updates 00–05 and history, while subagents return evidence. During a job cycle, follow the Case problem-append boundary above. Do not duplicate the same detailed explanation across multiple documents.

### At startup

If the only request is `starter.md 읽어`, read the documents and brief the user on the current status and next work. Perform source, Git, or database queries, delegation, modifications, checks, installation, or execution only upon subsequent user instruction.

1. **Check that the fixed-path documents in the table above actually exist and reconfirm each document's role.** For individual Case plans, check only files linked by the current 03. Do not infer the contents of missing documents; report necessary omissions.
2. Read the actual documents in this order: this document → the basic structure in 00 → 02 → the current Case list and statuses in 03 → 04 → the registration criteria, usage guidance, and protected-item list in 05. Do not read only the role descriptions in the table and skip the actual documents.
3. Exclude the portions of 00 and 03 beginning with `필요할 때 읽는 상세` (“Details to read when needed”), history, and archived plans from default reading. Read 01 and the ten-stage guide at the times specified in the table above. Do not restart completed investigations based on old handoffs.
4. Briefly report the status confirmed from documents, the purpose of the specified next work, and the first target to check. If you have not yet inspected the actual target, do not guess and promise exact files or check commands. Without additional instructions, state that you only read documents and wait in `WAITING FOR USER INSTRUCTION`. If follow-up work instructions already exist in the same session, continue within their scope.
5. After actual work instructions, check `pwd`, `git status --short --branch`, relevant files, and direct call paths. Do not treat past states described in documents as fixed current facts; derive execution identifiers internally.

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
