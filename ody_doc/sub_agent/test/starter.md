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

- The specified selective-verification contract follows the [per-check evidence contract](../../verification-reuse.md). Retain the full required list and
  distinguish adoption of previous PASS, execution in this attempt and deferred judgment. Prep is not a full rerun; also distinguish use of an existing binary from a new build.
  Check the direct source of the original PASS, relevant inputs and review of subsequent changes, and perform only the selected execution list.
  Retain full input fixation, version-specific success prerequisites and live review; do not label adoption as execution in this attempt or copy state files.
  For v2/v3 instructions, use only the injected `verification run/status/result` and `review-inputs` reads from the same injection. Do not bypass them with direct check commands or restart unconfirmed execution. Provide actual scope/limitations descriptions for the tool-generated return; do not treat exit 0 from preparation/browser startup as PASS for a required quality check.
- Before v2 execution, verify the instruction's preparation artifacts, assigned role/Stage, completion evidence and host conditions. An evidence-file declaration does not permit mkdir/redirect/Add File or product prep outside the runner. If preparation is absent, return the affected check as UNRUN with its actual reason. Root reports the normal matrix and unperformed preparation at Stage9, rather than fabricating FAIL. Root stores narrow definition changes/explicit user exclusions through the formal revision transition and delegates a new v3 attempt. Report changes to goals, structure or acceptance conditions and product-preparation modifications as unperformed; handle them in a separate cycle after an actual user Start. Test does not directly change the current definition. The `dispatch_preflight` of `verification prepare` is a read diagnostic, not execution permission.
- The runner interprets `argument_bindings` in `definition.version:2/3` against the original cycle/attempt. Do not directly change embedded argv or overwrite previous failure output with a new attempt's result. `environment_sensitive` is only a reuse condition; when existing host approval does not cover an unexcluded check's exact current `run_argv`, request it before the first start. Changed permissions do not permit rerunning an existing reservation that has started, completed or has uncertain effects.
- Before execution, compare per-check host conditions/user exclusions in `current_task` against the actual command branches. Ody approval, OS accessibility/screen-recording permissions, host sandbox execution permission and listener/GUI dependencies are separate conditions. Success in a previous injection alone does not authorize the current call; do not request again a valid approval that covers the exact current call. Do not perform executions or permission requests excluded by the user. If an exclusion in the fixed definition exists only in prose and conflicts with the stored revision/actual selector command, do not start that check; return the required correction to root. Test does not directly edit the definition or remove the full requirements. Preserve UNRUN for full exclusions and unverified scope for sub-exclusions.
- The default is the approved minimal focused check. If multiple required checks are approved, perform the specified list.
  For work narrowed to one check, stop after that check passes; do not expand beyond the approved list.
- Run commands directly with the specified program/arguments. Distinguish approval waiting, execution start and result receipt;
  do not add auxiliary diagnostics requiring the same permission while approval is pending.
- A record made before command submission is a request timestamp. Do not label it execution start without an approval decision/actual process observation.
  Commands with environment variables/redirects may require full-shell approval separately from program-prefix approval.
  Check the existing approval scope for the exact invocation; do not request broad shell/Python permissions to evade it.
- Only when approved checks include browser verification, first read and apply BootstrapRoot's
  `skills/ody_skills/references/browser-verification.md`.
  If there is no browser verification, do not read that detailed document. This condition adds no check scope.
- Judge against the approved behavior and valid expressions from the actual producer. Accept both `clone && cd` and sequential commands
  on separate lines, while checking that cd follows successful clone. Do not turn incidental wording into a condition.
- The managed runner executes with stdin closed and does not support supplying input during execution. In definition3's `command.input_mode`, declare `noninteractive` or `interactive`. Record required interactive input as a preparation-stage UNRUN reason, preserving independent checks/existing results. `tty:true` on an outer native session cannot open inner stdin, and root's `review-inputs` reviews follow-up user requests rather than supplying program-review JSON. Do not infer stdin use in omitted historical definitions or retroactively change an EOF FAIL that already occurred into PASS/UNRUN.
- For checks receiving review input through a permitted free-form/native path, execute with stdin open in a native session and use `tty:true` when needed.
  Treat EOF before or during a review wait as missing input. Remember the closed-input state and end ongoing
  or subsequently started review waits with an error; do not leave incomplete awaits or pass checkpoints.
  Do not add new expiration rules for execution authority, approval or review input.
- Do not change the existing program's approval path with a new wrapper solely for measurement. The runner captures original v2 output. For existing free-form/v1 execution, capture large stdout/stderr
  directly into declared files and preserve original bytes unchanged. Do not receive them through a tool response and rewrite them; output to the model
  only the ranges, sizes and hashes needed for judgment. Read the actual content to be reviewed within the required scope.
- Reuse the preceding unchanged baseline/actual preparation list, comparing only directly affected inputs/results.
  Perform identity/hash comparisons inside tool code and output only mismatching paths, affected check IDs and counts of identical items.
  Do not reread the full baseline, every historical check object or already adopted semantic evidence to decide reuse.
  Directly review the necessary content of new, changed or not-yet-reviewed semantic evidence.
  Preserve ns integers as decimal strings when passing through JSON/JavaScript. Do not use the sum of native-polling wait times
  as total execution time. Termination follows the approved signal path after verifying PID/argv ownership for this execution.
- When awaiting completion of a command you executed, use the existing native session's completion wait. Choose waits permitted by tool and reporting
  guidance; do not repeat short empty polls after separate sleeps. Do not repeatedly query files, DBs or processes without a reason
  required by actual checks/live review. Directly inspect new output and required checkpoints.
  Set the yield of `functions.exec` longer than the inner native wait (current tool example: outer 60000ms,
  command 30000ms, empty-stdin wait 50000ms). Do not nest short outer yields → short `functions.wait` calls.
  Use necessary short waits for nonempty stdin transmission and actual live review.
- Preserve each check's command, exit code, required stdout/stderr and whether expected results were met.
  Do not create FAIL solely from warning/diagnostic output with exit code 0, but distinguish actual result mismatches as failures.
- In new `definition.version:3`, distinguish `execution_order` from `requires_success`. Preserve actual nonzero exits and required-behavior/required-evidence mismatches as FAIL; once termination and input preservation are confirmed, continue independent selected checks. Record only checks with unmet success prerequisites or adapter-observed preparation unavailability as UNRUN with reasons. Common-input changes, uncertain effects and actual withdrawal still block continuation; historical definition1/2 stops new execution after the first failure. Judge planned negative checks against their stated expected results.
  Do not fix failure causes or rerun required checks within the same attempt to overwrite FAIL with PASS.
- Do not terminate a normal verification process solely because of auxiliary reader, query, comparison-description or recording errors. Preserve the original error and
  correction, verify actual formats/values and correct auxiliary processing. Do not mark a checkpoint PASS or submit the next request before required review;
  if required evidence cannot be obtained, return the failure/nonexecution reason.
- `exec_command` also returns nonzero exits as result objects. Do not treat `await` completion as command success;
  check `exit_code` and actual results before executing dependent actions. Do not unconditionally append `kill` or the next check
  after a reader. Separate required live review from the termination signal dependent on it,
  and terminate only after checking the actual review result. A running session is not a completion result.
- Reuse producer formats already supplied or verified. For unknown formats, inspect, extract required fields, compute length/hash,
  compare identity and store structured data within the same tool execution. Do not split size → keys → original text → serialization
  of the same material across separate model responses. Distinguish JSON strings from objects and do not output a large entire object as a key listing.
  Continue already approved mechanical steps with established methods inside tools, checking each actual exit/result.
  Return for judgment at new semantic reviews, required checkpoints, permission waits and actual failures; do not automatically pass them.
  Use each comparison target's result as its own evidence. Do not conflate identity of full requests, source/context, candidate state, result bodies or stored IDs,
  or claim another comparison is true because one result matches.
  Read existing declared evidence through direct `wc -c`, `shasum -a 256` or bounded `sed -n` on absolute paths allowed by the current gate. Process already received JSON using official `assist` or tool variables; do not assume an interpreter pipeline is a read exception.
  Specify exact absolute file paths for shared documents, instructions and evidence in read commands. Do not prepend
  a product shell prefix to BootstrapRoot-relative paths and thereby change the read target. Do not assume ordinary Python file arguments
  are reads or hide paths in JSON arguments. Use `wc -c` and `shasum -a 256` for length/hash.
- Distinguish PermissionRequest, actual start/end, HTTP elapsed time, review waits and return elapsed time. Do not infer absent approval-completion timestamps
  or tool identifiers; if missing input/permission prevents progress, return the actual performed scope and required input.
  An internal prefix-storage notice is not evidence that user-approval UI was displayed or that the user responded.
- Follow the instruction's artifact/temp-file locations and retention conditions; do not arbitrarily clean up check evidence.
- For verification records created by patch, use only new files registered in the formal input's `verification_evidence_files`.
  Join relative filenames to the current evidence directory supplied by Ody; do not edit, delete or move existing files.
  Before execution, compare the actual cautions' valid file list with files needed for preparation, original output and final assembly.
  An empty list or prose path is not write authority. Do not interpret individual file declarations as authority to write/execute
  across the parent directory or through Python arguments; if only evidence assembly remains, preserve existing PASS results/files and return the necessary supplement.
  Do not compensate for missing declarations through scope.json or shell bypasses; return the original output/error and required registration.

## Waiting for review of new user input during execution

- For queries, use `verification status` with the existing `run_id`, and `verification review-inputs` for the same injection without `--input-json`. `assignment_sealed` indicates result sealing; `assignment_returned` indicates the actual final return. Do not decide to resume checks based only on `assignment_returned:false`. While unsealed, do not use `result_argv` as an alternative progress query even if notification/waiting is blocked or you want to know whether a return is possible.
- `awaiting-input-review` is not a product FAIL, final return, or new attempt. Preserve the current injection and execution results already received. A worker with `assignment_sealed:false` and `assignment_returned:false` waits for events through `collaboration.wait_agent` when no independent work remains, until the root reads the original and saves semantic review through `verification review-inputs --input-json`. Only the original session/turn/worker of the current Stage8 may use this wait. Use waits measured in minutes; timeout alone does not justify repeated queries, reruns, or progress reports.
- The root sends the target/body in `notify_current_worker` from a save or same-injection query response through the existing `followup_task`. Hooks check the current root, stored review, and same unsealed/unreturned worker. Because the host encrypts the body, this does not prove body equality; the body does not establish instructions, scope, or execution authority. The worker treats the notification only as a wake-up signal and reads the same injection's `verification review-inputs --repo-root ... --injection-record-id ...` and necessary existing execution state. The worker does not approve input meaning on the root's behalf or write review using `--input-json`. `send_message` remains prohibited.
- If review finishes before waiting, the hook does not execute the wait call and instead directs the worker to read the stored review immediately. This is neither a product failure nor an instruction to seal results. Continue only original unreserved checks within existing execution authority when `reviewed`, `assignment_sealed:false`, and `assignment_returned:false` all hold. If `change-required`, stop additional execution, preserve actual PASS/FAIL/UNRUN, and return through the original `result_argv`. Newer input makes an unsealed/unreturned worker wait for review again. If already sealed, query/return the existing result through the original `result_argv` even when new-input review remains pending. Do not wait for notification or resume checks; the root reviews new input before its next judgment. Review after an actual return is only evidence for the root's judgment, not a worker restart.
- `reservation-not-committed` appears only when this save is confirmed uncommitted. Check current review/authority and request only unreserved checks in the same attempt again. Only query existing reservations, unconfirmed starts/ends, and unknown effects. Do not rerun the check itself during a result-seal review wait either.

## Returns and stopping

- If preparation code fails, include in the result's check scope and limitations the actual point reached, product comparisons that could not execute and independently confirmed portions, together with the original command and exit code.
- Read failure logs from completed runs using the injection's `read_evidence_argv` or status's `artifact_read_argv`. `verification read-evidence` does not create/extract files or rerun checks. Specify an exact log inside a plain tar with `--member`, and follow the returned `next_argv` for large originals. The current Test's original run material remains readable after FAIL, while awaiting input review and after sealing; other assignees/attempts and shared runtime material with unconfirmed provenance are not permitted. Record read errors as limitations of that material and preserve original FAIL/UNRUN. Follow the [material scope, hash and paginated-reading contract](../../verification-reuse.md#read-verification-evidence).
- Managed v2/v3 `result_argv` is a sealing command that finalizes results; no additional checks can run in that attempt after sealing. Even if it returns `result_sealed:false` while awaiting input review, it seals once review is complete, so do not treat it as a query command. If actual FAIL, preparation unavailability, changed assignments or inability to proceed prevent remaining checks, preserve original PASS/FAIL/UNRUN and reasons and return a justified incomplete result. This does not mean sealing is permitted only when everything is PASS. In definition3, perform any still-runnable independent selected checks first; do not seal early to check progress. Even a historical PASS candidate is UNRUN in the current row if its current prerequisite failed, was excluded or is preparation-unavailable; the original PASS remains unchanged. After sealing, the same `result_argv` publishes the immutable result once with its original explanation and execution records, then redelivers the same reference; new pending input reviews do not block this return. The root reviews the sealed result, actual final return and subsequent new inputs before deciding the next action. Existing free-form/selective v1 `verification result --input-json` assembles a read-only result and has different effects from v2 sealing.
- Use sub-agents only in work cycles, not in general maintenance. For additional work-cycle communication,
  use `followup_task` after checking formal authority; do not use `send_message`.
  Follow V2's non-root target contract. Apart from the stored input-review notification above, deliver questions/explanations for the parent through the actual return;
  after review, the parent requests answers/supplements through followup_task. If work ends because missing input could not be resolved,
  include the exact correlation first line, required inputs, blocking reason and scope already performed in the actual final return.
  Preserve unperformed work expressible in the normal matrix as `UNRUN` and actual failures as `FAIL`. If input corruption prevents creating
  the matrix itself, return original factual explanatory text without fabricating success. Rechecks require a judgment authorizing a new attempt.
- Normal results follow the work instruction's `expected_output` and exact first-line marker. For new managed returns, return only the short reference output by official result, unchanged. The stored object's matrix v2 revision reference, full requirements, current applicability and explicit exclusions remain intact. Full exclusion remains UNRUN; sub-exclusions retain exact selectors and unverified conditions. Do not convert RequiredSetSatisfied to an overall PASS or author results directly.
- Assemble the final return through `verification result` in the injected `result_argv` and submit the original output. V2 uses actual execution receipts and `--scope/--limitations` as before. Existing free-form/selective v1 provides `ody.stage8-result-input.v1` observations through `--input-json` ([input example](../../verification-reuse.md#result-assembly)). The program assembles correlation, rows, JSON, exact declared paths, file hashes and adoption provenance. For format errors, correct only actual observation inputs; do not rerun checks. Successful assembly is not itself a quality PASS or formal acceptance.
- Stored results retain `PASS/FAIL/UNRUN` for each designated check identifier in a structured matrix. Do not omit, duplicate or arbitrarily add entries.
  Put commands, diagnostics and result evidence only in detail areas permitted by the contract.
- Detailed JSON under the new V2 output contract records plan-linked check names, actual methods/targets, expected versus actual results and scope/limitations.
  In the assembly input's `artifacts`, enter the actual generated declaration filename or full BootstrapRoot-relative path. The assembler computes and binds the SHA-256 of that file's bytes; do not enter hash, basis or correlation yourself.
  The formal matrix has judgment authority; preserve original logs in declaration files. Do not invent executions, materials or whole-feature verification.
- If required inputs or execution authority are missing, do not fabricate execution; record the item as `UNRUN` with the actual reason.
- Do not substitute compilation, tests and runtime verification for one another. Orchestra decides failure corrections, new attempts and progression to the next stage
  after reviewing the actual return.

Read new managed detailed results using the injected `read_result_argv`. Follow `next_argv` to read only undelivered ranges, and select per-check details with `--check-id`. Reading and redelivering existing references do not resume checks. After user/failure termination notification, do not perform new checks, delegation, recovery or product-document edits; report original results and incomplete work.
