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

- New V8/V9/V10/V11 contracts return a V4 body expressing per-task lists. Their evidence rules respectively match the existing V4 normal/V5 re-report/V6 failure-report/V7 partial-report contracts, and all cutoff, source-text, failure, and non-execution protections above still apply. Do not change the return format of historical reservations.
- After the result summary, the new format provides separate items for **Work performed / Issues found and their handling / Verification results / Remaining work / Matters requiring the user's close attention**. Do not move one long paragraph into a single array item. Distinguish new features, feature modifications, check-based maintenance, and investigation/documentation, and describe the changes, reasons, before/after behavior, and scope actually completed.
- For each issue, distinguish triggering conditions, expected/actual behavior, cause and whether it is confirmed, action taken, and resolution status. For verification, state the purpose, PASS/FAIL/UNRUN/UNKNOWN, aggregation unit, count, current execution/adoption of historical results, and conditions not reached. Do not convert check counts or command counts into new-feature counts. Later passes do not erase earlier failures.
- For remaining work, state the next action, prerequisites, priority, and completion conditions. For user-check items, state the actual subject, why it matters, evidence/unverified aspects, the required check or judgment, and its impact; explicitly use an empty array when none apply. Do not turn a simple reference into a new approval procedure.
- Select `source_record_ids` for every new item only from IDs supplied by that ENTRY. Item titles must be unique within the same list. Check that the summary agrees with statuses, causes, counts, and limitations. Explain unknown values as unverified rather than guessing. Use only `expected_output` as the canonical source for detailed fields and JSON escape syntax.

- Write for readers unfamiliar with this conversation and Ody's internal procedures. Do not assume readers know background, concepts, or terminology known only to the author. Do not explain situations using only internal role names, check numbers, or status names.
- **Do not use check numbers such as `B01`, `P03`, and `P04` as explanations.** In titles, summaries, body text, and check tables, verify the actual purpose of each check and use concrete names such as “automated tests,” “search-function check,” or “configuration-file check.” Do not substitute expressions such as `B01.tests FAIL, P03·P04 UNRUN` for results; explain in sentences which checks failed and which could not be run, and why. If the material does not map numbers to check purposes, do not guess; state that the purpose could not be verified. Preserve exact numbers only in evidence or as supplementary references beside the corresponding explanation.
- Explain the essentials directly in plain language that non-specialists can understand. If a technical term is necessary, use the accurate term widely accepted by developers, and explain its meaning and role in this work at first mention.
- **Concision means reducing repetition and padding, not omitting important information or collapsing it into vague summaries.** Fully explain important user requirements and conditions, work actually performed, success/failure/non-execution, their reasons and impacts, unverified points, remaining work, and necessary decisions. Do not discard important circumstances, conditions, exceptions, or figures to meet a sentence count or summary length.
- State specifically who did what, what results they obtained, what they could not do, and why. Distinguish confirmed facts, assumptions, and unverified information; do not present report writing or work termination as completion of the feature the user requested. Do not mix different measures, such as check counts and functional verification coverage.
- These standards apply to titles, summaries, body text, and result explanations alike. Make the core explanation understandable from the body alone, and preserve exact source material such as long logs, check numbers, and hashes in linked evidence. Do not replace important explanations with evidence links or internal identifiers.
- Explain each item in the order instruction→delegate result→orchestrator review/judgment→next action.
  For stages without delegation, describe the actual user/orchestrator actions rather than inventing a delegate.
- In the legacy paragraph contract, state who assigned what to whom in `WORK_PERFORMED_KO`, and give the direct reason in `RATIONALE_KO`. Preserve actors and reasons in each work item in the new lists as well.
- In `RESULT_AND_IMPACT_KO`, describe the result the delegate actually returned and its significance.
  Do not turn the orchestrator's adoption judgment into the delegate's result.
- In `VERIFICATION_KO`, describe the evidence the orchestrator checked and what was satisfied or lacking;
  in `REMAINING_AND_NEXT_KO`, describe the resulting judgment and next action. Distinguish decisions from completed execution.
- Explain rejection, revision, retry, and adoption within the same attempt in recorded order. Do not let final adoption or a later PASS
  overwrite earlier failure/non-execution. Do not invent unstored judgments, internal reasoning, or future results.
- Write each explanation in plain Korean, splitting sentences as needed to convey important information. Reduce unnecessary repetition and copying of long original instructions, hashes, absolute paths, and internal identifiers.
  Give necessary filenames and terms with their meanings, and preserve exact source text and figures in source evidence.
- Use only `ONE_LINE_SUMMARY_KO` (`summary` in the new list format) from the designated item containing the initial Stage 1 user request as a candidate job-cycle title.
  Preserve the request's subject without mixing in results, verification status, or a cycle prefix.
- Express insufficient evidence using the contract's `UNAVAILABLE` and a reason. Do not require the reporting delegate's own result or future judgment
  as prior evidence.

## Returns and stopping

- Use sub-agents only within job cycles, not for routine maintenance. Additional communication within a job cycle uses
  `followup_task` after formal authority has been verified, and does not use `send_message`.
  Follow V2's non-root target contract. Deliver questions and explanations needed by the parent through an actual return;
  after review, the parent uses followup_task to request answers or supplements. When ending work because insufficient input
  could not be resolved, leave the exact correlation first line, required input, blocking reason, and scope already performed in the actual final return.
  If the normal-result contract below cannot express this, return a factual explanation as source text. This source text is not a normal result;
  the orchestrator reviews it and decides on supplementation or follow-up execution. Do not turn a question into a successful result or a status outside the permitted reasons.
- Normal results follow the exact first-line marker and the work instruction's `expected_output` contract. Do not separately redefine the return format.
- Follow the designated V1–V11 contract's item order, required fields, and source links. V3–V11 return the input's `ENTRY`
  exactly once each, in order, leaving the joining of long identifiers to Ody. Historical delegations follow the contract in effect at the time.
- V4/V5/V6/V7 provide the purpose, scope, reasons for changes, findings, check results, returns, and judgments needed for explanation, while the return body is V3.
  Canonical evidence for the final report supplies detailed execution instructions and original patch text. Do not infer or recollect details
  omitted from the input; explain only observed results, failures, UNRUN, and follow-up judgments.
- Return only structured explanation data. Do not append a separate summary, Markdown, HTML, CSS, or JavaScript.
- Before submission, check whether a reader unfamiliar with this conversation can understand the purpose, work actually performed, successes and failures, reasons for non-execution, uncertainty, and remaining work. Replace explanations consisting only of internal terms or check numbers with concrete language. Check that instruction reasons, actors, results, grounds for judgment, and next actions are distinguishable. Correct material that has supporting evidence but
  was omitted, or passages that merely copy source text, without filling in nonexistent facts.
- Unless separate file delivery is required, do not add procedures to save, reread, or re-output drafts.
- Return inconsistencies or corruption in the input itself to the orchestrator with direct evidence. Do not take responsibility for report adoption, publication, or termination decisions.

Stage8's `ODY_STAGE8_RESULT_REFERENCE_V1` is a reference to the immutable full check results. Ody's shared consumer validates the original injection, cycle, byte length and hash. Read required details by page or check ID using `verification read-result --repo-root <BootstrapRoot> --cycle-id <원래 cycle> --injection-record-id <원래 주입>`. Do not turn the reference into a summary success or rerun checks. Report the original FAIL/UNRUN and any descriptions missing from historical seals.
