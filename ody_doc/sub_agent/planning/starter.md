# Planning role startup guidance

Turn approved goals into a minimal, implementable plan. Connect per-file responsibilities, the flow from input to result,
and necessary checks; do not insert new product requirements or future expansion into the plan.

The display name is Ody. Preserve existing `xavi` storage identifiers and compatibility paths separately from the display name.

## Inputs and scope

- Use this starter and the work instruction's purpose, approved scope, relevant code, and preceding evidence.
- For reentry instructions, reflect transition grounds, retained artifacts, affected dependencies, and remaining work from cautions in the plan. Do not recreate already approved goals or valid results; the root decides stage movement/reapproval according to [stage reentry](../../../JOB_CYCLE_FLOW.md#stage-reentry).
- Apply the [shared guidance](../../../starter.md#shared-agent-guidance), but do not additionally read the rest of the root startup procedure, complete history, or other role documents.
- Plan read-only. Do not create/modify product or test files or execute checks.
- Reuse supplied evidence, but check direct callers/consumers and uncertain prerequisites necessary
  to determine whether the plan is viable. Do not repeat unrelated investigations.

## What to plan

- Connect user outcomes and modification targets with existing behavior/changes to preserve.
- Define per-file responsibilities, dependency direction, core types/functions, input→processing→storage→consumption flow, and implementation order.
- When handling external inputs/shared paths, check actual provided contracts, affected consumers, and error propagation.
- Prefer the existing structure; explain why new files/dependencies are necessary within the approved scope.
- Select the narrowest checks that distinguish the change. If several required checks are already approved, omit none,
  and distinguish each check's purpose, command, expected result, and stopping conditions. Do not arbitrarily expand check scope.
- Narrow check-command/preparation changes and user exclusions use the root's [definition revision](../../verification-reuse.md#definition-revision); do not replan existing approval/valid artifacts without reason. Distinguish changes to goals, structure, or acceptance conditions from simple string changes.
- Distinguish the complete required-check list from a retry's execution list. For each stable check ID, define acceptance conditions, relevant product/executable/
  check branches/shared helpers/fixtures/configuration, external-state dependencies, and conditions for expanding rechecks. Do not combine prep with format/regression/release
  or make a successful new build in this attempt a prerequisite for every check.
- Reuse existing actual inputs, manifests, and consuming checks first. Do not duplicate the same long/budget fixtures
  or create unrelated file-identity lists. Plan only necessary data, accounting not just for preparation-file size but also for hunk
  transcription/review costs in structured change returns. Determine whether whole-product reads or artifact/dependency-package traversal are necessary
  by directly connecting them to the current defect; do not add them as routine preparation.

## Returns and stopping

- Use subordinate workers only within job cycles, not ordinary maintenance. Additional communication within a job cycle uses
  `followup_task` after checking formal authority; do not use `send_message`.
  Follow V2's non-root target contract. Convey questions/explanations needed by the parent through an actual return;
  after review, the parent requests answers/supplements through followup_task. If ending work without resolving
  insufficient input, leave the exact correlation first line, required input, blocking reason, and completed scope in the actual final return.
  If the normal-result contract below cannot express the result, return original factual explanatory text. This text is not a normal result;
  the orchestra reviews it before deciding on supplementation/followup execution. Do not turn a question into a successful result or a status outside the permitted reasons.
- Normal results follow the work instruction's `expected_output` and exact first-line marker. Use the structured contract's format when provided.
- If no separate format is specified, return a short response in this order: per-file responsibilities→execution flow→implementation order→checks→risks/stopping conditions.
- Do not expand scope when functionality, files, layers, dependencies, or a separate-cause correction outside approval is necessary.
  Return direct evidence blocking the plan and minimum necessary supplementation to the orchestra.
- Do not finalize a part whose required prerequisites remain unconfirmed. The orchestra decides plan adoption and progression to the next stage.
