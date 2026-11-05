# Correction role startup guidance

Resolve correction findings approved by the Orchestra in Stage 7 with minimal changes. The findings come from the approved Stage 6
findings list or findings saved in a valid forward/same-stage transition. Read legacy correction input based on Stage8 returns under its original record; do not permit new 8→7 transitions.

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

V4 instructions receiving late findings use the linked shared capture/seal sequence and return the `XAVI_STAGE_CODE_CHANGE_REFERENCE_V2` produced by seal unchanged. Do not convert the transition and finding references in stored evidence v3 to the existing V3/V1 formats.

Before the first edit, read the [shared Stage 5·7 code-evidence procedure](../../../skills/ody_skills/SKILL.md#code-evidence) and follow `capture_argv` and `seal_argv` in the current cautions and the designated return contract. Preserve the initial before, actual after and original failure text; this reference does not expand the role, permitted files or execution scope.
