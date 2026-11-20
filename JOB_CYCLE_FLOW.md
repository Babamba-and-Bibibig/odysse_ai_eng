# Ten-Stage Work Cycle Guidelines

This is an operating guide for the orchestrator to understand the meaning and sequence of a work cycle and
know what to assess, instruct, and verify at each Stage. It also explains the role-specific starter paths and initial
instructions to give subagents, and how Ody responds to and records hook calls from Codex.

For modification principles that preserve the user-approved scope and core logic, follow [starter.md](starter.md#change-scope-and-core-logic); for detailed investigation, verification, and reporting standards, follow [the work principles in 01](ody_doc/01_full_implementation_plan.md#work-principles); for model selection, follow [Delegation in the operations skill](skills/ody_skills/SKILL.md#delegation).
For document roles and mandatory startup procedures, follow [starter.md](starter.md); for mandatory closeout procedures, follow [ender.md](ender.md); for detailed Case organization and transfer procedures, follow [the document management skill](skills/ody-maintenance-docs/SKILL.md). This document defines how formal work cycles operate.
A workflow being documented does not mean it has actually been verified on the current installation or host.

> **Modification protection: Do not modify this document unless the developer user explicitly instructs Codex to modify it directly.**

<a id="cycle-flow-1"></a>

## 1. Authority and Terminology

Decisions are governed by the latest user instructions, starter.md, and the operating rules in this document. Verify actual execution state and support
using current code, call paths, and stored evidence; do not invent behavior or success based on documentation alone.

- A **work cycle** is the formal unit of work connecting the request, planning, approval, implementation, verification, reporting, and termination of one user task.
  Its purpose is for the orchestrator to take responsibility for planning, delegation, review of returns, decisions, and final delivery for a task,
  and finish it by linking actual instructions, returns, and verification results through DB records. Multiple cycles can run sequentially in one session,
  and one unfinished cycle can continue across multiple sessions.
- A **Stage** is the current activity among the ten stages below. An **attempt** distinguishes repeated execution of the same Stage.
  Preserve previous instructions, returns, failures, and decisions even when retrying.
- A **canonical record** is a DB record that finalizes a cycle's stages, instructions, returns, and decisions. **Project History** is
  the linkage history connecting projects, sessions, and cycles with reports and termination. A **raw trace** is the specified original text actually observed or submitted.
  Do not conflate the responsibilities or original sources of these three records.

**A work cycle terminates automatically when it ends. This includes both successful Stage 10 completion and termination without completion due to an error; it does not wait for a separate termination keyword.** Follow §3.10 for actual termination recording and unbinding, and return to normal maintenance mode after termination. Distinguish termination from ongoing states such as waiting for approval, answers, execution permission, or worker results.

<a id="cycle-flow-1-1"></a>

### 1.1 Four Markers That Identify Formal Requests

When requesting a marker, follow the [direct chat input guidance](starter.md#direct-control-input). Do not accept control commands through selectable responses in a question tool. Distinguish ordinary questions and quotations from control input.

| User input | Permitted circumstances and meaning |
| --- | --- |
| The first non-empty line starts with `job_cycle start)` | Accept a new task at Stage 1 when no unfinished cycle is linked. |
| The first non-empty line starts with `job_cycle continue)` | Accept approval or corrections to the plan only after the orchestrator has written, checked, and delivered the complete Stage 2 plan and the state is exactly Stage 3 `Waiting(UserApproval, resume_at=UserApproval)`. |
| The first non-empty line starts with `job_cycle restart)` | Link an existing unfinished cycle that requires manual recovery because of a problem to a new root execution. Preserve the actual input, including any explanation after the command, and also check the storage conditions in §5.2 in a new turn of the same session or in another session. |
| The first non-empty line starts with `job_cycle end)` | Open the termination procedure for an existing cycle that the user wants to end manually because of a problem. Preserve explanations and follow-up requests after the command, along with the original text, and do not turn incomplete work into success. |

Do not execute a mistyped marker or a marker placed mid-sentence on the first content line as a command. Instead, explain the four exact markers and where to enter them in the edition's language. Leading whitespace and blank lines are allowed. This guidance preserves the original ordinary input, current state, and existing waiting context; it does not substitute for approval, recovery, or termination. No re-entry is needed if the marker is part of an explanation or quotation.

Use the `계속` marker only at Stage 3. The `복구` and `종료` markers are manual interventions for problems, not required inputs for normal progress or automatic termination.

**Distinguishing input from stored records:** A new command is recognized only at the beginning of the first nonempty line (leading indentation spaces are allowed). If that line contains different current-version markers, reject it; preserve the remaining lines as descriptive data. Markers in the middle of a sentence, backticks, quotations, code blocks or JSON responses are not new commands. If pasted text itself begins with a command on its first line, it will be accepted as a command, so use a report title or quotation format. For already stored canonical/raw/History records, validate the exact original text, session/turn and linkage, then also recognize the inclusion rules in effect at the time; do not turn stored records into new commands. **Consuming termination input:** Classification and receipt of new termination input and ending a response at an actual Stop use the same first-line rule. Retain checks for conflicts with other control markers, actual user authority and duplicates; do not require a standalone re-entry. Do not reproduce a previous completion report as the result of follow-up work requested alongside it.

Questions, explanations, status inquiries, and ordinary work requests that do not meet the marker and state conditions do not grant formal authority to proceed.
For a linked cycle, retain the same mode, monitoring, and restrictions, and automatically hand off normal session interruptions using the actual input.
If an error ends the cycle, terminate it automatically under §3.10. Automatic handoff and manual recovery apply only to cycles that have not yet ended; observing input or handing it off alone does not advance a stage.
Do not mix different markers on the first command line or interpret similar natural-language expressions as formal markers.

Before the user declares the transition to operations, Bootstrap self-modification, diagnosis, verification, and installation are development work outside a cycle.
However, if the user directly includes the start marker in an actual production task, perform a formal cycle even during development.
The AI must not synthesize or send markers on the user's behalf, or ask the user for workaround input, for maintenance or testing convenience.
When a problem requires manual intervention, it may explain the meaning of the recovery and termination markers.

Use `계속)` only for the Stage 3 plan decision. Do not reuse it for progression after Stage 4, answering questions, retries, recovery,
or termination. Distinguish authority checks for actual formal progression from approval to maintain the code implementing those checks.
Neither natural-language “continue” nor a new turn reopens a terminated cycle. After termination, first identify the current mode and the target
of the follow-up work. Perform approved Ody maintenance in normal mode, and accept new product changes through a formal start.

<a id="cycle-flow-2"></a>

## 2. Role Boundaries

| Actor | Responsibilities |
| --- | --- |
| User | Defines the task and approval scope, approves or corrects the overall plan, and chooses manual recovery or termination when problems occur. |
| Orchestrator | Interprets requests, develops the overall plan, issues stage-specific instructions, reviews actual returns, records decisions, evidence, and next actions, and makes the final delivery. |
| Subagent | Performs only one assigned role at the designated Stage and returns actual results. Does not decide progression to the next Stage or acceptance of results on the orchestrator's behalf. |
| Codex | Executes tools and subagents and sends hook events to Ody at supported points. Codex is also responsible for worker execution resources and their automatic release. |
| Ody | Receives hook inputs and protected commands, validates stage, authority, provenance, and bindings, and provides the prescribed DB records and currently permitted operations. The orchestrator assesses the validity of the content. |

**Codex calls the hooks; Ody is the harness that receives those calls.** This is not a structure in which
a separately named hook is called whenever the Stage changes. The same tool, input, and return hooks are handled differently
according to the current Stage and stored state. Stage transitions are finalized through the orchestrator's decisions referencing actual evidence and Ody's state validation.

<a id="cycle-flow-2-1"></a>

### 2.1 When Hooks Are Called and How Ody Handles Them

The current Ody configuration registers the following 11 events. Actual invocation depends on Codex loading and trusting the hooks and on support
in the relevant execution path. Do not assume that every tool result or internal executor state is observed.

| Hook event | When it occurs | What Ody does and what the orchestrator must know |
| --- | --- | --- |
| `SessionStart` | Session start | Observes startup initiation. Does not create authority to create, approve, or recover a cycle. |
| `UserPromptSubmit` | User input submission | Compares the four markers with stored state. Links formal input and provides currently permitted operations. Recovery guidance for a new session's first input and observation of candidate answers to questions also occur at this boundary. |
| `PreToolUse` | Before supported tool execution | Checks the current root, input, and state of protected cycle commands. For delegation creation, checks the stored instruction and initial review; for follow-up execution, checks the latest return review and one-time reservation. Rejects unauthorized worker operations before execution. |
| `PostToolUse` | After a supported tool result returns | Links actual protected-command execution results and delegation-call results to the original request. Worker-creation and instruction-receipt acknowledgments are not the worker's final results. |
| `SubagentStart` | Subagent execution starts | Links the reserved role and instruction to the actual worker's execution identity. A start event alone does not prove that the original file was read or the work completed. |
| `SubagentStop` | Subagent stop candidate or final response | First retains the actual return's original text and links it to the original delegation. Records the reason if formal incorporation is deferred; even a stored return is not yet an orchestrator-accepted result. |
| `PreCompact` | Before conversation summarization or compaction | Records an observation of formal affiliation and, if the corresponding canonical context exists, stores pre-compaction continuity information. |
| `PostCompact` | After conversation summarization or compaction | Checks stored continuity. Reconnects actual returns that were retained but whose formal incorporation was deferred, through the existing recovery boundary. Does not create Stage success. |
| `PermissionRequest` | Executor permission approval request | Observes the original text of an actual approval request under formal affiliation. Ody neither decides user approval on the user's behalf nor advances a Stage through observation alone. |
| `Interrupt` | Receipt of the user's request to interrupt root execution | Observes actual receipt. Does not mean that worker cancellation, task termination, failure handling, and Stage transition have all completed. |
| `Stop` | Root response stop candidate | Determines whether the response may end according to stored incomplete, user-waiting, or terminated state. Follow §3.10 for final termination's History linkage and unbinding. |

Ordinary tool Pre/Post events received in a Bound workspace are also within the scope of automatic trace recording.
Observation records do not grant execution authority. Delegation-tool calls and results, pre-execution rejections,
decisions and evidence submitted through protected commands, and prescribed returns and operational observations are recorded through existing paths.
Do not synthesize success or failure records for tool failures with no Post event or for unobserved content.
Ciphertext hashes and receipt acknowledgments do not prove that a worker received or incorporated plaintext.

<a id="precompact-memory"></a>

**Mandatory save timing for Ody Short-Term Memory:** `Ody단기기억` is Ody's feature for storing and restoring original work text. During work in which important instructions, decisions, modifications, or verification results become final, the top-level orchestrator selects necessary new content, saves it with `memory save`, and checks the receipt. In both normal mode (maintenance) and work cycles, use the current formal session and actual maintenance/cycle scope. Do not wait for a new decision opportunity immediately before automatic compaction. Do not save at every stage or tool call, or repeatedly copy the entire history.

- The orchestrator selects important content essential to the current work. From the latest objective and approved/permitted scope, actual changes and decisions, confirmed PASS/FAIL/UNRUN and uncertain effects, ongoing/waiting work, remaining requirements, and next permitted actions, save **the selected original text itself unchanged** in `sections`, including necessary user instructions, conditions, commands, errors, identifiers, and results. Do not re-summarize or paraphrase selected content or replace it with reference paths alone; retain its source as well. Distinguish decisions and notes newly written by the current orchestrator from quoted original text, and do not invent observations.
- Provide `title`, `summary`, and `sections`, and fill in the required string sections `objective, scope, changes, decisions, verification, remaining, next_action, references`. `title` and `summary` are lookup information and do not replace the original-text preservation body. Saving identical content reuses the file, while a save sequence number distinguishes the new save. Do not reread content just to check what was saved moments ago.
- `PreCompact` freezes the list of unconsumed saves for that session/scope as one batch, and `PostCompact` marks only completion of that same boundary. Redelivery of the same unfinished boundary retains the same batch; late saves remain for the next batch. The hook does not select new original text or run the same orchestrator again. Do not add manual compaction, a separate AI, periodic saving, or monitoring.
- After compaction, execute `restore_argv` from the brief notice and, if `next_argv` is present, follow it until `done=true`. Set the output limit to at least 6000 tokens per call, and read the original JSON by concatenating the `chunk` values for the same entry. Ody reads only the current UTF-8 page of the verified original text (up to 4096 bytes) and records the read position after a successful stdout write/flush. Delivering a save's last page automatically deletes its body, page information, and index entry. Merely receiving a notice or executing the lookup-only `memory read` does not complete consumption. Neither the user nor the model deletes files directly.
- On output failure, preserve the original text and read position. Cleanup failure after output remains in a small checkpoint and is resumed at the next save/restore/compaction hook. If an error says output succeeded but the receipt/cleanup failed, rerun the same restore command. Ody redelivers unrecorded pages; for already recorded pages, it returns only the current position and next argv, without the body. It does not delete new save sequence numbers or other sessions/scopes, and after a whole batch has been read, only a small receipt for duplicate-execution detection remains. Do not record successful stdout delivery as actual model understanding.
- Reuse restored memory in the current context. Before execution, recheck the current formal state, approval, role, and uncertain effects; do not treat memory as original DB records, actual user input, or new execution authority. Report storage/output failures as incomplete. Do not guarantee automatic preservation of content created after the last save.

**Host and responsibility boundaries:** The public PreCompact waits for hook command completion but does not give the same root model a new selection turn. Do not add a new model execution or compaction blocking. Selection belongs to the orchestrator; storage, freezing, range reads, output receipts, and cleanup belong to Ody.

<a id="cycle-flow-2-2"></a>

### 2.2 Obtaining Currently Permitted Operations

Ody's `next_operation` explains the current Stage and attempt, required inputs,
decision options, execution commands, and expected effects based on a single read of canonical state. Hook responses to formal input and `cycle status` use the same contract.

The orchestrator uses the returned executable, argv, and stdin instructions. It does not guess paths, identifiers, the current head, or decision types,
or arbitrarily adapt old commands to a new state. It writes semantic decisions and work content itself.
Use existing Ody paths to retrieve original text and pass verified values. Refresh the query only when new state is needed.

Keep the returned object unchanged in a tool variable and use the current command's `stdin_delivery_instructions`, execution environment,
required inputs and authority for actual execution. Apply the [status display example](skills/ody_skills/references/assistance.md#displaying-a-current-status) in the same call. Output the content, changes and failures the model needs for a new judgment.
Do not output instructions, identifiers or original text again if they have already been reviewed and remain unchanged. First read and assess
new required conditions, alternatives and review guidance, or those absent from context. Do not turn reduced output into omitted execution conditions.
If the actionable contract specifies `stdin.origin=InlineArgument`, insert the authored original text unchanged into the provided argv's
`--stdin-text` position, shell-quote each argument, and submit a single command with `tty=false` and empty stdin/EOF. Ody calculates
`auto` hash and length values from the actual argument. Do not create a SHA256 helper, PTY check or split transfer for this path.
Pass original text exceeding the OS argv capacity through the existing stdin contract in `details_argv`. Only then distinguish PTY payload writes
from waiting for command completion after the final EOF, and do not automatically rerun an already-started command after a transfer failure.
Apply the current contract's `project_shell_command_prefix` to the body of project program commands.
Submit official Ody control and capture/seal operations as standalone commands using the provided executable and argv, without this prefix, environment assignments or redirects.
Use actionable `argv`/`argv_bindings` directly; do not confuse them with the separate `inline_input` in a full response.
Follow the [document-checking guidance](skills/ody-maintenance-docs/references/document-system.md#문서-확인) for reading official documents and checking Git.
Handle lengths, hashes, structured copying and list generation inside the tool execution that uses those values. For a submission already decided on,
check its actual exit code and receipt, then continue through any necessary `refresh_argv` query in the same execution.
Do not create an intermediate response that returns only counts or success to the model and then passes the same values back again.
Return the actual decision material at boundaries requiring a new choice, failure handling, user approval, or review of instruction/return content.

Read declared Ody evidence using direct `wc -c`, `shasum -a 256`, and restricted `sed -n` on absolute paths permitted by the current gate. Extract fields from already received JSON using the currently provided official `assist` and tool variables. Do not assume stdin pipelines or Python qualify as reading exceptions.
For shared instructions and execution evidence, specify the exact absolute file path in the read command. Do not prepend
a project shell prefix to a BootstrapRoot-relative path and thereby change the read target. Do not regard Python itself as read-only
or hide paths in JSON arguments. Do not output the entire original text to the model and then extract it again.

`cycle plan`, `judge`, `approve`, `correct`, `dispatch`, `dispatch-review`, `followup-review`,
`clarify`, `recovery`, reporting and termination commands, and similar operations require protected execution bound to the current formal request.
When the orchestrator calls a command, Codex's Pre hook checks execution conditions, the Ody command stores evidence and results,
and the Post hook links the actual result to the original call. Do not bypass hook or command failures by modifying the DB directly.

<a id="cycle-flow-2-3"></a>

### 2.3 The Orchestrator's Responsibility for Problem Solving

A work cycle aims to complete the user's task through planning, implementation, verification, and reporting, with supporting evidence. The orchestrator must not substitute passing stages or a worker's completion declaration for success; it is responsible from the emergence of a problem through the resolution decision and final delivery.

- When a problem occurs, distinguish user expectations, confirmed failures, actual execution scope, candidate causes, and unknowns. Do not conflate product failure, Ody rejection, auxiliary-tool errors, uncertain effects, and normal waiting. Preserve failures and valid prepared materials, and find currently permitted recovery options.
- The orchestrator first checks and interprets already stored instructions, returns, decisions, and execution evidence through the current binding's DB and official queries. Do not recall a worker with questions already answered in the records; instruct the current role only to obtain missing new observations, make corrections, or perform verification. Distinguish query time, input identity, and unstored/uncertain scope; do not expand query permission into execution authority or unchanged repeated queries. Follow §4.2 for formal follow-up instructions after an actual return.
- Include concrete resolution questions the current role can answer, decision evidence, modification scope, and verification criteria in the existing delegation item. Investigate other paths sharing the same cause, but do not indiscriminately change implementations with different semantics. Do not decide on rewriting, expanding investigation, or termination before confirming the cause.
- Divide only independent work within the current contract's supported scope. Establish sequence and ownership for work depending on previous results, shared state, or the same files. Do not treat increasing worker count or repeatedly sending lengthy background as progress.
- Review actual returns and evidence to decide acceptance or rejection, and check the full input→processing→storage→consumption flow and protected behavior. A sum of individual successes does not prove overall success. If conflicts remain, explain the evidence and impact of each option, and obtain any necessary user decision.

Apply the decision procedure in [the orchestrator problem-solving skill](skills/ody-orchestration/SKILL.md) to the work at hand. Existing Stages, models, approval, input/return formats, records, hooks, follow-up instructions, and waiting follow §3–4 and the operations skill. New principles or external research do not justify expanding existing execution authority or bypassing hooks.

<a id="cycle-flow-3"></a>

## 3. The Ten Formal Stages

The orchestrator performs Stages 1–3 and 10 directly. Stages 4–9 use current-session subagents in the corresponding roles,
regardless of task size. The orchestrator's role document is `ody_doc/sub_agent/orchestra/starter.md`;
do not inject it into subagents instead of their own role documents. There is also no need to read all role starters additionally at startup.

| Stage | Activity | Responsible role and starter path to include in the initial instruction |
| --- | --- | --- |
| 1 | Receive user instructions | Performed directly by the orchestrator |
| 2 | Overall planning and self-check | Performed directly by the orchestrator |
| 3 | User approval or correction | The orchestrator processes the user's choice |
| 4 | Detailed planning | planning — `ody_doc/sub_agent/planning/starter.md` |
| 5 | Implementation | code — `ody_doc/sub_agent/code/starter.md` |
| 6 | Independent review | review — `ody_doc/sub_agent/review/starter.md` |
| 7 | Correct approved findings | correction — `ody_doc/sub_agent/correction/starter.md` |
| 8 | Focused testing | test — `ody_doc/sub_agent/test/starter.md` |
| 9 | Evidence-based reporting | report — `ody_doc/sub_agent/report/starter.md` |
| 10 | Final delivery and termination | Performed directly by the orchestrator |

The decision names below are guidance for understanding the normal flow. For actual execution, use the currently permitted operations in §2.2.
Initial instruction registration, review, execution, and return receipt for Stages 4–9 all follow the sequence in §4.

<a id="stage-1"></a>

### 3.1 Stage 1 — Receive User Instructions

- The orchestrator checks the goal, target, and constraints in the actual original request and records its summary of this work cycle's purpose and work. Preserve the user's original text unchanged; do not overwrite it with the summary.
- If only the start marker is entered or no work is specified, always ask the user what work to perform in this cycle. If a purpose can be inferred from the preceding conversation, present that inference for confirmation, for example, “Is ○○ the purpose of this work cycle?” Do not adopt an inference or work from a previous session as this cycle's confirmed purpose without user confirmation.
- If the start input clearly describes the work, summarize it. If the goal, target, or scope is unclear or would require the orchestrator to fill in gaps by inference, confirm those parts with the user. Before the user answers, do not arbitrarily supply a purpose or enter the next stage with `RequestAccepted`.
- Ody checks the start conditions at `UserPromptSubmit` and records the user request and cycle linkage.
- If waiting for clarification is necessary, use the currently permitted `ClarificationRequired` and record the actual answer through the existing clarification-wait and resume procedure. Preserve the clarification question, user answer, and final purpose summarized by the orchestrator with their links intact. If the answer is still unclear, ask again only about the necessary parts.
- Once the purpose is confirmed, the orchestrator submits a `RequestAccepted` decision and its grounds, including the purpose, target, and main constraints, and proceeds to Stage 2. Purpose confirmation does not substitute for plan approval at Stage 3. If the user requests termination before answering, truthfully record that the purpose remains unconfirmed and follow the existing manual termination procedure.

<a id="stage-2"></a>

### 3.2 Stage 2 — Overall Planning and Self-Check

- Following the original Stage 1 request and the [product work scope criteria](ody_doc/01_full_implementation_plan.md#request-scope-and-cycle-work-unit), record in the existing plan the current evidence for each requested fix or feature, the outcomes to group in this cycle, and reasons for deferral. Link the items in the version approved at Stage 3 to subsequent instructions and final results.
- Orchestra plans the goals, scope, non-goals, implementation direction, risks, required checks and completion criteria.
  When creating a new check, distinguish the product behavior that must be reached after preparation, the checks permitted during implementation, and the results to observe in independent verification.
  Confirm actual support for key dependencies first, and do not repeatedly investigate material already checked.
  Limit initial file exploration to current source, manifests and necessary documents. Do not mix generated records such as target and validation
  into recursive listings; when historical evidence is needed, read only the relevant records separately.
- Save the full plan with `cycle plan`, review it directly, and deliver it to the user.
- When ready, enter the Stage 3 approval wait with a `PlanReadyForApproval` judgment.
  Ody stores the original plan and judgment separately and does not authorize Stage 4–8 product work before approval. Limited reporting of actual partial work follows [separate reporting authority](#partial-report).

<a id="stage-3"></a>

### 3.3 Stage 3 — User Approval or Correction

- If a plan decision is needed, instruct the user to send `job_cycle continue)` and their actual approval or correction directly in a new chat message. Use question tools only to clarify information needed for interpretation, not to receive formal markers in place of direct input.

- Read the actual continue marker and response the user sent about the Stage 2 plan. Do not infer approval merely because the hook received a response.
- Record the actual choice using `cycle approve` or `cycle correct` from the current guidance.
  An approval judgment of `Approved` proceeds to Stage 4. For an actual plan correction, preserve the original text with `cycle correct`, then follow the `TerminatePlanChange` guidance. Use `cycle early-terminate --db … --cycle-id …` to read the initial plan, actual correction, current head/root, and input format, then submit the exact references, revision, reason, and concrete `changed_plan` through `--input-json stdin` for the protected write. The DB becomes `EarlyTerminated`, preserving the original Stage3 attempt. Do not convert ordinary questions, approval, or normal waiting into this termination. Retain the ability to read historical backward-stage and partial-report actions.

  <a id="stage3-early-briefing"></a>

  After early termination, deliver **the initial plan → the actual user change request → the concrete revised plan → the reason for early termination and the actual storage/cleanup status → direct-input instructions with a copyable `job_cycle start)` containing the revised plan**. Base this on the CLI's `briefing` and the actual Stop receipt; do not equate successful storage with completed disconnection. The actual original root Stop checks execution constraints and binds History before disconnecting. If it fails, handle only the remaining cleanup for the same record. A Stage9 assignee, HTML, Stage10, and product-document closeout are not required; do not automatically issue a new Start or reuse Continue.
- Ask questions if information needed for interpretation is missing. Do not request another continue marker to obtain approval for the Stage 4 detailed plan, or manufacture a Stage 3 state to perform maintenance.

<a id="stage-4"></a>

### 3.4 Stage 4 — Detailed Planning

- For checks, specify acceptance criteria by ID, related inputs, dependencies on shared helpers/external state,
  and conditions for expanding rechecks, so the full required list can be separated from the current execution list. Inputs and returns for new selective verification,
  and application of product verifiers, follow [the per-check evidence contract](ody_doc/verification-reuse.md). Retain existing free-form input contracts.
- **Initial instruction:** Provide the planning starter, approved objective and scope, current relevant code and call paths, and evidence obtained.
  Instruct the worker to plan file-level responsibilities, the flow from input to result, all paths affected by the same cause, core behavior to preserve,
  implementation order, required checks and stop conditions, and matters requiring user decisions.
- **Worker scope:** Read-only. Do not assign product-file modifications or test execution.
- **Return review:** Check whether the plan is actually implementable and whether it introduces new features, layers, dependencies, or unnecessary checks.
  Where external input, shared call paths, or similar factors exist, review the relevant §6 risks within the same plan.
- When the orchestrator finalizes `AcceptedForCodegen`, proceed to Stage 5. Handle supplementation and retries through currently permitted paths;
  do not substitute the existence of a plan or a passed format check for content validity.

<a id="stage-5"></a>

### 3.5 Stage 5 — Implementation

- **Initial instruction:** Provide the code starter, accepted detailed plan, permitted files and tools, existing changes to preserve, and completion criteria.
  Instruct the worker to preserve core behavior within the approved plan, correct every confirmed occurrence path of the same cause,
  and return the actual changes made in this attempt. Report new structural problems or risks of damaging core behavior under §6.
- **Worker scope:** Implementation. Do not perform independent review, Stage 8 checks, reporting, or termination, or declare success in advance.
- **Return review:** Check the actual changed files, behavior, dependency direction, errors, and unrun checks. Code changes use Ody's designated
  structured return format; do not infer this attempt's changes from the entire worktree at a later point.
- For new V3 implementation/correction, preserve files before the first modification using Ody's `code-evidence capture` from the actual instruction, and return the short reference generated by `seal`. The root reviews the list, hashes, and reasons from `code-evidence read --repo-root <BootstrapRoot> --record-id <evidence_record_id>` and the actual diffs for necessary `--path` selections. Do not require large diffs to be re-output in the model's response body or omitted because of response length. Follow-up changes in the same attempt accumulate from the initial before state. Follow historical V1/V2 original text as written.
- Store the `AcceptedForReview` decision to proceed to Stage 6.

<a id="stage-6"></a>

### 3.6 Stage 6 — Independent Review

- **Initial instructions:** Provide the review starter, approved requirements and plan, implementation results, and the necessary diffs and direct call paths.
  Also provide stored code-evidence references and selective lookup methods; do not treat references alone as completed review.
  Do not assume the plan itself is correct: require review of actual requirement omissions, behavioral errors, dependency direction and regression impact.
  Compare the preparation inputs of new tests against actual usage contracts, identifying the call path to the target behavior and unverified assumptions.
- **Assigned scope:** Read-only independent review. Do not assign product file changes, test execution, or additions based on preference or future requirements.
- **Return review:** Check each finding's triggering conditions, file location, actual impact and evidence, the change scope needed to fully resolve its cause, and risks to core behavior.
  Use Ody's designated structured findings list; do not accept the assignee's proposals unchanged as the approved scope.
- Orchestra decides which findings to approve and passes them to Stage 7 as `AcceptedFixList`.
  If there are no findings, preserve that fact. Do not invent work to fix or synthesize a transition that skips Stage 7.

<a id="stage-7"></a>

### 3.7 Stage 7 — Correct Approved Findings

- **Initial instruction:** Provide the correction starter and one exact correction basis: either the orchestrator-approved
  Stage 6 findings list or late findings stored in a formal transition under [§3.11](#stage-reentry). Also provide the original Stage 5 implementation, permitted files, and preservation scope.
- Use the correction input Ody constructs from stored evidence; do not retranscribe identifiers and findings as though they were new evidence.
- **Worker scope:** Correct every path to which the same cause of an approved item applies. Do not assign full reimplementation, rollback, or unrelated surrounding cleanup outside the accepted plan.
  Assign preparation of verification code for new corrections only within the explicitly approved scope, and distinguish it from actual verification execution at Stage 8.
  If there is nothing to correct, do not change files; record the provided correction basis and `no-change` according to the current return contract.
- **Return review:** Check the correspondence between approved items and actual code changes, whether they are resolved, and unrun checks.
  Store the `AcceptedForTest` decision to proceed to Stage 8.

<a id="stage-8"></a>

### 3.8 Stage 8 — Focused Testing

- **Initial instructions:** Provide the test starter, the exact approved check commands, expected results, required items, and stop conditions.
  Instruct the assignee to return execution results without changing product code, test code, or fixtures. Follow §7 for the check scope.
- Apply [05's fresh verification code principles](ody_doc/05_read_before_path_that.md#fresh-verification) to new changes.
  The orchestrator must have verification code prepared within the approved implementation/correction scope and confirm its actual readiness before delegating to Test.
  For checks requiring Ody evidence, declare all files needed for preparation, raw output, and the final baseline/index in the top-level `verification_evidence_files` of the formal work-input JSON before dispatch,
  and compare them against the effective list in the actual cautions.
  Prose paths or `verification_evidence_directory` alone do not grant file permissions. Retain free-form input in cycles that have not selected v2.
  Read existing evidence from the explicitly listed individual files using `cat`, `wc`, or `shasum`, and process it through stdin if needed.
  Do not expand individual file declarations into permission to read entire evidence directories or Python file arguments.
- v2 instructions must specify preparation artifacts, responsible roles/stages, evidence of completion, and host conditions. Product preparation must be performed in an approved Implementation/Correction stage or by an explicitly reviewed, complete check adapter. Do not instruct Test assignees to perform mkdir/redirect/Add File or prep outside the runner. An exit 0 from preparation alone is not a quality PASS; return missing preparation as UNRUN. Check `dispatch_preflight` and `definition_locked_by` in `verification prepare`, and do not interpret successful diagnostics as authorization to execute. Definition changes after delegated Pre must be handled as narrow revisions permitted within the current stage under §3.11. If changes to goals or acceptance conditions, or product work belonging to an earlier stage, are required, report them as unmet requirements; new work requires separate planning and approval after an actual user Start.
- Before preparing or selecting checks, root must apply [per-check host conditions and user exclusions](skills/ody_skills/references/verification-selection.md#host-conditions-and-explicit-exclusions). Connect the actual commands, preparation, and permitted scope to the instructions, and use the injected `run_argv` for managed v2 execution. `environment_sensitive` is a PASS reuse condition, not host permission. Do not create a new wrapper for a simple check or expand the approved scope on the grounds of preparation.
- **Only when approved checks include browser verification**, those responsible for preparation, review, correction, and execution must read the [browser verification details](skills/ody_skills/references/browser-verification.md) before execution. That document owns the driver, invocation method, actual pages, keystrokes, focus, screenshots, and connection cleanup. Connect the actual URL, verification session, approved semantic conditions, and observed evidence. This reference does not grant permission for new checks, product changes, or installation.
- New definition3 definitions must explicitly state actual success prerequisites using `requires_success`, with an empty list for independent items. Do not confuse execution order with success dependencies. Even when executions are grouped, stopping on dependent-resource failure, required live review, per-item returns, and preservation of raw evidence remain unchanged. Checks requiring review input must use a native session with stdin open and a TTY where needed. Treat EOF before or during a wait as absent input, and carry that state into ongoing and subsequent review waits. Do not turn absent input into PASS or add expiration limits to waits for execution authorization, approval, or review input. Close raw capture only after the actual process has terminated and its output has been fully consumed.
- **Return review:** Check the executed commands, exit codes, diagnostic output, semantic results, and `PASS/FAIL/UNRUN` for every required item.
  Use Ody's specified typed matrix, and compare the plan with returned items for omissions, arbitrary additions, and duplicates.
  Do not declare failure solely because a command with exit code 0 produced warnings or diagnostic output; assess actual result mismatches separately.
- Adopt an all-required-items PASS result, or `RequiredSetSatisfied` with verified satisfaction of currently applicable items and exact user exclusions, using the existing `AcceptedForReport`. A valid FAIL/UNRUN with actual approval and a Stage8 return/check matrix may enter Stage9 reporting through `AcceptedIncompleteForReport` after review of the original text, reasons for non-execution, and remaining work. Do not bypass unreviewed input, actual execution/permission waits, or unknown effects, and do not synthesize UNRUN from missing material or format errors. Completion of reporting, final delivery, and formal closure is separate from product check results; exclusions remain unverified.
- Preserve a FAIL when an approved **required verification command** has an unexpected nonzero exit, or an actual mismatch in required behavior, quality, or mandatory evidence is confirmed.
  With definition3, after confirming termination and input preservation, continue independent selected checks and mark only checks blocked by actual success prerequisites or unavailable preparation as UNRUN. Historical definition1/2 retain their original stop-on-first-failure behavior. Judge expected failures in planned negative checks
  according to those checks' contracts.
- Preserve the original errors and corrections from supplementary material lookups, readers, comparison explanations, and record writing. Do not terminate a verification process that is running normally
  or waiting for review solely because of such errors. Correct supplementary processing by checking the actual format and values,
  and do not allow checkpoint PASS or the next request before required review is complete. If mandatory evidence remains unavailable after correction,
  return failure/non-execution and the reason for that item. Do not treat changes to product code, tests, or fixtures,
  or rerunning an already failed required check in the same attempt, as corrections to supplementary processing.
- In the initial delegation's check list, distinguish required commands and semantic judgments from supplementary processing, and provide the actual producer's storage format
  and comparison targets. Assess whole-input identity, state-dependent candidate differences, result bodies, and stored IDs separately;
  do not submit a comparison that is actually false as evidence of identity.
  Accept valid representations such as `clone && cd` and sequential commands on separate lines while checking the actual required order.
  Do not arbitrarily make a line break or one particular string a product semantic condition.
- For new verification records that existing free-form/v1 assignees will save by patch, root must preregister relative filenames (for example, `execution/terminal.txt`)
  in the formal work-input JSON's `verification_evidence_files` array. Ody derives the evidence directory for the current cycle and attempt
  and includes it in the initial instructions. Only the current Stage8 assignee may add registered new files; modifying, deleting, or moving existing files,
  accessing other attempts, or using product paths is not permitted. Preserve corrections as new files as well, and do not use the assignee's scope.json
  as approval authority. During initial-instruction review, root must check both required outputs and missing registrations.
- Report valid FAIL/UNRUN through `AcceptedIncompleteForReport → Stage 9`, and PASS/RequiredSetSatisfied through `AcceptedForReport → Stage 9`, preserving the original results. New input marked `change-required` may also be reported while retaining its original text and unmet requirements. Do not perform product-code, test, or fixture changes, or work belonging to earlier stages, on their behalf in Stage8. Record changes to goals or acceptance conditions and late product-change requests in the current report; new work requires separate planning and approval after an actual user Start. Do not return from 8→7/2.
- Distinguish execution preparation and explanatory supplements possible within the current verification role from new checks. After reviewing the actual return, handle explanations through a formal followup and new execution through `RetryTest → new Stage 8 attempt` with a concrete reason. Narrow command/preparation changes and explicit exclusions follow §3.11's same-stage revision contract. Do not turn an invalid matrix into reporting success; request a supplemental return from the current role. Preserve the original FAIL/UNRUN, seal, and reservations with unknown effects; do not restart the same reservation or overwrite a FAIL with PASS in the same attempt. Use definition version2's `argument_bindings` for per-attempt output locations.
- Preserve historical 8→7 transitions, memories, and original failures for reading/replay. Do not perform new backward-stage transitions or save memories/redelegate for such transitions.
- If a required matrix is missing or malformed, request a formal supplemental return from the current assignee; if actual rechecking is necessary, handle it as a reviewed new attempt. Do not infer PASS or grounds for product changes from this.
  Do not select unnecessary rechecks when all required items are PASS.
- Do not overwrite an existing FAIL with PASS through a subsequent return in the same attempt. Preserve earlier implementation, failure, and non-execution records.

<a id="stage-9"></a>

### 3.9 Stage 9 — Evidence-Based Reporting

- **Initial instructions:** Provide the report starter and the Stage 1–8 input files and return contract prepared by Ody.
  Do not require the assignee's own result as prior evidence or have the assignee recollect original evidence.
- **Assigned scope:** Explain the actual instructions → assignee result → orchestrator judgment → next action in evidence order, in plain Korean.
  Do not invent assignees for stages before delegation. Do not assign product changes, new checks, publication, or Stage 10 closure.
- The report assignee returns explanatory data under the specified V1/V2/V3/V4/V5/V6/V7 contract. V4/V5/V6/V7 bodies use the V3 ENTRY format. New delegations follow the currently provided contract;
  stored historical delegations follow the contract used for that delegation. Do not reassign Ody's structured processing, such as joining long identifiers, to AI.
- **Return review:** Check not only format and provenance but also whether the reasons for instructions, actual results, grounds for judgment, and next actions are understandable.
  The full judgment for each attempt, including earlier rejections, corrections, retries, failures, and UNRUN, must not be obscured by the final adoption.
- Confirm that requirements for plain explanations and preservation of important information reached the report assignee's actual generation instructions. Review the return for explanations containing only check numbers, omitted important conditions or reasons, unsupported claims of 'no changes,' and descriptions of report closure as product completion. Request only the unmet content through the existing formal followup supplementation process. Do not guess the meanings of unfamiliar check names or causes; preserve the original return, structured fields, and provenance. The Report starter owns detailed writing criteria.
- After adoption, the orchestrator follows the current guidance to prepare publication material using `report-close`,
  and verifies publication/storage results using `stage9-close`. Distinguish the explanatory return, publication preparation, and actual publication completion.
- Ody connects the sessions and cycles of the project authenticated by Project History and publishes an immutable `report.json`
  based on Stage 1–8 evidence. Do not include Stage 9's own processing, Stage 10, or server operational status in the development report.
- Do not turn publication failure into development failure in Stage 1–8. Determine necessary corrections and retries from the actual failure and currently permitted state.

<a id="partial-report"></a>

**Report-only entry before approval or after partial work:** If an actual project problem prevents performing the remaining roles, the current orchestrator reviews the original records from Active Stages 1–7. Use the current main operation `ReviewPartialReport` or optional item `partial_report` in `next_operation`, and the current head/root and input format provided by the read-only `cycle partial-report --db … --cycle-id …`. Submit classification, reason, actual evidence, current reviewed_return, and reasons for each unperformed role through the protected write's `--input-json stdin`. A preparation query is not execution approval. If a current worker exists, review it after receiving its actual return; do not turn normal question/approval/host-permission waits, reservations/execution in progress, withdrawal, or user interruption into reporting. Operational failures that prevent Ody progression follow the existing failure-review/termination path.

The dedicated `PartialWorkForReport` decision preserves actual intake and existing plans/approvals and returns, and opens Stage 9 V7 ReportOnly authority. Do not enter through ordinary `judge`, direct DB writes, or fabricated Stage 4/8 records, approval, or check matrices. The V7 handoff's `PARTIAL_REPORT_CUTOFF_PREFIX_SHA256` and `partial_report` must link to the same original decision. The report worker explains why work was not performed, preserves the absence of original records, and does not modify or test the product. Followup and RetryReport within the same reporting role are allowed, but report-only authority does not permit resuming ordinary stage transitions or product work. When publication, final delivery, and formal termination requirements have actually been completed, the cycle is Complete and the development outcome is Incomplete. Existing Stage 8 V6 FAIL/UNRUN and V1–V5 follow their original criteria.

<a id="stage-10"></a>

### 3.10 Stage 10 — Final Delivery and Termination

- The orchestrator checks the actual completed scope, failures, UNRUN, and remaining risks, writes the final report body once, and passes it through `user_summary_input` of `final-close`. Determine the outcome from the actual `Complete/Failed/Blocked/Incomplete`.
- Before document closeout for normal completion, apply the [outstanding-request reconciliation](skills/ody_skills/SKILL.md#closeout-requests).
  Link requests received up to closeout to actual results, their Case locations, reasons for deferral, and handling after termination. The closeout input list is not the request list for the entire conversation; distinguish input storage, Case incorporation, handoff, and task completion. Preserve the current root's permitted scope for Case additions and the fixed final-delivery contract below.
- Evaluate new input after document finish separately from the existing document review. Do not edit the same documents again; answer the new request directly or review only documents that actually changed. Use the remaining input in `project-docs status` and valid existing receipts, requesting any necessary rereading of the body with `--reread true`. Completing input evaluation and completing FinalClose are separate matters.
- Consume the request-to-current-storage observations and Stage3 approval waiting for the same canonical cutoff from `observed_timing` in the FinalClose guidance. Calculate ns strings as integers in the tool. Values obtained before the final response do not represent the entire final-delivery duration; do not fill in unobserved time spent on host approval or program/HTTP execution. Tokens retain their separate official observation time/cutoff.
- **Before the first call**, read the current next operation's `execution_requirement`, `execution_environment`, argv and bindings, and stdin/`completion` contract together. Do not execute FinalClose after reading only summary output that omits the execution environment, or through a generic command helper that does not pass those conditions through.
- If a report exists and the current environment restricts local connections or listener creation, explicitly specify `sandbox_permissions: "require_escalated"` and a `justification` explaining the server connection/startup purpose in the actual `exec_command` from the first instructed call.
  Check not just the command string but the actual tool arguments and any required `tty`. If the execution conditions cannot be applied or approval is denied, do not substitute execution with default permissions. Distinguish Stage 3 approval from tool execution permission and follow the existing approval path.
  Preserve argv, snapshot, stdin hash, bytes, EOF, and the formal root session/turn under the existing contract.
- For normal termination with a report, Ody verifies a persistent server and the exact HTTP URL or operational error before FinalClose and incorporates that information into the body. Do not conceal server errors or change already finalized development results or publications.
  Open the browser only on the user's explicit `report open`.
- Evaluate termination receipts and command exit 0 separately from `report_access.kind=Ready`. If the result is `Unavailable`, do not describe report access as working; preserve the original error. Do not rerun the same FinalClose to overwrite it with Ready.
- **JSON-unescape the `frozen_user_response` string from the successful `xavi.final_close_completion.v1` response and send its original UTF-8 text unchanged as the final response.** Do not substitute the input body or the entire JSON object.
  After success, do not revise or add sentences, call tools, or emit commentary. Exact replay uses the same returned value.
- **Additional input during closeout execution:** If supplementary input arrives while `final-close` is waiting for host approval or execution results, first verify the actual result of the in-progress call. Preserving the original input and explaining that formal linkage is deferred neither grants new execution authority nor cancels closeout.
  If the call succeeded, follow the final-delivery contract above; this contract takes precedence over the general practice of checking status after supplementary input.
  If execution was actually denied without running, check the next operation permitted by the latest state. If effects are unknown, do not rerun.
  Do not interpret a same-turn tool denial in a terminal state as permission to resume the same cycle in the next turn.
  Preserve the fact that the additional request was not incorporated, and explain the handling path permitted in the current mode after disconnection.
- **Automatic termination:** At the actual current-root `Stop` subsequently sent by Codex, verify the stored FinalClose and Project History's termination preparation (kind 7) → termination binding (kind 8), then disconnect automatically.
  A separate `job_cycle end)` input is not required after Stage10 completion. Initial and repeated Stops reuse the same termination evidence; do not rerun or rewrite completed Stages, FinalClose, or reports. Open the next cycle only after termination binding and disconnection.
- **Default principle and fatal-error exception:** The default is to complete through Stage10. Force termination if an actual fatal error makes progress and permitted recovery impossible, and the completion principle would otherwise prevent termination while causing pointless repetition of the same failure or denial. Do not fill a repetition count or waiting period to prove the exception. Report the actual error, recovery results, preserved work, and remaining work to the user, and have the current root append the situation, problems, and observed evidence to `ody_doc/03_defects_and_cases.md`. Read the failure states and diagnostics below as distinguishing this exception decision from formal storage and disconnection after the actual Stop. Do not terminate arbitrarily based only on an error message, waiting, or a timeout, or portray the result as normal completion.
  If even Case storage or formal termination processing is blocked, preserve and report the available evidence and incomplete records rather than repeating the same denial.
<a id="operational-failure-review"></a>

- User `job_cycle end)` first revokes new execution authority for the current cycle, regardless of Stage, delegate returns, documents, DB, History or locks. Independently store the original input and cycle/generation, and publish termination through `ody.terminal-control.v2`. Report incomplete documents separately from whether external execution has actually stopped. After termination, do not perform new checks, delegation, recovery or product-document edits.
- An actual required Ody storage, delivery or association failure, or a currently valid `ody_progress_impossible` review, immediately uses the same termination path. For an existing `failure-review` submitted by the current root, validate the original observation, root, head and state. A review from an old owner/head is not grounds to terminate new work. Invalid command arguments, product FAIL/UNRUN, normal approval/execution/delegate waits, timeout and auxiliary display/cache failures are not automatic termination grounds.
- Publishing termination does not mean canonical FinalClose, normal success or History completion. Retain reading support for existing XFT1/XFT2 and historical user-termination records, but do not make them prerequisites for new termination. On recording failure, separately report stopping the current process, shared termination storage, association cleanup and external cancellation. If all storage fails, do not claim that effectiveness in other processes or after restart has been verified.
- At an actual root `Stop`, end the response with the supported `continue:false`. Do not synthesize this response for PreToolUse/PermissionRequest. Reject new effects at the termination gate; reading late results does not grant rerun authority. Do not require repeated Stops, document closeout or new diagnostics for the same Ody failure.
- Carry out normally feasible approved work through Stage9 reporting and Stage10 delivery. Normal FinalClose and subsequent History/release, and interpretation of actual new user input and supplemental requests, follow the existing contract. Do not resume a terminated cycle through a new turn or “continue.” Before new product execution, check for conflicts with the original unconfirmed external execution.

<a id="stage-reentry"></a>

### 3.11 Stage Re-entry After Evidence Review

Stage re-entry opens a new attempt at a needed Stage while preserving existing records. Existing sequential progression and return decisions remain the default.
Only when the optional `stage_transition` item is provided in the current `next_operation` may its preparation argv be used to check the actual destination and prerequisite evidence.
A preparation query is neither storage nor execution. Submit the root's semantic decision using the provided write argv and input format; do not synthesize a transition through ordinary `judge`
or direct DB modifications. Do not guess changes to historical argv or head values to fit new state.

- From an ongoing Stage 4–9 or Stage 9 reporting operational state, consider only Stage 4–9 destinations no lower than the current Stage. Even the same Stage is a new attempt, and actual prerequisite evidence, role, and approval remain required. Stage 10→9 and undoing termination are not permitted.
  Stages 1–3 use existing intake, planning, and approval paths. Arbitrary moves to Stage 1, 3, or 10, resuming terminated cycles,
  and canceling question/approval/blocked waits or user/error termination are not permitted. Stage 10 passes through the existing completion gate.
- If the current worker is executing, or the result of follow-up execution or a protected command is uncertain, handle that result and formal return first.
  If an actual return has arrived, link the exact latest return and review rationale in `current_assignment_review`.
  Do not discard unreviewed returns or use a new transition to bypass pre-execution waiting, execution in progress, or uncertain effects.
- Specify the reason, actual decision evidence (`basis`), accepted artifacts to retain (`retained_artifacts`), dependencies to recheck
  (`affected_dependencies`), and remaining work (`remaining_work`). Use IDs from the actual evidence in the preparation response;
  Ody binds hashes, previous head, approval, plan, and the new attempt. Structural checks in code do not replace the root's scope and impact review.
- Stage 5 requires valid accepted Stage 4 evidence; Stages 6 and 7 require 4–5; Stage 8 requires 4–7; Stage 9 requires 4–8.
  Stage 7 also requires accepted review evidence or concrete late findings stored in the transition. If later actual returns or follow-up corrections
  have invalidated an old acceptance, or earlier-stage work is needed, report that incompletion and the requirements. Do not simultaneously
  designate affected evidence for reuse. Do not create arbitrary transitions merely because Stage 6 had no findings.
- Distinguish work, preparation, and reporting adjustments within existing approval as `scoped-work`, `preparation`, and `report-correction`, respectively.
  Report major changes that redefine objectives, structure, or completion criteria as unperformed requirements. New writes reject `full-replan` and lower destinations; only historical stored records are read with their original meaning.
  Simple Stage re-entry does not change check definitions. Separately store narrow command/preparation changes or explicit user exclusions in the transition's `verification_revision`, including actual evidence, the new definition, and a full impact review. Link permitted preparation supplementation within Stage 8 to a new attempt at the same Stage 8. If earlier product preparation or source modifications are needed, report that unperformed work. Subsequent Stage 8 uses request/plan/run v3 and matrix v2 bound to that transition ID ([the exact input and exclusion contract](ody_doc/verification-reuse.md#definition-revision)).
  `change-required` stops the original execution; after reviewing the original return and new input, the root chooses either a justified revision within the same role or reporting the original result and additional requirements. For actual misclassification, specify a valid previous review in `supersedes` of `review-inputs` to correct only the same input batch, preserving the original, other changed inputs, and unreviewed input. Do not use a new attempt to bypass existing FAIL/UNRUN, unreviewed input, uncertain effects, or user withdrawal.
- When entering Stage 7 through a lawful transition that does not move earlier than the current Stage, use Ody's provided `transition-findings` input v2, code contract V4, and short reference V2.
  Preserve the exact finding IDs and original text from the transition, and do not invent returns that did not exist at Stages 6 or 8. The actual before/after rules
  for capture before the first modification and seal remain the same. Each role performs only its assigned Stage within the transition context in cautions and the currently permitted scope.
- Reporting re-entry's V5 input binds the selected actual Stage 8 evidence to the new report attempt and transition. Even if the same verification results can be retained,
  do not hide subsequent FAIL/UNRUN or changes. The report worker explains the provided input without rewriting previous publications or check results.
  Separately check the new report's ReportClose and publication. Do not insert Stage 9–10 operational events as Stage 1–8 development evidence.
- If History incorporation fails after canonical transition storage, read `history_reconciliation_error`. Do not resubmit the transition itself;
  follow the currently stored state and provided follow-up operations. The next protected command first links the unapplied History for the exact transition,
  and must not start new effects until that linkage finishes. Existing publications and publication inputs remain unchanged.
- Only for report supplementation within Stage 9 or reading historical stored transitions may an old normal pending state be linked to and replaced by a new transition.
  The next closeout inherits the initial document-comparison baseline. Do not clear user-termination or error-termination pending states through this path.

<a id="cycle-flow-4"></a>

## 4. Subagent Operations

<a id="cycle-flow-4-1"></a>

### 4.1 Sequence for Constructing and Executing Initial Instructions

1. Check the current Stage and approved scope, and select the role from the §3 table. Model, reasoning level, and `fork_turns`
   follow [Delegation in the operations skill](skills/ody_skills/SKILL.md#delegation). Link each role's necessary context and [shared starter guidance](starter.md#shared-agent-guidance); do not make it reread the root's entire remaining startup procedure.
2. Include the following in the initial instruction for that Stage. This list is a standard for writing work content, not a template
   that redefines Ody's actual input/return formats.

   | Instruction item | Required content |
   | --- | --- |
   | Role and Stage | Exactly one starter path from §3 and the current Stage. Instruct the worker to read that starter and perform only this Stage. |
   | Purpose and work | Specify what to do, why, and which results must be returned. |
   | Necessary context | Provide only the approved scope, accepted results from previous Stages, directly relevant code and evidence, and existing changes to preserve. |
   | Permitted scope | Files, tools, commands, check scope, and subsequent Stages the worker must not perform. |
   | Return and completion criteria | The current `expected_output`, exact return marker, and required evidence. The return format follows this contract; do not replace it with explanatory or summary guidance in the role document. |
   | Stop conditions | Conditions that actually block this work, such as missing required input or modifications outside approved scope, and what to return. |

3. The orchestrator writes and finalizes an instruction containing the purpose, required information, permitted scope, and completion criteria, and submits it to the current `cycle dispatch`.
   Ody combines the Stage-specific starter, stored approval, and input/return contracts, and checks structure and authority.
   An instruction issued by the current root in the current formal session/turn connects to the execution contract without separate self-Approve.
   Use the argv value Ody determines from the current snapshot for the dispatch ID. Distinguish human-editable work content from opaque IDs.
4. If new supplementary input changes the existing instruction's owner, or an actual omission is discovered, use the existing revision procedure.
   When needed, check stored content with the provided fields/read argv, submit the actual `Revise`, summary, and evidence
   to `cycle dispatch-review` under the optional `initial_review` contract, then issue a new instruction in the same Stage and attempt.
   Preserve historical Approve/Revise decisions; Ody does not write the original decision text on the orchestrator's behalf. Do not create a mandatory round trip
   of rereading and self-approving an already known instruction solely because its format was assembled. The orchestrator remains responsible for actual content assessment.
5. Create the subagent once using the current execution contract provided after issuance. Use the stored instruction or verified file-delivery
   guidance; do not arbitrarily change identifiers or original text. Providing a file and the actual worker reading it are separate facts.
   Pass prompt-reference paths, hashes, and lengths directly from the tool-result object without manual transcription. Also provide the installed executable,
   input, and evidence locations needed for execution. Stage 6 uses `code_evidence_read_argv` from the automatic cautions.
6. Ody links the delegation and worker through Codex's Pre→actual creation/start/result hooks.
   Even if Post, Start, and Stop observations arrive in a different order, use the original call/worker/return linkage; do not substitute a receipt acknowledgment for a final return.
7. Wait for the actual final return, then review the stored instruction and return together. Record the original return separately
   from the orchestrator's acceptance, rejection, or retry decision, and perform the next currently permitted operation.
   `--instruction-content references` in the return-review argv reduces re-output of the already reviewed initial instruction.
   Continue reading actual returns, omissions, and follow-up instructions. If the initial instruction's content is absent from context, restore it with the response's `full_context_argv`
   before deciding; hashes and file references alone do not replace content review.

Independent work within the same Stage may be divided within approved scope, but must not bring later Stages forward.
After initial review of the original text, preserve structured state and returns in tool variables/existing evidence, and output only changed fields needed for new decisions.
Do not re-output entire instructions, hunks, or identities every time. Reuse actual manifests, baselines, and CLI bindings for check preparation;
even when splitting batches, retain the original full check list and remaining UNRUN. Capture large output directly into declared files,
and do not change an approved program's execution path with wrappers used only for measurement.
Do not recursively nest previous instructions or complete reuse contracts in follow-up input. Pass necessary original text once,
and link accepted results' provenance, scope, and identity criteria with new-failure evidence and correction instructions. Do not omit required information.
For new selective verification, review all items, direct sources, and change references in the current `verification_view`,
write fresh dependency definitions and selections in `ody.stage8-work-request.v2`, and let the tool derive actual inputs. Use a verification adapter whose exit code represents the full check verdict; do not bypass it through direct command execution or retries of unconfirmed execution. After selecting v2, do not remove protections by omitting the contract; preserve historical v1/free-form input as originally written. Do not append copied existing objects, accumulated requirements, or full-retest instructions.
Do not discard valid PASS results for other items wholesale because some items FAIL, or hide the latest FAIL behind an old PASS.
Separate the roles and execution identities of implementation and independent review. Any further division of work by a subagent is also limited to its delegated scope.
Do not run another orchestrator through `codex exec`, a separate provider, or an app-server, or simulate production work in a separate repository.

<a id="cycle-flow-4-2"></a>

### 4.2 Discovering Omissions and Issuing Follow-up Instructions

- Waiting for an actual final return follows the event-waiting criteria in [Delegation in the operations skill](skills/ody_skills/SKILL.md#delegation).
  A wait expiring alone does not establish a missing return or worker failure, or justify a new attempt, interruption, or follow-up execution.
  When awakened by a notification, check the actual returns and user input that arrived, and handle them under the current Stage's review and authority contracts.
  If actual execution state could not be checked while awaiting a worker return, explain only that limited uncertainty. PermissionRequest is
  observation of an approval request, not evidence of approval completion or program start. Distinguish confirmed permission waiting, process execution, HTTP
  response elapsed time, checkpoint review, and final return; do not describe the worker's entire elapsed time as model computation time.
  If an actual approval blockage or missing required input arrives, immediately report the fact and necessary action. Do not make additional queries merely because a wait expired.
  If the user asks about delay or status, check the last actual event for the exact current worker to the extent necessary and answer. Do not describe
  execution as underway based on running alone; distinguish check completion, review, and waiting for the formal return. Do not expand this query into periodic monitoring.
- When actual interruption, permission-delivery failure, or repeated rejection is confirmed, begin the initial diagnosis in §5.2.1 without waiting for the user to prompt you.
  Do not report check execution merely from an in-progress indicator, or hide a confirmed approval blockage behind waiting for a subagent result.
- If the user explicitly withdraws execution, permission requests, GUI input, or product writes, the current root reads the actual input
  and first stores the restricted scope, reason, and input evidence using `record_argv_prefix` from the provided `delegation restriction` query.
  This reduces authority for the same worker and attempt; it is not a Stage transition or a new work instruction. Send only the storage response's
  `notify_current_worker` to that same worker that has not yet returned. If there is an explicit interruption request, the stored
  `interrupt_current_worker` may be used to request interruption. Do not create this exception from general complaints, status questions, or wait expiration.
  The worker reads the stored restriction and stops further withdrawn effects while preserving permitted independent work and existing results.
  Defer new execution of unclassified programs because they may cause withdrawn effects. OS popups inside an already started program differ
  from host PermissionRequest; an interruption response alone does not establish cancellation, termination, or final return.
  Review actual returns, failures, and late results with their original evidence, and retain the formal termination procedure. After notification, do not repeatedly query,
  create new workers, or automatically reauthorize. Follow Delegation in the operations skill for the exact recording and notification sequence.
- In both Ody maintenance and work cycles, do not use `send_message`; use `followup_task` for additional communication.
  V2 followup_task targets non-root agents. A child needing to ask its parent a question or provide an explanation conveys it through an actual return;
  the root requests answers or supplementation through followup_task after the review and registration procedure below.
  A worker ending its work because missing input could not be resolved records the correlation first line, required input, blocking reason, and actual work performed
  in its final return. If the normal structured contract cannot express this, return the original factual explanation and do not accept it as success.
  Do not turn missing Stage 5/7 input into fabricated `no-change` or `unavailable` outside its permitted reasons, or insufficient Stage 6 evidence
  into `no-findings`. Stage 8 retains actual FAIL, unexecuted UNRUN, and the rules for new check attempts.
  Do not manipulate a previous root's workers, arbitrarily use `interrupt_agent` while waiting for returns, or use unregistered `followup_task`.
  The stored user-withdrawal notification/interruption request above and stored Stage 8 input-review notifications follow their respective narrow contracts.
  If an omission is discovered, immediately report the missing information, discovery evidence, impact, and necessary supplementation, then wait for the actual final return.
  If the user corrects repeated approval requests or the execution method during execution, distinguish what must be incorporated from whether it is currently applied.
  Handle explicit withdrawal through the immediate restriction-storage procedure above; other work supplementation follows the return-review procedure below.
  Do not promise that repetition has stopped when the current instruction has not changed. Incorporate it through the omission record, return review, and formal
  follow-up procedure below; do not treat user complaints as arbitrary interruption authority or grounds to erase existing failures.
- Submit `missing_information`, `discovery_basis`, `impact`,
  and `required_correction` to the current `cycle omission-report`, and check the storage receipt. This report is neither an instruction to the worker nor progression authority.
- After the return, use `cycle context --delegated-review` to review the initial instruction, omission report, and actual latest return together.
  Preserve the exact already received return and the CLI's `sha256` in tool variables; when querying the same content again,
  pass it through `--known-return-sha256`. Only matching bodies become references; a different latest return is provided as original text.
  If supplementation is needed, store the review, evidence, and follow-up instruction in `cycle followup-review`, then execute the permitted `followup_task` once.
- For follow-up execution too, wait for and review a new final return. Do not overwrite earlier results, mistakes, or omissions with the last normal result.
  Do not send follow-up execution in advance to a worker still executing. For code supplementation in the same attempt, preserve in the instruction and final result
  the linkage between earlier actual changes and additional changes; do not combine changes from different attempts.
  Distinguish creation/transmission failure from the actual worker's work failure; do not report receipt, completion, and resource release as the same fact.
  Exclude transmitted `message` bodies from new storage. Preserve separately registered plaintext instructions and decisions and the stop hook's plaintext response; do not use ciphertext transmission as evidence of plaintext receipt or full-conversation storage.

<a id="cycle-flow-5"></a>

## 5. Ordinary Entry, Mistaken Starts, and Errors

Documents in `project/` may also be read and written in normal mode. Do not start a job cycle to create or edit documents. Distinguish actual document-file paths from product code/execution; document writing does not grant authority for checks, builds, installation or product-code changes.

<a id="cycle-flow-5-1"></a>

### 5.1 Waiting for User Answers and Handling Them

When awaiting a necessary answer in a formal Stage, compare the stored `UserClarification` wait with actual user input.
The `xavi.clarification_candidate.v1` supplied by Ody is a candidate answer. Only if the orchestrator judges it to be a relevant answer
may it accept it through the instructed protected `cycle clarify` and continue with currently permitted operations. Do not treat status inquiries or unrelated conversation as answers.
This is not Stage 3 plan approval and does not require an additional resume marker. Do not synthesize candidates, original input, or current authority.

<a id="cycle-flow-5-2"></a>

### 5.2 Resuming Unterminated Cycles and Recovery Under a New Root

A cycle with a stored operational-error termination barrier is not eligible for automatic recovery in the next session. Preserve normal progress and user/host waits, but for Ody's own required progress/termination failures, first publish an independent termination record and release the automatic association. DB incident recording is aftercare and must not delay termination. If the current cycle context remains unavailable after re-querying at a new root SessionStart/input, apply the same error termination. Formal FinalClose/History success and operational release are separate; if even the storage medium fails, report the unstored/unconfirmed state as it is and do not force repeated Stops. Continue ordinary conversation and Ody maintenance; before new product execution, review existing unconfirmed effects and aftercare. Follow [the contract in 05](ody_doc/05_read_before_path_that.md#guard-05-04).

- Preserve the existing cycle, Stage, approvals, work results and failure records even after model-capacity/service errors,
  an accidental ESC, session disconnection or interruption of a root/delegate turn. If evidence supports progress before automatic error termination, existing formal recovery may be used.
  If the fatal-error exception in §3.10 applies, first terminate new execution authority and report the original error and incomplete work to the user. Case recording is aftercare where possible, not a termination condition.
  Do not treat these events themselves as user termination or Stage completion. Check actual execution, applied effects and remaining work
  before choosing continuation, return retrieval or retry; this does not mean unconditionally rerunning commands with uncertain effects.
- At every SessionStart, Ody announces the current mode. If no cycle is associated, it shows **Ody (bootstrap system) maintenance mode**;
  if a cycle is associated, it shows the current state/Stage and a short description of the initial request. Separately report incomplete preparation or query failure.
  Session-start observation/guidance alone does not create canonical, History or root authority. This does not instruct an Orchestra asked only to read documents
  to investigate the DB further; distinguish the supplied guidance from the startup-document scope.
- If only the session was disconnected during normal progress or while awaiting user approval/an answer, automatically associate the new root's first actual input with the same cycle.
  Retain the original Stage, attempt, waits, monitoring and restrictions; do not require a recovery keyword each time.
- If an error results in `Blocked`, or failure/inability to progress in the current execution is confirmed, assess the default principle and fatal-error exception in §3.10.
  If continuation is possible, use formal recovery; if the exception applies, follow user reporting, Case addition and incomplete termination at the actual Stop.
  Do not assume an association is already released if there has not yet been an actual root Stop or termination storage/binding has failed.
  Retain manual recovery/termination for intentional interruption handoffs; do not erase the original error/Stage or turn it into success.
- Stage10 completion automatically terminates at the actual root Stop under §3.10. Do not repeat completed work or require a termination marker.
- Check for exactly one `Bound` association, a nonterminal state, membership in the same project/root and different previous/current
  `(session, turn)` values. A new turn in the same session is also eligible; if the first input is a recovery marker, no prior guidance history is required.
  Do not infer recovery for the same session/turn, child input, ambiguous/conflicting associations, `Pending/TerminalPending` or an already terminated state.
- The recovery association itself retains the same cycle, Stage, attempt and state. Link cross-session History only
  when the actual session changes. Preserve running delegates, unjudged returns and prepared instructions; link late events to the original execution.
  If ownership of a pre-execution instruction has changed, the new root must Revise it and review it again.
- A successful recovery handoff is the start of work resumption. After an interim report of the handoff result, Orchestra continues feasible follow-up work in the same formal root turn
  according to the stored approval scope, currently permitted actions and recovery context. Explicit user scope limits,
  user waits and termination follow their existing procedures. Do not mark incomplete work complete merely because the handoff succeeded.
  Ending the current response follows the Stop assessment in §3.10; it grants neither execution authority in the next turn nor permission to rerun commands with uncertain effects.
- If the original return is preserved but not incorporated, use the existing recovery path. Only when actual evidence shows that the original execution cannot continue
  or its return cannot be retrieved may Orchestra assess a retry of the same Stage using the current `cycle recovery`.
  Do not replace a delegate merely because execution status is uncertain or a return is late.
- Compare the original instructions/observations, current head and incorporated artifacts in the recovery context. `Continue` continues the original work,
  and `RecoverReturn` resumes storage of an actual completed return. Choose `RetryStage` only when there is evidence that execution never started or actually ended,
  and neither continuation nor return retrieval is possible. Submit the evidence, reasons, effects already applied and remaining work together.
  Recovery is not result adoption; retain return review for the original Stage/attempt. If a new instruction is needed after retry,
  start with the initial review under the current guidance, and do not use a previous delegate's late return as the new attempt's result.
  If compact, permission or interruption handling is incomplete, first check actual continuity, judgment and handoff evidence.
- Do not turn failures into PASS or fabricate results for a dead delegate. Replay historical stored recovery/retry under its original contract,
  without reusing it as new execution authority. Distinguish termination-association problems after FinalClose from recovery of a nonterminal cycle.
- **If the harness recovery path itself is blocked:** After comparing the current state with actual execution results and reviewing permitted formal recovery,
  stop repeated attempts if hook, reservation, ownership or return-evidence linkage problems prevent progress and there is no new evidence or permitted action.
  Do not spend tokens repeating the same rejected command, unchanged status query or response to Stop guidance that blocks termination.
  Do not determine this state solely from elapsed time or an expired wait, or immediately recommend termination based on a single model error.
- If the fatal-error exception in §3.10 applies, the current root adds the problem and observed evidence to Case, explains to the user
  **the currently blocked Stage and error, verified recovery results, preserved work and remaining work**, then ends the response.
  The harness handles error termination and association release at the actual current-root Stop. Do not require a separate user termination marker or enter one
  on the user's behalf. After release, maintenance edits and starting a new cycle each follow the user's approval scope.
- Automatic termination does not grant authority for new execution, command retries or stopping delegates. Verify actual termination storage, History binding and association release;
  if uncertain or failed, report the remaining processing. Do not revive an already closed cycle or alter the original FAIL/UNRUN.
- Case recording, handoff and transfer of blocking/recovery evidence follow the [document-management guidance](skills/ody-maintenance-docs/references/document-system.md#작업-중-기록과-이관).

<a id="cycle-flow-5-2-1"></a>

#### 5.2.1 Initial Diagnosis, Notification, and Handoff After Confirming an Actual Failure

- **Trigger conditions:** Investigate immediately upon receiving actual evidence of an anomaly, such as a server/turn interruption, admission rejection of a currently formal operation, denied access to declared materials for a recovered assignee,
  an approval request invisible to the user, approval notifications remaining after termination, or Stop guidance that contradicts currently permitted operations.
  Do not declare an incident merely because an operation takes a long time or a wait expires.
  Do not remain silent until evidence collection is complete: first report the current stage/attempt, last success, directly confirmed blocker, and next item to check.
- **Lookup scope:** Determine the next action first from diagnostics, actual returns, and direct evidence already received. Only when facts are missing, compare the current cycle's official status and connection state, necessary canonical records, and the assignee's recent trace against
  the original instructions and return. Collect cycle/head, root and child session/turn, dispatch/tool/event IDs,
  rejection reasons, approval requests/decisions/execution results, changed files, check results, and remaining work. Map display names
  to exact runtime IDs only when necessary. Leave unverified items unresolved, and do not repeatedly dump the entire DB or all sessions.
  For direct SQL, use `sqlite3 -readonly -safe -init /dev/null '<DB>' '<SELECT>'` and limit it to necessary columns and rows.
  If the schema is unclear, inspect it once. Do not write to the DB, bypass paths, or investigate out-of-scope hosts.
  Apply the [DB lookup and evidence-use procedure](skills/ody-orchestration/references/evidence-lookup.md) when selecting necessary records, inspecting their bodies, and composing the next instructions.
  A lookup argv for the same Blocked state is not work to repeat. Correct exact arguments using the supplied values; if execution is in progress, receive its original result. Use existing reporting authority for normal FAIL/UNRUN and partial results; only actual inability to proceed in Ody leads to failure-review → permitted closeout → the current root Stop. Do not re-collect already sufficient evidence through status/help/another assignee or explore internal Ody repairs within the job cycle.
- **Assessment:** Distinguish `running`, PermissionRequest, approval decisions, actual execution start/end, a normal final, and canonical adoption.
  A pre-execution rejection means the operation did not run, but a call without a result may have unknown effects. Denied reads are not evidence of file loss or corruption.
  Ordinary user input may restore the same cycle connection, so do not assume a recovery keyword is required in every case.
  Record external service outage causes, Ody recovery failures, host approval problems, and Orchestra command/wait mistakes separately.
- **Approval request delivery:** Verify the exact request, sending assignee, and original call. If UI confirmation is needed, ask the user whether that
  request is visible, but after a “not visible” answer, do not repeatedly ask them to approve the same request. Distinguish the visibility of a global approval notification
  from the visibility of request details and decision buttons. Record what has been confirmed at each step: request → host receipt → UI delivery → decision → original call resumption.
  Do not speculate about internal causes. Do not hide an approval failure with no response path behind `wait_agent`,
  or try to resolve it through automatic approval, assignee replacement, or rerunning the same command.
- **When continuation is impossible:** After considering formal recovery available under current authority, if admission, binding, approval delivery, or similar barriers
  leave no new evidence or executable action, stop repeating at that point. This includes cases where the recovery review itself
  was rejected before execution. Repeated Stop guidance is not new authority. If the fatal-error exception in §3.10 applies, follow §5.2 to
  add the problem to a Case, report the error and remaining work, and follow the incomplete termination performed by the actual root Stop. Do not delay notification until the investigation record is complete. Distinguish isolated tool rejections and normal waits
  from actual execution failures and blocked recovery paths, and do not arbitrarily start maintenance or a new cycle after release.
- **Cases and handoff:** Apply the in-work recording and transfer criteria in the [documentation management skill](skills/ody-maintenance-docs/SKILL.md).
- **Post-termination boundary:** After normal completion, automatic error termination, or user termination, verify canonical termination and release of the root connection. Preserve remaining child-assignee approval
  notifications, processes, and late returns as separate states. Do not claim that cycle termination alone canceled host requests or terminated processes.
  If no approved formal cleanup path exists, record the unresolved state and necessary next actions without
  rerunning the terminated cycle. If only documents or skills were changed, do not report that actual interruption recovery or the approval UI was also fixed.

<a id="cycle-flow-5-3"></a>

### 5.3 Failures, Mistaken Starts, and User Termination

- When manual termination is needed, instruct the user: “Please send `job_cycle end)` directly as a single line in the chat input box, not in the question-answer field.” If a formal End has already been received, do not request it again; follow the actual termination result. Do not add manual End as a condition for normal automatic termination.

- On failure, first check the original request, error, applied results, and what remains unknown. Distinguish normal execution rejection
  from failure of hook processing itself; do not blindly resend the same command/marker or overwrite records.
- If a mistaken start is discovered, stop subsequent Stages and delegation, and notify the user of the facts and impact.
  Perform minimal actions within actual approval scope, but present a concrete proposal and obtain approval for actions changing scope or product behavior.
- When the user sends a termination marker, retain actual results under the existing termination contract. A termination request alone does not publish a new report.
  New publication must satisfy currently valid evidence from either [Stage 8 acceptance for successful/incomplete reporting](#stage-8) (`AcceptedForReport`/`AcceptedIncompleteForReport`) or
  [report-only entry for partial work](#partial-report) (`PartialWorkForReport`),
  and [Stage 9's actual return-review and publication contract](#stage-9). Do not invent a URL for an unpublished report.
  Preserve product FAIL, UNRUN, and unperformed work; distinguish development outcomes from completion of reporting, final delivery, and formal termination.
- Distinguish the prohibition on arbitrarily interrupting an executing worker from user-requested termination. For unsupported recovery/termination states,
  explain the necessary evidence and blocked operation; do not invent completion or Stop events to proceed.

<a id="cycle-flow-6"></a>

## 6. Complete Corrections and Investigation That Preserve Core Logic

Reuse the same plans and evidence for necessary reviews at Stages 2, 4, and 6. Do not repeatedly create separate checklists.

**Preserve core behavior while resolving every path sharing the same cause.** Before investigation, planning, implementation, or review, apply the localized-modification, exhaustive-investigation, and structural-change decisions in [the modification guidelines](skills/ody-edit-guidelines/SKILL.md). For reporting, planning, and approval of structural causes or risks to core behavior, and for ambiguous requirements and reuse of existing approval, follow [starter's modification authority and scope](starter.md#change-scope-and-core-logic). This creates no authority to skip the current role or Stage; handle plan changes and approval through formal cycle procedures.

- Connect the user's objective, current input→processing→storage→consumption path, the modification/check scope needed to resolve the cause, and completion criteria.
- When reading external formats, check the actual provided contract and consumed fields, and verify that material outside the selected scope does not
  improperly cause the main result to fail. Also check whether failures in supplementary information propagate to the main work.
- When changing shared call paths, check the conditions under which existing and new behavior do not break each other.
  Do not treat required follow-up processing still unexecuted because of an earlier failure as successful verification.
- If a necessary premise is unconfirmed, do not finalize plans or execution dependent on it. Do not mark all unrelated items
  UNKNOWN or expand one unknown into a halt of all independent work.
- If actual input differs from design assumptions, reexamine relevant producer and consumer paths. Do not make serial patches that only change error wording
  or rerun without evidence. If approval scope must change, first explain the proposed complete resolution of the cause and its impact.

Do not judge design suitability solely by line counts, file counts, or tool-call counts. Use existing structures first;
do not add abstractions, duplicate state, or unauthorized fallback behavior without an actual need. Distinguish technical decisions within already approved scope
from new features, concepts, or design expansion. For detailed criteria, follow [01's cause, dependency, and design-review rules](ody_doc/01_full_implementation_plan.md#work-principles).

<a id="cycle-flow-7"></a>

## 7. Preventing Test-Time, Token, and Code Bloat

- Define the required direct checks and expansion conditions in Stage 4, and convey them exactly in the Stage 8 instructions.
  Prioritize narrow, focused checks. Do not treat the number of checks itself as evidence of sufficiency or automatically chain different check types.
- The current test role's default task is the approved minimum focused check. If the task has been reduced to one check, stop as soon as it passes.
  If multiple required checks have already been approved, follow that list and its stop conditions. Follow starter.md for approval of additional checks.
- Do not arbitrarily add tests, fixtures, or harnesses, or eliminate check failures through unapproved product changes.
  Under new definition3, preserve actual failures while completing independent selected checks, leaving only checks blocked by success dependencies or unavailable preparation as UNRUN. Continue to protect against shared-input changes, unknown effects, and current permission/withdrawal conditions; read historical definition1/2 as stop-on-first-failure contracts. The orchestrator decides on corrections and rechecks after the actual return. If independent checks remain executable, do not seal early by using result to query progress.
- **Do not newly create, expand, select, propose, or execute lengthy integration/E2E or realistic-simulation checks that configure multiple stages, hooks, installation, approval, publication, servers, final closure, disconnection, and similar operations together.
  This includes existing lengthy checks.**
  A check does not become minimal merely because it uses one command or `--exact`. The user performs real-world verification of the entire actual flow directly.
- Do not prepend synthetic tasks, preliminary probes, a separate Codex, or disposable-repository verification to the actual task.
  If one short check of a direct contract cannot establish the behavior, explain the unverified scope rather than creating a large substitute fixture.
- Write verification code for new changes from the current design and acceptance conditions. Repeat a passed check for the same change only when there is a relevant change, failure, or concrete unverified boundary. After confirming their role, clean up code no longer on execution paths, superseded duplicates, and one-off measurement checks whose results remain in history. Confirm and retain checks responsible for current regression prevention or historical-format compatibility. An old filename alone is not grounds for deletion.
- Follow the [document verification guidance](skills/ody-maintenance-docs/references/document-system.md#문서-확인) for the verification scope of Ody documentation work.

<a id="cycle-flow-8"></a>

## 8. Hook Replacement and Production Boundaries

Installation changes are not automatically included in normal Stage progression. Perform them only within user-approved maintenance scope,
and report source changes, checks, builds, installation, and actual host verification separately.

- When updating only the execution payload, retain the existing stable gate and settings; the next hook invocation
  selects the new executable from the receipt. The current `PayloadUpdated` path does not require a new session.
- Hook definition changes and initial installation require Codex to reload configuration and trust. Follow the
  `fresh_session_required` guidance for the current `ConfigurationUpdated/Installed`. Do not treat these as executable updates.
- Disabling and rollback are separate operations. When disabling, do not first remove files that cached hooks will call;
  observe the separate-session conditions and original-content comparisons for deletion rollback. Do not repeatedly delete or install different generations in the same session.
- Do not report installation success as successful loading or execution by the current host. Confirm actual operational evidence
  in a real task in a user-started session. On failure, compare storage and installation evidence read-only rather than blindly reinstalling.

<a id="cycle-flow-9"></a>

## 9. Evidence, Safety, and Reporting

Ody's purpose is to follow user-defined procedures and preserve actual instructions, returns, judgments, and results with their sources and relationships.
Orchestra explicitly submits judgments, mistakes, omissions, and next decisions; Ody stores, links, and cross-checks the finalized material.

- Canonical records and History are append-only. Do not migrate, rewrite, compact, backfill, reset,
  delete, or stage raw development traces in Git. Distinguish formal automatic appends to raw traces from manual data changes.
- If facts from ordinary tools inform a judgment, include the necessary facts in that judgment. Do not claim to have recorded hidden internal reasoning
  or unobserved messages. Cross-check failure and completion reports against DB evidence actually retrieved.
- Keep hooks, DBs, History, reports, and server state within Bootstrap-owned areas. Maintain the connected project `project/` as an independent Git
  work target; do not create Ody-managed `.xavi`, `.codex`, DBs, or reports inside it.
- Keep report development evidence within Stages 1–8, and explanations of Stage 9–10 processing, errors, and termination in the final user report.
  Do not reconstruct past changes from the current worktree or turn a later PASS into success for an earlier attempt.
- Operational token information is separate and read-only. Sum and subtract Codex-provided values within their actual attribution scope; unpublished cycles
  and confirmed partial subtotals may also be displayed distinctly. Do not fill unknown values with zero or estimates, or label partial values as totals.
  A lookup failure must not cause report serving, publication, FinalClose, or detachment to fail, or cause immutable material to change.
- Do not substitute implementation, compilation, checks, installation, live observation, ACTIVE, or READY for one another. Changes to external systems or Codex,
  unauthorized substitution of an unselected LLM, and damage to inherited changes or Git history are subject to the common approval and preservation rules.

<a id="cycle-flow-10"></a>

## 10. Documents and Closeout

Follow [starter.md](starter.md#8-문서-역할과-읽기) for Ody maintenance document roles and mandatory startup, and [ender.md](ender.md) for maintenance document closeout explicitly requested by the user. Use [$ody-maintenance-docs](skills/ody-maintenance-docs/SKILL.md) for Case investigation, organization, automatic transfer, plan integration, and reference maintenance. Completion of Stage 10 does not automatically trigger **Ody maintenance document closeout**.

Project documents are separate. Projects configured with `project/doc/` receive the actual project starter body at cycle intake and read the required documents. If actual work occurred, perform the project ender and per-document review and updates before FinalClose, whether completing normally, encountering an error before Stage 10, or terminating at the user's request. Currently, only root directly patches the nine specified documents and uses `project-docs finish` to confirm actual changes and NO CHANGE reasons. Do not start new implementation, checks, or delegation while termination is pending. Preserve the original failure, incompleteness, or termination request; after confirming completion, continue the existing closeout through the normal termination command or an actual Stop. Do not report missing configuration, lost files, or changes made after confirmation as automatically processed, and do not run the root ender as a substitute.
