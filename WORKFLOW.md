# The ten-stage Ody job cycle

This document defines the stages, roles, instructions, hook boundaries, recovery, and closure of a formal job cycle. Common authorization, model, startup, and closeout rules are in [starter.md](starter.md). A documented path is not evidence that a particular host has executed it successfully. Edit this procedure only at the user's explicit direction.

## 1. Authority and formal input

**Default completion and fatal-error exception:** complete the job cycle through Stage 10 by default. As stated in the [goals and acceptance criteria](ody_doc/01_full_implementation_plan.md), terminate when a fatal error makes progress and permitted recovery impossible while the completion rule would trap the cycle in futile repeated failures or denials. Report to the user and have the current root append the issue and observed evidence to the Case record. Do not manufacture retries or waiting time to demonstrate the loop. Read subsequent failure diagnoses and automatic terminal storage/detachment together with that exception judgment and the actual root Stop. Ordinary waits, recoverable errors and timeout alone do not authorize abandonment; verify actual storage and detachment separately.

Apply the latest user instruction and the operating rules. A cycle connects one task's request, plan, approval, implementation, verification, report, and final delivery. A session can contain several successive cycles, and a cycle can span sessions. A Stage identifies the current kind of work; an attempt distinguishes repeated work within that Stage. Preserve earlier instructions, returns, failures, and judgments.

Canonical records define the cycle's transitions and evidence. Project History connects projects, sessions, cycles, publications, and closure. Raw trace preserves actual observations and submitted text. Do not interchange their authority.

| Exact user marker | Meaning and required state |
| --- | --- |
| Prompt contains `job_cycle start)` | Admit a new task at Stage 1 only when no nonterminal cycle is bound. |
| Prompt contains `job_cycle continue)` | Approve or correct the reviewed Stage 2 plan only at Stage 3 `Waiting(UserApproval, resume_at=UserApproval)` in the same session. |
| Prompt contains `job_cycle restart)` | Request supported handoff of an existing nonterminal cycle to a new root `(session, turn)`; keep the whole actual prompt. |
| Prompt contains the exact contiguous marker `job_cycle end)` | Request user termination of the existing job cycle; preserve surrounding explanation and follow-up requests without turning unfinished work into success. |

The continue marker is only for Stage 3 plan approval/correction. Restart/end markers are manual interventions for problems, not routine progress or closeout requirements. Classification, receipt, storage and replay use the same containment rule; retain conflicting-marker checks and actual user authority. Do not require a standalone resubmission.

Questions, explanations, status requests and ordinary instructions do not create Start, Stage 3 approval, manual restart or termination authority without the exact marker and state. Actual supplementary input, including a general question, may nevertheless attach to the current nonterminal formal turn under its existing authority; attachment creates neither new approval nor a stage transition. Do not combine markers or infer them from similar natural language. Do not synthesize a user's start/approval/termination input for maintenance or testing. Ody maintenance remains outside the cycle unless the user actually starts a product task.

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

Apply `project_shell_command_prefix` to product commands. Submit official Ody control/capture/seal using the supplied executable/argv as standalone commands without this prefix, environment assignments or redirects. Use actionable `argv`/`argv_bindings` directly, not the full view's separate `inline_input`. Official-document Git reads explicitly use `git -C <BootstrapRoot>` and exact documents after `--`; append `diff --check -- <document>` for whitespace or `diff --no-ext-diff --no-textconv -- <document>` for body differences.

Read common documents, instructions and evidence using exact absolute paths; never apply the project prefix to BootstrapRoot-relative document reads. Use `wc -c`, `shasum -a 256`, or `cat <allowed-file> | python3 -c <stdin-processing>`. A general Python file argument is not automatically read-only. Do not hide paths inside JSON or print whole records merely to extract fields.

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

Define acceptance conditions, related inputs, shared-helper/external-state dependencies and rerun-expansion conditions for stable check IDs, separating the complete required inventory from current execution. Follow the [per-check evidence contract](ody_doc/verification-reuse.md) for new selective input/returns and separate product-verifier integration; preserve existing free-form input contracts.

### 3.5 Implementation

Give code its starter, accepted plan, allowed files/tools, preserved changes, and completion conditions. It implements only the approved minimum; it does not perform independent review, Stage 8, reporting, or closure. Review actual files, behavior, dependency direction, errors, and unrun checks. Use the specified structured change return for this attempt, not an inference from the later whole worktree. `AcceptedForReview` leads to Stage 6.

For new V3 implementation/correction instructions, preserve file bytes or absence before the first edit through the actual Ody `code-evidence capture` argv and return the short reference generated by `seal`. Root review uses `code-evidence read --repo-root <BootstrapRoot> --record-id <evidence_record_id>` for inventory, hashes, and reasons, selecting `--path` for necessary actual diffs. Do not require large diffs to be reprinted through model text or omitted to fit the return. Same-attempt follow-ups accumulate from the first before; historical V1/V2 original contracts remain unchanged.

### 3.6 Independent review

Give review the actual requirements, plan, implementation/diff, and direct call paths. The plan and implementer's claims are not assumed correct. Review is read-only and runs no tests. Findings must identify trigger, location, evidence, impact, and minimum correction; taste and hypothetical future work are not defects. Review the structured findings and submit the exact `AcceptedFixList` for Stage 7. Preserve an empty list without inventing work or a stage-skipping transition.

Include stored code-evidence references and selective `code-evidence read` instructions in the review handoff. A short reference alone is not completed review.

### 3.7 Corrections

Give correction exactly one authorized basis: the accepted Stage 6 findings or the actual valid Stage 8 FAIL/UNRUN return selected for correction. Include original implementation, scope, and preserved changes. Use Ody's stored correction input rather than retranscribing opaque identifiers or manufacturing a new basis. Fix only the authorized issues. Do not reimplement, roll back, clean up unrelated code, add/run tests, or perform later stages. For no required change, preserve the basis and return the contract's `no-change`. Review the correspondence between basis and changes, then submit `AcceptedForTest`.

### 3.8 Focused verification

Give test its starter and exact approved commands, expected semantic results, required items, evidence paths, and stop conditions. Test does not edit product/test/fixture code. Review commands, exit codes, diagnostic output, semantic results, and the exact typed `PASS/FAIL/UNRUN` matrix; check missing, extra, and duplicate items. Exit zero with warnings is not automatically failure, while a real behavioral mismatch can fail despite exit zero. Only actual PASS for every required item permits `AcceptedForReport`; existing selective-contract reading/replay retains validated adoption of a directly sourced prior PASS without claiming new execution, but it cannot substitute for fresh-code verification of a new modification. Preserve the complete inventory, original failures and remaining UNRUN under the [per-check evidence contract](ody_doc/verification-reuse.md).

For each new modification, the root writes fresh verification code and prepares approved browser checks across viewports/languages as a clear execution unit on the actual host. Do not copy, reuse or rerun historical tests/drivers as a substitute for new verification; derive expectations from user requirements, approved acceptance conditions and the current original incident. Handle cwd, TMPDIR, raw capture, and owned server/browser cleanup inside a fixed driver in the declared current runtime. For legacy free-form/v1, keep external invocation direct, such as `cd ProjectRoot && node <exact-driver-path>`, rather than repeating whole-shell approvals caused by outer environment assignments or redirects. V2 registers the complete driver command and externally invokes only injected `run_argv`. Limit required `prefix_rule` to the interpreter and exact driver path; never request broad shell/Python authority. Actual host approval remains required, and expanded scope needs separate permission. For v2, request required permission on exact `run_argv` before its first start; `environment_sensitive` controls PASS reuse, not host authority. Do not introduce a wrapper for simple checks. Specify the actual product URL, verification session, platform-correct keys/focus, and approved semantic assertions; preserve historical PASS as original evidence, not a substitute for new-modification verification. With CDP, fix an explicit target; other browsers use their control method's session/page identity. Grouped execution retains first-failure stopping, required live review, per-item returns, and evidence preservation.

Before dispatch, declare every required new preparation, raw-output and final baseline/index file in the formal work-input JSON's top-level `verification_evidence_files`, then compare with actual cautions' effective list. Prose and `verification_evidence_directory` alone grant no file access. Free-form input remains valid only before the job cycle selects v2. V2 instructions identify prerequisite artifacts, responsible role/permitted stage, actual completion evidence and host conditions. Authorized Implementation/Correction or an explicitly reviewed complete check adapter performs preparation; do not instruct Test to run mkdir, redirects, Add File or prep outside the runner. Preparation exit 0 is not quality PASS; missing preparation returns UNRUN. `verification prepare`'s `dispatch_preflight` and `definition_locked_by` are read-only diagnosis, not execution permission or proof from successful JSON output. Read exact existing evidence files with `cat`, `wc` or `shasum`, piping bytes to stdin processing when needed; a single-file declaration does not authorize directory-wide or Python-file-argument reads.

Write fresh verification code for each new modification and make only confirmed minimal corrections in a newly authorized attempt. After settled scrolling in a fixed viewport, recompute coordinates and use consecutive viewport images for tall content. Directly inspect all required images from the heading through the final required text/caption for missing or clipped content. Empty section padding and DOM bounds alone are not product-quality or complete-image criteria.

After navigation/reload, confirm the destination/same-document transition and app readiness, not an old heading or fixed delay. Keep review stdin open in the native session, using TTY when needed. Remember EOF before/during review so active/subsequent waits fail for missing input. Throughout the connection lifetime, propagate unexpected close/error, disconnect or owned-browser exit to pending/subsequent requests and active/subsequent review waits. Preserve partial results before owned cleanup; distinguish expected cleanup from failure. Add no expiry to execution authority, approval or review input.

Accept equivalent valid producer forms such as `clone && cd` and sequential shell lines while checking required order. Do not make one newline or incidental string a product requirement. Saved-prefix notices do not prove approval UI display or a user response.

An unexpected nonzero exit of a required check, or a mismatch in required behavior/quality/evidence, stops the remaining checks, which return `UNRUN`. An explicitly planned negative check uses its own expected result. Do not repair product code or rerun a failed required check in the same attempt.

An auxiliary reader/comparison/recording failure is preserved and corrected using the real producer format; it does not by itself authorize killing a healthy verification process. Do not announce checkpoint PASS before the required review. If essential evidence still cannot be obtained, return its failure/unrun status. Distinguish request identity, source/context, state-dependent candidates, result body, and stored IDs; one successful comparison does not prove another.

For legacy free-form/v1 contracts, register every new patch-written evidence file in the formal `verification_evidence_files` array using relative paths such as `execution/terminal.txt`. Ody derives the current cycle/attempt directory. Only the current Stage 8 actor may add declared new files; it may not overwrite/delete/move old records or write to a different attempt/product path. Corrections use new files. A child's scope file does not grant authority. The root checks that needed output paths were declared before delegation.

Review the actual cause in a valid FAIL/UNRUN matrix and choose permitted `VerificationCorrectionRequired → Stage 7` or `RetryTest` for a new Stage 8 attempt. A genuine definition, required-inventory or command revision requires `VerificationPlanRevisionRequired → Stage 2` and fresh Stage 3 user approval; malformed matrices grant no such authority. If only the new attempt ID/output location varies, the runner resolves explicit definition-version2 `argument_bindings` from the original cycle/attempt ([contract](ody_doc/verification-reuse.md#attempt-bound-argv)). Preserve original FAIL/UNRUN and uncertain-effect reservations; never restart the same reservation. After the Stage 8→7 judgment is successfully saved, the root must use the existing `memory save` before issuing the new correction instruction, irrespective of compaction. Save the actual failure, established/unknown cause, attempted fixes, approved correction scope, preserved behavior, statuses, remaining checks, and next action. Use exact current references to the failed attempt/return and transition, verify the receipt once, and do not re-read or duplicate the same save. Memory does not replace the formal correction basis. Report a save failure accurately; do not request compaction to save.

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

If supplementary input arrives while `final-close` awaits host approval or execution results, consume that call's actual result first. Retaining input or deferring its attachment neither cancels the call nor grants new authority. Successful FinalClose takes precedence over ordinary post-input status refresh: deliver its exact frozen response without further tools. Preserve any unapplied request for handling under the mode after detachment; a new turn or plain ‘continue’ cannot reopen a terminal job cycle.

The subsequent actual current root Stop verifies FinalClose and History terminal preparation (kind 7)→TerminalBound (kind 8), then automatically detaches the job cycle. No additional end marker is required. Repeated Stops reuse stored evidence without rerunning completed Stages, FinalClose or reports. Admit another job cycle only after verified terminal binding and detachment; never claim successful release when storage, History or release remains unconfirmed.

Complete approved `WorkRemaining` through Stage 10 by default. Status questions, complaints, delegate returns, `stop_hook_active=true`, ordinary waits and timeout do not authorize abandonment. Apply the fatal-error exception in section 1 and the goals document only after checking the actual error, permitted recovery and absence of an executable next action. Report the error, recovery outcome, preserved work and remaining work; the current root appends the issue and observed evidence to `ody_doc/03_defects_and_cases.md`. Do not manufacture retries or waiting time to establish the exception. If recording or terminal processing is blocked too, preserve available evidence and report unfinished processing instead of repeating the failure.

At the actual current formal root Stop, the failure path preserves the original Stage/attempt, full reviewed prefix, actual Stop, failures, FAIL/UNRUN and unfinished work. Distinguish stored Blocked, AmbiguousRecovery, unresolved judgment effects and actual recovery failure after formal review. An ExecutionEndProof alone must not bypass available RuntimeRecovery and root review. Factual diagnoses consumed after Stop are not independent instructions to abandon work. Never fabricate user input, Stop, publication, Stage 10 success or release. A judgment blocked by `PartialOrUnknownEffect` must not be retried. Genuine user-input waits, exact host-approval waits, normal unfinished work and intentional `InterruptedHandoffComplete` are not automatic failure termination. Preserve explicit user termination and historical reconciliation; it is not a prerequisite for automatic closure.

## 4. Delegation and return review

1. Select the current Stage's role. Before dispatch, return review or follow-up, load and apply [ody-job-cycle Delegation](skills/ody_skills/SKILL.md#delegation), including its model/reasoning/fork parameters. Supply one role starter, current purpose, minimum necessary context, authorized files/tools/checks, exact output/completion contract, and real stop conditions. Role prose never replaces `expected_output`.
2. Finalize the actual task instruction and submit the current `cycle dispatch`. Use Ody's provided dispatch ID. A valid instruction issued by the current formal root/session/turn does not require a redundant self-Approve. The root still owns substantive review.
3. For a real omission or ownership change, inspect necessary fields and use the existing `dispatch-review` Revise path before a replacement instruction. Preserve prior approvals/revisions. Do not reread/reapprove unchanged instructions merely for formatting.
4. Forward prompt-reference paths, hashes and lengths directly from the tool result object without manual transcription. Include the supplied installed executable, input and evidence locations. Stage6 uses actual cautions' `code_evidence_read_argv`. Use the supplied execution contract to create the child once. Preserve the stored text or validated file handoff; providing a file does not prove it was read. Pre/Start/Post/Stop connect the original call, child, instruction, and actual return even if their observation order differs.
5. Wait for the actual final return and review it with its instruction, omissions, and follow-ups. Preserve the child's words separately from root acceptance/rejection/retry. Use `--instruction-content references` only for instructions already reviewed; restore missing context through `full_context_argv` before judging.

Independent work may be divided within approved scope without advancing stage order. Keep exact structured data in systems/evidence; after first review, print new meaningful fields instead of whole instructions/diffs/identity lists. Reuse real manifests, baselines, bindings, and the full required-check/UNRUN list. Capture large output directly to declared files; do not add measurement wrappers that change authorization. Keep implementation and independent review separate. Do not run another orchestrator through `codex exec`, a separate provider, app-server, or a simulated workspace.

For new selective verification, review current `verification_view` complete inventory, direct sources and change references, then compose fresh `ody.stage8-work-request.v2` dependency definitions/selections and let the program capture actual inputs. Use a verification adapter whose exit code represents the complete check verdict; never bypass it with direct commands or retries of unverified execution. After v2 selection, omitting its contract or switching to v1/free-form cannot disable protection. Preserve historical input/returns verbatim. Do not append old objects, accumulated requirements or whole-rerun instructions. Some failed checks do not discard other valid PASS wholesale, and an older PASS cannot conceal a newer FAIL. Follow the [per-check evidence contract](ody_doc/verification-reuse.md) for adoption, new execution, undetermined checks, whole-input freezing and first-failure stopping, and [inputs and limitations](ody_doc/verification-reuse.md#result-assembly) for final-return assembly.

### Omissions and follow-up

Use the starter's event-wait rules. A wait timeout is not a missing return or permission to query, interrupt, replace an agent, retry, or send follow-up. Distinguish permission waiting, actual process execution, HTTP timing, checkpoint review, and final return; total elapsed child time is not model compute time. Report an actual essential input/permission problem promptly.

If the user corrects repeated approvals or execution methods while work is running, distinguish the intended change from what is currently applied. Do not promise repetition has disappeared while the actual instruction remains unchanged. Apply corrections through omission records, actual return review, and formal follow-up. User dissatisfaction does not authorize arbitrary interruption or removal of earlier failures.

Do not use `send_message`. `followup_task` targets non-root agents. A child needing information returns the correlation first line, missing input, blocked reason, and actual work. Never disguise missing input as `no-change`, `no-findings`, unsupported `unavailable`, or PASS. If the typed contract cannot express the facts, return a factual explanation without pretending it is an accepted result.

Do not manipulate a previous root's child, interrupt a running child arbitrarily, or send unregistered follow-up. Save `missing_information`, `discovery_basis`, `impact`, and `required_correction` through `cycle omission-report` and verify the receipt. The report itself is not an instruction or authority.

After the return, use the current delegated-review context. Reuse the exact returned text and CLI SHA-256 via `--known-return-sha256`; only an exact match becomes a reference. Review a different latest return in full. Save the substantive follow-up review and plain-text instruction using `cycle followup-review`, then execute the permitted follow-up once. Await and review its new final return. Preserve earlier mistakes and changes, and handle Stage 8 FAIL/UNRUN in a new attempt after its cause is resolved. Transport-message bodies are not proof of plaintext receipt; separately registered instructions/judgments and actual final text retain their evidence role.

## 5. Clarification, recovery, and termination

A `xavi.clarification_candidate.v1` is only a candidate. Compare the actual answer with saved `UserClarification`; adopt a relevant answer through protected `cycle clarify`. A status question or unrelated instruction is not an answer or Stage 3 approval. Do not require another resume marker just to answer a clarification.

After model capacity/service errors, accidental ESC, session loss or root/child turn interruption, preserve the job cycle, stage, approvals, results and failures. Such events are neither user termination nor stage completion. Choose continuation, return recovery or retry from actual execution, applied effects and remaining work; do not blindly replay uncertain-effect commands.

SessionStart reports maintenance when no cycle is bound, or the bound task's short description and verified work state. During document closeout, show stopped product work, closeout errors/review/completion and actual Stop waiting, with the previous Stage as history. Startup alone resumes neither product execution nor closeout ownership. A failed status read remains unconfirmed. Document-only startup does not authorize additional DB investigation.

After an ordinary session break, the new root's first real input may hand off the same nonterminal job cycle while preserving Stage/attempt/waits. Do not unconditionally resume a blocked cycle; check actual effects and permitted recovery against section 3.10's default completion and fatal-error exception. Intentional interrupted handoff retains manual recovery/end choices. Stage 10 completion automatically closes through the actual root Stop; no extra end marker is required. Validate the exact bound association, project/root, nonterminal state and distinct previous/current `(session, turn)`. Do not infer recovery for a child, same turn, ambiguous binding, Pending/TerminalPending or terminal state.

A new same-session host recovery turn requires separate verified public root lineage at actual PreToolUse/Stop, state-neutral `RootTurnRecovery`, current-head revalidation and actual-user-input precedence under [05-03](ody_doc/05_read_before_path_that.md#guard-05-03). Existing closeout intent blocks automatic recovery and cannot be transferred by RuntimeBoundary. General supplementary user input may establish attachment; do not require the Stage 3 continue marker. Inspect stored returns and execution effects before starting anything anew. Attachment is not worker startup, resumed checks, reviewed returns or task completion.

Handoff preserves running children, pending returns, prepared instructions, and original event attribution. A changed pre-execution instruction owner uses Revise. Successful handoff starts continued work; it is not task completion or permission to replay uncertain effects. Continue authorized work in that formal root turn, subject to actual waits and user limits.

Use retained-return recovery when an actual return exists but was not ingested. `Continue` resumes original work; `RecoverReturn` resumes saving a real completion; `RetryStage` requires evidence that execution never began or actually ended and cannot continue/recover. Save reasons, already-applied effects, and remaining work. Lateness or absence from a list does not prove failure. Keep the original attempt's return review and attribute late returns to that attempt. Resolve incomplete compact/permission/interruption continuity before dependent operations.

If formal recovery itself is blocked, compare current state, actual execution and permitted recovery first. When hook/reservation/ownership/return-evidence linkage prevents progress and no new evidence or permitted action exists, stop repeated denials, unchanged queries and identical Stop responses. Elapsed time, wait expiry or a single model error alone does not establish this condition.

When the fatal-error exception in section 3.10 is established, have the current root append the issue and observed evidence to the Case, report the blocked Stage, actual error, checked recovery, preserved work and remaining work, then use the existing failure-termination path at the actual current root Stop. Do not require or fabricate a user end marker. Verify canonical termination, History binding and detachment separately; report any unsaved or unfinished processing. Preserve original failures, unknown effects and unfinished artifacts, and never revive a terminal job cycle. Maintenance repair and a new job cycle for remaining work retain their separate approval boundaries. Document edits do not prove runtime, Stop or installation repair.

### 5.2.1 Initial diagnosis and notification

On actual interruption, current admission denial, denied declared-evidence access, an inaccessible approval prompt, post-termination approval notices or contradictory Stop guidance, notify the user promptly of Stage/attempt, last success, observed blocker and next diagnostic. Elapsed time or a wait timeout alone is not an incident. Use bounded current status, exact actor/turn/tool identities and relevant original records; direct SQL requires `sqlite3 -readonly -safe -init /dev/null '<DB>' '<SELECT>'`. Distinguish request, UI delivery, decision, actual execution, return and acceptance. Do not infer missing/corrupt data from denied reads or tool progress from `running`.

If the exact approval prompt is confirmed invisible, preserve that fact and check the supported response path; do not repeatedly demand approval, hide the blocker behind agent waits, self-approve, replace the worker or replay unknown effects. Host request cancellation and process termination require their own supported authority and evidence; job cycle detachment proves neither. Preserve late events under their original execution. Apply section 3.10's exception when permitted recovery is blocked with no executable next action, without manufacturing repetitions. Keep external-service failure, Ody recovery failure, host permission and agent command/waiting mistakes distinct.

When identical attempts and denials begin repeating under unchanged conditions, or the next call is clearly another identical retry, stop and notify the user first. Do not defer notification until investigation or detailed recording is complete. Distinguish valid changed-condition comparisons and wait timeouts from repeated denial.

On failure, inspect the real request, original error, actual effects, and unknowns. Distinguish an intentional denial from hook failure. Do not overwrite records or blindly repeat markers/commands. On an accidental start, stop advancing/delegating and report the facts and impact. Use the actual user's termination contract; before `AcceptedForReport`, do not invent a publication or report URL. Unsupported recovery/termination remains a reported limitation, not a fabricated event.

## 6. Scope, tests, installation, and evidence

Reuse relevant Stage 2/4/6 evidence. Connect the user result to actual producer/consumer paths and the smallest necessary change/check. Check external contracts and directly affected errors; unrelated optional metadata must not fail the main task without a real contract. Do not claim unexecuted dependent paths passed. A failed premise blocks only the work that depends on it. Prefer existing structure over unnecessary abstractions, duplicate state, or unsupported fallbacks.

Keep Stage 8 to the approved focused checks. No extra full-workspace, stress, security, or long combined E2E runs; a single command or `--exact` does not make a large scenario focused. Never add a synthetic task, separate Codex, or disposable end-to-end rehearsal before real work. A documentation-only change needs only document/reference/diff checks.

Installation is not automatic stage progression. In approved maintenance, report source, tests, build, installation, and actual host use separately. `PayloadUpdated` preserves stable gates/configuration and takes effect on subsequent hook calls without requiring a new session. Initial installation or `ConfigurationUpdated` requires the actual fresh-session/trust path. Disable/rollback is separate work; do not remove cached hook targets prematurely or repeatedly delete/reinstall generations to bypass constraints.

Canonical/History are append-only. Do not migrate/rewrite/compact/backfill/reset/delete raw trace or stage it in Git. Include relevant observations in explicit judgments and never claim hidden reasoning or unobserved messages. Keep Ody DB/hooks/reports/server state outside the independent product repository. Preserve original failures, missing evidence, and unavailable results rather than reconstructing old work from the current tree.

Provider token information is a separate read-only observation with exact attribution and arithmetic. Distinguish unqueried, partial, unavailable, and total; never fill unknown values with zero or estimates. A token query failure must not modify immutable evidence or fail report access, publication, FinalClose, or detachment. Compilation, tests, runtime, installation, ACTIVE, and READY are different claims.

## 7. Documentation closeout

Ody maintenance documentation and product documentation are separate systems. [starter.md](starter.md#documentation-and-startup) owns mandatory startup and document roles; [ender.md](ender.md) owns user-requested Ody closeout. Apply [ody-maintenance-docs](skills/ody-maintenance-docs/SKILL.md) for Case cleanup, archival, plan consolidation and reference repair. Stage 10 does not automatically run root ender or close out Ody maintenance documents.

Accepting a user end request stops product execution, checks and new delegation/retries while required documents are closed out. Acceptance, document completion and terminal confirmation at actual Stop are distinct. Use the shared read-only pending prefix/owner/head/current-hash projection for acceptance, startup, tool and periodic notices; do not transfer ownership or create receipts merely to display status. Show previous Stage only as history and preserve actual failure reasons and patch targets without exposing bodies/tokens. A stored pending closeout survives loss of the document directory. Only actual User/UserBoundary input can transfer ownership, and a current formal root without that ownership cannot use ordinary-work gates to continue mutations, delegation or controls. See [05-19](ody_doc/05_read_before_path_that.md#guard-05-19).

For a configured `project/doc/`, consume the actual project starter at admission. After substantive work, normal completion, pre-Stage-10 error termination and user termination all require project ender consumption and necessary product-document updates before FinalClose. Only the pending closeout root may directly patch the nine indicated documents and confirm actual changes and NO CHANGE reasons with `project-docs finish`. If ender changed, reread its current body using the supplied exact `project-docs status` command. Preserve original failure and termination provenance; document completion is not FinalClose. Do not start implementation, checks or delegation during closeout. Unconfigured documents, lost files and changes after confirmation must not be reported as automatic completion.
