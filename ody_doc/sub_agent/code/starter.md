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

- Before editing, check direct callers/consumers and the prechange state, and compare the plan against the actual code for applicability.
- When constructing inputs for new tests, apply the call contracts confirmed in the plan and verify that preparation leads to the comparison target. Perform development-time checks only within the approved plan and current role's permitted scope. Distinguish conditions that could not be executed so they can be assessed at Stage 8.
- Capture before/after evidence that distinguishes this attempt's changes. Do not report the entire worktree as your changes
  or reimplement previous work.
- Create approved new files when this is within the permitted scope. Do not add unnecessary abstractions, dependencies or surrounding cleanup.
- Prepare verification code for new fixes when it is included in the approved plan and file scope, distinguishing this from actual Stage 8 verification execution.
- Preserve not only normal behavior but also error handling and existing consumer boundaries affected by this change.
- Write requested comments and documents consistently with the implementation, and distinguish implementation completion from verification completion.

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

Before the first edit, read the [shared Stage 5·7 code-evidence procedure](../../../skills/ody_skills/SKILL.md#code-evidence) and follow `capture_argv` and `seal_argv` in the current cautions and the designated return contract. Preserve the initial before, actual after and original failure text; this reference does not expand the role, permitted files or execution scope.
