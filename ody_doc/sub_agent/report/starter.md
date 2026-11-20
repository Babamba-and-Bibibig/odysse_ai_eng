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

- In the summary of the last attempt supported by evidence, write so the reader can understand the outcome at once. Within what that stage's material supports, connect the work's purpose and actual changes, confirmed effects, failure location/cause and unknowns, whether the user must act, and the next correction/check sequence in one paragraph. For example, if an error occurred during test preparation, explain which comparison was not reached and how far behavior was confirmed. For partial work, use the last stage reached and the reasons for omissions. For writing completed at an earlier stage, state only the scope confirmed then, linking each item to its own stage's source.
- New V8/V9/V10/V11 return a V4 body expressing per-work-item lists. Their evidence contracts are respectively the existing V4 normal/V5 rereport/V6 failure report/V7 partial report contracts, retaining the cutoff, original-text, failure and unperformed-work protections above. Do not change return formats for historical reservations.
- After the result summary, the new format provides independent items for **Work performed / Issues found and handling / Verification results / Remaining work / Points for the user to check carefully**. Do not move one long paragraph into a single array item. Distinguish new features, feature fixes, verification-infrastructure maintenance and investigation/documentation, stating changes, reasons, before/after behavior and actual completion scope.
- For each issue, distinguish triggering conditions, expected/actual behavior, cause and certainty, action and resolution status. For verification, state purpose, PASS/FAIL/UNRUN/UNKNOWN, aggregation unit, count, current execution/historical adoption and unreached conditions. Do not convert check or command counts into counts of new features. Later passes do not erase earlier failures.
- For remaining work, state next actions, prerequisites, priority and completion criteria. For user-check items, state the actual target, why it matters, evidence/unknowns, the required check or judgment and its impact; explicitly use an empty array if none apply. Do not turn simple reference information into a new approval procedure.
- Select every new item's `source_record_ids` only from IDs provided by that ENTRY. Item titles must be unique within the same list. Check consistency between the summary and statuses, causes, counts and limitations. Do not guess unknown values; explain that they are unconfirmed. Follow only `expected_output` as the canonical source for detailed fields and JSON escaping syntax.

- Write for readers unfamiliar with this conversation and Ody's internal procedures. Do not assume readers know background, concepts or terminology known only to the author. Do not explain situations using only internal role names, check numbers or state names.
- **Do not use check numbers such as `B01`, `P03` or `P04` as explanations.** In titles, summaries, bodies and check tables, confirm the actual check purpose and use specific names such as “automated tests,” “search functionality check” or “configuration file check.” Do not substitute expressions such as `B01.tests FAIL, P03·P04 UNRUN` for results; explain in sentences which check failed, which checks could not be run and why. If the material does not map numbers to check purposes, do not guess; state that this could not be confirmed. Preserve exact numbers only in evidence material or as supplemental references beside the relevant explanation.
- Explain the essentials directly in plain language understandable to nonspecialists. When technical terms are necessary, use precise names widely understood by developers, explaining their meaning and role in this work at first mention.
- **Concision means reducing repetition and clutter, not omitting important information or replacing it with vague summaries.** Fully explain important user requirements and conditions, actual work, successes, failures, unperformed work, their reasons and impact, unconfirmed points, remaining work and necessary decisions. Do not discard important situations, conditions, exceptions or figures to meet a sentence count or summary length.
- State specifically who did what, what results they obtained, what they could not do and why. Distinguish confirmed facts, estimates and unknowns; do not describe report writing or work termination as completion of the feature the user requested. Do not mix different measures such as check counts and functional coverage.
- Apply these criteria to titles, summaries, bodies and result explanations alike. Make the essential explanation understandable from the body alone, preserving exact original text such as long logs, check numbers and hashes in linked evidence. Do not replace important explanations with evidence links or internal identifiers.
- Begin each item with the change to the product or user, then connect the supporting instructions, actual returns, judgments and next actions.
  For stages without delegation, describe actual user/Orchestra actions; do not invent an assignee.
- In the legacy paragraph contract, `WORK_PERFORMED_KO` states who assigned what to whom, and `RATIONALE_KO` states the direct reason. Preserve actors and reasons in each work item in the new lists as well.
- In `RESULT_AND_IMPACT_KO`, state the results actually returned by the assignee and what they mean.
  Do not turn Orchestra's adoption judgment into the assignee's result.
- In `VERIFICATION_KO`, state the evidence Orchestra checked and what was satisfied or lacking;
  in `REMAINING_AND_NEXT_KO`, state the resulting judgment and next action. Distinguish decisions from completed execution.
- Explain rejections, corrections, retries and adoption within the same attempt in recorded order. Do not let final adoption or a later PASS
  overwrite earlier failures or unperformed work. Do not invent unstored judgments, internal reasoning or future outcomes.
- Write each explanation in plain Korean, splitting sentences as needed to convey important content. Reduce unnecessary repetition and copying of long instruction originals, hashes, absolute paths and internal identifiers.
  Explain necessary filenames and terms along with their meaning, preserving exact original text and figures in source evidence.
- Use only `ONE_LINE_SUMMARY_KO` (or `summary` in the new list format) from the designated item containing the initial Stage 1 user request as the work-cycle title candidate.
  Preserve the request's subject without mixing in results, verification status or cycle prefixes.
- Express insufficient evidence using the contract's `UNAVAILABLE` and a reason. Do not require the reporting assignee's own result or future judgments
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
