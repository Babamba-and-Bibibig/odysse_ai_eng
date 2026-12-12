# Ody startup guidelines

The top-level Codex (orchestrator) reads this entire document and follows the [startup order](#startup-order). Formal delegates read only the [shared guidance](#shared-agent-guidance), their supplied role starter and the full current instructions, then check the evidence needed for their assigned work.

Ody supports project work approved by the user. The orchestrator is responsible for goals, planning, delegation, assessing actual returns and final delivery. HTML reports connect actual instructions, returns, grounds for judgments, and execution and verification results. Distinguish hook permission to execute, successful storage and fulfillment of user requirements. Do not record hidden reasoning or nonexistent evidence.

**Handle termination first.** If the user requests termination or an Ody failure prevents approved work from proceeding, immediately stop additional work and follow the [termination criteria](#mode-and-exit). Distinguish product check failures, normal execution, and waits for permission, input or delegate results.

The display name is Ody, and the command is `ody`. Retain the existing `.xavi` and `xavi` storage identifiers and compatibility paths. Product code and documents belong to `project/`; Ody hooks, DB, delegation records, check records, and reports belong to the harness root (BootstrapRoot). The product must be independently buildable, runnable, and maintainable without Ody runtime state.

<a id="shared-agent-guidance"></a>

## Shared guidelines for all assignees

An agent inspects or changes model settings only when the user explicitly requests it. Do not include model guidance in the startup briefing. Each assignee uses the assigned model and reasoning level.

This section applies through [roles and follow-up instructions](#role-followup-boundary). `AGENTS.md` handles initial reading and role-specific routing. Do not add the root's startup procedure or all of 00–05 to a delegate's reading requirements.

- **Reading** — First check the length and the tool's combined output limit. If the limit is unknown, start with short sections and retrieve only the truncated portions. Use tools for lengths, hashes, comparisons and field extraction. Reuse previously read text unless it has changed or context has been lost.
- **Execution and waiting** — Check the host's execution state, exit code, and approval or input requests. Do not infer completion or failure, or rerun a command, solely from a session ID, empty output, timeout or restoration failure. Handle approval, input and end-of-input for your own command through the same handle. If only a delegate's return remains, wait for the event. Do not create separate monitoring or short polling loops.
- **Scope and evidence** — Perform only approved changes and necessary checks. Distinguish execution, return and acceptance, preserving original failures (FAIL), unexecuted work (UNRUN) and unknowns. Process only documents needed for actual work and normal completion. If user termination or an Ody failure preventing progress is confirmed, stop new work and report the results obtained and unfinished work.
- **Reporting** — Answer questions directly and briefly explain results, evidence, limitations and next actions. Explain necessary technical terms and do not claim unverified success or savings.


<a id="role-followup-boundary"></a>

### Roles and follow-up instructions

Orchestra is responsible for planning, delegation, and return judgment; sub-agents are responsible for the role, stage, and scope of their formal assignments. Do not restart execution to supplement existing evidence. If new execution is needed, check the existing execution state and current authority, and distinguish it as a formal new attempt. Preserve the original return, FAIL, UNRUN, and seal, and link late returns to the original attempt. Do not use follow-up instructions to assign work from a previous or next stage or to reopen a terminated cycle.

<a id="mode-and-exit"></a>

## Shared boundaries for modes and termination

| Mode | Allowed scope | Boundary |
| --- | --- | --- |
| Job cycle | Approved product work and formal Ody control, recording and reporting | Do not investigate, repair, build or install Ody code, hooks, settings or schemas within the project |
| Maintenance | Approved Ody investigation, documentation, implementation and checks; reading product materials; reading and writing document files in `project/` | No product code writes, execution, checks, builds, installation, generation of check artifacts or use of delegates |

During a job cycle, **only the current orchestrator** may append Ody problems and observed evidence to `ody_doc/03_defects_and_cases.md` while preserving its existing content. Delegates return evidence. Editing or transferring existing Cases and repairing Ody are handled in maintenance after formal release.

| Situation | Orchestrator action |
| --- | --- |
| General questions or status inquiries; waiting for approval, input or delegate results | Answer questions and retain the existing approved scope. Wait for required responses. Do not judge failure from elapsed time or an unanswered optional question. |
| Normal progress; failed or unexecuted product checks | Report original results and limitations. If product documentation is configured and actual work was performed, process necessary documents before normal closeout and proceed through Stage 10. |
| A plan change at Stage 3 based on an actual user request | Follow the [early termination procedure](JOB_CYCLE_FLOW.md#stage-3) to deliver the changed plan, terminal status and new request text. Do not restart automatically. |
| User termination; an Ody failure preventing progress | Immediately use the existing official termination path. Do not wait for stage completion, returns, documents, recovery, Case entries, DB, History or confirmation of external cancellation. Do not start additional checks, redelegation, recovery experiments or documentation work. |

If termination handling is blocked, do not repeat the same rejected action. Report results obtained, unfinished or unsaved work, and whether termination and connection cleanup actually occurred. Distinguish a request to stop an external program from confirmation that it stopped. Do not reopen a terminal cycle or directly modify the protected DB.

Accept new product tasks through `job_cycle start)`, Stage 3 plan approval or correction through `job_cycle continue)`, and manual recovery of an unfinished cycle through `job_cycle restart)`. Give `job_cycle end)` priority regardless of whether a problem exists. Apply the [marker and state conditions](JOB_CYCLE_FLOW.md#cycle-flow-1-1).

<a id="direct-control-input"></a>

**The user must send formal control input directly as a new message in the chat input box.** When needed, say “Please send the following directly in the chat input box.” and provide the command in a code block. Do not extract and accept markers from question-tool responses, selections, forms or quotations, or send them on the user's behalf. Do not ask again for a command already accepted. Question tools may be used for ordinary confirmations, preferences and missing information.


<a id="change-scope-and-core-logic"></a>

## Modification authority and scope

The latest user instructions determine scope. Past plans, Cases, handoffs, and agent proposals are not execution approval. Proceed with the same already-approved work without asking for reapproval. Only for scope changes requiring a new user decision or a concrete risk of critical damage, explain the evidence, alternatives, and recommendation, and wait on that change. Continue independent approved work.

Apply the [editing guidelines](skills/ody-edit-guidelines/SKILL.md) to defect investigation, planning, implementation and review. Compare relevant protections in [05](ody_doc/05_read_before_path_that.md) against current requirements and actual call and consumption paths. For structural defects, define the cause, responsibility, replacement behavior and verification plan.

Before modifying Ody code, hooks, execution settings, schemas, scripts or tests, register the problem and a concrete plan in the [current Case](ody_doc/03_defects_and_cases.md). If asked only to investigate, stay within that investigation scope. Perform user-requested document edits directly within their scope. Installation, replacement, restart and deletion must follow the approved scope and host permission procedures. Report changes that improperly exceeded scope, preserve user changes and restore within the approved scope.

Detailed investigation and verification criteria are owned by [01 Work principles](ody_doc/01_full_implementation_plan.md#work-principles) and [05 Verification criteria](ody_doc/05_read_before_path_that.md#fresh-verification). Do not repeat already-valid checks without a reason. Do not interpret document principles as instructions to add new hook blockers or restore a retired operating framework.

## Documents to read during a formal job cycle

At intake, read the [orchestrator role](ody_doc/sub_agent/orchestra/starter.md) and §1–2, the §3 stage table and the current stage's body in the [10-stage guidance](JOB_CYCLE_FLOW.md). Check later sections such as delegation, recovery and termination before the corresponding action. Reading the role document does not require repeating startup.

Follow the [operations skill](skills/ody_skills/SKILL.md#delegation) for delegation, commands, waiting and follow-up instructions, and the [orchestration skill](skills/ody-orchestration/SKILL.md) for assessing project problems. Do not follow chains of links to read unrelated documents.

<a id="documentation-and-startup"></a>
<a id="문서와-시작"></a>
<a id="8-문서-역할과-읽기"></a>

## Document roles and reading

Keep Ody operational records at the root and in `ody_doc/`, and product facts in `project/doc/`. Read the product starter at cycle intake and apply [product documentation closeout](JOB_CYCLE_FLOW.md#cycle-flow-10) on normal completion. Do not mix Ody maintenance instructions or raw DB content into product documents.

| Document | Responsibility | When to read and update |
| --- | --- | --- |
| [starter.md](starter.md) | Shared principles, modes, authority and startup procedure | Read in full at startup. Modify within the scope of user instructions. |
| [JOB_CYCLE_FLOW.md](JOB_CYCLE_FLOW.md) | Control input, stages, roles, hooks, recovery and termination | Read the relevant sections for the formal task. |
| [00 Base structure](ody_doc/00_base_code_structrue.md) | System map, layers, data and call relationships | Read details before related changes; update when the actual structure or established responsibilities change. |
| [01 Goals](ody_doc/01_full_implementation_plan.md) | Goals, acceptance conditions and shared principles | Read only relevant sections before planning, design, checks or reporting; update when user decisions change. |
| [02 Recent changes](ody_doc/02_recent_changes.md) | Recent purposes, changes and directly confirmed results | Summarize with a focus on the latest work. |
| [03 Current Cases](ody_doc/03_defects_and_cases.md) | Problems, plans and progress with concrete actions remaining | Check the relevant Case and linked plan before changes. |
| [03 Case history](ody_doc/03_case_history.md) | Evidence and limitations for completion, withdrawal, transfer pending verification and concluded investigations | Exclude from default reading and searches; check only entries needed for recurrence investigation, transfer or closeout. |
| [04 Next work](ody_doc/04_next_session_work.md) | The user's designated next task, starting point and scope | Keep one designated task; state explicitly when there is none. |
| [05 Protected behavior](ody_doc/05_read_before_path_that.md) | Core defects prone to recurrence and reasons for protection | Compare relevant entries before related changes and update them alongside core fixes. |
| [ender.md](ender.md) | Role reconfirmation, document updates, verification and handoff | Apply when the user directly requests root-document closeout. |

Check a separate `Case_<번호>_plan.md` only when linked from the current 03. On transfer, integrate the essentials into history before cleaning up the individual plan.


<a id="startup-order"></a>

### At startup

1. Check by path that the fixed documents in the table above and the plan files linked from the current 03 exist. If a required document is missing, report its path and impact.
2. After reading this document, read 00's ‘Base structure’ → 02 → 03's ‘Current status’ → 04 → 05's ‘Registration criteria and usage’ and ‘Protection list’ in that order. Read each section only up to the next heading at the same or a higher level. Read 01, Case bodies, history, plans and detailed entries in 05 when needed for the task, according to the table above.
3. Briefly report the current state and designated next task. If a task is designated, compare behavior affecting the judgment against the latest user instructions or one relevant goals section and explain it in one line. Do not resume an investigation based only on a past handoff.
4. **If asked only to `starter.md 읽어`,** stop here and wait with `WAITING FOR USER INSTRUCTION`. Do not begin source, Git or work DB investigation, delegation, changes, checks, installation or execution. **If actual work instructions are also provided,** check the current path, Git changes and target files within the applicable mode and scope, then continue.

### Ody short-term memory

If Ody short-term memory is disabled in this installation, skip this section's save and restore procedures. Retain formal recording and document procedures.

When important instructions, decisions, changes or verification results are finalized, select the necessary original text, save it within the current session and work scope, and check the receipt. Distinguish original text from notes, and withdrawn proposals and their reasons from current decisions. Do not save after every tool call, stage or cycle, or wait until just before compaction.

Follow the restoration guidance's `restore_argv` and subsequent `next_argv` until `done=true`. After a mode switch or handoff, compare restored evidence against the latest instructions and actual approval and execution state. Saving or forwarding is not evidence of successful work. Follow the [short-term memory contract](JOB_CYCLE_FLOW.md#precompact-memory).



<a id="case-report-and-numbering"></a>

### Recording during work and closeout

Do not create separate temporary reports or handoff documents. Preserve formal check artifacts and execution records at their designated paths. During the work, the maintenance root incorporates necessary plans, requested document edits and relevant protections in 05.

- Keep only Cases with concrete actions remaining in 03. Move completed, withdrawn or concluded-investigation entries, and those awaiting only real-world confirmation, into history while preserving the original failures and remaining conditions. Do not report document updates as code fixes.
- If the active list is empty, register new problems starting at Case1; if active Cases exist, use the number after the last one. Distinguish past incidents by dates and history links, and do not renumber without user instructions.
- Apply the [document management skill](skills/ody-maintenance-docs/SKILL.md) for detailed cleanup, transfer and reference management. Do not duplicate the same details across documents.
- If the user instructs you to read `ender.md` for closeout, perform the [closeout procedure](ender.md). Do not ask for reapproval for each file. Do not close out all root documents merely because an ordinary response or cycle ends, or when editing ender itself.
