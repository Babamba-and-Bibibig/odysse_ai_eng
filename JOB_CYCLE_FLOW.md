# The ten-stage Ody job cycle

This document defines the stages, roles, instructions, hook boundaries, recovery, and closure of a formal job cycle. Common authorization and startup rules are in [starter.md](starter.md); detailed investigation, verification and reporting principles are in [01](ody_doc/01_full_implementation_plan.md#work-principles); model selection and waiting belong to [Delegation](skills/ody_skills/SKILL.md#delegation), and closeout belongs to [ender.md](ender.md). A documented path is not evidence that a particular host has executed it successfully. Edit this procedure only at the user's explicit direction.

<a id="cycle-flow-1"></a>

## 1. Authority and formal input

**Default completion and fatal-error exception:** complete the job cycle through Stage 10 by default. As stated in the [goals and acceptance criteria](ody_doc/01_full_implementation_plan.md), terminate when a fatal error makes progress and permitted recovery impossible while the completion rule would trap the cycle in futile repeated failures or denials. Report to the user and have the current root append the issue and observed evidence to the Case record. Do not manufacture retries or waiting time to demonstrate the loop. Read subsequent failure diagnoses and automatic terminal storage/detachment together with that exception judgment and the actual root Stop. Ordinary waits, recoverable errors and timeout alone do not authorize abandonment; verify actual storage and detachment separately.

Apply the latest user instruction and the operating rules. A cycle connects one task's request, plan, approval, implementation, verification, report, and final delivery. A session can contain several successive cycles, and a cycle can span sessions. A Stage identifies the current kind of work; an attempt distinguishes repeated work within that Stage. Preserve earlier instructions, returns, failures, and judgments.

Canonical records define the cycle's transitions and evidence. Project History connects projects, sessions, cycles, publications, and closure. Raw trace preserves actual observations and submitted text. Do not interchange their authority.

<a id="cycle-flow-1-1"></a>

### 1.1 Four exact request markers

| Exact user marker | Meaning and required state |
| --- | --- |
| Prompt contains `job_cycle start)` | Admit a new task at Stage 1 only when no nonterminal cycle is bound. |
| Prompt contains `job_cycle continue)` | Approve or correct the reviewed Stage 2 plan only at Stage 3 `Waiting(UserApproval, resume_at=UserApproval)` in the same session. |
| Prompt contains `job_cycle restart)` | Request supported handoff of an existing nonterminal cycle to a new root `(session, turn)`; keep the whole actual prompt. |
| Prompt contains the exact contiguous marker `job_cycle end)` | Request user termination of the existing job cycle; preserve surrounding explanation and follow-up requests without turning unfinished work into success. |

The continue marker is only for Stage 3 plan approval/correction. Restart/end markers are manual interventions for problems, not routine progress or closeout requirements. Classification, receipt, storage and replay use the same containment rule; retain conflicting-marker, actual-user-authority and duplicate checks. Do not require a standalone resubmission. Do not re-output an earlier completion report as the result of a follow-up task included in the same request.

Questions, explanations, status requests and ordinary instructions do not create Start, Stage 3 approval, manual restart or termination authority without the exact marker and state. Actual supplementary input, including a general question, may nevertheless attach to the current nonterminal formal turn under its existing authority; attachment creates neither new approval nor a stage transition. Do not combine markers or infer them from similar natural language. Do not synthesize a user's start/approval/termination input for maintenance or testing. Ody maintenance remains outside the cycle unless the user actually starts a product task.

A normal session break can be automatically handed off while retaining its stage, attempt, wait, restrictions, and observation scope. A cycle blocked by an error is not automatically resumed. A continuation marker is solely a Stage 3 plan decision, not authority for later stages, clarification, retry, recovery, or termination.

<a id="cycle-flow-2"></a>

## 2. Responsibilities and hooks

The user defines the task and approvals. The orchestrator interprets the request, plans, issues instructions, reviews actual returns, submits judgments, and delivers the final result. A child performs only its delegated role. Codex runs tools and agents and calls supported hooks. Ody validates authority and evidence, stores the actual records, and supplies the currently permitted operation; the AI decides the substantive meaning.

<a id="cycle-flow-2-1"></a>

### 2.1 Hook events and Ody processing

Codex calls Ody's hooks; a change of Stage does not create a separate hook. The registered events are `SessionStart`, `UserPromptSubmit`, `PreToolUse`, `PostToolUse`, `SubagentStart`, `SubagentStop`, `PreCompact`, `PostCompact`, `PermissionRequest`, `Interrupt`, and `Stop`.

- `SessionStart` observes startup and explains mode/binding; it creates no approval or root authority.
- `UserPromptSubmit` validates formal markers and state, preserves real input, and supplies permitted continuation or clarification candidates.
- `PreToolUse` validates protected commands, delegation, and actor/stage scope before execution. `PostToolUse` connects actual command/tool results to their original call.
- `SubagentStart` connects the reserved role/instruction to the actual child identity. It does not prove that the child read a file. `SubagentStop` retains the actual return before formal ingestion and review; it does not mean the orchestrator accepted it.
- Compact events preserve and check supported continuity; they do not create success. Permission requests observe a pending user choice and are not approval or process start. Interrupt observes the actual interruption, not completed cancellation or closure.
- Root `Stop` uses the saved work/wait/closure state. Final history binding and detachment follow section 3.10.

Supported general tool Pre/Post events in a bound workspace are also traced. Observation is not execution authority. Do not invent a missing Post result or use an encrypted payload, hash, or receipt as proof of plaintext delivery or completed work.

<a id="cycle-flow-2-2"></a>

### 2.2 Obtain the current permitted operation

Use the current `next_operation` supplied by formal hook responses or `cycle status`. Its executable, argv, bindings, stdin delivery, execution environment, alternatives, and expected effects come from one saved snapshot. Do not guess identifiers, paths, head values, enum spellings, or replace them with old commands.

Preserve the returned object in tool variables and print only new information needed for judgment. Read all newly relevant conditions and review material; reducing output is not permission to omit prerequisites. Reuse unchanged instructions and evidence already reviewed. Let tools compute lengths, hashes, structured copies, and comparisons at the point of use.

For `stdin.origin=InlineArgument`, place the exact text in the supplied `--stdin-text` argv slot, shell-quote each argument, and run one command with `tty=false` and empty stdin/EOF. Ody computes `auto` hashes/lengths. Do not add hash helpers, PTY probes, or split transfers. Only payloads exceeding OS argv limits use the existing `details_argv` stdin contract; distinguish payload transmission, EOF, and command completion, and do not automatically restart after uncertain execution.

Apply `project_shell_command_prefix` to product commands. Submit official Ody control/capture/seal using the supplied executable/argv as standalone commands without this prefix, environment assignments or redirects. Use actionable `argv`/`argv_bindings` directly, not the full view's separate `inline_input`. Official-document Git reads explicitly use `git -C <BootstrapRoot>` and exact documents after `--`; append `diff --check -- <document>` for whitespace or `diff --no-ext-diff --no-textconv -- <document>` for body differences.

Read common documents, instructions and evidence using exact absolute paths; never apply the project prefix to BootstrapRoot-relative document reads. Use direct `wc -c`, `shasum -a 256` and bounded `sed -n` permitted by the current gate. Transform already-observed JSON with the supplied official `assist` or tool variables; an interpreter pipeline is not a read exception. A general Python file argument is not automatically read-only. Do not hide paths inside JSON or print whole records merely to extract fields.

Use the returned `stdin_delivery_instructions`, environment and required inputs. After a decided submission, check its actual exit/receipt and follow the required `refresh_argv` in the same tool execution where appropriate. Return to model judgment for new instructions, substantive return review, failure, or a required user decision. Protected commands including `cycle plan`, `judge`, `approve`, `correct`, `dispatch`, `dispatch-review`, `followup-review`, `clarify`, `recovery`, report and close require current formal authority. Never edit a database to bypass a failed hook or command.

<a id="cycle-flow-2-3"></a>

### 2.3 The orchestrator owns problem solving

A job cycle's purpose is to complete the user's task through planning, implementation, verification and reporting with evidence. The orchestrator remains responsible from problem discovery through solution judgment and final delivery; stage progression or a worker's completion statement cannot substitute for success.

- When problems arise, distinguish user expectations, confirmed failures, actual execution scope, candidate causes and unknowns. Do not mix product failures, Ody denials, helper errors, uncertain effects and normal waits. Preserve failures and usable preparation, and seek currently permitted recovery.
- The orchestrator first checks and interprets stored instructions, returns, judgments and execution evidence through the current association's DB and official queries. Do not recall workers for questions records already answer; assign only missing new observations, corrections or verification to the current role. Distinguish query time, input identity and unsaved/unconfirmed scope. Read authority grants neither execution authority nor repeated unchanged-state queries. Formal follow-up after an actual return follows §4.2.
- Fill existing delegation items with concrete solution questions the current role can answer, judgment evidence, correction scope and verification criteria. Investigate other paths sharing the cause without automatically changing semantically different implementations. Do not conclude that rewriting, broader investigation or termination is necessary before identifying the cause.
- Divide only independent work within what the current contract supports. Establish ordering and ownership for work depending on earlier results, shared state or the same files. More workers or repeated long background delivery is not progress.
- Review actual returns and evidence to accept/reject them, comparing the complete input→processing→storage→consumption flow and protected behavior. The sum of individual successes does not establish overall success. For remaining conflicts, explain evidence and each option's effects and obtain necessary user decisions.

Apply the [orchestration problem-solving skill](skills/ody-orchestration/SKILL.md) to the relevant task for this principle's judgment procedure. Existing Stage, model, approval, input/return format, recording, hook, follow-up and waiting rules remain governed by §3–4 and the operating skill. New principles or external research do not expand existing execution authority or justify bypassing hooks.

<a id="cycle-flow-3"></a>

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

<a id="stage-1"></a>

### 3.1 Receive the request

Read the real goal, target, constraints, and missing essential information. The prompt hook checks admission and records the request/binding. Submit `RequestAccepted` with reasoning when understood; use the available `ClarificationRequired` path when an answer is essential. Do not implement before approval.

<a id="stage-2"></a>

### 3.2 Overall plan

Define scope/non-goals, implementation direction, necessary dependencies, risks, focused checks, and completion conditions. Start with relevant source/manifests/documents, excluding generated target/validation trees. Read historical evidence only for a specific need. Save the plan with `cycle plan`, review it yourself, present it, and submit `PlanReadyForApproval` to wait at Stage 3. The plan text and readiness judgment are separate records.

<a id="stage-3"></a>

### 3.3 User decision

Read the actual continuation marker and answer; a hook receipt is not itself approval. Save `cycle approve` or `cycle correct` as supplied. `Approved` moves to Stage 4; `CorrectionRequiresStage2` returns to Stage 2. Ask only for essential ambiguity. Do not require another continuation marker merely for the detailed Stage 4 plan or manufacture Stage 3 for maintenance.

<a id="stage-4"></a>

### 3.4 Concrete plan

Give planning its starter, approved purpose/scope, relevant source/call paths, and evidence. Require file responsibilities, producer-to-consumer flow, implementation order, minimal checks, and real stop conditions. Planning is read-only and runs no tests. Review feasibility and reject unapproved features, dependencies, layers, or unnecessary checks. Submit `AcceptedForCodegen` only after substantive review.

Define acceptance conditions, related inputs, shared-helper/external-state dependencies and rerun-expansion conditions for stable check IDs, separating the complete required inventory from current execution. Follow the [per-check evidence contract](ody_doc/verification-reuse.md) for new selective input/returns and separate product-verifier integration; preserve existing free-form input contracts.

<a id="stage-5"></a>

### 3.5 Implementation

Give code its starter, accepted plan, allowed files/tools, preserved changes, and completion conditions. It implements only the approved minimum; it does not perform independent review, Stage 8, reporting, or closure. Review actual files, behavior, dependency direction, errors, and unrun checks. Use the specified structured change return for this attempt, not an inference from the later whole worktree. `AcceptedForReview` leads to Stage 6.

For new V3 implementation/correction instructions, preserve file bytes or absence before the first edit through the actual Ody `code-evidence capture` argv and return the short reference generated by `seal`. Root review uses `code-evidence read --repo-root <BootstrapRoot> --record-id <evidence_record_id>` for inventory, hashes, and reasons, selecting `--path` for necessary actual diffs. Do not require large diffs to be reprinted through model text or omitted to fit the return. Same-attempt follow-ups accumulate from the first before; historical V1/V2 original contracts remain unchanged.

<a id="stage-6"></a>

### 3.6 Independent review

Give review the actual requirements, plan, implementation/diff, and direct call paths. The plan and implementer's claims are not assumed correct. Review is read-only and runs no tests. Findings must identify trigger, location, evidence, impact, and minimum correction; taste and hypothetical future work are not defects. Review the structured findings and submit the exact `AcceptedFixList` for Stage 7. Preserve an empty list without inventing work or a stage-skipping transition.

Include stored code-evidence references and selective `code-evidence read` instructions in the review handoff. A short reference alone is not completed review.

<a id="stage-7"></a>

### 3.7 Corrections

Give correction exactly one authorized basis: the accepted Stage 6 findings or the actual valid Stage 8 FAIL/UNRUN return selected for correction. Include original implementation, scope, and preserved changes. Use Ody's stored correction input rather than retranscribing opaque identifiers or manufacturing a new basis. Fix only the authorized issues. Prepare fresh verification code only within explicitly authorized implementation/correction scope. Do not reimplement, roll back, clean up unrelated code, arbitrarily add or execute tests, or perform later stages. For no required change, preserve the basis and return the contract's `no-change`. Review the correspondence between basis and changes, then submit `AcceptedForTest`.

<a id="stage-8"></a>

### 3.8 Focused verification

Give test its starter and exact approved commands, expected semantic results, required items, evidence paths, and stop conditions. Test does not edit product/test/fixture code. Review commands, exit codes, diagnostic output, semantic results, and the exact typed `PASS/FAIL/UNRUN` matrix; check missing, extra, and duplicate items. Exit zero with warnings is not automatically failure, while a real behavioral mismatch can fail despite exit zero. Only actual PASS for every required item permits `AcceptedForReport`; existing selective-contract reading/replay retains validated adoption of a directly sourced prior PASS without claiming new execution, but it cannot substitute for fresh-code verification of a new modification. Preserve the complete inventory, original failures and remaining UNRUN under the [per-check evidence contract](ody_doc/verification-reuse.md).

For each new modification, the orchestrator arranges fresh verification code within authorized implementation/correction scope and confirms its actual preparation before dispatching Test. Prepare approved checks across viewports and languages as a reusable execution unit on the actual host. Do not copy, reuse or rerun historical tests/drivers as a substitute for new verification; derive expectations from user requirements, approved acceptance conditions and the current original incident. Handle cwd, TMPDIR, raw capture, and owned server/browser cleanup inside a fixed driver in the declared current runtime. For legacy free-form/v1, keep external invocation direct, such as `cd ProjectRoot && node <exact-driver-path>`. V2 registers the complete driver command and externally invokes only injected `run_argv`. Do not repeat, for each item, invocations that require whole-shell approval because of outer environment assignments or redirects. Limit required `prefix_rule` to the interpreter and exact driver path; never request broad shell/Python authority. For v2, request required host permission on exact `run_argv` before its first start; `environment_sensitive` controls PASS reuse, not host authority. Do not introduce a wrapper for simple checks or expand the driver beyond the approved checks. Specify the actual product URL, verification session, OS-correct keyboard input and focus, and approved semantic assertions. Reuse valid PASS only for the same unchanged modification, preserving its original evidence rather than substituting it for new-modification verification.

Before execution, compare the driver's syntax, actual selectors/configuration keys, Node and browser execution contexts, platform input, document-readiness conditions and output slots. Do not equate a browser's native focus boundary or BODY default with actual access to a background element; judge from events, targets and evidence of return. For a preparation or measurement error rather than a product defect, pass its cause and minimum correction to the next authorized attempt. For an already-read driver within the same unchanged modification, pass the necessary minimum corrections in that new attempt instead of rewriting it. With CDP, fix an explicit target; other browsers use their control method's session/page identity. Grouped execution retains first-failure stopping, required live review, per-item returns, and evidence preservation.

Before dispatch, declare every required new preparation, raw-output and final baseline/index file in the formal work-input JSON's top-level `verification_evidence_files`, then compare with actual cautions' effective list. Prose and `verification_evidence_directory` alone grant no file access. Free-form input remains valid only before the job cycle selects v2. Read existing evidence only from explicitly named individual files under section 2.2's current-gate read rules; a single-file declaration does not authorize directory-wide or Python-file-argument reads. Process already-observed JSON with official `assist` or tool variables, never assuming interpreter-pipeline permission.

V2 instructions identify prerequisite artifacts, responsible role/permitted stage, actual completion evidence and host conditions. Authorized Implementation/Correction or an explicitly reviewed complete check adapter performs preparation; do not instruct Test to run mkdir, redirects, Add File or prep outside the runner. Preparation exit 0 is not quality PASS; missing preparation returns UNRUN. Check `verification prepare`'s `dispatch_preflight` and `definition_locked_by`; successful diagnosis is not execution permission. A definition change after delegation Pre requires formal plan revision and fresh user approval.

Write fresh verification code for each new modification and make only confirmed minimal corrections in a newly authorized attempt. After settled scrolling in a fixed viewport, recompute coordinates and use consecutive viewport images for tall content. Directly inspect all required images from the heading through the final required text/caption for missing or clipped content. Empty section padding and DOM bounds alone are not product-quality or complete-image criteria.

For approved browser checks, read [browser verification](skills/ody_skills/references/browser-verification.md). After navigation/reload, confirm the destination document or same-document transition and app readiness before judgment; an old heading or fixed delay does not establish readiness. When review input is required, use a native session that keeps stdin open, with TTY when needed. Remember EOF before/during review so active/subsequent review waits end for missing input. Handle unexpected connection close/error, disconnect and owned-browser exit throughout the connection lifetime, propagating failure to pending/subsequent requests and active/subsequent review waits. Preserve partial results before cleaning up owned execution, and distinguish normal cleanup from verification failure. Add no expiry to execution authority, approval or review input. Distinguish technical document/render-readiness waits from approval and review-input waits. Do not let `requestAnimationFrame` in a hidden tab indefinitely block focus reads. Do not close capture files before the child process's close and output consumption have completed.

Accept equivalent valid producer forms such as `clone && cd` and sequential shell lines while checking required order. Do not make one newline or incidental string a product requirement. Saved-prefix notices do not prove approval UI display or a user response.

An unexpected nonzero exit of a required check, or a mismatch in required behavior/quality/evidence, stops the remaining checks, which return `UNRUN`. An explicitly planned negative check uses its own expected result. Do not repair product code or rerun a failed required check in the same attempt.

Preserve auxiliary lookup, reader, comparison-explanation and recording errors together with their corrections. Such an error alone does not authorize terminating a verification process that is running normally or awaiting review. Check the actual format and values to correct the auxiliary processing; do not permit checkpoint PASS or the next request before required review is complete. If essential evidence remains unavailable after correction, return the item's failure/unrun status and reason. Product/test/fixture edits and same-attempt reruns of an already-failed required check are not auxiliary-processing corrections. In the initial check list, distinguish required commands and semantic judgments from auxiliary processing, and supply the actual producer's storage format and comparison target. Judge whole-input identity, state-dependent candidate differences, result bodies and stored IDs separately. Never submit an actually false comparison as evidence of equality.

For legacy free-form/v1 contracts, register every new patch-written evidence file in the formal `verification_evidence_files` array using relative paths such as `execution/terminal.txt`. Ody derives the current cycle/attempt directory. Only the current Stage 8 actor may add declared new files; it may not overwrite/delete/move old records or write to a different attempt/product path. Corrections use new files. A child's `scope.json` does not grant authority. The root checks that needed output paths were declared before delegation.

Review the actual cause in a valid FAIL/UNRUN matrix and choose permitted `VerificationCorrectionRequired → Stage 7` or `RetryTest` for a new Stage 8 attempt. A genuine definition, required-inventory or command revision requires `VerificationPlanRevisionRequired → Stage 2` and fresh Stage 3 user approval; malformed matrices grant no such authority. If only the new attempt ID/output location varies, the runner resolves explicit definition-version2 `argument_bindings` from the original cycle/attempt ([contract](ody_doc/verification-reuse.md#attempt-bound-argv)). Preserve original FAIL/UNRUN and uncertain-effect reservations; never restart the same reservation. After the Stage 8→7 judgment is successfully saved, the root must use the existing `memory save` before issuing the new correction instruction, irrespective of compaction. Save the actual failure, established/unknown cause, attempted fixes, approved correction scope, preserved behavior, statuses, remaining checks, and next action. Connect original references to the current cycle, failed Stage 8 attempt/return and transition judgment. Take necessary file paths directly from current Ody input/query results and record their base directory. Do not reuse an earlier check's read authority as the new attempt's write path. Verify the receipt once, and do not re-read or duplicate the same save for that transition. Memory does not replace the formal correction basis. Report a save failure accurately; do not request compaction to save.

A missing/invalid matrix requires the available retest path, not fabricated PASS or correction evidence. If all required items pass, do not choose an unnecessary retest. Later same-attempt returns never overwrite the original FAIL/UNRUN history.

<a id="stage-9"></a>

### 3.9 Evidence-based report

Give report its starter and Ody's prepared Stage 1–8 input files/return contract. It reads the supplied bounded evidence and writes clear English explanations in instruction→actual return→orchestrator judgment→next action order. Do not invent a child for a root-only stage. The reporter does not modify product files, run tests, recollect missing history, publish, or close the cycle.

Use the supplied V1/V2/V3/V4 contract; V4 returns a V3 ENTRY body. Preserve legacy schema field names such as `WORK_PERFORMED_KO`: they are protocol identifiers; this edition's explanation values are English and its locale is `en-US`. Old stored delegations retain their own contracts. Leave long identifier assembly and deterministic formatting to Ody.

Review format, sources, meaningful explanations, rejected results, corrections, retries, earlier FAIL/UNRUN, and the actual rationale for each judgment. After acceptance, use `report-close` and `stage9-close` as supplied; a reporter return, prepared publication, and actual publication are distinct. Ody publishes immutable `report.json` with Stage 1–8 development evidence tied to authenticated Project History. Stage 9's own processing, Stage 10, and server operations do not become development evidence. A publication failure does not retroactively fail development.

<a id="stage-10"></a>

### 3.10 Final delivery and closure

Write the actual completion/failure/unrun/remaining-risk summary once and pass it as `user_summary_input` to `final-close`. Choose the real `Complete/Failed/Blocked/Incomplete` outcome. Use `observed_timing` from the same canonical cutoff; calculate integer nanoseconds in tools and do not invent unobserved approval/program/HTTP time. Provider token observations keep their own scope and cutoff.

Before the first call, read `execution_requirement`, `execution_environment`, argv/bindings, stdin, and completion together. If the supplied FinalClose needs local networking/listeners blocked by the sandbox, set `sandbox_permissions: "require_escalated"` and a `justification` stating the server connection/start purpose on the actual `exec_command` call. Check tool arguments and required tty as well as the command text. If denied or unavailable, do not silently run with weaker settings. Stage 3 approval is distinct from host tool permission.

Ody checks the persistent server and exact report URL or preserves its operational error before finalization. A receipt/exit zero is not the same as `report_access.kind=Ready`. Preserve `Unavailable`; do not repeat FinalClose to change it to Ready. Open a browser only on an explicit `report open` request.

On successful `xavi.final_close_completion.v1`, JSON-decode `frozen_user_response` and send that exact UTF-8 text as the final response. Do not substitute the input or whole JSON object. After success, do not edit/add sentences, call tools, or send commentary. Exact replay uses the same response.

If supplementary input arrives while `final-close` awaits host approval or execution results, consume that call's actual result first. Retaining input or deferring its attachment neither cancels the call nor grants new authority. Successful FinalClose takes precedence over ordinary post-input status refresh: deliver its exact frozen response without further tools. Preserve any unapplied request for handling under the mode after detachment; a new turn or plain ‘continue’ cannot reopen a terminal job cycle.

The subsequent actual current root Stop verifies FinalClose and History terminal preparation (kind 7)→TerminalBound (kind 8), then automatically detaches the job cycle. No additional end marker is required. Repeated Stops reuse stored evidence without rerunning completed Stages, FinalClose or reports. Admit another job cycle only after verified terminal binding and detachment; never claim successful release when storage, History or release remains unconfirmed. After FinalClose, do not regenerate, republish or overwrite reports, or retroactively add Stage 9–10 material. Formal termination must not leave an association blocking the next job cycle; never hide a failure through direct DB edits.

Complete approved `WorkRemaining` through Stage 10 by default. Status questions, complaints, delegate returns, `stop_hook_active=true`, ordinary waits and timeout do not authorize abandonment. Apply the fatal-error exception in section 1 and the goals document only after checking the actual error, permitted recovery and absence of an executable next action. Report the error, recovery outcome, preserved work and remaining work; the current root appends the issue and observed evidence to `ody_doc/03_defects_and_cases.md`. Do not manufacture retries or waiting time to establish the exception. If recording or terminal processing is blocked too, preserve available evidence and report unfinished processing instead of repeating the failure.

At the actual current formal root Stop, the `FailureTerminated` path preserves the original Stage/attempt, full reviewed prefix, actual Stop, failures, FAIL/UNRUN and unfinished work. Distinguish stored Blocked, AmbiguousRecovery, unresolved judgment effects and actual recovery failure after formal review. Factual diagnoses consumed after Stop are not independent instructions to abandon work. Never fabricate user input, Stop, publication, Stage 10 success or release. A judgment blocked by `PartialOrUnknownEffect` must not be retried. Genuine user-input waits, exact host-approval waits, normal unfinished work and intentional `InterruptedHandoffComplete` are not automatic failure termination. Preserve explicit user termination and historical reconciliation; it is not a prerequisite for automatic closure.

<a id="cycle-flow-4"></a>

## 4. Delegation and return review

<a id="cycle-flow-4-1"></a>

### 4.1 Prepare and issue the initial instruction

1. Select the current Stage's role. Before dispatch, return review or follow-up, load and apply [ody-job-cycle Delegation](skills/ody_skills/SKILL.md#delegation), including its model, reasoning effort and `fork_turns` parameters. Supply one role starter, current purpose, minimum necessary context and [starter shared guidance](starter.md#shared-agent-guidance), authorized files/tools/checks, exact output/completion contract, and real stop conditions. Do not make each role reread the entire remaining root startup procedure. Role prose never replaces `expected_output`.
2. Finalize the actual task instruction and submit the current `cycle dispatch`. Use Ody's provided dispatch ID. A valid instruction issued by the current formal root/session/turn does not require a redundant self-Approve. The root still owns substantive review.
3. For a real omission or ownership change, inspect necessary fields and use the optional `initial_review` contract’s existing `cycle dispatch-review` with `Revise` before a replacement instruction. Preserve prior approvals/revisions. Do not reread/reapprove unchanged instructions merely for formatting.
4. Forward prompt-reference paths, hashes and lengths directly from the tool result object without manual transcription. Include the supplied installed executable, input and evidence locations. Stage6 uses actual cautions' `code_evidence_read_argv`. Use the supplied execution contract to create the child once. Preserve the stored text or validated file handoff; providing a file does not prove it was read. Pre/Start/Post/Stop connect the original call, child, instruction, and actual return even if their observation order differs.
5. Wait for the actual final return and review it with its instruction, omissions, and follow-ups. Preserve the child's words separately from root acceptance/rejection/retry. Use `--instruction-content references` only for instructions already reviewed; restore missing context through `full_context_argv` before judging.

Independent work may be divided within approved scope without advancing stage order. Keep exact structured data in systems/evidence; after first review, print new meaningful fields instead of whole instructions/diffs/identity lists. Reuse real manifests, baselines, bindings, and the full required-check/UNRUN list. Capture large output directly to declared files; do not add measurement wrappers that change authorization. Keep implementation and independent review separate. Do not run another orchestrator through `codex exec`, a separate provider, app-server, or a simulated workspace.

For new selective verification, review current `verification_view` complete inventory, direct sources and change references, then compose fresh `ody.stage8-work-request.v2` dependency definitions/selections and let the program capture actual inputs. Use a verification adapter whose exit code represents the complete check verdict; never bypass it with direct commands or retries of unverified execution. After v2 selection, omitting its contract or switching to v1/free-form cannot disable protection. Preserve historical input/returns verbatim. Do not append old objects, accumulated requirements or whole-rerun instructions. Some failed checks do not discard other valid PASS wholesale, and an older PASS cannot conceal a newer FAIL. Follow the [per-check evidence contract](ody_doc/verification-reuse.md) for adoption, new execution, undetermined checks, whole-input freezing and first-failure stopping, and [inputs and limitations](ody_doc/verification-reuse.md#result-assembly) for final-return assembly.

<a id="cycle-flow-4-2"></a>

### 4.2 Omissions and follow-up

Use the [Delegation event-wait rules](skills/ody_skills/SKILL.md#delegation). A wait timeout alone is not a missing return or permission to query, call `interrupt_agent`, replace an agent, retry, or send follow-up. On an actual notification, inspect the received return or user input and apply the current stage's review and authority contract. Describe only the execution state actually verified. Distinguish permission waiting, actual process execution, HTTP timing, checkpoint review and final return; total elapsed child time is not model compute time. Report an actual essential input or permission problem promptly. If the user asks about delay or status, inspect the exact current worker's last actual event only as needed to answer; `running` alone does not prove check execution. Distinguish completed checks, review and formal-return waiting, and do not expand this inquiry into periodic monitoring.

If the user corrects repeated approvals or execution methods while work is running, distinguish the intended change from what is currently applied. Do not promise repetition has disappeared while the actual instruction remains unchanged. Apply corrections through omission records, actual return review, and formal follow-up. User dissatisfaction does not authorize arbitrary interruption or removal of earlier failures.

Do not use `send_message`. `followup_task` targets non-root agents. A child needing information returns the correlation first line, missing input, blocked reason, and actual work. Never disguise missing input as `no-change`, `no-findings`, unsupported `unavailable`, or PASS. If the typed contract cannot express the facts, return a factual explanation without pretending it is an accepted result.

Do not manipulate a previous root's child, interrupt a running child arbitrarily, or send unregistered follow-up. Save `missing_information`, `discovery_basis`, `impact`, and `required_correction` through `cycle omission-report` and verify the receipt. The report itself is not an instruction or authority.

After the return, use the current delegated-review context. Reuse the exact returned text and CLI SHA-256 via `--known-return-sha256`; only an exact match becomes a reference. Review a different latest return in full. Save the substantive follow-up review and plain-text instruction using `cycle followup-review`, then execute the permitted follow-up once. Await and review its new final return. Preserve earlier mistakes and changes, and handle Stage 8 FAIL/UNRUN in a new attempt after its cause is resolved. Transport-message bodies are not proof of plaintext receipt; separately registered instructions/judgments and actual final text retain their evidence role.

<a id="cycle-flow-5"></a>

## 5. Clarification, recovery, and termination

<a id="cycle-flow-5-1"></a>

### 5.1 Clarification waits and answers

A `xavi.clarification_candidate.v1` is only a candidate. Compare the actual answer with saved `UserClarification`; adopt a relevant answer through protected `cycle clarify`. A status question or unrelated instruction is not an answer or Stage 3 approval. Do not require another resume marker just to answer a clarification.

<a id="cycle-flow-5-2"></a>

### 5.2 Resume an unfinished cycle and recover a root

- After model capacity/service errors, accidental ESC, session loss or root/child turn interruption, preserve the existing job cycle, stage, approvals, work results and failures. When evidence permits progress before automatic error termination, the existing formal recovery remains available. If section 3.10's fatal-error exception applies, append the issue to the Case, report it to the user and follow incomplete termination at the actual root Stop. These events themselves are neither user termination nor stage completion. Choose continuation, return recovery or retry from actual execution, applied effects and remaining work; this does not authorize unconditional replay of uncertain-effect commands.
- At every SessionStart, Ody announces the current mode. With no bound job cycle, it announces **Ody bootstrap-system maintenance mode**; with a bound job cycle, it shows the current state/Stage and a short description of the original request. Incomplete preparation and query failures are reported separately. Startup observation and guidance create no canonical, History or root authority. An orchestrator asked only to read documents is not thereby instructed to investigate the DB; distinguish supplied guidance from the startup-document scope.
- If only the session was disconnected during normal progress or a user-approval/clarification wait, automatically attach the new root's first actual input to the same job cycle. Preserve the original Stage, attempt, waits, observation and restrictions; do not require a recovery keyword every time.
- If an error leaves the job cycle `Blocked`, or actual execution failure or inability to proceed is established, judge section 3.10's default completion rule and fatal-error exception. Use formal recovery if progress remains possible; otherwise, when the exception applies, report to the user, append the Case and follow incomplete termination at the actual Stop. Do not assume detachment when the actual root Stop has not occurred or terminal storage/binding failed. Preserve manual recovery/end choices for an intentional interrupted handoff, and never erase the original error/stage or turn it into success.
- Stage 10 completion automatically closes at the actual root Stop under section 3.10. Do not repeat completed work or request an end marker.
- Check exactly one `Bound` association, nonterminal state, the same project/root affiliation, and distinct previous/current `(session, turn)` values. A new turn in the same session is allowed. If the first input contains the restart marker, no prior guidance history is required. Do not infer recovery for the same session/turn, child input, ambiguous/conflicting bindings, `Pending/TerminalPending`, or terminal state.
- Recovery attachment preserves the same job cycle, Stage, attempt and state. Connect cross-session History only when the session actually changes. Preserve running workers, unjudged returns and prepared instructions; attribute late events to their original execution. If an instruction's owner changed before execution, the new root uses Revise and reviews it again.
- Successful recovery handoff is the start of resumed work. After an intermediate handoff report, continue possible work in the same formal root turn under saved approval, current permitted operations and recovery context. Follow existing procedures for explicit user scope limits, user waits and termination. Handoff success does not complete unfinished work. Ending the current response follows section 3.10's Stop judgment; it grants neither execution authority in a later turn nor permission to replay uncertain-effect commands.
- If an actual return was retained but not ingested, use the existing recovery path. Judge a same-Stage retry through current `cycle recovery` only when actual evidence establishes that the original execution cannot continue and its return cannot be recovered. Do not replace a worker merely because execution is uncertain or its return is late.
- Compare the recovery context's original instruction, observations, current head and applied artifacts. `Continue` resumes original work; `RecoverReturn` resumes saving an actual completed return. Choose `RetryStage` only with evidence that execution never began or actually ended and continuation/return recovery is impossible. Submit evidence, reasons, already-applied effects and remaining work. Recovery is not result acceptance; preserve return review for the original Stage/attempt. If a retry needs a new instruction, start with its initial review under current guidance. Never use a previous worker's late return as the new attempt's result. Resolve actual continuity, judgment and handoff evidence before dependent work when compact/permission/interruption processing is incomplete.
- Do not turn failures into PASS or fabricate a dead worker's result. Replay historical stored recovery/retries under their original contracts, not as fresh execution authority. Distinguish a terminal association problem after FinalClose from nonterminal recovery.
- **If the harness's recovery path itself is blocked:** compare current state with actual execution results and review permitted formal recovery. If hook/reservation/ownership/return-evidence linkage still prevents progress and no new evidence or permitted operation exists, stop repeated attempts. Do not spend tokens repeating the same denied command, unchanged status query or identical response to Stop guidance blocking termination. Elapsed time or wait expiry does not establish this condition; a single model error alone does not justify immediately recommending termination.
- When section 3.10's fatal-error exception applies, the current root appends the issue and observed evidence to the Case, explains **the blocked stage and actual error, checked recovery outcome, preserved work and remaining work**, then ends its response. The harness processes error termination and detachment at the actual current root Stop. Do not require or synthesize a user end marker. Maintenance repair and a new job cycle after detachment each remain subject to the user's approval scope.
- Automatic termination grants no authority for new execution, command retries or worker interruption. Verify actual terminal storage, History binding and detachment. If uncertain or failed, report the unfinished processing. Never revive a terminal job cycle or alter the original FAIL/UNRUN.
- Case recording, handoff and archival of blocking/recovery evidence follow [document management](skills/ody-maintenance-docs/references/document-system.md#작업-중-기록과-이관).

<a id="cycle-flow-5-2-1"></a>

#### 5.2.1 Initial diagnosis, notification and handoff for an actual incident

- **Trigger:** immediately investigate actual abnormal evidence such as a server/turn interruption, admission denial for a current formal operation, denied access to a recovered worker's declared artifacts, an approval request invisible to the user, approval notices remaining after termination, or Stop guidance contradicting the current permitted operation. Mere elapsed time or wait expiry is not an incident. Do not remain silent until evidence collection finishes: first report the current stage/attempt, last success, directly observed blocker and next diagnostic.
- **Query scope:** compare the current job cycle's official status and binding, necessary canonical records, the relevant worker's recent trace and original instruction/return. Gather cycle/head, root and child session/turn, dispatch/tool/event IDs, denial reasons, approval requests/decisions/execution results, changed files, check results and remaining work. Correlate display names with exact runtime IDs only when needed. Leave unverified items unconfirmed; do not repeatedly print the whole DB or whole sessions. Direct SQL uses `sqlite3 -readonly -safe -init /dev/null '<DB>' '<SELECT>'`, limited to needed columns and rows. Inspect an unknown schema once. Do not write the DB, bypass paths or investigate out-of-scope host locations. Apply the [DB query and evidence procedure](skills/ody-orchestration/references/evidence-lookup.md) to select necessary records, inspect bodies and construct the next instruction.
- **Judgment:** distinguish `running`, PermissionRequest, approval decisions, actual execution start/end, a normal final return and canonical acceptance. Pre-execution rejection means no execution, but a call without a result may have unknown effects. Denied reads do not prove lost or corrupt files. Ordinary user input can restore attachment to the same job cycle; do not claim every case requires a recovery keyword. Separately record external-service interruption causes, Ody recovery failure, host approval problems and orchestrator command/waiting mistakes.
- **Approval-request delivery:** identify the exact request, sending worker and original call. When UI confirmation is needed, ask whether that request is visible; after the user confirms it is not, do not repeatedly request approval of the same invisible prompt. Distinguish a global approval notice from the detailed request and decision buttons. Record what is established at each boundary: request → host receipt → UI delivery → decision → resumption of the original call. Do not guess internal causes. Do not hide an approval blocker with no response path behind `wait_agent`, or resolve it through self-approval, worker replacement or replay of the same command.
- **When progress is impossible:** if admission, binding, approval delivery or another boundary remains blocked after reviewing formal recovery permitted by current authority, with no new evidence or executable operation, stop repetitions then. This includes pre-execution denial of recovery review itself. Identical Stop guidance grants no new authority. If section 3.10's fatal-error exception applies, append the issue to the Case under section 5.2, report the error and remaining work, and follow incomplete termination at the actual root Stop. Do not postpone notification until the investigation record is complete. Distinguish a single tool denial or normal wait from actual execution failure or a blocked recovery path. Do not independently start maintenance or a new job cycle after detachment.
- **Case and handoff:** apply the [document management skill](skills/ody-maintenance-docs/SKILL.md)'s rules for recording and archival during work.
- **After termination:** after normal completion, automatic error termination or user termination, verify canonical termination and root detachment. Preserve remaining child approval notices, processes and late returns as separate states. Job cycle termination proves neither host-request cancellation nor process termination. Without an authorized formal cleanup path, record uncertainty and required next action without rerunning the terminal job cycle. Document/skill edits alone do not establish repaired interruption recovery or approval UI.

<a id="cycle-flow-5-3"></a>

### 5.3 Failures, accidental starts and user termination

On failure, inspect the real request, original error, actual effects, and unknowns. Distinguish an intentional denial from hook failure. Do not overwrite records or blindly repeat markers/commands. On an accidental start, stop advancing/delegating and report the facts and impact. Use the actual user's termination contract; before `AcceptedForReport`, do not invent a publication or report URL. Unsupported recovery/termination remains a reported limitation, not a fabricated event.

<a id="cycle-flow-6"></a>

## 6. Minimum implementation and investigation

Reuse relevant Stage 2/4/6 evidence. Connect the user result to actual producer/consumer paths and the smallest necessary change/check. Check external contracts and directly affected errors; unrelated optional metadata must not fail the main task without a real contract. Do not claim unexecuted dependent paths passed. A failed premise blocks only the work that depends on it. Prefer existing structure over unnecessary abstractions, duplicate state, or unsupported fallbacks.

<a id="cycle-flow-7"></a>

## 7. Prevent excessive testing time, tokens and code

- Define necessary direct checks and expansion conditions at Stage 4 and transmit them exactly in the Stage 8 instruction. Prefer narrowly focused checks; neither the number of checks nor automatic chaining of check types establishes sufficiency.
- The Test role's default work is the approved minimum focused check. If work was reduced to one check, stop immediately after it passes. If several required checks were already approved, follow that list and its stop conditions. Approval of additional checks follows starter.md.
- Do not arbitrarily add tests, fixtures or harnesses, or eliminate a check failure through an unapproved product change. After the first meaningful failure, leave remaining checks UNRUN and return correction/retest judgment to the orchestrator.
- **Do not create, expand, select, propose or execute long combined integration/E2E or real-work simulations covering multiple Stages together with hook installation, approval, publication, server operation, final termination or detachment. This includes existing long checks.** A single command or `--exact` does not make such a scenario minimal. The user directly performs real-world verification of the complete actual flow.
- Do not prepend a synthetic task, preliminary probe, separate Codex or disposable-repository verification to actual work. If one short direct-contract check cannot establish something, explain the unverified scope rather than building a large substitute fixture.
- Verification of Ody documentation follows [document checking](skills/ody-maintenance-docs/references/document-system.md#문서-확인).

<a id="cycle-flow-8"></a>

## 8. Hook replacement and actual host use

Installation changes are not automatically included in normal Stage progression. Perform them only within user-approved maintenance scope, reporting source changes, checks, build, installation and actual host verification separately.

- For execution-payload-only updates, preserve existing stable gates/configuration; subsequent hook calls select the new executable identified by the receipt. The current `PayloadUpdated` path does not require a new session.
- Hook-definition changes and initial installation require Codex to reload configuration and trust. Follow the current `ConfigurationUpdated/Installed` receipt's `fresh_session_required` guidance. Do not treat this as the same procedure as an executable update.
- Disable and rollback are separate work. Do not remove files that cached hooks may still call before disabling them. For deletion rollback, preserve its different-session conditions and comparison with originals. Do not repeatedly delete or switch installation generations in the same session.
- Installation success does not establish successful loading or execution on the current host. Obtain actual operational evidence from a real task in a user-started session. On failure, compare stored and installation evidence read-only rather than blindly reinstalling.

<a id="cycle-flow-9"></a>

## 9. Evidence, safety and reporting

Ody preserves the user's procedure and actual instructions, returns, judgments and results together with their sources and relationships. The orchestrator explicitly submits judgments, mistakes, omissions and next decisions; Ody stores, connects and compares the confirmed material.

- Canonical/History are append-only. Do not migrate, rewrite, compact, backfill, reset or delete raw development trace, or stage it in Git. Distinguish formal automatic trace append from manual data changes.
- When an ordinary tool observation supports a judgment, include the necessary facts in that judgment. Do not claim to have recorded hidden reasoning or unobserved messages. Compare failure and completion reports with actually queried DB evidence.
- Keep hooks, DB, History, reports and server state in Bootstrap-owned space. Keep the connected `project/` as an independent Git work target; do not create Ody-managed `.xavi`, `.codex`, DB or reports inside it.
- Development-report evidence covers Stages 1–8. Put Stage 9–10 processing, errors and termination explanations in the final user report. Do not reconstruct historical changes from the current worktree or turn a later PASS into an earlier attempt's success.
- Operational tokens are separate read-only information. Sum and subtract Codex-provided values within their actual attribution scope, distinguishing unpublished rounds and confirmed partial subtotals where shown. Never fill unknown values with zero or estimates, or present partial values as totals. Token-query failure must neither fail report access, publication, FinalClose or detachment nor modify immutable material.
- Implementation, compilation, checks, installation, actual operational observation, ACTIVE and READY are not interchangeable. Changes to external systems or Codex, unauthorized substitution with an unselected LLM, and damage to inherited changes or Git history remain subject to common approval and preservation rules.

<a id="cycle-flow-10"></a>

## 10. Documentation and closeout

Ody maintenance-document roles and mandatory startup follow [starter.md](starter.md#documentation-and-startup); maintenance-document closeout explicitly requested by the user follows [ender.md](ender.md). Use [$ody-maintenance-docs](skills/ody-maintenance-docs/SKILL.md) for Case investigation, cleanup, automatic archival, plan consolidation and reference repair. Stage 10 completion does **not** automatically trigger Ody maintenance-document closeout.

Project documentation is separate. For a project with configured `project/doc/`, receive the actual project starter at job cycle admission and read its required documents. After substantive work, normal completion, errors before Stage 10 and user termination all require project ender consumption and document-specific review/updates before FinalClose. Only the current root directly patches the nine indicated documents and confirms actual changes and NO CHANGE reasons through `project-docs finish`. Do not begin new implementation, checks or delegation during pending closeout. Preserve the original failure, unfinished work and termination request; after confirming document completion, continue the existing closeout through the normal termination command or actual Stop. Do not report unconfigured documents, lost files or changes after confirmation as automatically completed, and do not run the root ender as a substitute.
