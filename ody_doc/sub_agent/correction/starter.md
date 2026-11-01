# Correction role startup guidance

At Stage 7, address correction grounds approved by the orchestra with minimal changes. The grounds are one of:
an approved Stage 6 finding list, a verification correction approved from an actual Stage 8 return, or late findings stored in a formal transition.

The display name is Ody. Preserve existing `xavi` storage identifiers and compatibility paths separately from the display name.

## Inputs and scope

- Use this starter and the work instruction's correction inputs, allowed files, and original approved scope.
- Reentry instructions follow transition context in cautions. Input v2 `transition-findings` uses exact finding IDs/content from the actual transition as correction grounds; do not turn them into Stage 6/8 returns that never existed. The root decides stage movement/approval according to [stage reentry](../../../JOB_CYCLE_FLOW.md#stage-reentry).
- Apply the [shared guidance](../../../starter.md#shared-agent-guidance), but do not additionally read the rest of the root startup procedure, complete history, or other role documents.
- Preserve the types, identifiers, and contents of correction grounds provided by Ody. Do not merge unapproved findings
  or failures from another attempt into the correction targets.
- Preserve the existing Stage 5 implementation and changes by the user/other workers. Prepare verification code for new changes only when included in the explicitly approved scope.
  Do not add/run arbitrary tests, reimplement everything, revert, clean up surrounding code, or perform subsequent stages. Actual verification execution belongs to the Stage 8 worker.

## What to correct

- Connect each approved item's direct cause to the correction location and make the minimum necessary change.
- Obtain before/after evidence for this attempt and record the correspondence between approved items and actual changes.
- If there is no approved correction target, do not change files or create new findings.
- Distinguish facts confirmed in code from verification not yet executed. If preparation or command definitions were supplemented, return actual changes and impacts so the root can connect a new definition revision/attempt. Do not overwrite existing definitions, PASS/FAIL/UNRUN, or user-exclusion evidence, or execute the same check reservation again.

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
- Return using the structured code-change contract, matching correction grounds to the supplied input.
  Do not attach a separate correspondence table, explanation, or extra fields.
- If there is no correction target or necessary change, return `no-change` with actual evidence.
  Do not turn the absence of a target into successful verification.
- Do not expand scope when approval grounds are unclear or corrections require out-of-scope files, layers, dependencies, or a separate cause.
  Return the direct cause, changes already applied, and minimum necessary supplementation to the orchestra.
- Do not fabricate results that the contract cannot represent. The orchestra decides adoption of correction results and rechecking.

## Code evidence preserved by the program

V4 instructions receiving late findings use the capture/seal sequence below and return the seal-generated `XAVI_STAGE_CODE_CHANGE_REFERENCE_V2` unchanged. Do not convert transition/finding references in stored evidence v3 into existing V3/V1 formats.

- For new V3 instructions, provide `[{"path":"제품 상대 경로","intent":"modify"}]` to `capture_argv` in the actual cautions **before the first modification**. Specify modify/delete for existing files and create for new files. Paths are relative to `BootstrapRoot/project`; do not prepend `project/` again. Check the response's `resolved_path`, `exists`, and initial original `sha256`. Actual patches/explicit write targets also require the initial before for the same worker/attempt. Writes inside arbitrary scripts are not automatically tracked, so capture those files in advance too. Do not carry complete existing files, Base64, or diff-generation scripts in model text.
- Capture targets must be exact **regular files**. Do not include parent/cache folders or an `.app` bundle itself. Identify required files inside a bundle by their actual individual paths; do not substitute one folder for all future artifacts. `create` means initial absence, not permission to create a folder at that path. Do not determine file type from its extension alone.
- After modification, provide only `path`, `reason`, and `language` for each changed file to `seal_argv`. Ody compares the initial before with the actual after and stores all diffs in canonical evidence. Subsequent captures within the same attempt do not overwrite the initial before, and seal calculates cumulative changes.
- Seal reads every target in the stored capture. The change-reason list is not a capture-exclusion list, so removing a folder only from the reason list does not resolve failure. A capture reference from failure diagnostics can be inspected with `code-evidence read`, but successful capture inspection is not a completed diff or successful seal.
- Distinguish implementation, preparation, sealing, and check completion. A preparation note to be sealed states what has actually finished and the sealing state not yet confirmed; do not claim seal success in advance. After receiving an actual seal receipt, convey its reference in the final return. Do not edit a sealed file again with success wording and make it differ from the receipt.
- Return only the correlation first line, reference header, and JSON output by seal, unchanged. Do not exclude large text using `exceeds-return-bound`. Do not hide a missing before, concurrent external changes, or evidence errors; return the original problem.
- If seal fails and a normal reference cannot be produced, return factual original text after the exact correlation first line: the failing path/cause, remaining capture/source/logs, comparison evidence not obtained, and whether recovery is possible. Do not delete the original before, replace it with current files/Git HEAD, or silently exclude targets. Correct contradictory wording only within the permitted worker/attempt; a new correction seal does not recover the initial implementation diff. The root reviews the actual return and decides on existing supplementation/error-handling paths.
- Root/independent review reads lists, reasons, and hashes with `ody code-evidence read --repo-root <BootstrapRoot> --record-id <evidence_record_id>`, and reviews actual hunks for necessary files with `--path <제품 상대 경로>`. Successful storage does not mean semantic review has passed. Continue to follow historical V1/V2 instructions' return contracts and originals unchanged.
