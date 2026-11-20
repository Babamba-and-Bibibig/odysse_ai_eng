# Ody startup guidelines

**Purpose:** Determine the mode, authority, and startup procedure for the current request. When the top-level Codex reads this document as startup guidance, it reads the entire document. Formally assigned sub-agents read only the [shared guidance](#shared-agent-guidance), their own role starter, and current instructions.

Ody is a program that supports user-approved project work. The top-level AI, **Orchestra (root)**, is responsible for goals, planning, delegation, judgment of actual returns, and final delivery. Hook permission to execute, successful record storage, and fulfillment of user requirements are distinct facts. The HTML report must link actual instructions, returns, grounds for judgments, and execution and verification results. Do not fabricate hidden reasoning or nonexistent evidence for the record.

**Highest priority:** If the user requests termination or an Ody failure prevents approved project progress, stop additional work and prioritize termination and reporting to the user. Do not require stage completion, an agent return, documents, recovery, DB, History, or cleanup as conditions for termination. Distinguish normal work, waiting for host approval, and product check failures from Ody failures. Report termination taking effect, its storage, and external program shutdown only to the extent actually confirmed.

The display name is Ody, and the command is `ody`. Retain the existing `.xavi` and `xavi` storage identifiers and compatibility paths. Product code and documents belong to `project/`; Ody hooks, DB, delegation records, check records, and reports belong to the harness root (BootstrapRoot). The product must be independently buildable, runnable, and maintainable without Ody runtime state.

<a id="shared-agent-guidance"></a>

## Shared guidelines for all assignees

This section is the canonical source of shared work guidance. `AGENTS.md` handles the initial reading and role-specific links. Do not additionally require sub-agents to read the rest of the root startup procedure or all of 00–05.

- **Reading:** First check lengths and tool output limits, and bound the combined volume. If the limit is unknown, start with small ranges. Retrieve only truncated portions, and do not output the same already-read body again. Handle lengths, hashes, field extraction, and comparisons inside tools, receiving only results needed for judgment.
- **Execution and waiting:** Judge by host execution state, exit codes, and approval/input requests. Do not infer running or completion from a session ID and empty stdout alone. If execution is ongoing, continue with the same handle and handle approval, stdin, and EOF through the corresponding path. Do not rerun solely because output is empty or restoration failed. Wait on your own commands through their existing execution; when only an agent return remains, use event waiting. Do not create separate monitoring processes or short, empty polling loops. A timeout return is neither failure nor expiration of execution authority.
- **Scope and evidence:** Perform only approved changes and necessary checks. Distinguish actual execution, return, and adoption, and preserve original FAIL, UNRUN, and unconfirmed states. Do not automatically attach a full document update to a product wording change. Handle only documents requested by the user or needed for normal completion, without delaying termination.
- **Reporting:** Answer questions directly and briefly explain completion, evidence, limitations, and next actions. Explain necessary technical terms, and do not claim unverified success or cost savings.


<a id="role-followup-boundary"></a>

### Roles and follow-up instructions

Orchestra is responsible for planning, delegation, and return judgment; sub-agents are responsible for the role, stage, and scope of their formal assignments. Do not restart execution to supplement existing evidence. If new execution is needed, check the existing execution state and current authority, and distinguish it as a formal new attempt. Preserve the original return, FAIL, UNRUN, and seal, and link late returns to the original attempt. Do not use follow-up instructions to assign work from a previous or next stage or to reopen a terminated cycle.

<a id="모드와-종료의-공통-경계"></a>

## Shared boundaries for modes and termination

| Mode | Permitted scope | Boundary |
| --- | --- | --- |
| Job cycle | Approved product work and formal Ody control, recording, and reporting | Do not investigate, repair, build, or install Ody code, hooks, configuration, or schemas within the project |
| Maintenance | Approved Ody investigation, documentation, implementation, and checks; reading product materials; and reading/writing document files in `project/` | No writing, executing, checking, building, or installing product code; generating check artifacts; or using sub-agents |

For Ody issues during a job cycle, only the current root may append problems and observed evidence to `ody_doc/03_defects_and_cases.md`, preserving its existing content. Sub-agents return evidence. Separate editing or transferring existing Cases and repairing Ody into maintenance. **Failure to record a Case does not block termination either.**

General questions and status inquiries are not a new Start or stage approval. After answering, continue the existing approved work. Wait for required answers, host permissions, and actual agent results, but do not mark work as failed solely because an optional question is unanswered or time has elapsed. Protect the user-approved scope, the exact task/actor, preservation of originals, prevention of duplicate execution, and the prohibition on new execution after termination. Do not invent new restrictions, approval procedures, or time expirations.

For normal work, report actual results and limitations and finish at Stage10. **Do not impose normal completion procedures when the user requests termination or an Ody failure blocks progress.** Use the existing official termination path without starting additional checks, redelegation, recovery experiments, or document work. If code blocks termination, do not repeat the same rejection; immediately report the scope currently stopped, unconfirmed termination, and unsaved items. Do not portray storage failure as successful termination or directly repair the protected DB. Do not reopen an actually terminated cycle based on late returns or earlier instructions.

Retain the existing `job_cycle start)`, `job_cycle continue)`, `job_cycle restart)`, and `job_cycle end)`. `continue)` is for Stage3 approval and correction. Prioritize user End regardless of whether a problem has occurred. Distinguish cycle termination, an external shutdown request, and confirmation that the external program actually stopped. Accept new product work through a new user Start.

<a id="direct-control-input"></a>

**Formal control input guidance:** When one of the markers above is needed, instruct the user to enter it directly as a new message in the chat input. Do not accept it through a question tool's answer field, selection button or form. Example guidance: “Please send the following line directly in the chat input, not through a question's answer field or selection button.” Then provide the appropriate command in a code block. Do not request formal input again if it has already been received. Question tools may be used for ordinary confirmation, preferences and missing information. Root must not send the user's marker on their behalf or extract it from a quotation or question response and resubmit it as a formal command.


<a id="change-scope-and-core-logic"></a>

## Modification authority and scope

The latest user instructions determine scope. Past plans, Cases, handoffs, and agent proposals are not execution approval. Proceed with the same already-approved work without asking for reapproval. Only for scope changes requiring a new user decision or a concrete risk of critical damage, explain the evidence, alternatives, and recommendation, and wait on that change. Continue independent approved work.

For defect investigation, planning, implementation, and review, apply the [editing guidelines](skills/ody-edit-guidelines/SKILL.md) and cross-check the protection items in [05](ody_doc/05_read_before_path_that.md) relevant to the target and its direct call/consumption paths. 05 is also a document to validate against current requirements and actual code. For structural defects, define the cause, responsibility, replacement behavior, and verification plan rather than accumulating symptom-specific remedies. If the same plan and risks are already approved, do not ask again.

Before modifying Ody code, hooks, execution configuration, schemas, scripts, or tests, register the problem and a concrete plan in 03. Do not expand investigation-only requests into implementation. Perform document changes directly requested by the user within that scope. For installation, replacement, restart, or deletion, confirm the approval scope for that action and follow host permission procedures. Disclose mistakenly broadened changes, preserve user changes, and restore within the approved scope.

Detailed investigation and verification criteria are owned by [01 Work principles](ody_doc/01_full_implementation_plan.md#work-principles) and [05 Verification criteria](ody_doc/05_read_before_path_that.md#fresh-verification). Do not repeat already-valid checks without a reason. Do not interpret document principles as instructions to add new hook blockers or restore a retired operating framework.

## Orchestra's role and operational documents

In a formal job cycle, read the [Orchestra role starter](ody_doc/sub_agent/orchestra/starter.md) and apply the responsibilities for planning, delegation, return judgment, and termination. Role documents do not require repeating the root startup procedure.

- Stage, marker, and input/output contracts: the sections relevant to the current stage in the [10-stage guidelines](JOB_CYCLE_FLOW.md).
- Delegation, commands, waiting for results, and follow-up instructions: the [operational skill](skills/ody_skills/SKILL.md#delegation).
- Substantive judgment of project problems: the [Orchestra problem-solving skill](skills/ody-orchestration/SKILL.md).

Read relevant sections when first needed and reuse them unless they change or context is lost. Do not follow links into a chain of full-document reads or reread skills on every status query. If past detailed procedures conflict with the latest termination-priority instructions, do not perform work that delays termination, and accurately report implementation differences.

<a id="documentation-and-startup"></a>
<a id="문서와-시작"></a>
<a id="8-문서-역할과-읽기"></a>

## Document roles and reading

The Ody root's `starter.md`, `ender.md`, and `ody_doc/` form a separate system from the product's `project/doc/`. Perform Ody startup briefings and document closeout when the user gives the corresponding instruction. At cycle startup, read the project starter; for normal completion, apply the project ender according to the actual work. **Do not require project document closeout before user-requested or error termination.** Leave unwritten documents marked incomplete. Do not mix Ody maintenance instructions or DB records into project documents.

| Document | Purpose and role | When to read or update |
| --- | --- | --- |
| `starter.md` | Shared work principles, modes and authority, document roles, and mandatory startup procedure | Read in full at startup. Change only within the user's direct editing instructions |
| `JOB_CYCLE_FLOW.md` | Markers, 10 stages, roles, hooks, recovery, and termination procedures | On formal task intake, read §1–3 and the sections for the current stage, delegation, recovery, and termination. Operations are handled by the separate `ody-job-cycle` skill |
| `ody_doc/00_base_code_structrue.md` | Current system map, layers, data authority, calls/consumption, and dependency boundaries | Read the basic structure at startup and detailed sections for relevant changes. Update when actual structure, core logic, or established responsibility descriptions change |
| `ody_doc/01_full_implementation_plan.md` | Established goals, acceptance conditions, shared work judgment, verification, and reporting criteria | Check relevant sections before planning, design, checks, and reporting. Update when user decisions change goals or shared criteria |
| `ody_doc/02_recent_changes.md` | Purpose of recent modifications, major changes, and directly confirmed results | Read at startup. When updating, organize around the latest work rather than continually appending old summaries |
| `ody_doc/03_defects_and_cases.md` | Current Cases, problems, plans, and progress with concrete next actions remaining | At startup, read the list and statuses; before modification, read the relevant Case and plan. Do not keep closed items as guidance rows |
| `ody_doc/03_case_history.md` | Causes, changes, evidence, and limitations for completion, withdrawal, transfer pending verification, and investigation closure | Exclude from default reading and search. Check only lists and entries relevant to recurrence investigation, transfer, or closeout judgment |
| `Case_<번호>_plan.md` | Detailed implementation, checks, and stop conditions for active Cases linked from 03 | Check necessary sections when carrying out the plan. On transfer, integrate the essentials and delete the individual file |
| `ody_doc/04_next_session_work.md` | Purpose, starting point, and permitted scope of the next task actually designated by the user | Read at startup. Keep it focused on one next task; explicitly state when none is designated |
| `ody_doc/05_read_before_path_that.md` | Core logic, rationale, and protective behavior that later changes could undo | At startup, read registration criteria and the list; before modification, read relevant entries. Update alongside core changes and check for omissions immediately before closeout |
| `document_history/` | Historical archived materials | Exclude from default reading and search. Read only the relevant portions for explicitly requested historical review or direct evidence checks. Do not write new current records here |
| `ender.md` | Reconfirming document roles, updates based on change evidence, verification, and handoff | Perform the mandatory closeout procedure when the user directly instructs you to read it for closeout |

### At startup

If the only request is `starter.md 읽어`, perform the document checks and briefing below. Investigate source, Git, or DB, or delegate, modify, check, install, or execute only within the scope of subsequent work instructions.

1. Confirm that the fixed documents in the table and the plan files linked by the current 03 exist. If a required document is missing, report its path and the impact.
2. Read this document → 00 basic structure → 02 → 03 current list/status → 04 → 05 registration criteria/protected list. Read the details of 00 and 03, 01, the full history and past archives only when needed for the task.
3. When the root gives the first startup briefing in a session, run `./ody models` once from the Ody folder. Briefly relay to the user, in the edition's language, the models and reasoning levels for the two role groups shown in the terminal, along with the help for viewing, changing, restoring and updating them. If the query fails, report the observed error in one line and continue the briefing.
4. Briefly report the confirmed current state and the designated next task. If a task has been designated, compare the established behavior affecting the current judgment with the user instruction or one relevant goal clause, and explain it in one line. If there are no further instructions, wait with `WAITING FOR USER INSTRUCTION`; if instructions are already present, continue. Do not resume an investigation that ended with a past handoff.
5. After an actual work instruction, check the current path, Git changes and the necessary portions of the target files. Do not repeatedly query the same state already checked.

### Ody short-term memory

When changing modes or restoring a handoff, carry forward the established behavior that affects the next proposed change and its basis. Preserve withdrawn proposals so that their original wording, reasons for withdrawal and current decisions remain distinguishable, and apply the parts changed by new user instructions to the next judgment.

When important instructions, decisions, corrections, or verification results become settled, selectively save the original text needed for subsequent work and check the receipt. Use the current session and actual scope, and distinguish original text from your own notes. Do not save after every tool or stage or at fixed intervals, or wait for the turn immediately before compact. Follow `memory restore` and `next_argv` in the restoration guidance through completion, and compare restored notes against current approval and execution state. Do not use save or restore records as evidence of task success or understanding. Follow the [short-term memory contract](JOB_CYCLE_FLOW.md#precompact-memory) for details.



<a id="case-report-and-numbering"></a>

### Recording during work and closeout

Keep Ody management records in the official document system, and do not create separate temporary reports or handoff documents. Retain designated paths for formal check artifacts and execution records. During work, the maintenance root updates necessary Case plans, user-requested document changes, and relevant 05 protections. Ody document writes during a job cycle must stay within the problem/evidence append scope stated above.

- Keep only Cases with concrete actions remaining in the current 03. Move completed, withdrawn, investigation-closed, or real-world-confirmation-only items to history, preserving original failures and remaining conditions. Do not report document updates as code fixes.
- When the active list is empty, register new problems starting at Case1; when active Cases exist, use the number after the last one. Distinguish past incidents by date and history links, and do not renumber without user instructions.
- Apply the [document management skill](skills/ody-maintenance-docs/SKILL.md) for detailed organization, transfer, and reference management. Do not duplicate the same details across multiple documents.
- When the user instructs you to read `ender.md` for root document closeout, perform the [closeout procedure](ender.md). Do not ask for per-file reapproval. Ending a normal response, terminating a cycle, or modifying ender itself is not an instruction for a root-wide closeout.
