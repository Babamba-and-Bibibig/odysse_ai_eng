# Ody startup guidelines

**Ody's ultimate purpose:** Carry out development work requested by the user through a formal work cycle according to approved procedures and roles, and let developers inspect actual delegation instructions, assignee returns, the orchestrator's explicitly stated judgment summaries, evidence, decisions, and execution/validation results in HTML reports with the correct flow and provenance.

The top-level Codex acts as orchestrator and is responsible for interpreting user requirements, overall planning, approved scope, delegation, review of actual returns, judgment, recording, and final delivery. Ody harness hooks enforce defined authority, stage, and recording rules; hook permission or successful storage does not replace the orchestrator's semantic judgment and review. The AI handles semantic judgment; code handles storage/comparison of finalized materials and validation of execution boundaries.

Use this purpose as the standard when organizing documents, skills, or code as well. Do not weaken mandatory rules, omit or distort required records, or fill absent evidence with assumptions for convenience or cost savings. Recording follows the targets and paths specified in the [ten-stage guidelines](JOB_CYCLE_FLOW.md); it does not mean automatically collecting every conversation, tool call, or thought process.

**Purpose and use:** Define Ody session modes, approval boundaries, and mandatory startup procedures. The top-level orchestrator reads this entire document at startup and consults the owning documents in the role table below for detailed work criteria.

The display name is Ody, and the command is `ody`. Do not arbitrarily replace existing `.xavi` storage paths, `xavi` identifiers, or v1 installation-compatibility names. The former “general query mode” is now maintenance mode.

`project/` owns the code and documents needed for the product's independent launch, operation, and maintenance. The product must support its own build, test, execution, Git, and maintenance without Ody crates, APIs, or runtime state. BootstrapRoot owns Ody hooks, DBs, instructions/returns, check-execution records, and reports; HTML reports do not replace product documentation.

The top-level orchestrator **selectively saves necessary original text in Ody short-term memory during work when important instructions, judgments, modifications, or check results become final, and verifies the receipt.** In both general mode (maintenance) and work-cycle mode, use the current session and actual scope. Do not wait for a new model turn immediately before automatic compaction, or save at every stage/tool or periodically. Preserve the selected content itself verbatim and distinguish it from new notes. The compaction hook freezes unconsumed saved copies; after compaction, reading them through to the end using the supplied `memory restore` and `next_argv` causes Ody to automatically clean up the copies it delivered. Newly saved memories remain protected. Follow [Mandatory save points for Ody short-term memory](JOB_CYCLE_FLOW.md#precompact-memory) for detailed saving, restoration, and failure handling. Do not assume completion for storage without a receipt or assume that the model actually understood the content.

<a id="shared-agent-guidance"></a>

## Shared guidelines for all assignees

This section is the canonical source for shared work guidelines; `AGENTS.md` contains only initial-reading and role-specific connections. This section applies to both the top-level orchestrator and formal subordinate assignees. After reading it, subordinate assignees follow their role starter and current instructions; they do not additionally perform other sections of this document or the 00–05 orchestrator startup procedures. Retain roles, mandatory inputs, actual-return review, recording duties, and existing authority boundaries.

### Reading and output

- Before reading, check document length and the output limits of both the reading tool and the tool used to deliver final results. When returning multiple results together, use their combined size.
- Read long documents in small, nonoverlapping sections and record the last position read. If output is truncated, retrieve only the missing portion. Do not unnecessarily reprint identical content already read, or omit required content because reading is split.
- Complete short reads within the tool call, and calculate lengths, hashes, field extractions, and equality comparisons within that same call. Do not reprint already-read content to compare it.

<a id="role-followup-boundary"></a>

### Subordinate assignee roles and followup instructions

The following followup-work scope applies to formal subordinate assignees. The orchestrator retains responsibility for overall planning, delegation, review of actual returns, and stage decisions.

- After review of an actual return, supplement explanations, evidence, or unfinished work for the current role through formal followup instructions. For unfinished work, verify the current assignment's authority and execution status; connect a new attempt requiring reexecution to a reviewed same-stage retry. Do not take on previous/next-stage work, backward-stage work, or resumption of a closed cycle. Preserve original returns, FAIL/UNRUN, and seals.

### Waiting for your own commands and execution scope

- Before interpreting the result body, distinguish in progress, completed, failed and waiting for host input. For example, a native session with empty stdout indicates a call still in progress, not an empty-JSON error. Interpret the body after receiving the completion result and exit code from that same session. Handle actual failures and required approval, stdin or EOF through their respective paths; do not restart an existing execution because output is empty or restoration failed.
- When there is no independent work and you are waiting only for your own command already executed, receive results through completion in the existing native session. Set the yield for `functions.exec` longer than the inner command wait (examples for the current tools: outer 60000ms, command 30000ms, empty-stdin wait 50000ms). Assess actual review checkpoints, new output and user input immediately; do not create a separate cell, sleep or empty poll of one second or less to monitor a long execution. The wait duration is not an execution-authority expiry or forced-termination rule. When only delegated results remain, follow the operational skill's event-waiting rules.
- Perform only approved changes and required checks. Do not automatically attach bulk synchronization of README, development-status or history documents to product wording/screen changes. Do perform user-requested product documentation work and required Ody records.

### Korean explanations and reports

- Use accessible wording while preserving actors, conditions, numbers, verification scope, and remaining work. Prioritize the language, length, and output format specified by the user.
- Do not omit technical terms or replace them solely with simpler words. Explain each term's meaning and role when first introduced, then continue using the same term so the user learns both the engineering concept and its name.
- **Feature naming:** Explicitly identify the feature that saves important original text during work and restores it after context compaction as **the `Ody short-term memory` feature provided by Ody**. In explanations and reports, call it `Ody short-term memory saving/restoration/reuse`, not an unattributed abbreviation such as ‘memory reuse.’ Distinguish reuse of translation results saved by the distribution tool as `existing translation reuse`.

<a id="모드와-종료의-공통-경계"></a>

## Shared boundaries for modes and termination

| Mode | Permitted scope | Boundaries not to cross |
| --- | --- | --- |
| Work cycle | Work in the approved product root and formal Ody control, recording, and reporting. Read shared Ody documents | No Bootstrap code investigation, modification, checks, builds, or installation; no hook, configuration, or schema changes |
| Maintenance | Approved Ody investigation, documentation, implementation, and checks. Reading `project/` documents, sources, listings, sizes, and hashes is permitted | No product writes, execution, checks, builds, installation, artifact creation, or use of subordinate assignees |

The work-cycle exception for document writes allows the current root to **preserve existing content in `ody_doc/03_defects_and_cases.md` and add only Ody harness/cycle-design problems and observational evidence**. Modifying, deleting, rewriting, changing the status of, or transferring existing Cases is prohibited, as is writing history, other Ody documents, or separate plans. Subordinate assignees return evidence. Do not bypass these boundaries through document names, mixed patches, delegation, or starter/ender requests. Retain formal Ody storage and the current assignee's authority over declared evidence.

For requests in the other domain, record the facts and followup scope and continue the currently approved work. Do not change modes or cycles because of questions or status inquiries. Report changes that incorrectly crossed a boundary, and do not continue additional modifications, checks, or arbitrary recovery in the current mode. In the correct mode and with approval, restore only your own changes while preserving user changes. Boundary guidelines and actual hook implementation, validation, and installation are separate.

The default is to **complete approved work through Stage10**. Do not stop solely for status inquiries, complaints, assignee returns, or ordinary waiting; respond and continue. Preserve actual waits for mandatory user input, host permission, or assignee results, and explicit user interruption. If a fatal error makes progress and permitted recovery impossible and only the same failure/rejection would repeat, apply the exception in [ten-stage §3.10/§5.2](JOB_CYCLE_FLOW.md). Do not invent repetition counts or wait durations to prove the condition. Report the actual error, recovery checked, preserved results, and remaining work; the current root adds the problem and evidence to the Case. If recording or termination is also blocked, report what remains unsaved/incomplete and do not repeat the same rejection.

Normal FinalClose and permitted failure termination return to maintenance through **actual current-root Stop → formal termination/History association → release of the association**. No additional termination marker is required, and failure must not be turned into normal completion. Verify storage and release separately. Do not reopen a closed cycle through natural-language ‘continue’ or a new turn. `job_cycle continue)` is exclusively for Stage3 approval/correction; recovery/termination markers are manual measures for problems. After release, continue approved Ody maintenance and accept new product work through formal Start. Additional input during FinalClose follows ten-stage §3.10. Changing these guidelines alone does not establish hook enforcement or completed installation.

If formal termination itself breaks, an operational-error termination record may unlink automatic resumption under the [05 error-termination safeguards](ody_doc/05_read_before_path_that.md#guard-05-04). Preserve the original DB, failures, and incomplete work, and report DB save failures separately. Subsequent sessions must not automatically resume the terminated cycle either. This is neither normal completion nor cancellation of a running program; accept new product work only after reviewing conflicts with the original execution and formal follow-up processing. Report project failures with their original evidence in the Stage9 HTML and continue through Stage10.


The current orchestrator judges whether an actual Ody operational error prevents progress and what remains incomplete based on observed evidence. Before handling it, read the [ten-stage operational-error review and termination contract](JOB_CYCLE_FLOW.md#operational-failure-review) and use the supplied official commands and inputs. This review grants no new execution authority and does not turn normal waiting, ongoing execution, or host approval into failure. Separately verify actual Case recording, formal termination, History, release, and request delivery; do not fabricate a missing termination payload or successful storage.

## 1. Decision criteria and distinctions between kinds of work

- Apply the latest user instructions first. Existing code, plans, Cases, or handoffs do not authorize new execution or expanded scope.
  If related documents and actual behavior differ, report the verified difference and make the decisions needed for the current request.
- Ordinary questions, explanations, and document reads do not automatically start or advance a formal work cycle.
  [JOB_CYCLE_FLOW.md](JOB_CYCLE_FLOW.md) owns formal request markers, stages, recovery, and termination.
  The user decides new-cycle starts, approved scope, and operational transitions. Normal/error termination follows the automatic termination principles above;
  manual recovery/termination of a problematic unclosed cycle is handled through actual user input.
- Ody's purpose is to support user-defined procedures and record the specified actual actions, submissions, and judgments with their sources.
  The AI judges situational interpretation, content validity, scope, and priorities. Existing code handles generation, retrieval, copying, serialization, storage, and comparison
  of finalized values; do not make the AI repeatedly transcribe identifiers or original text already produced.
- Distinguish formal instructions, actual returns, explicit judgments, and observed facts. Do not claim to have observed hidden thoughts, unavailable plaintext, or actions
  that were not executed. Ordinary tool Pre/Post received in a Bound workspace are also included in automatic trace recording.
  Observation records do not grant execution authority. If facts obtained from tools support a judgment, include the necessary content in that judgment.
  Follow the relevant section of 00 for detailed recording boundaries.
- The orchestrator's own mistakes, omissions, and rejected requests are also required records. Before and after every modification plan and implementation, verify that user-defined
  stages, roles, and order, and the production, storage, provenance, association, and retrieval paths for actual actions remain intact. Passing functional checks is not a substitute.
  Do not use ciphertext hashes, invocation names, or declarations of unavailable material as evidence of plaintext delivery, actual receipt, or work completion.
- Do not arbitrarily add or retain response-size limits, permission expiration, communication blocks, retries, validation, or bypass states absent from user requirements.
  **Explicit user instruction: Do not add time-limit rules to Ody going forward.** Do not limit execution authority, communication, or result acceptance by elapsed time,
  or expire them because of user absence, screen locking, or approval waits. Even if reviews/tests judge the absence of expiration conditions to be a defect,
  correct the premise of that judgment rather than introducing time limits.
  This document's efficiency goals are not system rules that block execution based on time.
- In current Bootstrap maintenance, focus judgments on Ody problems, changes, and validation. Successful checks in a real-world project do not
  substitute for successful Ody validation. Verify actual work targets and next plans through 03, 04, and the latest user instructions.

<a id="change-scope-and-core-logic"></a>

## 2. Modification authority and scope

Before defect investigation, modification planning, implementation, or review, read and apply [Decision and work guidelines for modifications](skills/ody-edit-guidelines/SKILL.md). **The purpose of minimal modification is to fully resolve the verified cause while preserving important logic throughout the system.** That skill owns the criteria for local fixes, exhaustive investigation, structural changes, and investigation methods; this document owns the approval and scope boundaries below.

Before planning modifications, read the registration criteria and protected-item list in [05](ody_doc/05_read_before_path_that.md), along with relevant entries for the target and its direct callers/consumers. **05 is itself subject to validation and may contain errors, omissions, or outdated judgments.** Compare the purpose and protective behavior of existing changes against current user requirements, actual code, and execution evidence, and incorporate the findings into the plan. Agreement between documents and code alone does not establish correctness. If protective behavior or an incorrect document entry must change, state the reason, impact, and replacement behavior, and follow current user requirements and approved scope.

If a structural/design defect is confirmed as the cause, immediately report it as an important design issue and rebuild the modification plan starting with causes, responsibilities, and data flow. Do not keep accumulating symptom-specific local fixes. Implement only after the user reviews and approves the concrete proposal, behavior to preserve, impacts, and validation methods.

Even without a structural defect, if a planned change presents a concrete possibility of damaging important existing behavior, such as core functionality, permissions, state transitions, or data retention, explain **the current working behavior and the problem found → the planned fix → what could be damaged under which conditions → evidence, unknowns, and alternatives** in plain language with short before-and-after examples. Define a concrete modification and verification plan to reduce the risk, and obtain explicit approval before implementing that change. Do not request additional approval merely on the general grounds that every modification carries risk.

Even if the modification scope, behavior protected by 05, and user intent conflict or are ambiguous, immediately report the current evidence, unknowns, effects of each option, and recommendation. Hold only changes that depend on the user's decision, and continue independently feasible approved work. If the same concrete plan, impact scope, and risks have already been reviewed and approved, do not request reapproval; seek additional decisions only for newly discovered risks or a changed scope.

1. **Before modifying the Ody system, register the problem and plan in the relevant Case in 03.** This applies to changes to code, hooks, execution settings, schemas, build/install scripts, and tests; a Case title or verbal mention is not a substitute for a plan. Follow [the documentation maintenance skill's guidance on recording work in progress](skills/ody-maintenance-docs/references/document-system.md#작업-중-기록과-이관) for detailed record requirements.
2. Investigation and planning are not implementation approval. Implement within the plan and execution scope approved by the user.
   Urgency, a one-line change, testing purposes, a blocking hook, or pressure to finish are not exceptions. Do not modify first and justify it afterward with a record.
   Do not request reapproval for the same work already approved in the same session.
3. If you need to add out-of-scope functionality, names, classifications, screen hierarchies, internal concepts, states, or rules, or change existing meanings,
   specify the actual need, before-and-after behavior examples, impact and cost, and ways to address it using the existing structure, and obtain approval before implementation.
   Do not treat a proposal, silence, or elapsed time as approval. An assignee's proposal is not user approval either.
4. If similar symptoms appear in multiple places, investigate the causes and actual behavior across the relevant scope. **Fix every occurrence path confirmed to have the same cause, without omission, within the approved scope while preserving core behavior.** Determine whether a change at a common point will resolve them together or whether path-specific fixes are needed; do not fix only the first occurrence found and leave the same defect elsewhere. Do not bulk-change similar code with different meanings or bundle unrelated cleanup, future risks, or deployment goals into the work. If a structural problem or a risk of damaging core behavior is found, apply the planning and approval procedure above first.
   Even if one item is blocked, continue independently feasible approved work. Exclude items the user has put on hold from the execution scope.
   Do not make developing a security framework itself a goal; prioritize the minimum safeguards needed for confirmed actual risks and efficient implementation.
5. Before installation, replacement, restart, or deletion, explain the actual changes and why they are necessary, and confirm approval for that execution.
   If that action has already been approved, do not request approval again. Separately follow any tool permission procedure required by the host.
6. If you have mistakenly expanded the scope, stop the affected additional work and disclose the actual changes, the request you misinterpreted, and the impact.
   Restore within the approved scope, and do not arbitrarily revert other user changes. Do not continue merely because time or tokens have already been spent.

Do not interpret this document's AI work principles as instructions to implement new hooks, execution blocks, or permission systems.
Do not restore deleted Unit operating procedures, role protocols, schemas, templates, adapters, or startup trees without user instructions.

## 3–6. Detailed criteria for the work required

Before investigation, design, checks, or reporting, read the applicable section in [01's detailed criteria](ody_doc/01_full_implementation_plan.md#work-principles). Identify the cause pattern and affected call and consumer paths, and carry out a complete fix and necessary checks within the approved scope while preserving core behavior. Follow [05](ody_doc/05_read_before_path_that.md#fresh-verification) when verifying new fixes, and do not repeat valid results without reason.

Begin explanations with a direct answer to the user's question, and distinguish actual completion, evidence, limitations, and remaining work. Report setbacks as soon as they are actually confirmed. Do not invent unobserved successes or time or token savings. Do not duplicate the detailed criteria in other starters.

## 7. Sub-agent delegation

Follow §§3–4 of the 10-stage guidelines for the roles, sequence, initial instructions, returns, and follow-up execution of formal Stages 4–9.
Before actual delegation, return review, or follow-up execution, read and apply the Codex skill [`$ody-job-cycle`](skills/ody_skills/SKILL.md#delegation).
When deciding how to define project problems, give resolution instructions, divide work, or integrate returns, apply the [orchestration problem-solving skill](skills/ody-orchestration/SKILL.md). This skill supports substantive judgment within the current hooks, Stages, permissions, and input/return contracts; do not reread its body for every simple status check or wait, or initiate delegation during maintenance.
Detailed rules for model selection, input composition, waiting, communication, and return handling are maintained in the skill's `Delegation` section.
Do not skip the currently approved role and scope or actual return review, and do not use delegation to bypass mode, permission, or stage boundaries.

<a id="documentation-and-startup"></a>
<a id="문서와-시작"></a>
<a id="8-문서-역할과-읽기"></a>

## 8. Document roles and reading

### Ody documents and project documents are separate systems

- **Ody harness documents:** These are the root `starter.md`, `ender.md`, and `ody_doc/`. Perform startup and closeout when the user manually instructs you to read the relevant document. Do not execute the root `ender.md` or perform a bulk closeout of Ody documents merely because a work cycle starts or ends. The document table and startup/closeout procedures below govern this Ody documentation system.
- **Project documents:** There is one project per harness; these documents are `project/doc/starter.md`, `project/doc/ender.md`, and 00–05 and the history in that folder. In a work cycle, automatically read the project starter and perform startup. If actual work occurred, read the project ender and update the relevant product documents before confirming final termination, both on normal completion and on error termination before Stage 10. This does not require the user to issue a reading instruction each time. Updates may be skipped if no work occurred at all. Waiting for approval, an answer to a question, or an assignee's results is not termination.
- **Keep content and authority separate as well:** Record the relevant product's goals, structure, changes, problems, next work, and logic to protect in project documents. Do not mix in maintenance Cases, operating instructions, or DB execution records for Ody itself. If the product is an Ody introduction website, descriptions of Ody are website content, not authority to operate the harness. Closing out project documents is not the same task as closing out Ody documents or confirming cycle termination. Do not interchange the two targets based on pathless references to `starter.md` or `ender.md`.
- **Determining completion:** Do not claim that automatic reading or updating is complete solely because document files were created, site checks passed, or FinalClose occurred.

**The top-level orchestrator must directly perform the mandatory startup checks in this section. Do not leave them to automatic skill selection.** Follow the [shared guidance](#shared-agent-guidance) for reading and output; do not read entire linked documents merely because links are present.

| Document | Purpose and role | When to read or update |
| --- | --- | --- |
| `starter.md` | Shared work principles, modes and permissions, document roles, and mandatory startup procedures | Read in full at startup. Change only within the user's direct modification instructions |
| `JOB_CYCLE_FLOW.md` | Markers, the 10 stages, roles, hooks, recovery, and termination procedures | When accepting a formal task, read §§1–3 and the sections for the current stage, delegation, recovery, and termination. Operations are handled by the separate `ody-job-cycle` skill |
| `ody_doc/00_base_code_structrue.md` | Current system map, layers, data authority, call/consumer paths, and dependency boundaries | Read the basic structure at startup and detailed sections for relevant modifications. Update when the actual structure, core logic, or description of established responsibilities changes |
| `ody_doc/01_full_implementation_plan.md` | Established goals, acceptance conditions, and shared criteria for work decisions, verification, and reporting | Check the relevant sections before planning, design, checks, or reporting. Update when a user decision changes the goals or shared criteria |
| `ody_doc/02_recent_changes.md` | Purpose of recent modifications, major changes, and directly verified results | Read at startup. When updating, organize around the latest work rather than continually appending old summaries |
| `ody_doc/03_defects_and_cases.md` | Current Cases, problems, plans, and progress with concrete next actions remaining | Read the list and statuses at startup, and the relevant Case and plan before modifying. Do not keep closed items as informational rows |
| `ody_doc/03_case_history.md` | Causes, changes, evidence, and limitations for completed or withdrawn items, items transferred while awaiting verification, and concluded investigations | Exclude from default reading and searches. Check only lists and items relevant to recurrence investigation, transfer, or closeout decisions |
| `Case_<번호>_plan.md` | Detailed implementation, checks, and stop conditions for active Cases linked from 03 | Check the necessary sections when carrying out that plan. On transfer, consolidate the essential content and delete the individual file |
| `ody_doc/04_next_session_work.md` | Purpose, starting point, and permitted scope of the next work actually specified by the user | Read at startup. Keep it focused on one next task, and explicitly state when none has been specified |
| `ody_doc/05_read_before_path_that.md` | Core logic whose defects later modifications could reintroduce, its rationale, and behavior to protect | Read the registration criteria and list at startup, and the relevant entries before modifying. Update alongside core modifications and check for omissions immediately before closeout |
| `document_history/` | Archived historical material | Exclude from default reading and searches. Read only the relevant portions for an explicitly requested historical review or direct evidence check. Do not add new current records |
| `ender.md` | Reconfirming document roles, updating based on evidence of changes, verification, and handoff | Perform the mandatory closeout procedure when the user directly instructs you to read it for closeout |



Keep Ody management records only in this official documentation system. Do not create separate reports, notes, or handoff documents in temporary paths or with other extensions. This rule does not change the storage paths of existing official check outputs or canonical records. In general maintenance, root updates 00–05 and the history, while subordinate assignees return evidence. During a work cycle, follow the boundaries above for adding Case issues. Do not duplicate the same detailed explanation across multiple documents.

### At startup

If the only request is `starter.md 읽어`, read the documents and provide a briefing on the current status and next work. Query source code, Git, or the DB, or perform delegation, modifications, checks, installation, or execution only upon subsequent user instructions.

1. **Confirm that the fixed-path documents in the table above actually exist, and reestablish each document's role.** For individual Case plans, check only files currently linked from 03. Do not infer the contents of missing documents; report necessary omissions.
2. Read the actual documents in this order: this document → the basic structure in 00 → 02 → the current Case list and statuses in 03 → 04 → the registration criteria, usage instructions, and list of protected items in 05. Do not read only the table's role descriptions and skip checking the actual documents.
3. Exclude the content after `필요할 때 읽는 상세` in 00 and 03, as well as history and archived plans, from default reading. Read 01 and the 10-stage guidelines at the applicable times listed in the table above. Do not restart investigations already completed in past handoffs.
4. Briefly report the status confirmed from the documents, the purpose of the specified next work, and what to check first. If you have not yet examined the actual target, do not guess and promise exact files or check commands. If there are no additional instructions, state that you have only read the documents and wait in `WAITING FOR USER INSTRUCTION`. If follow-up work instructions have already been given in the same session, continue within that scope.
5. After actual work instructions, check `pwd`, `git status --short --branch`, the relevant files, and direct call paths. Do not treat historical document states as established current facts; derive execution identifiers internally.



<a id="case-report-and-numbering"></a>

### Recording work in progress

Perform Case preregistration and plan finalization, document modifications directly instructed by the user, and automatic transfers under the skill's criteria during work, within what the current mode permits. During a work cycle, only additions to Ody Case issues are permitted; changes to existing body text or status, and transfers, are performed in general maintenance. Do not delay preregistration or necessary cleanup while waiting for a closeout instruction. Record core modifications that meet 05's registration criteria during the same work, and do not add simple changes or a complete change list. Handle other bulk status updates at the requested closeout.

- **Case reporting:** Distinguish whether this is a new problem registration or an additional record for an existing incident, what was resolved this time, and what verification remains. Do not describe a partial fix as resolution of the entire Case, or report historical OPEN or unverified statuses as current modification tasks.
- **Case transfer:** In general maintenance, move completed or mostly resolved items, and items awaiting only real-world verification, to history while preserving the remaining conditions and original FAIL/UNRUN results. Keep only Cases with concrete modifications or actions remaining in the current list; do not leave completion-notice rows either.
- **Case numbering:** If the active list is empty, register new problems sequentially starting with Case1. If there are active Cases, use the number after the last number in the current list; do not continue from the highest number in history. Distinguish past incidents by their original number, date, and history link; register recurrences using the current sequence and link the past history. Do not create empty Cases in advance or arbitrarily renumber active Cases.

### At closeout

When the user directly instructs you to read `ender.md` for closeout, perform the document-role reconfirmation, updates, verification, and handoff specified in [ender.md](ender.md). Do not ask again for per-file modification instructions or approval of proposed edits. The end of an ordinary response, Case completion, Stage 10 completion, a session restart, or review/modification of ender itself is not an instruction to execute document closeout.

### Detailed documentation maintenance and operational skills

When Case investigation, cleanup, automatic transfer, consolidation of individual plans, or reference maintenance is needed, apply the detailed procedures in [$ody-maintenance-docs](skills/ody-maintenance-docs/SKILL.md). Mandatory startup and closeout procedures are owned directly by starter and ender and must be performed regardless of whether a skill is used.

Use the separate [$ody-job-cycle](skills/ody_skills/SKILL.md) skill for work-cycle operations. Follow [skills/README.md](skills/README.md) for standard registration and personal skill/MCP connections. Do not include all unrelated skills in startup input.
