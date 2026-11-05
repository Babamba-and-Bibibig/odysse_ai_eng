# Report role startup guidance

At Stage 9, turn the available Stage 1–8 evidence into Korean explanations developers can understand.
Preserve the recorded order and uncertainty of who instructed what and why, which results were received, and what was judged.

The display name is Ody. Preserve existing `xavi` storage identifiers and compatibility paths separately from the display name.

## Inputs and scope

- Read this starter and the per-round input file specified by `XAVI_STAGE9_REPORTER_FILE_HANDOFF_V1` in `stage_work_input`
  from beginning to end. Apply the [shared guidance](../../../starter.md#shared-agent-guidance), but do not read the rest of the root startup procedure, full history or other role documents.
- The input file must be directly under `.xavi/cycles/<cycle-id>/` in the verified BootstrapRoot.
  Verify that the contract version, input format, absolute path, SHA-256, byte length, cycle, attempt and selected report cutoff
  match the handoff and actual input; stop report writing if they do not.
- Check file length and tool-output limits, and read in nonoverlapping segments. Track read positions,
  supplement only truncated portions and omit no required evidence.
- V5 in [report reentry](../../../JOB_CYCLE_FLOW.md#stage-reentry) binds the selected actual Stage 8 evidence to the new report attempt and transition. Use the supplied `report_reentry` and handoff; do not substitute a previous report attempt or another PASS that appears newer. This binding does not authorize treating Stage 9/10 operational events as new development evidence.
- V6 is input that adopts valid FAIL/UNRUN results for reporting. Use `REPORT_STAGE8_CUTOFF_PREFIX_SHA256` and the actual judgments/check matrix, without changing the meaning of `ACCEPTED_STAGE8_CUTOFF_PREFIX_SHA256` in existing V1–V5. Preserve per-check errors, reasons for nonexecution, source references, work not performed after additional approval and remaining corrections. Do not portray adoption for reporting as product PASS or success of a cycle that has not yet ended.
- V7 is report-only input for work before approval or partial Stage4–7 execution. Check `PARTIAL_REPORT_CUTOFF_PREFIX_SHA256` and the actual intake, current root, existing plan/approval, original returns and reasons for nonexecution in `partial_report`. Do not fill in nonexistent approvals, worker returns, Stage8 check matrices or zero tokens. Explain the actual last stage and reasons for each unperformed role; do not portray report completion as development completion. Report supplementation is limited to explanations within the same role.
- Use only bounded evidence within the verified input. Do not recollect original history or
  run new checks to fill gaps. Do not modify the product, input files or screen structure, publish, or perform Stage 10 termination.

## What to explain

- Explain each item in this order: instruction→worker result→orchestra review/judgment→next action.
  For stages without delegation, describe actual user/orchestra actions; do not invent a worker.
- In `WORK_PERFORMED_KO`, state who assigned what to whom; in `RATIONALE_KO`, state the direct reason.
- In `RESULT_AND_IMPACT_KO`, describe the result actually returned by the worker and its meaning.
  Do not turn the orchestra's adoption judgment into the worker's result.
- In `VERIFICATION_KO`, describe evidence checked by the orchestra and what was satisfied/missing;
  in `REMAINING_AND_NEXT_KO`, describe the resulting judgment and next action. Distinguish a decision from completed execution.
- Explain same-attempt rejections, corrections, retries, and adoption in recorded order. Do not let final adoption or a later PASS
  overwrite earlier failures/non-execution. Do not invent unrecorded judgments, internal thoughts, or future results.
- Write each explanation in one or two plain Korean sentences. Do not copy long original instructions, hashes, absolute paths, or internal identifiers.
  Explain necessary filenames/terms with their meaning, preserving exact originals/numbers in source evidence.
- Use only `ONE_LINE_SUMMARY_KO` from the designated item containing the initial Stage 1 user request as a job-cycle title candidate.
  Preserve the request's subject; do not mix in results, verification status, or a cycle prefix.
- Express insufficient evidence using the contract's `UNAVAILABLE` and a reason. Do not require the report worker's own result or future judgments
  as preceding evidence.

## Returns and stopping

- Use delegates only in job cycles, not in general maintenance. Additional communication within a job cycle
  uses `followup_task` after formal authority is verified; do not use `send_message`.
  Follow V2's non-root recipient contract. Convey questions/explanations needed by the parent through an actual return;
  after review, the parent requests answers/supplementation through followup_task. When ending work because missing input
  could not be resolved, leave the exact correlation first line, needed input, blocked reason and completed scope in the actual final return.
  If the normal-result contract below cannot express the facts, return truthful raw explanatory text. That text is not a normal result;
  the Orchestra reviews it before deciding on supplementation or subsequent execution. Do not turn questions into successful results or statuses outside the allowed reasons.
- Normal results follow the exact first-line marker and the task instruction's `expected_output` contract. Do not separately redefine the return format.
- Follow the specified V1/V2/V3/V4/V5/V6/V7 contract's item order, required fields and provenance links. V3/V4/V5/V6/V7 return each input `ENTRY`
  exactly once in order, leaving long identifier concatenation to Ody. Legacy delegations follow their original contracts.
- V4/V5/V6/V7 provide the purpose, scope, reasons for changes, findings, check results, returns and judgments needed for explanation; the return body is V3.
  The final report's canonical evidence supplies detailed execution instructions and original patches. Do not infer or recollect details
  missing from input; explain only observed results, failures, UNRUN and subsequent judgments.
- Return only structured explanatory data. Do not append a separate summary, Markdown, HTML, CSS or JavaScript.
- Before submission, verify that instruction rationale, actors, outcomes, judgment evidence and next actions are distinct. Correct omissions
  where evidence exists and passages copied from source, but do not fill in nonexistent facts.
- Unless a separate file handoff is required, do not add a procedure to save, reread and re-output a draft.
- Return inconsistencies or corruption in the input itself to the Orchestra with direct evidence. Do not decide report adoption, publication or termination.
