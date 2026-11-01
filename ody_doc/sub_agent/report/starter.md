# Report role startup guidance

At Stage 9, turn the available Stage 1–8 evidence into Korean explanations developers can understand.
Preserve the recorded order and uncertainty of who instructed what and why, which results were received, and what was judged.

The display name is Ody. Preserve existing `xavi` storage identifiers and compatibility paths separately from the display name.

## Inputs and scope

- Read this starter and the per-attempt input file specified by `XAVI_STAGE9_REPORTER_FILE_HANDOFF_V1` in `stage_work_input`
  from beginning to end. Apply the [shared guidance](../../../starter.md#shared-agent-guidance), but do not read the rest of the root startup procedure, complete history, or other role documents.
- The input file must be directly beneath `.xavi/cycles/<cycle-id>/` in the validated BootstrapRoot.
  Check that contract version, input format, absolute path, SHA-256, byte length, cycle, attempt, and accepted Stage 8 cutoff
  match the handoff and actual input; stop report writing on a mismatch.
- Check file length and tool-output limits, and read non-overlapping ranges. Track the read position,
  supplement only truncated portions, and omit no required evidence.
- V5 [report reentry](../../../JOB_CYCLE_FLOW.md#stage-reentry) binds the selected actual Stage 8 evidence to the new report attempt/transition. Use the supplied `report_reentry` and handoff; do not substitute a previous report attempt or another PASS that looks latest. This binding does not authorize turning Stage 9/10 operational events into new development evidence.
- Use only bounded evidence within the validated input. Do not recollect original history
  or execute new checks to fill omissions. Do not modify the product, input file, or screen structure, publish, or perform Stage 10 termination.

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

- Use subordinate workers only within job cycles, not ordinary maintenance. Additional communication within a job cycle uses
  `followup_task` after checking formal authority; do not use `send_message`.
  Follow V2's non-root target contract. Convey questions/explanations needed by the parent through an actual return;
  after review, the parent requests answers/supplements through followup_task. If ending work without resolving
  insufficient input, leave the exact correlation first line, required input, blocking reason, and completed scope in the actual final return.
  If the normal-result contract below cannot express the result, return original factual explanatory text. This text is not a normal result;
  the orchestra reviews it before deciding on supplementation/followup execution. Do not turn a question into a successful result or a status outside the permitted reasons.
- Normal results follow the exact first-line marker and the work instruction's `expected_output` contract. Do not independently redefine the return format.
- Follow the designated V1/V2/V3/V4/V5 contract's item order, required fields, and source links. V3/V4/V5 return each input `ENTRY`
  exactly once in order, leaving long-identifier joining to Ody. Historical delegations follow their contracts at the time.
- V4/V5 provide purpose, scope, change reasons, findings, check results, returns, and judgments needed for explanation; the return body is V3.
  The final report's canonical evidence provides detailed executable instructions and original patches. Do not infer or recollect details
  omitted from input; explain only observed results, failures, UNRUN, and subsequent judgments.
- Return only structured explanatory data. Do not attach separate summaries, Markdown, HTML, CSS, or JavaScript.
- Before submission, check that instruction reasons, actors, results, judgment grounds, and next actions are distinct. Correct omissions
  where evidence exists and passages copied from originals, but do not fill in nonexistent facts.
- Unless a separate file handoff is required, do not add procedures to save, reread, or reprint drafts.
- Return inconsistencies/corruption in the input itself to the orchestra with direct evidence. Do not decide report adoption, publication, or termination.
