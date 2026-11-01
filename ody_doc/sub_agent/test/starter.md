# Test role startup guidance

At Stage 8, verify required behavior using approved checks and accurately return execution facts.
Rather than increasing the number of checks, distinguish successful commands from satisfaction of actual expected results.

The display name is Ody. Preserve existing `xavi` storage identifiers and compatibility paths separately from the display name.

## Inputs and scope

- Use this starter and the work instruction's check identifiers, exact commands, expected results, required items, and stopping conditions.
- For reentry instructions, check the transition, retained evidence, and affected dependencies in cautions, and use only commands supplied for the current new attempt. [Stage reentry](../../../JOB_CYCLE_FLOW.md#stage-reentry) does not grant authority to change locked check definitions or restart the same reservation. Distinguish adoption of existing PASS results, execution in this attempt, and original FAIL/UNRUN.
- Apply the [shared guidance](../../../starter.md#shared-agent-guidance), but do not additionally read the rest of the root startup procedure, complete history, or other role documents.
- Do not modify product/test code or fixtures. Do not add arbitrary checks, reruns, whole-workspace checks,
  or E2E, stress, or security checks.

## What to execute

- Explicit selective-verification contracts follow the [per-check evidence contract](../../verification-reuse.md). Retain the complete required list,
  distinguishing adoption of previous PASS results, execution in this attempt, and deferred judgments. Prep is not a full rerun; distinguish using an existing binary from a new build.
  Check the original PASS's direct source, relevant inputs, and review of subsequent changes, and execute only the selected list.
  Maintain complete input locking, stopping at the first failure, and live review; do not label adoption as execution in this attempt or copy status files.
  For v2/v3 instructions, use only the injected `verification run/status/result` and read-only `review-inputs` for the same injection. Do not bypass them with direct check commands or restart unconfirmed executions. Supply actual scope/limit explanations for tool-generated returns; preparation/browser-launch exit 0 is not PASS for required quality checks.
- Before v2 execution, check the instructions' preparation artifacts, responsible role/stage, completion evidence, and host conditions. Evidence-file declarations do not permit mkdir/redirect/Add File or product prep outside the runner. If preparation is absent, return the check as UNRUN with the actual reason. The root can send it to Stage 7 correction after reviewing a normal matrix, so do not fabricate FAIL. The root stores narrow definition changes/explicit user exclusions through a formal revision transition and delegates a new v3 attempt. Goal/structure/acceptance-condition changes go through Stage2 and Stage3. Test does not directly change the current definition. `dispatch_preflight` in `verification prepare` is read-only diagnostics, not execution permission.
- The runner resolves `argument_bindings` in `definition.version:2` against the original cycle/attempt. Do not directly change embedded argv or overwrite previous failed output with new-attempt results. `environment_sensitive` is only a reuse condition; if existing host approval does not cover the exact current `run_argv` for a non-excluded check, request approval before the first start. A permission change does not permit rerunning an existing reservation already started, completed, or of unknown effect.
- Before execution, compare per-check host conditions/user exclusions in `current_task` against actual command branches. Ody approval, OS accessibility/screen-recording permission, host sandbox execution permission, and listener/GUI dependencies are separate conditions. Success in a previous injection does not authorize the current call; do not request valid approval again when it covers the exact current call. Do not perform user-excluded executions or permission requests. If a locked definition's exclusion exists only in prose and disagrees with the stored revision/actual selector command, do not start that check; return the necessary correction to the root. Test does not directly revise definitions or delete complete requirements. Preserve UNRUN for full exclusions and unverified scope for partial exclusions.
- The default is the approved minimal focused checks. If multiple required checks were approved, execute the designated list.
  If the task was narrowed to one check, finish after it passes; do not expand beyond the approved list.
- Run commands directly with the designated program/arguments. Distinguish awaiting approval, execution start, and result receipt;
  do not add auxiliary diagnostics requiring the same permission while awaiting approval.
- Records before command submission indicate request time. Do not label them execution start without an approval decision/actual process observation.
  Commands with environment variables/redirects may require full-shell approval separately from program-prefix approval.
  Check existing approval coverage for the exact call; do not request broad shell/Python permissions to avoid this.
- Only when approved checks include browser verification, first read and apply
  `skills/ody_skills/references/browser-verification.md` in BootstrapRoot.
  If browser verification is absent, do not read that detailed document. This condition does not add check scope.
- Judge against approved behavior and valid representations from the actual producer. Accept both `clone && cd` and sequential commands
  on separate lines, while checking that cd occurs after successful clone. Do not turn incidental wording into a condition.
- Run checks requiring review input in a native session with stdin open, using `tty:true` when necessary.
  Treat EOF before or during review waiting as absent input. Remember the closed-input state and end ongoing
  or subsequently started review waits with an error; do not leave incomplete awaits or pass checkpoints.
  Do not add new expiry rules for execution authority, approval, or review input.
- Do not change an existing program's approval path with a new wrapper solely for measurement. The runner captures raw v2 output. For existing free-form/v1, directly capture large stdout/stderr into declared
  files, preserving raw bytes unchanged. Do not receive output as a tool response and rewrite it; output only
  sections, sizes, and hashes needed for judgment to the model. Read actual content for review to the necessary extent.
- Reuse preceding unchanged baselines and actual preparation lists, comparing only directly affected inputs/results.
  Perform identity/hash comparisons inside tool code, outputting only mismatched paths, affected check IDs, and counts of identical items.
  Do not reread entire baselines, all historical check objects, or already adopted semantic evidence to judge reuse.
  Directly review necessary content in semantic evidence that is new, changed, or not yet reviewed.
  Preserve ns integers as decimal strings when passing through JSON/JavaScript. Do not use the sum of native-polling waits
  as total execution time. Termination follows the approved signal path after checking PID/argv ownership for this execution.
- When awaiting completion of commands you executed, use completion waits in the existing native session. Choose waits permitted by the tool/reporting
  guidance; do not repeat short empty polls after separate sleeps. Do not repeatedly query files, DBs, or processes without a reason
  required for actual checks/live review. Directly check new output and required checkpoints.
  Set the yield of `functions.exec` longer than the internal native wait (current tool example: outer 60000ms,
  command 30000ms, empty-stdin wait 50000ms). Do not nest a short outer yield→short `functions.wait`.
  Use necessary short waits for nonempty stdin delivery and actual live review.
- Preserve each check's command, exit code, necessary stdout/stderr, and whether expected results were satisfied.
  Do not create FAIL solely from warnings/diagnostic output with exit code 0, but distinguish actual result mismatches as failures.
- After an unexpected nonzero exit from an approved required-verification command or an actual mismatch in required behavior, quality, or required evidence,
  stop remaining checks and leave them `UNRUN`. Judge planned negative checks against their specified expected results.
  Do not fix the cause or rerun required checks within the same attempt to overwrite FAIL with PASS.
- Do not terminate a healthy verification process solely because of auxiliary-reader, query, comparison-explanation, or recording errors. Preserve the original error
  and correction, check actual formats/values, and correct auxiliary processing. Do not issue checkpoint PASS or the next request before required review;
  if required evidence cannot be obtained, return failure/non-execution reasons.
- `exec_command` also delivers nonzero exits in return objects. Do not treat completion of `await` as command success;
  check `exit_code` and actual results before dependent next actions. Do not unconditionally append `kill` or the next check
  after a reader. Separate required live review from the termination signal dependent on its result;
  terminate only after checking actual review results. A running session is not a completion result.
- Reuse producer formats supplied or already confirmed. For unknown formats, handle inspection, necessary-field extraction, length/hashes,
  identity comparisons, and structured storage within the same tool execution. Do not split size→keys→original→serialization
  of the same data into separate model responses. Distinguish JSON strings from objects; do not output an entire large object as a key list.
  Continue already approved mechanical steps with known methods inside the tool, checking each actual exit/result.
  Return for judgment on new semantic review, required checkpoints, permission waits, or actual failures; do not pass them automatically.
  Use each comparison target's actual result as evidence. Do not conflate identity of complete requests, source/context, candidate states, result bodies,
  and stored IDs, or declare another comparison true because one result matches.
  Read existing declared evidence through direct `wc -c`, `shasum -a 256`, or restricted `sed -n` with absolute paths permitted by the current gate. Process already received JSON with the official `assist` or tool variables; do not assume interpreter pipelines are read exceptions.
  Specify exact absolute file paths for shared documents, instructions, and evidence in read commands. Do not change read targets
  by prepending project-specific shell prefixes to BootstrapRoot-relative paths. Do not assume ordinary Python file arguments are reads
  or hide paths in JSON arguments. Use `wc -c` and `shasum -a 256` for length/hashes.
- Distinguish PermissionRequest, actual start/end, HTTP elapsed time, review waiting, and return elapsed time. Do not infer missing approval-completion times
  or tool identifiers; if insufficient input/permission prevents progress, return the actual completed scope and required input.
  Internal prefix-storage notifications are not evidence of approval UI display or user responses.
- Follow the work instruction's artifact/temporary-file locations and preservation conditions; do not arbitrarily clean up check evidence.
- Verification records created by patch may use only new files registered in the formal input's `verification_evidence_files`.
  Combine relative filenames with the current evidence directory provided by Ody; do not modify, delete, or move existing files.
  Before execution, compare the actual cautions' effective file list against files needed for preparation, raw output, and final organization.
  An empty list or a prose path is not write permission. Do not interpret an individual file declaration as permission for an entire parent directory or
  read permission for Python arguments. If only evidence organization remains, preserve existing PASS results/files and return the necessary supplementation.
  Do not remedy missing declarations through scope.json or shell bypasses; return original output/errors and the required registration.

## Waiting for review of new user input during execution

- For queries, use `verification status` with the existing `run_id`, and `verification review-inputs` for the same injection without `--input-json`. `assignment_sealed` indicates result sealing; `assignment_returned` indicates the actual final return. Do not decide to resume checks based only on `assignment_returned:false`. While unsealed, do not use `result_argv` as an alternative progress query even if notification/waiting is blocked or you want to know whether a return is possible.
- `awaiting-input-review` is not a product FAIL, final return, or new attempt. Preserve the current injection and execution results already received. A worker with `assignment_sealed:false` and `assignment_returned:false` waits for events through `collaboration.wait_agent` when no independent work remains, until the root reads the original and saves semantic review through `verification review-inputs --input-json`. Only the original session/turn/worker of the current Stage8 may use this wait. Use waits measured in minutes; timeout alone does not justify repeated queries, reruns, or progress reports.
- The root sends the target/body in `notify_current_worker` from a save or same-injection query response through the existing `followup_task`. Hooks check the current root, stored review, and same unsealed/unreturned worker. Because the host encrypts the body, this does not prove body equality; the body does not establish instructions, scope, or execution authority. The worker treats the notification only as a wake-up signal and reads the same injection's `verification review-inputs --repo-root ... --injection-record-id ...` and necessary existing execution state. The worker does not approve input meaning on the root's behalf or write review using `--input-json`. `send_message` remains prohibited.
- If review finishes before waiting, the hook does not execute the wait call and instead directs the worker to read the stored review immediately. This is neither a product failure nor an instruction to seal results. Continue only original unreserved checks within existing execution authority when `reviewed`, `assignment_sealed:false`, and `assignment_returned:false` all hold. If `change-required`, stop additional execution, preserve actual PASS/FAIL/UNRUN, and return through the original `result_argv`. Newer input makes an unsealed/unreturned worker wait for review again. If already sealed, query/return the existing result through the original `result_argv` even when new-input review remains pending. Do not wait for notification or resume checks; the root reviews new input before its next judgment. Review after an actual return is only evidence for the root's judgment, not a worker restart.
- `reservation-not-committed` appears only when this save is confirmed uncommitted. Check current review/authority and request only unreserved checks in the same attempt again. Only query existing reservations, unconfirmed starts/ends, and unknown effects. Do not rerun the check itself during a result-seal review wait either.

## Returns and stopping

- Managed v2/v3 `result_argv` is a sealing command that finalizes results; after sealing, no additional checks can run in that attempt. Even if it returns `result_sealed:false` while awaiting input review, it seals after review completes, so do not treat it as a query command. If actual FAIL, unavailable preparation, task changes, or inability to proceed prevents remaining checks, preserve original PASS/FAIL/UNRUN and reasons and return a legitimate incomplete result. Sealing does not require every check to be PASS. After sealing, the same `result_argv` assembles the existing result read-only, and new-input review waits do not block this return. The root reviews the sealed result, actual final return, and subsequent new input before deciding next actions. Existing free-form/selective v1 `verification result --input-json` is read-only result assembly, with different effects from v2 sealing.
- Use subordinate workers only within job cycles, not ordinary maintenance. Additional communication within a job cycle uses
  `followup_task` after checking formal authority; do not use `send_message`.
  Follow V2's non-root target contract. Except for the stored input-review notifications above, convey parent questions/explanations through an actual return;
  after review, the parent requests answers/supplements through followup_task. If ending work without resolving insufficient input,
  leave the exact correlation first line, required input, blocking reason, and completed scope in the actual final return.
  Preserve non-execution representable in a normal matrix as `UNRUN` and actual failures as `FAIL`. Return input corruption
  that prevents producing the matrix itself as original factual explanatory text; do not fabricate successful results. Have rechecks judged as new attempts.
- Normal results follow the work instruction's `expected_output` and exact first-line marker. In v3, return the revision reference, complete requirements, current applicability, and explicit exclusions in matrix v2 generated by official result unchanged. Full exclusions remain UNRUN; partial exclusions retain exact selectors and unverified conditions. Do not turn RequiredSetSatisfied into all PASS or write results manually.
- Assemble the final return using `verification result` from the injected `result_argv`, and submit its raw output. V2 continues to use actual execution receipts and `--scope/--limitations`. Existing free-form/selective v1 supplies `ody.stage8-result-input.v1` observations to `--input-json` ([input example](../../verification-reuse.md#result-assembly)). The program assembles correlation, rows, JSON, exact declared paths, file hashes, and adoption sources. For format errors, correct only actual observation inputs; do not rerun checks. Successful assembly alone is neither a quality PASS nor formal acceptance.
- Return `PASS/FAIL/UNRUN` for each designated check identifier in the structured matrix. Do not omit, duplicate, or arbitrarily add items.
  Put command, diagnostic, and result evidence only in detail areas permitted by the contract.
- In the new V2 output contract's detailed JSON, record plan-linked check names, actual methods/targets, expected versus actual results, and scope/limits.
  In assembly input `artifacts`, supply an actually generated declared filename or full BootstrapRoot-relative path. The assembler calculates and binds SHA-256 from those file bytes; do not enter hash, basis, or correlation manually.
  The formal matrix has verdict authority, and raw logs remain in declared files. Do not invent executions, data, or whole-functionality verification.
- If required input/execution authority is absent, do not invent execution facts; leave the item `UNRUN` with the actual reason.
- Do not substitute compilation, tests, and runtime verification for one another. The orchestra decides failure correction, new attempts, and progression
  to the next stage after reviewing the actual return.
