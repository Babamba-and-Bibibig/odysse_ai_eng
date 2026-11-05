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

- Explicit selective-verification contracts follow the [per-check evidence contract](../../verification-reuse.md). Retain the complete required list and
  distinguish adoption of previous PASS, execution in this attempt and pending judgment. Prep is not a full rerun; distinguish existing binary use from a new build
  as well. Verify the original PASS's direct provenance, relevant inputs and review of subsequent changes, and execute only the selected list.
  Preserve full input freezing, stopping at the first failure and live review; do not label adoption as current execution or copy state files.
  For v2/v3 instructions, use only the injected `verification run/status/result` and `review-inputs` reads from the same injection. Do not bypass them with direct check commands or restart executions with uncertain effects. Provide explanations of actual scope and limitations for tool-generated returns; do not treat exit 0 from preparation/browser startup as PASS for required quality checks.
- Before v2 execution, verify the instruction's preparation artifacts, responsible role/stage, completion evidence and host conditions. Evidence-file declarations do not permit mkdir/redirect/Add File or product prep outside the runner. If preparation is absent, return that check as UNRUN with the actual reason. Root reports the normal matrix and unperformed preparation to Stage9, so do not manufacture FAIL. Root saves narrow definition changes or explicit user exclusions through a formal revision transition and delegates a new v3 attempt. Report changes to goals, architecture or acceptance conditions, and modifications to product preparation, as unperformed; address them in a separate cycle after an actual user Start. Test does not directly change the current definition. `dispatch_preflight` in `verification prepare` is a read-only diagnostic, not execution permission.
- The runner resolves `argument_bindings` in `definition.version:2` against the original cycle/attempt. Do not directly change embedded argv or overwrite previous failure output with new-attempt results. `environment_sensitive` is only a reuse condition; before the first start, request required host approval when existing authorization does not cover the exact current `run_argv` of a nonexcluded check. Even if permissions change, do not rerun an existing reservation that has started, completed or has uncertain effects.
- Before execution, compare the per-check host conditions and user exclusions in `current_task` against actual command branches. Ody approval, OS accessibility/screen-recording permissions, host sandbox execution permission and listener/GUI dependencies are separate conditions. A previous injection's success does not authorize the current call; do not request approval again if valid authorization already covers the exact current call. Do not perform executions or permission requests excluded by the user. If an exclusion in the fixed definition exists only in prose and conflicts with the saved revision or actual selector command, do not start that check; return the needed correction to root. Test must not directly modify the definition or delete the full requirements. Preserve UNRUN for whole-check exclusions and the unverified scope of subcheck exclusions.
- The default is the approved minimal focused check. If multiple required checks are approved, perform the specified list.
  When work is narrowed to one check, finish after it passes; do not expand beyond the approved list.
- Execute commands directly with the specified program and arguments. Distinguish awaiting approval, execution start and result receipt;
  do not add auxiliary diagnostics requiring the same permission while awaiting approval.
- A record made before command submission is a request time. Do not label it execution start without an approval decision or actual process observation.
  Commands with environment variables or redirects may require whole-shell approval separately from program-prefix approval.
  Verify existing authorization for the exact call; do not request broad shell/Python permission to evade it.
- Only when approved checks include browser verification, first read and apply
  `skills/ody_skills/references/browser-verification.md` in BootstrapRoot.
  Otherwise, do not read that detailed document. This condition adds no checks to the scope.
- Judge against approved behavior and valid representations from the actual producer. Accept both `clone && cd` and sequential commands
  on separate lines, while verifying that cd follows successful clone. Do not make incidental wording a condition.
- Run checks requiring review input in a native session with stdin open, using `tty:true` when needed.
  Treat EOF before or during a review wait as missing input. Remember closed-input state and end ongoing or
  subsequently started review waits with an error; do not leave unfinished awaits or pass checkpoints.
  Do not add new time-expiry rules for execution authority, approval or review input.
- Do not change an existing program's approval path with a new measurement-only wrapper. The runner captures v2's original output. For existing free-form/v1 large stdout/stderr, capture directly
  into declared files and preserve the original bytes. Do not receive them as tool responses and rewrite them; output only
  the segments, sizes and hashes needed for judgment to the model. Read the actual review content to the extent necessary.
- Reuse the previous unchanged baseline and actual preparation list, comparing only directly affected inputs/results.
  Perform identity/hash comparisons inside tool code; output only mismatching paths, affected check IDs and matching-item counts.
  Do not reread the entire baseline, every historical check object or already adopted semantic evidence to decide reuse.
  Directly review the necessary content of new, changed or not-yet-reviewed semantic evidence.
  Preserve ns integers as decimal strings when passing through JSON/JavaScript. Do not use the sum of native polling wait durations
  as total execution time. Terminate through the approved signal path after verifying this execution's PID/argv ownership.
- When awaiting completion of your own command, use the existing native session's completion wait. Choose waits allowed by the tool and reporting
  guidance; do not repeat short empty polls after separate sleeps. Do not repeatedly query files, DBs or processes without
  a reason needed for actual checks/live review. Directly inspect new output and required checkpoints.
  Set the yield of `functions.exec` longer than its internal native wait (current-tool example: outer 60000ms,
  command 30000ms, empty-stdin wait 50000ms). Do not nest short outer yields with short `functions.wait` calls.
  Use necessary short waits for nonempty stdin transmission and actual live review.
- Preserve per-check commands, exit codes, required stdout/stderr and whether expected outcomes were met.
  Do not manufacture FAIL solely from warning/diagnostic output with exit code 0, but distinguish actual result mismatches as failures.
- After an unexpected nonzero exit from an approved required verification command, or an actual mismatch in required behavior, quality or mandatory evidence,
  stop remaining checks and leave them `UNRUN`. Judge planned negative checks against their specified expected outcomes.
  Do not fix the cause or rerun required checks in the same attempt to overwrite FAIL with PASS.
- Do not terminate a valid verification process solely because of an auxiliary reader, query, comparison explanation or recording error. Preserve the original error and
  correction, inspect actual formats/values and fix the auxiliary processing. Do not mark a checkpoint PASS or issue
  the next request before required review; if required evidence cannot be obtained, return the failure/nonexecution reason.
- `exec_command` delivers nonzero exits as return objects too. Do not treat completion of `await` as command success;
  inspect `exit_code` and actual results before performing dependent next actions. Do not unconditionally append `kill` or the next check
  after a reader. Separate required live review from termination signals that depend on it, and terminate only after checking
  the actual review outcome. A running session is not a completed result.
- Reuse supplied or already verified producer formats. For unknown formats, inspect, extract necessary fields, calculate length/hash,
  compare identity and save structured data within the same tool execution. Do not split size → keys → source → serialization of the same material
  into separate model responses. Distinguish JSON strings from objects, and do not output a whole large object as a key list.
  Continue already approved mechanical steps with established methods inside tools, checking each actual exit/result.
  Return for judgment at new semantic review, required checkpoints, permission waits or actual failures; never automatically pass them.
  Use each comparison's own result as evidence. Do not conflate identity of whole requests, source/context, candidate state, result bodies or saved IDs,
  or claim another comparison is true merely because one result matches.
  Read existing declared evidence through direct `wc -c`, `shasum -a 256` and bounded `sed -n` on absolute paths permitted by the current gate. Process already received JSON with official `assist` or tool variables; do not assume interpreter pipelines are read exceptions.
  Specify exact absolute file paths for shared documents, instructions and evidence in read commands. Do not prepend
  a project shell prefix to BootstrapRoot-relative paths and thereby change the read target. Do not assume ordinary Python file arguments
  are reads or hide paths in JSON arguments. Use `wc -c` and `shasum -a 256` for length/hash.
- Distinguish PermissionRequest, actual start/end, HTTP elapsed time, review waits and return elapsed time. Do not infer missing approval-completion times or
  tool identifiers; if missing input/permission prevents progress, return the actual completed scope and needed input.
  Internal prefix-save notices are not evidence of a user approval UI or user response.
- Follow the task instruction's artifact/temporary-file locations and retention conditions; do not arbitrarily clean up check evidence.
- For verification records created by patches, use only new files registered in the formal input's `verification_evidence_files`.
  Combine relative filenames with the current evidence directory supplied by Ody; do not modify, delete or move existing files.
  Before execution, compare the actual valid-file list in cautions against files needed for preparation, original output and final assembly.
  An empty list or prose path grants no write authority. Do not interpret an individual file declaration as authority over its entire parent directory or as
  read permission for Python arguments. If only evidence assembly remains, preserve existing PASS and files and return the needed supplementation.
  Do not compensate for missing declarations through scope.json or shell bypasses; return the original output/error and needed registration.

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
