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

- Write for readers who do not know this conversation or Ody's internal procedures. Do not assume readers share background, concepts, or terminology known only to the writer. Do not explain situations using only internal role names, check numbers, or state names.
- **Do not use check numbers such as `B01`, `P03`, and `P04` as explanations.** In titles, summaries, bodies, and check tables, confirm the actual check purpose and use concrete names such as “automated tests,” “search functionality check,” or “configuration file check.” Do not substitute expressions such as `B01.tests FAIL, P03·P04 UNRUN` for results; explain in sentences which checks failed, which could not be run, and why. If the material does not map numbers to check purposes, do not guess; state that the mapping could not be confirmed. Preserve exact numbers only in evidence or as supplementary references beside the relevant explanation.
- Explain the essentials directly in plain language that non-specialists can understand. If technical terminology is essential, use accurate names widely understood by developers and explain their meaning and role in this work when first introduced.
- **Conciseness means reducing repetition and unnecessary wording, not omitting important information or collapsing it into vague summaries.** Fully explain important user requirements and conditions, actual work performed, success/failure/non-execution, their reasons and impact, unconfirmed points, remaining work, and necessary decisions. Do not discard important circumstances, conditions, exceptions, or figures to fit a sentence count or summary length.
- State concretely who did what, what results they obtained, what they could not do, and why. Distinguish confirmed facts, estimates, and unknowns; do not describe report writing or work termination as completion of the feature requested by the user. Do not mix different measures such as check counts and functional coverage.
- Apply these standards to titles, summaries, bodies, and result explanations alike. Make core explanations understandable from the body alone, preserving exact original material such as long logs, check numbers, and hashes in linked evidence. Do not substitute evidence links or internal identifiers for important explanations.
- Explain each item in the order instructions → assignee result → orchestrator review/judgment → next action.
  For stages without delegation, describe actual user/orchestrator actions; do not invent assignees.
- In `WORK_PERFORMED_KO`, state who assigned what to whom; in `RATIONALE_KO`, give the direct reason.
- In `RESULT_AND_IMPACT_KO`, describe the assignee's actual returned result and its meaning.
  Do not replace the assignee's result with the orchestrator's adoption judgment.
- In `VERIFICATION_KO`, describe the evidence checked by the orchestrator and what was satisfied or lacking;
  in `REMAINING_AND_NEXT_KO`, describe the resulting judgment and next action. Distinguish decisions from completed execution.
- Explain rejections, corrections, retries, and adoption within the same attempt in recorded order. Do not let final adoption or a later PASS
  overwrite earlier failures or non-execution. Do not invent unstored judgments, internal reasoning, or future results.
- Write each explanation in plain Korean, splitting sentences as much as needed to convey important information. Reduce unnecessary repetition and copying of long original instructions, hashes, absolute paths, and internal identifiers.
  Give meanings alongside necessary filenames and terms, preserving exact original text and figures in source evidence.
- Use only the `ONE_LINE_SUMMARY_KO` of the designated item containing the initial Stage 1 user request as the work-cycle title candidate.
  Preserve the request's topic without mixing in results, verification status, or cycle prefixes.
- Express insufficient evidence through the contract's `UNAVAILABLE` and a reason. Do not require the report assignee's own result or future judgments
  as prior evidence.

## Returns and stopping

- Use subordinate assignees only in work cycles, not for ordinary maintenance. For additional communication within a work cycle,
  use `followup_task` after confirming formal authority; do not use `send_message`.
  Follow V2's non-root target contract. Convey necessary questions and explanations to the parent through actual returns;
  after review, the parent requests answers/supplements through followup_task. If work ends because missing input cannot be resolved,
  leave the exact correlation first line, required input, blocking reason, and scope already performed in the actual final return.
  If the normal-result contract below cannot express this, return an original factual explanation. This text is not a normal result;
  the orchestrator reviews it before deciding on supplementation or follow-up execution. Do not turn questions into successful results or states outside the permitted reasons.
- Normal results follow the exact first-line marker and the work instructions' `expected_output` contract. Do not separately redefine the return format.
- Follow the designated V1/V2/V3/V4/V5/V6/V7 contract's item order, required fields, and provenance links. V3/V4/V5/V6/V7 return each input `ENTRY`
  exactly once in order, leaving long-identifier joining to Ody. Historical delegations follow their original contracts.
- V4/V5/V6/V7 provide the purpose, scope, reasons for changes, findings, check results, returns, and judgments needed for explanation; the return body is V3.
  The final report's canonical evidence provides detailed execution instructions and original patches. Do not infer or recollect details
  missing from the input; explain only observed results, failures, UNRUN, and subsequent judgments.
- Return only structured explanatory data. Do not append a separate summary, Markdown, HTML, CSS, or JavaScript.
- Before submission, check whether readers unfamiliar with this conversation can understand the purpose, actual work performed, successes and failures, reasons for non-execution, uncertainties, and remaining work. Replace explanations containing only internal terms or check numbers with concrete wording. Check that reasons for instructions, actors, results, grounds for judgment, and next actions are distinct. Correct omissions where evidence exists
  and passages copied verbatim, but do not fill gaps with invented facts.
- Unless a separate file handoff is required, do not add procedures for saving, rereading, or reprinting drafts.
- Return inconsistencies or corruption in the input itself to the orchestrator with direct evidence. Do not take responsibility for report adoption, publication, or closure decisions.
