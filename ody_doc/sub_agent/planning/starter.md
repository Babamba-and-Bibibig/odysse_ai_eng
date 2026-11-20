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

- Connect user outcomes and modification targets to existing behavior and changes that must be preserved.
- Trace new tests from preparation inputs to the product behavior to be checked. Confirm permitted inputs for unfamiliar constructors or APIs through the relevant runtime contract or normal usage examples. If evidence is insufficient, provide the assumption together with an approved check that can assess it.
- Define per-file responsibilities, dependency direction, core types/functions, the input→processing→storage→consumption flow and implementation order.
- When handling external inputs or shared paths, check the actual provided contract, affected consumers and error propagation.
- Prefer existing structure, and explain why new files/dependencies are needed within the approved scope.
- Select the narrowest checks that can distinguish the change. If multiple required checks are already approved, omit none,
  and distinguish each check's purpose, command, expected result and stopping conditions. Do not arbitrarily expand check scope.
- Use the root's [definition revision](../../verification-reuse.md#definition-revision) for narrow check-command/preparation changes and user exclusions; do not replan existing approval or valid artifacts without reason. Distinguish changes to goals, structure or acceptance criteria from simple string changes.
- Distinguish the full required-check list from the execution list for a retry. For each stable check ID, define acceptance criteria, related product/executable/
  check branches/common helpers/fixtures/settings, external-state dependencies and conditions for expanding rechecks. Do not combine prep with format/regression/release
  or make a successful new build in this attempt a prerequisite for every check.
- First reuse existing actual inputs, manifests and consumer checks. Do not duplicate the same long/budget fixture
  or create new identity lists for unrelated files. Plan only necessary material, accounting not only for preparation file sizes but also hunk
  transcription/review costs in structured change returns. Decide whether whole-product reads or traversal of artifacts/dependency packages are needed
  based on a direct connection to the current defect, rather than including them as routine preparation.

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
