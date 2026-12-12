---
name: ody-maintenance-docs
description: Maintain Ody documents, cases and references; check public/development-only boundaries and links when editing documentation, and organize case repair order and archival. Routine startup and closeout remain in starter.md and ender.md; excludes product documentation and job-cycle operations.
---

# Managing the Ody maintenance documentation system

Organize maintenance documentation for Ody itself. Per-project product documentation systems and the ten-stage operational skill are separate. Do not use this skill to modify product documentation or start/end a job cycle.

## Distinguishing mandatory procedures from detailed tasks

[starter.md](../../starter.md#documentation-and-startup) directly owns document roles, ownership and mandatory startup procedures; [ender.md](../../ender.md) directly owns mandatory closeout procedures for role reconfirmation, updates, verification and handoff. Perform startup and closeout according to those documents whether or not this skill is selected. Do not create another authoritative copy of those procedures in this skill.

Read [Case repair units and order](references/document-system.md#case-repair-units) when registering, grouping or prioritizing Cases; [Records and archival during work](references/document-system.md#작업-중-기록과-이관) for investigation records, automatic archival and individual-plan integration; and [Document checks](references/document-system.md#문서-확인) for reference maintenance. Apply these during startup and closeout too when the corresponding detailed work is needed.

**When updating document content or adding links/anchors, apply [Public scope and link validation](references/document-system.md#document-audience-and-links).** Do not conclude that a public-edition link is valid merely because the target file exists in the source. Distinguish shared requirements from development-edition-only Case evidence, and check existing classifications, official synchronization validation, and completion receipts. If synchronization fails, fix the cause before validating again; do not repeatedly submit the same input.

Documents under `project/` are out of scope. Do not expand documentation-organization instructions into authority to modify code, build, install or publish remotely. Document updates and archival already authorized by user instructions do not require renewed approval for each file.

Follow the root starter for the current mode's write boundary. During a job cycle, the current orchestrator preserves all existing content in `ody_doc/03_defects_and_cases.md` and only appends Ody harness/job-cycle design problems and observed evidence. Do not modify/delete existing Cases, change their status or reorganize them; write or archive `03_case_history.md`; create/delete separate plans; or update other Ody documents. Perform cleanup and archival in ordinary maintenance after formal disconnection. The automatic archival criteria below also apply within this mode boundary.

## Organizing Cases into repairable units

When defining a Case's replacement behavior and completion criteria, apply them to the original event and check compatibility with the confirmed objective at that time. If correcting an earlier proposal, connect the proposal made then, the evidence for withdrawing it and the behavior to apply now in the existing judgment paragraph.

In Ody maintenance, implement multiple Cases **in numerical order by default, one per session**. Prioritize the scope and order specified by the user. **Design each Case as a suitable workload whose modifications, verification and records can be completed in one session.** After recording all original problems, evidence and requirements, proceed in this order: **group related modification flows/shared verification → assess session workload and independent completion boundaries → finalize priorities and numbering**. Do not directly convert implementation-stage, file or module lists into Case counts. The actual Case body must state the reasons for grouping/separation and the session-completion boundary; do not report reorganization complete merely because the count decreased or titles changed. Follow [Case repair units and ordering](references/document-system.md#case-repair-units) above for detailed judgments and records.

For each Case, state whether code fixes, skill/instruction improvements, or both are needed, and why. Preserve the mapping between original items and final Cases, dependencies, and unverified points. Registration or restructuring is not implementation approval, and completing one Case does not automatically authorize implementing the next. Distinguish document-wide organization from this implementation-unit limit.

## Criteria for not retaining Cases indefinitely

- Move completed items, or nearly completed items awaiting only real-world confirmation, to history with the confirmed results and remaining conditions. Do not keep accumulating individual notice rows or empty plan files for completed items in the current inventory.
- **Automatically archive an unresolved Case without requesting further approval when sufficient user review and at least five substantive agent reviews are confirmed.** Do not create a sixth review or a new reproduction merely to retain a current Case because its cause remains unknown or it lacks real-world verification.
- Confirm review counts from existing conversations, Cases and verification records. Count reviews that compared evidence and made judgments; do not inflate the count by treating repeated output of the same result, simple status queries or repetition of the same check as new reviews. Briefly retain the necessary count and evidence in the existing Case; do not create a separate counter document or monitoring process.
- Judge sufficient user review from repeated review, correction, installation or organization instructions concerning the result. Do not require a fixed approval phrase or extra confirmation. If records are insufficient, do not invent a count; organization may still follow a direct user archival instruction or an investigation-closure criterion where no additional evidence or actionable next step remains. Do not repeat work merely to reach five reviews for this cleanup.
- State the archival status accurately. Use `RESOLVED` for a verified resolution, `CLOSED — investigation closed due to observation limits` when closed for lack of further investigative evidence, and state the condition when only real-world confirmation remains. Do not turn original FAIL/UNRUN, unverified results or uncertain causes into PASS or a confirmed cause.
- Do not carry closed items forward as pending work in 04 or current unresolved items in 05. When an actual recurrence or new evidence changes the judgment and permits concrete action, register the item with the current sequence number under [starter's Case reporting and numbering rules](../../starter.md#case-report-and-numbering) and link its history. When the active inventory is empty, the next is Case1; historical OPEN wording alone does not automatically reopen it.

Keep the completion report brief: currently remaining Cases, archival results and instructions actually changed. Do not repeatedly report historical incidents without evidence establishing their causes as standing unresolved tasks.
