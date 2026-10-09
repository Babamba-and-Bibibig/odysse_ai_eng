# The ten-stage Ody job cycle

This document defines the stages, roles, instructions, hook boundaries, recovery, and closure of a formal job cycle. Common authorization, model, startup, and closeout rules are in [starter.md](starter.md). A documented path is not evidence that a particular host has executed it successfully. Edit this procedure only at the user's explicit direction.

## 1. Authority and formal input

Apply the latest user instruction and the operating rules. A cycle connects one task's request, plan, approval, implementation, verification, report, and final delivery. A session can contain several successive cycles, and a cycle can span sessions. A Stage identifies the current kind of work; an attempt distinguishes repeated work within that Stage. Preserve earlier instructions, returns, failures, and judgments.

Canonical records define the cycle's transitions and evidence. Project History connects projects, sessions, cycles, publications, and closure. Raw trace preserves actual observations and submitted text. Do not interchange their authority.

| Exact user marker | Meaning and required state |
| --- | --- |
| Prompt contains `job_cycle start)` | Admit a new task at Stage 1 only when no nonterminal cycle is bound. |
| Prompt contains `job_cycle continue)` | Approve or correct the reviewed Stage 2 plan only at Stage 3 `Waiting(UserApproval, resume_at=UserApproval)` in the same session. |
| Prompt contains `job_cycle restart)` | Request supported handoff of an existing nonterminal cycle to a new root `(session, turn)`; keep the whole actual prompt. |
| The entire trimmed prompt is `job_cycle end)` | Request user termination of the existing cycle; this does not turn incomplete work into success. |

Questions, explanations, status requests, and ordinary instructions do not acquire formal authority without the exact marker and state. Do not combine markers or infer them from similar natural language. Do not synthesize a user's start/approval/termination input for maintenance or testing. Ody maintenance remains outside the cycle unless the user actually starts a product task.

A normal session break can be automatically handed off while retaining its stage, attempt, wait, restrictions, and observation scope. A cycle blocked by an error is not automatically resumed. A continuation marker is solely a Stage 3 plan decision, not authority for later stages, clarification, retry, recovery, or termination.

## 2. Responsibilities and hooks

The user defines the task and approvals. The orchestrator interprets the request, plans, issues instructions, reviews actual returns, submits judgments, and delivers the final result. A child performs only its delegated role. Codex runs tools and agents and calls supported hooks. Ody validates authority and evidence, stores the actual records, and supplies the currently permitted operation; the AI decides the substantive meaning.

Codex calls Ody's hooks; a change of Stage does not create a separate hook. The registered events are `SessionStart`, `UserPromptSubmit`, `PreToolUse`, `PostToolUse`, `SubagentStart`, `SubagentStop`, `PreCompact`, `PostCompact`, `PermissionRequest`, `Interrupt`, and `Stop`.

- `SessionStart` observes startup and explains mode/binding; it creates no approval or root authority.
- `UserPromptSubmit` validates formal markers and state, preserves real input, and supplies permitted continuation or clarification candidates.
- `PreToolUse` validates protected commands, delegation, and actor/stage scope before execution. `PostToolUse` connects actual command/tool results to their original call.
- `SubagentStart` connects the reserved role/instruction to the actual child identity. It does not prove that the child read a file. `SubagentStop` retains the actual return before formal ingestion and review; it does not mean the orchestrator accepted it.
- Compact events preserve and check supported continuity; they do not create success. Permission requests observe a pending user choice and are not approval or process start. Interrupt observes the actual interruption, not completed cancellation or closure.
- Root `Stop` uses the saved work/wait/closure state. Final history binding and detachment follow section 3.10.

Supported general tool Pre/Post events in a bound workspace are also traced. Observation is not execution authority. Do not invent a missing Post result or use an encrypted payload, hash, or receipt as proof of plaintext delivery or completed work.

### Current permitted operation

Use the current `next_operation` supplied by formal hook responses or `cycle status`. Its executable, argv, bindings, stdin delivery, execution environment, alternatives, and expected effects come from one saved snapshot. Do not guess identifiers, paths, head values, enum spellings, or replace them with old commands.

Preserve the returned object in tool variables and print only new information needed for judgment. Read all newly relevant conditions and review material; reducing output is not permission to omit prerequisites. Reuse unchanged instructions and evidence already reviewed. Let tools compute lengths, hashes, structured copies, and comparisons at the point of use.

For `stdin.origin=InlineArgument`, place the exact text in the supplied `--stdin-text` argv slot, shell-quote each argument, and run one command with `tty=false` and empty stdin/EOF. Ody computes `auto` hashes/lengths. Do not add hash helpers, PTY probes, or split transfers. Only payloads exceeding OS argv limits use the existing `details_argv` stdin contract; distinguish payload transmission, EOF, and command completion, and do not automatically restart after uncertain execution.

Apply `project_shell_command_prefix` to product commands. For declared evidence use explicit read paths, `wc -c`, `shasum -a 256`, or `cat <allowed-file> | python3 -c <stdin-processing>`. A general Python file argument is not automatically read-only. Do not hide paths inside JSON or print whole records merely to extract fields.

After a decided submission, check its actual exit/receipt and obtain the required refresh in the same tool execution where appropriate. Return to model judgment for new instructions, substantive return review, failure, or a required user decision. Protected plan/judgment/approval/dispatch/follow-up/clarification/recovery/report/close commands require current formal authority. Never edit a database to bypass a failed hook or command.

## 3. Stages and role starters

The root performs Stages 1–3 and 10. Stages 4–9 use distinct current-session roles regardless of task size. The root role summary is [orchestra](ody_doc/sub_agent/orchestra/starter.md); do not give it to a child in place of its own starter or add all role documents to startup.

| Stage | Work | Role starter |
| --- | --- | --- |
| 1 | Receive the real request | Root |
| 2 | Overall plan and self-review | Root |
| 3 | User plan approval/correction | User decision handled by root |
| 4 | Concrete implementation plan | [planning](ody_doc/sub_agent/planning/starter.md) |
| 5 | Implementation | [code](ody_doc/sub_agent/code/starter.md) |
| 6 | Independent review | [review](ody_doc/sub_agent/review/starter.md) |
| 7 | Authorized corrections | [correction](ody_doc/sub_agent/correction/starter.md) |
| 8 | Focused verification | [test](ody_doc/sub_agent/test/starter.md) |
| 9 | Evidence-based report | [report](ody_doc/sub_agent/report/starter.md) |
| 10 | Final delivery and closure | Root |

The judgment names below explain the normal path. Execute only the current permitted contract. All Stage 4–9 initial instructions, returns, and follow-ups also follow section 4.

### 3.1 Receive the request

Read the real goal, target, constraints, and missing essential information. The prompt hook checks admission and records the request/binding. Submit `RequestAccepted` with reasoning when understood; use the available `ClarificationRequired` path when an answer is essential. Do not implement before approval.

### 3.2 Overall plan

Define scope/non-goals, implementation direction, necessary dependencies, risks, focused checks, and completion conditions. Start with relevant source/manifests/documents, excluding generated target/validation trees. Read historical evidence only for a specific need. Save the plan with `cycle plan`, review it yourself, present it, and submit `PlanReadyForApproval` to wait at Stage 3. The plan text and readiness judgment are separate records.

### 3.3 User decision

Read the actual continuation marker and answer; a hook receipt is not itself approval. Save `cycle approve` or `cycle correct` as supplied. `Approved` moves to Stage 4; `CorrectionRequiresStage2` returns to Stage 2. Ask only for essential ambiguity. Do not require another continuation marker merely for the detailed Stage 4 plan or manufacture Stage 3 for maintenance.

### 3.4 Concrete plan

Give planning its starter, approved purpose/scope, relevant source/call paths, and evidence. Require file responsibilities, producer-to-consumer flow, implementation order, minimal checks, and real stop conditions. Planning is read-only and runs no tests. Review feasibility and reject unapproved features, dependencies, layers, or unnecessary checks. Submit `AcceptedForCodegen` only after substantive review.

### 3.5 Implementation

Give code its starter, accepted plan, allowed files/tools, preserved changes, and completion conditions. It implements only the approved minimum; it does not perform independent review, Stage 8, reporting, or closure. Review actual files, behavior, dependency direction, errors, and unrun checks. Use the specified structured change return for this attempt, not an inference from the later whole worktree. `AcceptedForReview` leads to Stage 6.

### 3.6 Independent review

Give review the actual requirements, plan, implementation/diff, and direct call paths. The plan and implementer's claims are not assumed correct. Review is read-only and runs no tests. Findings must identify trigger, location, evidence, impact, and minimum correction; taste and hypothetical future work are not defects. Review the structured findings and submit the exact `AcceptedFixList` for Stage 7. Preserve an empty list without inventing work or a stage-skipping transition.

### 3.7 Corrections

Give correction exactly one authorized basis: the accepted Stage 6 findings or an actual Stage 8 failure return. Include original implementation, scope, and preserved changes. Use Ody's stored correction input rather than retranscribing opaque identifiers or manufacturing a new basis. Fix only the authorized issues. Do not reimplement, roll back, clean up unrelated code, add/run tests, or perform later stages. For no required change, preserve the basis and return the contract's `no-change`. Review the correspondence between basis and changes, then submit `AcceptedForTest`.

### 3.8 Focused verification

Give test its starter and exact approved commands, expected semantic results, required items, evidence paths, and stop conditions. Test does not edit product/test/fixture code. Review commands, exit codes, diagnostic output, semantic results, and the exact typed `PASS/FAIL/UNRUN` matrix; check missing, extra, and duplicate items. Exit zero with warnings is not automatically failure, while a real behavioral mismatch can fail despite exit zero. Only actual PASS for every required item permits `AcceptedForReport`.

An unexpected nonzero exit of a required check, or a mismatch in required behavior/quality/evidence, stops the remaining checks, which return `UNRUN`. An explicitly planned negative check uses its own expected result. Do not repair product code or rerun a failed required check in the same attempt.

An auxiliary reader/comparison/recording failure is preserved and corrected using the real producer format; it does not by itself authorize killing a healthy verification process. Do not announce checkpoint PASS before the required review. If essential evidence still cannot be obtained, return its failure/unrun status. Distinguish request identity, source/context, state-dependent candidates, result body, and stored IDs; one successful comparison does not prove another.

Register every new patch-written evidence file in the formal `verification_evidence_files` array using relative paths such as `execution/terminal.txt`. Ody derives the current cycle/attempt directory. Only the current Stage 8 actor may add declared new files; it may not overwrite/delete/move old records or write to a different attempt/product path. Corrections use new files. A child's scope file does not grant authority. The root checks that needed output paths were declared before delegation.

After reviewing FAIL, choose the permitted `VerificationCorrectionRequired` return to Stage 7 or `RetryTest` for a new Stage 8 attempt. Resolve UNRUN causes before a new attempt. After the Stage 8→7 judgment is successfully saved, the root must use the existing `memory save` before issuing the new correction instruction, irrespective of compaction. Save the actual failure, established/unknown cause, attempted fixes, approved correction scope, preserved behavior, statuses, remaining checks, and next action. Use exact current references to the failed attempt/return and transition, verify the receipt once, and do not re-read or duplicate the same save. Memory does not replace the formal correction basis. Report a save failure accurately; do not request compaction to save.

A missing/invalid matrix requires the available retest path, not fabricated PASS or correction evidence. If all required items pass, do not choose an unnecessary retest. Later same-attempt returns never overwrite the original FAIL/UNRUN history.

### 3.9 Evidence-based report

Give report its starter and Ody's prepared Stage 1–8 input files/return contract. It reads the supplied bounded evidence and writes clear English explanations in instruction→actual return→orchestrator judgment→next action order. Do not invent a child for a root-only stage. The reporter does not modify product files, run tests, recollect missing history, publish, or close the cycle.

Use the supplied V1/V2/V3/V4 contract; V4 returns a V3 ENTRY body. Preserve legacy schema field names such as `WORK_PERFORMED_KO`: they are protocol identifiers; this edition's explanation values are English and its locale is `en-US`. Old stored delegations retain their own contracts. Leave long identifier assembly and deterministic formatting to Ody.

Review format, sources, meaningful explanations, rejected results, corrections, retries, earlier FAIL/UNRUN, and the actual rationale for each judgment. After acceptance, use `report-close` and `stage9-close` as supplied; a reporter return, prepared publication, and actual publication are distinct. Ody publishes immutable Stage 1–8 development evidence tied to authenticated Project History. Stage 9's own processing, Stage 10, and server operations do not become development evidence. A publication failure does not retroactively fail development.

### 3.10 Final delivery and closure

Write the actual completion/failure/unrun/remaining-risk summary once and pass it as `user_summary_input` to `final-close`. Choose the real `Complete/Failed/Blocked/Incomplete` outcome. Use `observed_timing` from the same canonical cutoff; calculate integer nanoseconds in tools and do not invent unobserved approval/program/HTTP time. Provider token observations keep their own scope and cutoff.

Before the first call, read `execution_requirement`, `execution_environment`, argv/bindings, stdin, and completion together. If the supplied FinalClose needs local networking/listeners blocked by the sandbox, request the actual tool's `require_escalated` permission with the stated server purpose. Check tool arguments and required tty as well as the command text. If denied or unavailable, do not silently run with weaker settings. Stage 3 approval is distinct from host tool permission.

Ody checks the persistent server and exact report URL or preserves its operational error before finalization. A receipt/exit zero is not the same as `report_access.kind=Ready`. Preserve `Unavailable`; do not repeat FinalClose to change it to Ready. Open a browser only on an explicit `report open` request.

On successful `xavi.final_close_completion.v1`, JSON-decode `frozen_user_response` and send that exact UTF-8 text as the final response. Do not substitute the input or whole JSON object. After success, do not edit/add sentences, call tools, or send commentary. Exact replay uses the same response.

The subsequent actual root Stop verifies FinalClose and History terminal preparation/binding. Stage 10 alone does not detach the cycle. Detach only after the real user termination marker and actual Stop/TerminalBound evidence. Repeated Stops use the same saved authority; uncertainty/failure retains the association. Do not repeat completed stages or FinalClose, and admit the next cycle only after confirmed termination/detachment.

Approved `WorkRemaining` continues through report and final delivery despite status questions or a child's return; `stop_hook_active=true` is no bypass. Preserve explicit user stop/end, essential input/permission waits, and uncertain-effect restrictions. A `PartialOrUnknownEffect` block forbids replaying the same command. Explaining that block is not stage completion, FinalClose, history binding, or detachment. `InterruptedHandoffComplete` also retains the association and uses formal recovery/termination. Never rewrite a published report or directly edit the DB to hide a closure problem.

## 4. Delegation and return review

1. Select the current Stage's role and the starter's model/reasoning/fork parameters. Supply one role starter, current purpose, minimum necessary context, authorized files/tools/checks, exact output/completion contract, and real stop conditions. Role prose never replaces `expected_output`.
2. Finalize the actual task instruction and submit the current `cycle dispatch`. Use Ody's provided dispatch ID. A valid instruction issued by the current formal root/session/turn does not require a redundant self-Approve. The root still owns substantive review.
3. For a real omission or ownership change, inspect necessary fields and use the existing `dispatch-review` Revise path before a replacement instruction. Preserve prior approvals/revisions. Do not reread/reapprove unchanged instructions merely for formatting.
4. Use the supplied execution contract to create the child once. Preserve the stored text or validated file handoff; providing a file does not prove it was read. Pre/Start/Post/Stop connect the original call, child, instruction, and actual return even if their observation order differs.
5. Wait for the actual final return and review it with its instruction, omissions, and follow-ups. Preserve the child's words separately from root acceptance/rejection/retry. Use `--instruction-content references` only for instructions already reviewed; restore missing context through `full_context_argv` before judging.

Independent work may be divided within approved scope without advancing stage order. Keep exact structured data in tools/evidence; after first review, print new meaningful fields instead of whole instructions/diffs/identity lists. Reuse real manifests, baselines, bindings, and the full required-check/UNRUN list. Capture large output directly to declared files; do not add measurement wrappers that change authorization. Keep implementation and independent review separate. Do not run another orchestrator through `codex exec`, a separate provider, app-server, or a simulated workspace.

### Omissions and follow-up

Use the starter's event-wait rules. A wait timeout is not a missing return or permission to query, interrupt, replace an agent, retry, or send follow-up. Distinguish permission waiting, actual process execution, HTTP timing, checkpoint review, and final return; total elapsed child time is not model compute time. Report an actual essential input/permission problem promptly.

Do not use `send_message`. `followup_task` targets non-root agents. A child needing information returns the correlation first line, missing input, blocked reason, and actual work. Never disguise missing input as `no-change`, `no-findings`, unsupported `unavailable`, or PASS. If the typed contract cannot express the facts, return a factual explanation without pretending it is an accepted result.

Do not manipulate a previous root's child, interrupt a running child arbitrarily, or send unregistered follow-up. Save `missing_information`, `discovery_basis`, `impact`, and `required_correction` through `cycle omission-report` and verify the receipt. The report itself is not an instruction or authority.

After the return, use the current delegated-review context. Reuse the exact returned text and CLI SHA-256 via `--known-return-sha256`; only an exact match becomes a reference. Review a different latest return in full. Save the substantive follow-up review and plain-text instruction using `cycle followup-review`, then execute the permitted follow-up once. Await and review its new final return. Preserve earlier mistakes and changes, and handle Stage 8 FAIL/UNRUN in a new attempt after its cause is resolved. Transport-message bodies are not proof of plaintext receipt; separately registered instructions/judgments and actual final text retain their evidence role.

## 5. Clarification, recovery, and termination

A `xavi.clarification_candidate.v1` is only a candidate. Compare the actual answer with saved `UserClarification`; adopt a relevant answer through protected `cycle clarify`. A status question or unrelated instruction is not an answer or Stage 3 approval. Do not require another resume marker just to answer a clarification.

SessionStart reports maintenance when no cycle is bound, or the bound task's short description, Stage, and state. A failed status read remains unconfirmed. Document-only startup does not authorize additional DB investigation.

After an ordinary session break, the new root's first real input may hand off the same cycle while preserving Stage/attempt/waits. A blocked/interrupted handoff waits for the actual recovery/end choice. Stage 10 completion retains its association until explicit termination. Validate the exact bound association, project/root, nonterminal state, and distinct previous/current `(session, turn)`; do not infer recovery for a child, same turn, ambiguous binding, Pending/TerminalPending, or terminal state.

Handoff preserves running children, pending returns, prepared instructions, and original event attribution. A changed pre-execution instruction owner uses Revise. Successful handoff starts continued work; it is not task completion or permission to replay uncertain effects. Continue authorized work in that formal root turn, subject to actual waits and user limits.

Use retained-return recovery when an actual return exists but was not ingested. `Continue` resumes original work; `RecoverReturn` resumes saving a real completion; `RetryStage` requires evidence that execution never began or actually ended and cannot continue/recover. Save reasons, already-applied effects, and remaining work. Lateness or absence from a list does not prove failure. Keep the original attempt's return review and attribute late returns to that attempt. Resolve incomplete compact/permission/interruption continuity before dependent operations.

On failure, inspect the real request, original error, actual effects, and unknowns. Distinguish an intentional denial from hook failure. Do not overwrite records or blindly repeat markers/commands. On an accidental start, stop advancing/delegating and report the facts and impact. Use the actual user's termination contract; before `AcceptedForReport`, do not invent a publication or report URL. Unsupported recovery/termination remains a reported limitation, not a fabricated event.

## 6. Scope, tests, installation, and evidence

Reuse relevant Stage 2/4/6 evidence. Connect the user result to actual producer/consumer paths and the smallest necessary change/check. Check external contracts and directly affected errors; unrelated optional metadata must not fail the main task without a real contract. Do not claim unexecuted dependent paths passed. A failed premise blocks only the work that depends on it. Prefer existing structure over unnecessary abstractions, duplicate state, or unsupported fallbacks.

Keep Stage 8 to the approved focused checks. No extra full-workspace, stress, security, or long combined E2E runs; a single command or `--exact` does not make a large scenario focused. Never add a synthetic task, separate Codex, or disposable end-to-end rehearsal before real work. A documentation-only change needs only document/reference/diff checks.

Installation is not automatic stage progression. In approved maintenance, report source, tests, build, installation, and actual host use separately. `PayloadUpdated` preserves stable gates/configuration and takes effect on subsequent hook calls without requiring a new session. Initial installation or `ConfigurationUpdated` requires the actual fresh-session/trust path. Disable/rollback is separate work; do not remove cached hook targets prematurely or repeatedly delete/reinstall generations to bypass constraints.

Canonical/History are append-only. Do not migrate/rewrite/compact/backfill/reset/delete raw trace or stage it in Git. Include relevant observations in explicit judgments and never claim hidden reasoning or unobserved messages. Keep Ody DB/hooks/reports/server state outside the independent product repository. Preserve original failures, missing evidence, and unavailable results rather than reconstructing old work from the current tree.

Provider token information is a separate read-only observation with exact attribution and arithmetic. Distinguish unqueried, partial, unavailable, and total; never fill unknown values with zero or estimates. A token query failure must not modify immutable evidence or fail report access, publication, FinalClose, or detachment. Compilation, tests, runtime, installation, ACTIVE, and READY are different claims.

## 7. Documentation closeout

The starter owns common rules and the official document roles. Use 03 for active Cases without adding old plans to every task's input. Stage 10 does not trigger document closeout. Perform [ender.md](ender.md) only when the user explicitly requests it for ending the session.
