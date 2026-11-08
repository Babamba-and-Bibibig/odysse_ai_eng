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

- Explicit selective-verification contracts follow the [per-check evidence contract](../../verification-reuse.md). Retain the full required list,
  distinguishing adoption of previous PASS, execution in this attempt, and deferred judgment. Prep is not a complete rerun; distinguish use of existing binaries from new builds
  as well. Confirm the original PASS's direct provenance, relevant inputs, and review of subsequent changes, and perform only the selected execution list.
  Retain whole-input freezing, version-specific success prerequisites, and live review; do not mark adoption as execution in this attempt or copy state files.
  For v2/v3 instructions, use only the injected `verification run/status/result` and read-only `review-inputs` from the same injection. Do not bypass them with direct check commands or restart unconfirmed executions. Provide explanations of actual scope and limitations for tool-generated returns; do not treat exit 0 from preparation/browser startup as PASS for required quality checks.
- Before v2 execution, check the instructed preparation artifacts, responsible roles/stages, completion evidence, and host conditions. Evidence-file declarations do not permit mkdir/redirect/Add File or product prep outside the runner. If preparation is missing, return the affected check as UNRUN with its actual reason. Root reports the normal matrix and unperformed preparation in Stage9, so do not fabricate FAIL. Root stores narrow definition changes and explicit user exclusions through formal revision transitions and delegates them as new v3 attempts. Report changes to goals, structure, or acceptance conditions and corrections to product preparation as unperformed work, to be handled in a separate cycle after an actual user Start. Test does not directly change the current definition. `dispatch_preflight` in `verification prepare` is read-only diagnostics, not authorization to execute.
- The runner resolves `argument_bindings` in `definition.version:2/3` against the original cycle/attempt. Do not directly change embedded argv or overwrite previous failed output with new-attempt results. `environment_sensitive` is only a reuse condition. If existing host approval does not cover a non-excluded check's exact current `run_argv`, request approval before its first start. A permission change does not permit reexecuting an existing reservation that has started, completed, or has unknown effects.
- Before execution, compare the per-check host conditions and user exclusions in `current_task` against actual command branches. Ody approval, OS accessibility/screen-recording permission, host sandbox execution permission, and listener/GUI dependencies are separate conditions. A previous injection's success alone does not authorize the current invocation; do not request valid approval again if it already covers the exact current invocation. Do not perform executions or permission requests excluded by the user. If a locked definition's exclusions exist only in prose and conflict with the stored revision or actual selector command, do not start the affected check; return the needed correction to root. Test must not directly modify the definition or delete the full requirements. Preserve UNRUN for whole-check exclusions and unverified scope for subcheck exclusions.
- The default is the approved minimum focused check. If multiple required checks have been approved, perform the specified list.
  If the task has been reduced to one check, stop after it passes; do not expand beyond the approved list.
- Execute commands directly with the specified programs and arguments. Distinguish waiting for approval, execution starting, and result receipt;
  do not add supplementary diagnostics requiring the same permission while approval is pending.
- A record made before command submission records the request time. Do not mark execution as started without an approval decision and actual process observation.
  Commands with environment variables or redirects may require approval of the full shell command separately from program-prefix approval.
  Check the existing approval scope for the exact invocation; do not request broad shell/Python permissions to avoid this.
- Only when approved checks include browser verification, first read and apply BootstrapRoot's
  `skills/ody_skills/references/browser-verification.md`.
  If browser verification is absent, do not read that detailed document. This condition does not add check scope.
- Judge against approved behavior and valid representations from the actual producer. Accept both `clone && cd` and sequential commands
  on separate lines, while confirming that cd occurs after clone succeeds. Do not turn incidental wording into a condition.
- Run checks that accept review input in a native session with stdin open, using `tty:true` where necessary.
  Treat EOF before or during a review wait as absent input. Remember the closed-input state and end ongoing
  or subsequent review waits with an error, without leaving unfinished awaits or passing checkpoints.
  Do not add new expiration rules for execution authorization, approval, or review input.
- Do not change an existing program's approval path through a new wrapper used only for measurement. The runner captures raw v2 output. For existing free-form/v1 paths, capture large stdout/stderr directly
  into declared files, preserving raw bytes unchanged. Do not receive it as a tool response and rewrite it; show the model
  only the sections, sizes, and hashes needed for judgment. Read actual material requiring review within the necessary scope.
- Reuse the previous unchanged baseline and actual preparation list, comparing only directly affected inputs/results.
  Perform identity/hash comparisons inside tool code and output only mismatching paths, affected check IDs, and matching-item counts.
  Do not reread the entire baseline, every historical check object, or already adopted semantic evidence to decide reuse.
  Directly review the necessary content of semantic evidence that is new, changed, or not yet reviewed.
  Preserve ns integers as decimal strings when passing through JSON/JavaScript. Do not use the sum of native polling wait durations
  as total execution time. Termination follows an approved signal path that verifies ownership of this execution's PID and argv.
- When waiting for commands you executed to complete, use completion waits on the existing native session. Choose waits permitted by the tool and reporting
  guidance; do not repeat short empty polls after separate sleeps. Do not repeatedly query files, the DB, or processes
  without a reason required for actual checks or live review. Directly inspect new output and required checkpoints.
  Set `functions.exec`'s yield longer than the internal native wait (current tool examples: outer 60000ms,
  command 30000ms, empty-stdin wait 50000ms). Do not nest short outer yield → short `functions.wait`.
  Use necessary short waits for nonempty stdin transmission and actual live review.
- Preserve each check's command, exit code, necessary stdout/stderr, and whether expected results were met.
  Do not create FAIL solely from warnings or diagnostic output with exit code 0, but distinguish actual result mismatches as failures.
- In new `definition.version:3`, distinguish `execution_order` from `requires_success`. Preserve actual nonzero exits and required-behavior/mandatory-evidence mismatches as FAIL, and continue independent selected checks once termination and input preservation are confirmed. Leave only checks with unmet success prerequisites or adapter-observed preparation unavailability as UNRUN, with reasons. Continue blocking shared-input changes, unknown effects, and actual withdrawal; historical definition1/2 stop new execution after the first failure. Judge planned negative checks by their stated expected results.
  Do not fix failure causes or rerun required checks within the same attempt to overwrite FAIL with PASS.
- Do not terminate a normal verification process solely because of supplementary reader, query, comparison-explanation, or record errors. Preserve original errors
  and corrections, and correct supplementary processing by checking actual formats and values. Checkpoint PASS or
  the next request is prohibited before required review; return failure/non-execution reasons if mandatory evidence cannot be obtained.
- `exec_command` also delivers nonzero exits as return objects. Do not treat completion of `await` as command success;
  check `exit_code` and actual results before performing dependent next actions. Do not unconditionally append `kill` or the next check
  after a reader. Execute required live review separately from a termination signal dependent on its result,
  and terminate only after checking the actual review result. A running session is not a completed result.
- Reuse producer formats that were provided or already verified. For unfamiliar formats, inspect, extract needed fields, measure length/hash,
  compare identity, and store structured output within the same tool execution. Do not split size → keys → raw text → serialization
  of the same material across separate model responses. Distinguish JSON strings from objects, and do not print an entire large object as a key listing.
  Continue already approved mechanical steps with established methods within the tool, checking each actual exit/result.
  Return for judgment at new semantic reviews, required checkpoints, permission waits, or actual failures; do not pass them automatically.
  Use each comparison target's result unchanged as evidence. Do not conflate identity comparisons for the full request, source/context, candidate state, result body,
  and stored ID, or claim one comparison is true merely because another result matches.
  Read existing declared evidence through direct `wc -c`, `shasum -a 256`, and restricted `sed -n` on absolute paths permitted by the current gate. Process already received JSON through the official `assist` or tool variables; do not assume interpreter pipelines are a read exception.
  Specify exact absolute file paths for common documents, instructions, and evidence in read commands. Do not prepend
  project shell prefixes to BootstrapRoot-relative paths and thereby change the read target. Do not assume ordinary Python file arguments
  are reads or hide paths in JSON arguments. Use `wc -c` and `shasum -a 256` for lengths/hashes.
- Distinguish PermissionRequest, actual start/termination, HTTP elapsed time, review waits, and return elapsed time. Do not infer nonexistent approval-completion timestamps
  or tool identifiers. If missing input or permission prevents progress, return the actual scope performed and required input.
  Internal prefix-storage notifications are not evidence that approval UI was shown to the user or that the user responded.
- Follow the work instructions' artifact/temporary-file locations and retention conditions; do not arbitrarily clean up check evidence.
- For verification records created by patch, use only new files registered in the formal input's `verification_evidence_files`.
  Combine relative filenames with the current evidence directory provided by Ody; do not modify, delete, or move existing files.
  Before execution, compare the effective file list in the actual cautions with the files needed for preparation, raw output, and final organization.
  Empty lists and prose paths do not grant write permission. Do not interpret individual file declarations as permission to read entire parent directories
  or Python arguments. If only evidence organization remains, preserve existing PASS results and files and return the necessary supplement.
  Do not compensate for missing declarations through scope.json or shell bypasses; return the original output/errors and required registrations.

## Waiting for review of new user input during execution

- For queries, use `verification status` with the existing `run_id`, and `verification review-inputs` for the same injection without `--input-json`. `assignment_sealed` indicates result sealing; `assignment_returned` indicates the actual final return. Do not decide to resume checks based only on `assignment_returned:false`. While unsealed, do not use `result_argv` as an alternative progress query even if notification/waiting is blocked or you want to know whether a return is possible.
- `awaiting-input-review` is not a product FAIL, final return, or new attempt. Preserve the current injection and execution results already received. A worker with `assignment_sealed:false` and `assignment_returned:false` waits for events through `collaboration.wait_agent` when no independent work remains, until the root reads the original and saves semantic review through `verification review-inputs --input-json`. Only the original session/turn/worker of the current Stage8 may use this wait. Use waits measured in minutes; timeout alone does not justify repeated queries, reruns, or progress reports.
- The root sends the target/body in `notify_current_worker` from a save or same-injection query response through the existing `followup_task`. Hooks check the current root, stored review, and same unsealed/unreturned worker. Because the host encrypts the body, this does not prove body equality; the body does not establish instructions, scope, or execution authority. The worker treats the notification only as a wake-up signal and reads the same injection's `verification review-inputs --repo-root ... --injection-record-id ...` and necessary existing execution state. The worker does not approve input meaning on the root's behalf or write review using `--input-json`. `send_message` remains prohibited.
- If review finishes before waiting, the hook does not execute the wait call and instead directs the worker to read the stored review immediately. This is neither a product failure nor an instruction to seal results. Continue only original unreserved checks within existing execution authority when `reviewed`, `assignment_sealed:false`, and `assignment_returned:false` all hold. If `change-required`, stop additional execution, preserve actual PASS/FAIL/UNRUN, and return through the original `result_argv`. Newer input makes an unsealed/unreturned worker wait for review again. If already sealed, query/return the existing result through the original `result_argv` even when new-input review remains pending. Do not wait for notification or resume checks; the root reviews new input before its next judgment. Review after an actual return is only evidence for the root's judgment, not a worker restart.
- `reservation-not-committed` appears only when this save is confirmed uncommitted. Check current review/authority and request only unreserved checks in the same attempt again. Only query existing reservations, unconfirmed starts/ends, and unknown effects. Do not rerun the check itself during a result-seal review wait either.

## Returns and stopping

- Read failure logs from completed executions using the injection's `read_evidence_argv` or status's `artifact_read_argv`. `verification read-evidence` does not create/extract files or rerun checks. Specify an exact log in a plain tar using `--member`, and follow the returned `next_argv` for large original output. The current Test may read its original execution material even after FAIL, during input-review waits, or after sealing; other assignees/attempts and shared runtime with unconfirmed provenance are not permitted. Leave read errors as limitations of that material and preserve the original FAIL/UNRUN. Follow the [material scope, hashes, and paged-reading contract](../../verification-reuse.md#read-verification-evidence).
- Managed v2/v3 `result_argv` is a sealing command that finalizes results; no additional checks may run in that attempt after sealing. Even if it returns `result_sealed:false` while input review is pending, it seals once review finishes, so do not treat it as a query command. If actual FAIL, unavailable preparation, task changes, or inability to proceed prevent remaining checks, return a justified incomplete result preserving original PASS/FAIL/UNRUN and reasons. Sealing is not restricted to all-PASS results. In definition3, first perform any independent selected checks that remain executable; do not seal early to check progress. Even for a historical PASS candidate, the current row is UNRUN if its current prerequisites failed, were excluded, or are unavailable; preserve the original PASS. After sealing, the same `result_argv` assembles existing results read-only, and a new input-review wait does not block that return. Root decides the next action after reviewing the sealed result, actual final return, and subsequent new input. Existing free-form/selective v1 `verification result --input-json` is read-only result assembly and differs in effect from v2 sealing.
- Use subordinate assignees only in work cycles, not for ordinary maintenance. For additional communication within a work cycle,
  use `followup_task` after confirming formal authority; do not use `send_message`.
  Follow V2's non-root target contract. Except for the stored input-review notifications above, convey questions/explanations for the parent through actual returns;
  after review, the parent requests answers/supplements through followup_task. If work ends because missing input cannot be resolved,
  leave the exact correlation first line, required input, blocking reason, and scope already performed in the actual final return.
  Preserve non-execution expressible in a normal matrix as `UNRUN`, and actual failures as `FAIL`. For input corruption
  that prevents creating the matrix itself, return an original factual explanation without fabricating a successful result. Have rechecks assessed as new attempts.
- Normal results follow the work instructions' `expected_output` and exact first-line marker. For v3, return the revision reference, full requirements, current applicability, and explicit exclusions from matrix v2 generated by the official result unchanged. Full exclusions remain UNRUN; subcheck exclusions retain exact selectors and unverified conditions. Do not turn RequiredSetSatisfied into all-PASS or write results manually.
- Assemble the final return through `verification result` in the injected `result_argv`, and submit its original output. v2 continues to use actual execution receipts and `--scope/--limitations`. For existing free-form/selective v1, provide `ody.stage8-result-input.v1` observations to `--input-json` ([input example](../../verification-reuse.md#result-assembly)). The program assembles correlation, rows, JSON, exact declared paths, file hashes, and adoption provenance. Correct only actual observation input for format errors; do not rerun checks. Successful assembly itself is neither quality PASS nor formal acceptance.
- Return `PASS/FAIL/UNRUN` in the structured matrix for each specified check identifier. Do not omit, duplicate, or arbitrarily add items.
  Place commands, diagnostics, and result evidence only in detail areas permitted by the contract.
- In the new V2 output contract's detail JSON, record plan-linked check names, actual methods/targets, expected versus actual results, and scope/limitations.
  In assembly input's `artifacts`, provide actually generated declared filenames or complete BootstrapRoot-relative paths. The assembler calculates and binds SHA-256 hashes of those file bytes, so do not enter hash, basis, or correlation manually.
  The formal matrix holds judgment authority; preserve raw logs in declared files. Do not invent executions, material, or verification of complete functionality.
- If required input or execution permission is missing, do not fabricate execution; leave the affected item as `UNRUN` with the actual reason.
- Do not substitute compilation, tests, and runtime verification for one another. The orchestrator decides on failure corrections, new attempts, and progression
  to the next stage after reviewing actual returns.
