# Ody Goals, Acceptance Conditions, and Shared Work Principles

**Purpose and use:** Preserve user-confirmed Ody goals and acceptance conditions, and shared judgment criteria for investigation, design, verification, and reporting. Read the relevant sections before planning, scope changes, and related work; update them when confirmed requirements change. 00 owns the current structure, 03 owns individual execution plans and progress, and starter owns approval and mode boundaries.

Ody supports the user-approved ten-stage process and links actual instructions, returns, judgments, changes, checks, and reports to evidence. AI handles semantic judgment; code handles storage and comparison of confirmed material.

1. Maintain the five ownership areas in [00](00_base_code_structrue.md) and an independent product repository.
2. Carry approved job cycles through reporting and exact final delivery while preserving explicit user-waiting, interruption, termination, and unknown-effect boundaries.
3. Preserve actual failures, non-execution, original evidence, persistent ordering, original links, and the distinction between return and adoption.
4. Provide structured development results together with their original evidence. Derived explanations do not replace actual evidence.
5. Reduce unnecessary rereading, transcription, repeated queries, and model round trips while maintaining mandatory review, permissions, and evidence. Verify savings through actual usage. Focus translation calls on necessary wording and public-document judgments; perform mandatory candidate checks without AI calls for changes with no translation targets. Reduce repetition of preserved values and duplicate execution of identical translation requests, but do not infer meaning from insufficient context or skip checks. Handle ordinary and large-scale source changes within the permitted public scope through the same review and publication process, without repeatedly modifying the distribution implementation. Code handles mechanically determinable document assembly, input splitting, and reuse; correct translation meaning and actual candidate errors within the relevant scope while preserving evidence. Exclude `project/` product files from Ody distribution inputs, change detection, and AI calls.
6. Provide a source distribution independently usable in Korean. Use `job_cycle start)`, `job_cycle continue)`, `job_cycle end)`, and `job_cycle restart)` as inputs. Maintain functional parity with the English edition and preserve commands, schemas, original evidence, and historical input compatibility. Provide UI, help, errors, HTML reports, AI instructions, and required documents in Korean; internal developer comments may remain English. Do not add a runtime language toggle. Manage distribution wording corrections together with translation collection, application, and final-result checks. Unchanged wording, `preserved`, and a language value of `null` do not justify allowing untranslated display text; do not treat partial replacement as complete translation. Distinguish necessary preservation of machine contracts, original user text, and stored evidence from complete translation of human-facing text.
7. Provide source and DB creation/migration code. Do not provide the distributor's DB, products, settings, installation receipts, credentials, PC paths, or build outputs. Users build and install for themselves. Retain development-edition tests, but exclude test code and test-only material from Korean and English distributions delivered to ordinary users. Apply this standard to future distribution-tool runs as well, while retaining pre-distribution verification through internal check material generated from the same source and translations.
8. Apply the original work's noncommercial terms consistently while preserving independent third-party terms and rights already granted.

Ordinary maintenance must distinguish Ody changes from permitted reading of product material and must not extend into product writes, execution, or checks. [starter](../starter.md#모드와-종료의-공통-경계) owns the actual boundaries for mode, approval, use of subordinate agents, and document writes.

Both modes must allow reading the initial order, instructions, returns, judgments, and termination state of current, past, and terminated job cycles as stored originals in the original DB, not just summaries. Queries must not require switching modes, copying the DB into the product folder, or asking the user to re-enter the order. Direct DB writes are prohibited; preserve formal storage paths and current approval, stage, and assignee authority.

The default goal for an approved job cycle is completion through Stage10. If a fatal error makes progress and permitted recovery impossible, leaving only repetition of the same failure or denial, promptly report the cause, preserved results, and remaining work in detail, then terminate while preserving failure and incompleteness. When sufficient evidence establishes that progress is impossible, do not require every recovery option to be attempted and fail. Recovery is a means of meaningfully continuing existing work after events such as an accidental Esc, terminal closure, or session disconnection; do not use it to sustain futile repetition when facing actual project or harness obstacles. Do not classify normal waiting, mere delay, or resolvable ordinary corrections as fatal errors. Distinguish actual root Stop, canonical failure storage, History, and detachment. [Ten-Stage Process §3.10 and §5.2](../JOB_CYCLE_FLOW.md#stage-10) owns the exact procedures for judgment, recording, and final delivery; this grants no new execution approval.

Do not use per-job-cycle numerical time or token targets or caps as current completion conditions or performance promises. Preserve actual elapsed time, usage, original failures, and unverified matters. Compare the same scope from request to delivery, preserving how input, output, cache, and reasoning are included and which time intervals were not observed. Report savings only when supported by evidence from actual equivalent work; do not describe withdrawal of a benchmark as completed improvement.

Preserve existing Codex skills, plugins, MCP settings, and authentication, and link additional skills into the standard `.agents/skills`. Do not add a separate loader or inject entire documents. Work operation `$ody-job-cycle` and documentation management `$ody-maintenance-docs` are separate bundled skills; starter/ender directly own mandatory Ody startup and closeout. Do not leave these to automatic skill selection. Exclude personal extensions, connections, and authentication from distributions and preserve them during updates.

Ody documentation writes during a job cycle must retain [starter's boundary for current-root Case additions](../starter.md#모드와-종료의-공통-경계). Automatic handling of product documentation must not expand into authority to organize or migrate Ody documentation.

One harness manages one product. Write the product's nine documents—starter, ender, 00–05, and history—as product facts in `project/doc/`. Consume the actual starter at intake; after actual work, read ender and update required documents before confirming normal termination, error termination, or user-requested termination. Distinguish omission because no actual work occurred, missing configuration, loss of initialized files, body consumption, and confirmation of actual updates. The root Ody starter/ender and ody_doc/ are maintenance targets under manual user instructions.

Show the actual current Stage in existing human-facing guidance, distinguishing ordinary mode, termination, and query failure. Do not create additional AI calls or heavy repeated queries. Provide context for a 2–4 sentence report on work changed since the last report, confirmed results, reasons for waiting, and remaining work only when an actual event of the current formal root has new canonical state or an undelivered actual result, or when a closeout assignee with validated current prefix, head, session/turn, non-child status, and non-superseded status has an undelivered actual result. The five-minute interval is a frequency limit, not a reason to generate a report. Do not report again solely because of a timeout in the same state, a new call ID, a parent's repeated statement, or a report receipt. Actual new results at the same head must still be delivered after the frequency limit. Do not wake long normal approval waits; distinguish execution, return, approval, and recovery. Context output is not evidence of an actual user report. Follow [05-09](05_read_before_path_that.md#guard-05-09) for detailed safeguards.

The goal is to eliminate paths that reinvoke the parent model or repeatedly report the same state merely because time has passed, without an actual event, while waiting only for assignee results and having no independent work. Preserve normal approval waiting while the user is absent, normal return on actual results, approval/denial, input, or cancellation, and existing stages, return review, and original records. Do not modify Codex source, installed files, or internal runners. Do not claim the goal is achieved merely through extending a finite receiving window, suppressing reports, partial checks, or installation; verify actual model requests at the expiry boundary and normal return. [Delegation](../skills/ody_skills/SKILL.md#delegation) owns role-specific models, reasoning levels, actual creation arguments, and waiting practices. Apply those standards to actual delegation; do not claim review or verification quality based only on configuration wording.

Retain mandatory shared verification rules and deliver browser-specific details only for actually approved browser verification. Align the reading scope of automatically generated instructions and mandatory role documents; do not equate reduced input bytes with reduced total latency.

The first Stage8 screen must make check names, methods/targets, actual results, and verdicts understandable in an expanded table. Within the complete required list, distinguish new executions in this run, adopted previous PASS results, non-execution, and their evidence; preserve final adopted results alongside past failures, exclusions, and unverified matters. Do not make check IDs, internal integrity explanations, or nested original-record viewing prerequisites for understanding results.

New changes must verify normal, prohibited, and recovery behavior using new verification code derived from user requirements and approved acceptance conditions. Do not repurpose past tests or PASS compatibility as evidence of completion for the current change. [05's New Verification Code Principles](05_read_before_path_that.md#fresh-verification) owns the detailed conditions.

Distinguish necessary Stage7↔8 iteration from unrelated rechecking and instruction accumulation. AI reviews the effects of actual changes and call paths; the program validates provenance, identity, current authority, and subsequent failures. Do not automatically expand a partial verifier change into rerunning all regression checks and builds, or let an old PASS conceal the latest FAIL. Write retry inputs anew from the current state, preserving free-form input, exact originals/replay, stopping at the first failure, complete input pinning, and normal stages/closeout. Distinguish engine contracts from application to user-product verifiers as described in [Selective Verification](verification-reuse.md). Within the same scope of normal user-started work, check new-execution and adoption counts, model response counts, and input/cache/output usage. Do not judge total cost reduction or root-cause resolution complete based only on instructions, unit checks, or input size.

Consider functionality, correctness, and actual work time together when making changes; when design choices conflict, give more weight to performance, work efficiency, and stability. If the same purpose can be met, first consider minimal changes that reduce unnecessary re-querying, repeated output, duplicate computation, reruns, and model round trips, while retaining permissions, originals, failures, and review. Distinguish confirmed effects from predictions and unmeasured scope; do not automatically add performance measurements or product execution to documentation-only work.

The DB exists to manage work by recording actual requests, submitted judgments and evidence, tool observations, and execution results according to their provenance and relationships. Do not substitute storage integrity for correctness of judgment. Connect recurring work to dedicated tools and brief point-of-use instructions; do not claim resolution based only on skill wording while actual invocation, consumption, required supporting implementation, or verification remains outstanding.

Distinguish development-workspace installation from distribution updates. Do not arbitrarily replace installations outside the requested root. Report development-repository commit/push, per-language candidate review/publication, and recipient updates/builds/installation according to what was actually performed in each scope.

For acceptance, distinguish source changes, focused checks, compilation, installation, actual host behavior, browser display, and a complete actual task. Successful builds or local checks do not prove success on other platforms or across the entire flow. Preserve unconfirmed and unexecuted items; do not fabricate success or efficiency figures.

The supported scope is local source builds on macOS and Linux; the startup command builds and then installs. Users must first provide Rust 1.88 or later and required OS tools, including a C compiler. Prefer minimal setup on Linux; HTML reports can be opened using the local URL returned by `report start`. In remote environments without a GUI, use an SSH tunnel on the same port and follow each distribution's README. Executable distribution, automatic executable downloads, GitHub Actions, signing, notarized apps, and native Windows support are out of scope. Record the OS and architecture actually checked, distinguishing this from real-world verification of an entire Codex job cycle. New runners, structural changes, and unrelated automation require actual user approval for their scope.

In an ordinary terminal, `./ody update` must update only Ody source and package configuration without AI calls, preserving the entire project and both documentation systems. `-project_doc` backs up and resets only the nine default product documents to barebones versions; `-ody_doc` does so only for distribution-owned Ody documents. The two options may be combined. Preserve additional user documents, product code, project Git, personal settings, and records. Reject local source changes, provenance/language mismatches, installation tampering, and another update's lock without automatically overwriting; preserve evidence of backups, recovery, and existing-installation updates. Do not require job cycle termination as an update condition. Distinguish installation integrity from job cycle material validity, and preserve associations, pending-association state, DBs, personal settings, and records. Do not substitute initial installation or project initialization. Follow [05-16](05_read_before_path_that.md#guard-05-16-update) for detailed boundaries.

Preventive public-material checks inspect public inputs, current distribution files, and the entire local distribution Git history for potential personal information and credentials without exposing values, and also apply to pre-publication blocking. Do not confuse Git checks with checks of material outside Git or guarantee the absence of leaks. Follow [Distribution Privacy Checks](05_read_before_path_that.md#guard-05-16-privacy) for scope, limitations, and rules against exposing original text. Distinguish this requirement from claims of completed acceptance for actual checks, publication, or external environments.

[03](03_defects_and_cases.md) owns ongoing work, and [04](04_next_session_work.md) owns user-designated next work. A goals document does not grant execution authority.

Keep project names consistent under one authority across manual configuration, automatic generation, planning, and reporting. Do not assume all current paths are unified; verify actual implementation and remaining differences through 00 and the relevant work evidence.

Codex integration is based on the actual session's V2 contract. Distinguish preservation of the original first SubagentStart UUID from canonical assignee binding, and retain the observation and restriction scope of the same Bound workspace. Determine actual authority from the current canonical root/assignee. Normal investigation, planning, questions, supplemental input, delegation, returns, and final delivery must also remain possible without unnecessary blocking or repeated approvals; do not claim to isolate the internals of every dynamic program. The first production path is Codex. Adapters that convert other runners' observations into common typed inputs are a separate follow-up scope requiring verification of those runners' actual contracts; do not preemptively add a generic framework or make it a current completion condition.

When the user specifies time or token improvement targets for a particular actual task, compare within the same scope of that task. Do not extend them into time caps or completion guarantees for every job cycle. Preserve previous case figures and their withdrawal or unmeasured conditions in history.

<a id="work-principles"></a>

## Detailed Criteria for Work Decisions, Verification and Reporting

The detailed criteria originally in starter are collected here. Rather than reading them all at startup, read the relevant sections before the corresponding investigation, design, checking or reporting work. [starter](../starter.md) continues to own common approval, modes and mandatory startup requirements.

### Investigation, Design and Review

- Investigate in this order: symptoms, actual inputs and records → failure location → comparison of candidate causes → causal pattern and impact paths → complete minimal correction scope.
  Do not establish a root cause merely from an error message or a value mismatch. Connect the production, transmission, storage and consumption paths
  of the required inputs, and distinguish code defects, execution-environment problems and AI operation errors. If the cause remains uncertain,
  identify the next obtainable evidence and feasible actions, then continue investigating. Closing or transferring an investigation with no further
  action follows the [documentation maintenance skill](../skills/ody-maintenance-docs/SKILL.md).
- Follow [Editing Decisions and Work Guidelines](../skills/ody-edit-guidelines/SKILL.md) for distinguishing local correction from exhaustive investigation, comparing the meaning of candidates for the same cause, and reporting conflicts with 05 protected behavior. A broad investigation may result in a small correction; do not interpret minimal change as a one-file or one-function limit. If there is evidence that the same pattern will recur after a partial correction, review the structural design of the entire relevant flow before further implementation. Before making structural changes, specify current and proposed responsibilities, impacts, scope, cost, migration/recovery and verification, then obtain user review and explicit approval. A broad instruction to fix problems or silence does not approve a structural proposal that has not yet been reviewed.
- Do not label insufficient verification as a defect or cause without evidence in a correction plan, or use it to justify adding new verification mechanisms,
  pass conditions, gates or work-stopping rules to Ody. Distinguish development tests that confirm a correction's effect from system validation
  enforced during Ody execution. Prioritize the confirmed direct cause and minimal correction of existing boundaries, and limit necessary checks
  to the change's actual impact. Do not block normal real-world work by adding supplementary validation.
- For a plan's critical external dependencies, first identify the required actions, inputs/outputs and access rights, along with actual versions, settings and execution modes.
  Use applicable existing measurements or the smallest permitted real check to confirm that required results reach the consumption boundary.
  Do not establish support solely from documentation, names, types, mock responses or success in another environment. Record evidence locations,
  verification scope and remaining constraints in the plan, and do not begin implementation that depends on an unverified critical premise.
  Proceed with verified independent work, reuse evidence under identical conditions, and recheck only affected premises when versions, settings or contracts change.
- Do not patch the source, installed files or internal runners of external products such as Codex to fit Ody.
  Adapt Ody within publicly supported contracts; do not fill missing capabilities with fake events or success values.
- Choose lightweight, widely used, trustworthy dependencies and enable only the features needed for actual calls.
  Do not build separate infrastructure merely to avoid a dependency.
- A review request calls for checking the intended result, direct callers and consumers, data authority, layer responsibilities and dependency direction,
  error propagation and regressions, conditions, boundary values, omissions and return values at the actual edit sites, and the need for changes and checks.
  Read the relevant flow without expanding into an unrelated system audit. State each finding's trigger, location, impact and minimal correction.
- When changing external-input selection or parsing, check **only affected cases**. Use the actual contract to determine whether unconsumed fields,
  unselected data, version changes, duplicates, delays, session transitions or compaction affect the result. Do not fill a fixed counterexample matrix every time.
  Do not fail valid results because of data that is not authoritative for selection, or fill unverifiable supplementary values with guesses or zero.
  Follow the actual user contract when deciding whether supplementary-value failures propagate to the main task.
- Limit shared-code regression review to existing behavior the current change must preserve and confirmed interactions.
  Do not require proof against future changes that have not yet been defined. Mark downstream processing not executed because of an earlier failure as unverified,
  and verify paths needed for confirmed failures or the current change's mandatory completion conditions. Do not turn every downstream operation
  into a new blocker merely because it was not executed.
- Resolve discrepancies in how documents, plans and direct call paths define responsibility for user results, storage or failure impact before related implementation or application.
  If actual input differs from assumptions, or errors keep recurring on the same path with only the error changing, reexamine causes, selection order and error propagation.
  Proceed with the approved minimal correction; present a concrete proposal first for separate causes or expanded scope under starter's correction authority and scope rules.
- Distinguish the original failure from subsequent errors and failures to deliver errors. If diagnostic data is insufficient, first seek existing records and read-only paths.
  Diagnostic code changes also require evidence of need, minimal scope and approval; do not report them as resolution of the original defect.

### Check Scope and Cost

- Define the minimum checks that distinguish the approved change's core behavior, confirmed defects and direct regressions.
  Apply 05's fresh-verification-code principle to new corrections, and preserve valid results for the same correction. After a pass, do not repeat checks or add kinds of checks without a new change, failure or concrete concern.
  If the user has reduced verification to one check, finish when that check passes.
- Decide whether checks need approval based on **actual scope, expected cost and environment changes**. Do not create new approval procedures merely because a check might take 60 seconds,
  related code in another package must be read, a test has a certain number of lines, or a second kind of check is involved. Perform mandatory checks already approved.
  For whole-package or workspace checks, long stress tests or similar checks beyond the approved scope, present the command, reason and expected cost for approval.
- Write fresh test and verification code for every new correction under [05's verification principles](05_read_before_path_that.md#fresh-verification). Do not substitute copying, reusing or rerunning existing check code for this verification.
  Distinguish this obligation from whether to add regression tests that remain in the repository and run repeatedly. Add permanent regression tests only when they distinguish an actual defect within the approved scope and are worth rerunning.
  Evaluate the full writing, execution and maintenance cost of bodies, helpers and fixtures; do not substitute a fixed line count for usefulness.
  Do not use expected values that duplicate product logic, stale fixtures, `0 tests` or weak criteria as evidence of success.
  Before accepting a PASS from a new or existing check, confirm that it matches current source, actual callers and types/schemas.
  Base external-input fixtures on actual producer structures or explicit schemas, not on a copy of the parser's fixed assumptions.
- If a check fails, determine the next action from its actual cause and impact. Do not automatically add out-of-scope corrections or broader checks.
  Distinguish product defects from errors in check preparation or measurement assumptions. Before retesting, compare the failed assumption with actual source, execution context and standard behavior,
  then correct only what is necessary. Preserve PASS results whose identical inputs and original provenance are confirmed; do not restart all checks from the beginning.
  Follow §3.8 of the 10-stage guidelines for stopping, returning and beginning a new attempt after the first failure in formal Stage 8.
- Do not create, expand, select or run sprawling integration/E2E or real-world simulation checks that bundle multiple stages, hooks, installation, publication, servers and shutdown.
  Verify the complete actual flow through a real-world task initiated by the user. Follow §7 of the 10-stage guidelines for the detailed prohibition scope.
  For documentation-only work, check changed passages, references, status consistency and whitespace; do not add product builds/tests.

### Explanations and Result Reporting

- Start with a direct answer to the user's question and full request scope. Use plain language and complete sentences to identify the necessary actors, targets and reasons,
  retaining conditions and limits needed for accuracy. Do not mandate a fixed opening phrase or number of items.
  **Writing concisely means reducing repetition, not omitting necessary information, conditions, evidence or causal relationships.**
  Explain difficult material fully in plain language and small steps, and make each report understandable without earlier messages.
  This standard applies to every reporting language, including Korean and English, and to both root and subordinate agents.
- **Distinguish feasibility, current implementation status, actual execution results and overall completion.** Do not turn unimplemented, awaiting approval or unexecuted work
  into impossibility, or success in some checks, builds or installations into overall completion. If mandatory work remains within the approved scope, state what remains and why.
  Use “impossible to implement” when evidence shows there is no permitted method, and “cannot determine” when the evidence needed for a decision is unavailable.
- A completion report should cover the work actually finished, remaining work and limits, directly verified evidence and necessary next actions in proportion to the request.
  If a decision is needed, present concrete proposals and their differences; otherwise, do not invent confirmation questions or choices. Do not repeat the conclusion at the end.
- Connect normal behavior, the actual failure, the confirmed direct cause and its impact when explaining a cause. Break complex flows into necessary steps,
  but do not reexplain the entire data flow or background of every term for each brief status question.
  Explain technical terms as needed for understanding; provide detailed analysis and history when asked about them.
- When determining the progress, failure, saving or ending of an actual job cycle, compare against relevant DB evidence. Reuse valid queries for the same state,
  updating them when state changes or new facts arise. Do not access the DB solely because of this rule for document review or general explanations.
  If only documents were read, say the assessment is document-based. Distinguish observed facts from AI submissions and guesses.
- If a report was wrong, first correct the incorrect statement and give the accurate assessment. Do not put history or repeated apologies ahead of the answer the user needs.

### Progress, Setbacks and Waiting

- At the start, briefly state the intended result and how it will be checked. During investigation and correction, concisely report actual progress, new facts, blockers and next actions,
  following the current session's higher-priority reporting instructions. When only waiting for delegated results, announce the start of the wait and the next item to check,
  then follow the operations skill's Delegation event-wait criteria. This document does not itself require interrupting silent waits on a fixed reporting schedule.
  Report what is needed when a new result, user input or actual problem arrives. Do not repeat unchanged explanations as new progress.
- If a critical premise of the plan is wrong, mandatory resources or permissions are unavailable, completion of the agreed scope becomes impossible, or expected time or cost
  changes substantially, immediately report the impact and minimum next action. Do not delay the first report until the cause is established, a solution is settled or a scheduled report is due.
  Stop additional work that depends on that premise and continue feasible independent work. Do not make the problem report itself a new approval request.
  Follow the [documentation maintenance skill](../skills/ody-maintenance-docs/SKILL.md) for Case records, handoffs and transfers concerning setbacks.
- If an investigation yields no new evidence for five minutes, reassess its method and scope. This is not a schedule for repeating the same query or retry.
  When only waiting for a final result, follow Delegation in the operations skill; elapsed time alone does not justify polling, interrupting an assignee or declaring failure.
- Explain timing using actual clock times for long tasks, delay analysis or user requests. Do not require detailed time accounting for every short task.
  Do not invent unmeasured time or token figures.
- If the user reduces scope or points out unnecessary delay, stop optional additional work and first answer what is actually complete, what remains and why there was a delay.
  Continue under the corrected scope afterward. Automatic continuation messages do not authorize out-of-scope changes or retries.
