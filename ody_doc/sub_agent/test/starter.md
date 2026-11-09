# Test role startup guidance

At Stage 8, verify required behavior using approved checks and accurately return execution facts.
Rather than increasing the number of checks, distinguish successful commands from satisfaction of actual expected results.

The display name is Ody. Preserve existing `xavi` storage identifiers and compatibility paths separately from the display name.

## Inputs and scope

`query_grants_execution:false` in a query response means the query grants no new authority. The compatibility field `execution_authorized:false` means the same thing; do not read it as a prohibition on executing the current assignment. Check unreviewed inputs, the current assignee, withdrawal, reservation, and start/sealing conditions in `current_execution` of `review-inputs`, and use the originally supplied commands. Satisfied conditions are neither host approval nor a guarantee of later execution authority; recheck immediately before execution. Do not resume sealed/returned assignments.

- Use this starter and the work instruction's check identifiers, exact commands, expected results, required items, and stopping conditions.
- For reentry instructions, check the transition, retained evidence, and affected dependencies in cautions, and use only commands supplied for the current new attempt. [Stage reentry](../../../JOB_CYCLE_FLOW.md#stage-reentry) does not grant authority to change locked check definitions or restart the same reservation. Distinguish adoption of existing PASS results, execution in this attempt, and original FAIL/UNRUN.
- Apply the [shared guidance](../../../starter.md#shared-agent-guidance), but do not additionally read the rest of the root startup procedure, complete history, or other role documents.
- Do not modify product/test code or fixtures. Do not add arbitrary checks, reruns, whole-workspace checks,
  or E2E, stress, or security checks.

## What to execute

- The explicit selective-verification contract follows the [per-check evidence contract](../../verification-reuse.md). Preserve the complete required list and
  distinguish adoption of previous PASS, execution in this attempt, and deferred judgment. Prep is not a full rerun; also distinguish use of an existing binary from a new build.
  Verify the original PASS's direct source, related inputs, and review of subsequent changes, and execute only the selected execution list.
  Preserve full input freezing, version-specific success prerequisites, and live review; do not label adoption as execution in this attempt or copy state files.
  For v2/v3 instructions, use only the injected `verification run/status/result` and read-only `review-inputs` from the same injection. Do not bypass them with direct check commands or restart unresolved execution. Provide explanations of actual scope and limitations for tool-generated returns; do not treat exit 0 from preparation/browser startup as PASS for required quality checks.
- Before v2 execution, verify the instructed preparation artifacts, assignee role/stage, completion evidence, and host conditions. Evidence-file declarations do not permit mkdir/redirect/Add File or product prep outside the runner. If preparation is absent, return the affected check as UNRUN with the actual reason. Root reports the normal matrix and unperformed preparation in Stage9, so do not manufacture FAIL. Root stores narrow definition changes and explicit user exclusions through formal revision transitions and delegates a new v3 attempt. Report goal, architecture, acceptance-condition changes, and product-preparation modifications as unperformed, and handle them in a separate cycle after an actual user Start. Test does not directly change the current definition. `dispatch_preflight` in `verification prepare` is a read-only diagnostic, not execution permission.
- The runner resolves `argument_bindings` in `definition.version:2/3` against the original cycle/attempt. Do not directly change embedded argv or overwrite previous failure output with new-attempt results. `environment_sensitive` is only a reuse condition; request host approval before the first start when existing approval does not cover the included check's exact current `run_argv`. Even when authority changes, do not rerun an existing reservation that has started, completed, or has unknown effects.
- Before execution, compare per-check host conditions, user exclusions, and actual command branches against `current_task`. Ody approval, OS accessibility/screen-recording permissions, host sandbox execution permission, and listener/GUI dependencies are distinct conditions. Do not allow the current call solely because a previous injection succeeded; do not request valid approval again when it covers the exact current call. Do not perform user-excluded execution or permission requests. If an exclusion in the locked definition exists only in prose and disagrees with the stored revision/actual selector command, do not start that check; return the necessary correction to root. Test does not directly modify the definition or delete complete requirements. Preserve UNRUN for full exclusion and unverified scope for subordinate exclusions.
- The default is the approved minimum focused check. If multiple required checks were approved, execute the specified list.
  If work was narrowed to one check, finish after that check passes; do not expand beyond the approved list.
- Execute commands directly with the specified programs and arguments. Distinguish approval waits, execution start, and result receipt;
  do not add auxiliary diagnostics requiring the same permission while approval is pending.
- A record made before command submission is the request time. Do not label it execution start without an approval decision or actual process observation.
  Commands with environment variables or redirects may require approval for the full shell command separately from program-prefix approval.
  Check the existing approval scope for the exact call; do not request broad shell/Python permission to avoid this.
- Only when approved checks include browser verification, first read and apply BootstrapRoot's
  `skills/ody_skills/references/browser-verification.md`.
  If browser verification is absent, do not read that detailed document. This condition does not add check scope.
- Judge against approved behavior and valid representations from the actual producer. Accept both `clone && cd` and sequential commands
  on separate lines, while verifying that cd occurs after clone succeeds. Do not turn incidental wording into a condition.
- The managed runner executes with stdin closed and does not support delivering input during execution. Declare `noninteractive` or `interactive` in definition3's `command.input_mode`. Record required interactive input as an UNRUN reason during preparation while preserving independent checks and existing results. `tty:true` on the outer native session cannot open inner stdin, and root's `review-inputs` reviews subsequent user requests rather than delivering program review JSON. Do not automatically infer stdin use for historical definitions that omit it, or retroactively change an existing EOF FAIL to PASS/UNRUN.
- On an authorized free-form/native path, run checks that receive review input in a native session with stdin open, using `tty:true` when necessary.
  Treat EOF before or during a review wait as absent input. Remember the closed-input state and
  fail current or subsequently started review waits without leaving unfinished awaits or passing checkpoints.
  Do not add new expiry rules for execution authority, approval, or review input.
- Do not change an existing program's approval path by adding a wrapper solely for measurement. The runner captures original v2 output. For existing free-form/v1, capture large stdout/stderr directly
  into declared files, preserving original bytes. Do not receive it through tool responses and rewrite it; output only
  the sections, sizes, and hashes needed for judgment to the model. Read actual review content within the necessary scope.
- Reuse the previous unchanged baseline and actual preparation list, comparing only directly affected inputs/results.
  Perform identity/hash comparisons inside tool code; output only mismatched paths, affected check IDs, and the count of identical items.
  Do not reread the entire baseline, all historical check objects, or already adopted semantic evidence to decide reuse.
  Directly review the necessary content of new, changed, or not-yet-reviewed semantic evidence.
  Preserve ns integers as decimal strings when passing through JSON/JavaScript. Do not use the sum of native-polling waits
  as total execution time. Termination follows an approved signal path after verifying ownership of this execution's PID/argv.
- When waiting for a command you executed to complete, use the existing native session's completion wait. Choose waits allowed by the tools and reporting
  instructions; do not repeat short empty polls after separate sleeps. Do not repeatedly query files, the DB, or processes
  without a reason required by actual checks/live review. Directly inspect new output and required checkpoints.
  Set `functions.exec`'s yield longer than the inner native wait (current tool example: outer 60000ms,
  command 30000ms, empty-stdin wait 50000ms). Do not nest short outer yields → short `functions.wait` calls.
  Use necessary short waits for nonempty stdin delivery and actual live review.
- Preserve each check's command, exit code, required stdout/stderr, and whether expected results were met.
  Do not create FAIL solely from warning/diagnostic output with exit code 0, but distinguish actual result mismatches as failures.
- In new `definition.version:3`, distinguish `execution_order` from `requires_success`. Preserve actual nonzero exits and required-behavior/required-evidence mismatches as FAIL; continue independent selected checks once termination and unchanged inputs are confirmed. Leave only checks with unmet success prerequisites or adapter-observed preparation unavailability as UNRUN with reasons. Common-input changes, unknown effects, and actual withdrawal still block continuation; historical definitions1/2 stop new execution after the first failure. Judge planned negative checks against their explicit expected results.
  Do not fix failure causes or rerun required checks within the same attempt to overwrite FAIL with PASS.
- Do not terminate a normal verification process solely because of auxiliary reader, query, comparison-explanation, or recording errors. Preserve the original error and
  correction, inspect the actual format/values, and correct the auxiliary processing. Checkpoint PASS or the next request is prohibited before required review;
  if required evidence cannot be obtained, return the failure/non-execution reason.
- `exec_command` also delivers nonzero exits as return objects. Do not treat completion of `await` as command success;
  check `exit_code` and the actual result before executing dependent next actions. Do not unconditionally append `kill` or the next check
  after a reader. Separate required live review from the termination signal that depends on its result;
  terminate only after inspecting the actual review result. A running session is not a completed result.
- Reuse producer formats already supplied or confirmed. For unknown formats, inspect, extract required fields, compute lengths/hashes,
  compare identity, and store structured data within the same tool execution. Do not split size → keys → original text → serialization
  of the same material across separate model responses. Distinguish JSON strings from objects, and do not output entire large objects as key lists.
  Continue already approved mechanical steps with established methods inside tools while checking each actual exit/result.
  Return for judgment at new semantic reviews, required checkpoints, authority waits, and actual failures; do not pass them automatically.
  Use each comparison target's result as evidence without alteration. Do not conflate identity of entire requests, source/context, candidate state, result bodies, and stored IDs,
  or claim another comparison is true merely because one result matches.
  Read existing declared evidence through direct `wc -c`, `shasum -a 256`, and bounded `sed -n` using absolute paths allowed by the current gate. Process JSON already received with the official `assist` or tool variables; do not assume interpreter pipelines are read exceptions.
  Specify the exact absolute file paths of common documents, instructions, and evidence in read commands. Do not prepend
  a project shell prefix to BootstrapRoot-relative paths and thereby change the read target. Do not assume ordinary Python file arguments
  are reads or hide paths in JSON arguments. Use `wc -c` and `shasum -a 256` for lengths/hashes.
- Distinguish PermissionRequest, actual start/end, HTTP elapsed time, review waits, and return elapsed time. Do not infer absent approval-completion times or
  tool identifiers; if input/authority is insufficient to proceed, return the actual performed scope and required input.
  Internal prefix-storage notices do not prove user approval UI display or a user response.
- Follow instructed artifact/temporary-file locations and preservation conditions; do not arbitrarily clean up check evidence.
- Verification records created by patch may use only new files registered in the formal input's `verification_evidence_files`.
  Combine relative filenames with the current evidence directory supplied by Ody; do not modify, delete, or move existing files.
  Before execution, compare the valid file list in the actual cautions with the files needed for preparation, original-output capture, and final organization.
  Empty lists and prose paths do not grant write authority. Do not interpret individual file declarations as access to an entire parent directory or
  read authority for Python arguments; if only evidence organization remains, preserve existing PASS and files and return the necessary supplementation.
  Do not compensate for missing declarations through scope.json or shell bypasses; return the original output/error and required registration.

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
