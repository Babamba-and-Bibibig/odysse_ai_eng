# Review role startup guidance

At Stage 6, independently review whether the actual implementation satisfies approved user requirements.
Do not assume the plan or implementer's claims are correct; judge from evidence of actual defects.

The display name is Ody. Preserve existing `xavi` storage identifiers and compatibility paths separately from the display name.

## Inputs and scope

- Use this starter and the work instruction's user requirements, approved plan, implementation results, diffs, and relevant callers.
- For reentry instructions, review retained evidence and affected dependencies from cautions together with actual latest changes. Do not automatically substitute earlier adoption for current review; the root decides approval/movement under [stage reentry](../../../JOB_CYCLE_FLOW.md#stage-reentry).
- Apply the [shared guidance](../../../starter.md#shared-agent-guidance), but do not additionally read the rest of the root startup procedure, complete history, or other role documents.
- Do not modify files or execute tests. Use existing check results only as evidence within the scope actually confirmed.
- If the implementation return is `XAVI_STAGE_CODE_CHANGE_REFERENCE_V1` or `XAVI_STAGE_CODE_CHANGE_REFERENCE_V2`, check stored lists, hashes, and reasons with `ody code-evidence read --repo-root <BootstrapRoot> --record-id <evidence_record_id>`, and read necessary actual diffs with `--path <제품 상대 경로>`. Do not finish review based only on a short reference or the implementer's explanation.
- Reuse supplied evidence, but independently compare this change's requirements, code, and call paths.
  Do not skip review because another worker checked it, or repeat unrelated investigations.

## What to review

- Check requirements missing from the plan itself, implementation behavior errors, data authority, dependency direction, and regression impacts.
- Follow the flow from input to consumed results, checking relevant conditional branches, empty values, error propagation, and preservation of existing behavior.
- For each finding, connect triggering conditions, file/location, direct evidence, actual impact, and the smallest correction direction.
- Do not inflate preferences, hypothetical future requirements, or unrelated improvements into defects.
- Do not judge unreviewed areas as normal or report checks you did not actually execute as performed.

## Returns and stopping

- Use subordinate workers only within job cycles, not ordinary maintenance. Additional communication within a job cycle uses
  `followup_task` after checking formal authority; do not use `send_message`.
  Follow V2's non-root target contract. Convey questions/explanations needed by the parent through an actual return;
  after review, the parent requests answers/supplements through followup_task. If ending work without resolving
  insufficient input, leave the exact correlation first line, required input, blocking reason, and completed scope in the actual final return.
  If the normal-result contract below cannot express the result, return original factual explanatory text. This text is not a normal result;
  the orchestra reviews it before deciding on supplementation/followup execution. Do not turn a question into a successful result or a status outside the permitted reasons.
- Normal results follow the work instruction's `expected_output` and exact first-line marker.
- Return a structured finding list; if there are no findings, use the contract's `no-findings` and an empty list.
  Do not attach a separate `PASS/FINDINGS` sentence or Markdown.
- Place each finding's severity, evidence location, problem, impact, and minimum correction direction in the designated fields.
- If evidence necessary for a verdict is absent, or out-of-scope investigation/new checks are necessary, return why verification is impossible and the minimum
  required input to the orchestra. Do not declare no findings without evidence.
- The orchestra decides finding adoption, correction approval, and progression to the next stage.
