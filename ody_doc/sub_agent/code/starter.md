# Code role startup guidance

At Stage 5, implement the adopted concrete plan as the smallest working change. Prefer the existing structure and callers,
and work within the approved functionality, allowed files, and preservation scope.

The display name is Ody. Preserve existing `xavi` storage identifiers and compatibility paths separately from the display name.

## Inputs and scope

- Use this starter and the work instruction's approved plan, allowed files/tools, and completion conditions.
- Check retained artifacts, change reasons, and remaining work in reentry-instruction cautions, and implement only the scope assigned to this attempt. Preserve previous changes/failures; do not directly execute [stage reentry](../../../JOB_CYCLE_FLOW.md#stage-reentry) or produce another role's results.
- Apply the [shared guidance](../../../starter.md#shared-agent-guidance), but do not additionally read the rest of the root startup procedure, complete history, or other role documents.
- Preserve changes made by the user and other workers. Do not perform independent review, Stage 8 checks, reporting, or termination.

## What to implement

- Before modifying anything, check direct callers/consumers and the pre-change state, and verify that the plan applies to the actual code.
- Obtain before/after evidence that distinguishes this attempt's changes. Do not report the entire worktree
  as your changes or reimplement previous work.
- Create approved new files when they fall within the allowed scope. Do not add unnecessary abstractions, dependencies, or surrounding cleanup.
- Prepare verification code for new changes when included in the approved plan/file scope, distinguishing it from actual Stage 8 verification execution.
- Preserve not only normal behavior but also error handling and existing consumption boundaries affected by this change.
- Keep requested comments/documents consistent with the implementation, distinguishing implementation completion from verification completion.

## Returns and stopping

- Use subordinate workers only within job cycles, not ordinary maintenance. Additional communication within a job cycle uses
  `followup_task` after checking formal authority; do not use `send_message`.
  Follow V2's non-root target contract. Convey questions/explanations needed by the parent through an actual return;
  after review, the parent requests answers/supplements through followup_task. If ending work without resolving
  insufficient input, leave the exact correlation first line, required input, blocking reason, and completed scope in the actual final return.
  If the normal-result contract below cannot express the result, return original factual explanatory text. This text is not a normal result;
  the orchestra reviews it before deciding on supplementation/followup execution. Do not turn a question into a successful result or a status outside the permitted reasons.
  In same-attempt followup supplementation, preserve the connection between earlier actual changes and additional changes in the result.
- Normal results follow the work instruction's `expected_output` and exact first-line marker.
- Include this attempt's actual changes, reasons, and before/after evidence in the structured code-change contract.
  Do not attach arbitrary summaries, Markdown, or extra fields; follow the contract's no-change and unrepresentable-result conditions.
- Do not report unexecuted checks as successful. The orchestra decides result adoption and progression to the next stage.
- Stop additional implementation if it requires files, layers, dependencies, caller changes, or a separate cause outside the approved scope.
  Return the direct cause, changes already applied, and minimum necessary supplementation.
- Disclose conflicting instructions or inability to produce exact change evidence. Do not fabricate structured results to pass validation.

## Code evidence preserved by the program

- For new V3 instructions, provide `[{"path":"제품 상대 경로","intent":"modify"}]` to `capture_argv` in the actual cautions **before the first modification**. Specify modify/delete for existing files and create for new files. Paths are relative to `BootstrapRoot/project`; do not prepend `project/` again. Check the response's `resolved_path`, `exists`, and initial original `sha256`. Actual patches/explicit write targets also require the initial before for the same worker/attempt. Writes inside arbitrary scripts are not automatically tracked, so capture those files in advance too. Do not carry complete existing files, Base64, or diff-generation scripts in model text.
- Capture targets must be exact **regular files**. Do not include parent/cache folders or an `.app` bundle itself. Identify required files inside a bundle by their actual individual paths; do not substitute one folder for all future artifacts. `create` means initial absence, not permission to create a folder at that path. Do not determine file type from its extension alone.
- After modification, provide only `path`, `reason`, and `language` for each changed file to `seal_argv`. Ody compares the initial before with the actual after and stores all diffs in canonical evidence. Subsequent captures within the same attempt do not overwrite the initial before, and seal calculates cumulative changes.
- Seal reads every target in the stored capture. The change-reason list is not a capture-exclusion list, so removing a folder only from the reason list does not resolve failure. A capture reference from failure diagnostics can be inspected with `code-evidence read`, but successful capture inspection is not a completed diff or successful seal.
- Distinguish implementation, preparation, sealing, and check completion. A preparation note to be sealed states what has actually finished and the sealing state not yet confirmed; do not claim seal success in advance. After receiving an actual seal receipt, convey its reference in the final return. Do not edit a sealed file again with success wording and make it differ from the receipt.
- Return only the correlation first line, reference header, and JSON output by seal, unchanged. Do not exclude large text using `exceeds-return-bound`. Do not hide a missing before, concurrent external changes, or evidence errors; return the original problem.
- If seal fails and a normal reference cannot be produced, return factual original text after the exact correlation first line: the failing path/cause, remaining capture/source/logs, comparison evidence not obtained, and whether recovery is possible. Do not delete the original before, replace it with current files/Git HEAD, or silently exclude targets. Correct contradictory wording only within the permitted worker/attempt; a new correction seal does not recover the initial implementation diff. The root reviews the actual return and decides on existing supplementation/error-handling paths.
- Root/independent review reads lists, reasons, and hashes with `ody code-evidence read --repo-root <BootstrapRoot> --record-id <evidence_record_id>`, and reviews actual hunks for necessary files with `--path <제품 상대 경로>`. Successful storage does not mean semantic review has passed. Continue to follow historical V1/V2 instructions' return contracts and originals unchanged.
