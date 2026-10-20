---
name: ody-maintenance-docs
description: Organize Ody maintenance Cases and documents, including records, automatic archival, plan consolidation and reference repair. Mandatory startup and closeout remain in starter.md and ender.md; excludes product documentation and ten-stage operation.
---

# Ody maintenance document management

Organize Ody's own maintenance documents. Product documentation and ten-stage operation are separate. This skill neither modifies the product nor starts or terminates a job cycle.

## Mandatory procedures and detailed work

[starter.md](../../starter.md#documentation-and-startup) directly owns document roles, ownership and mandatory startup; [ender.md](../../ender.md) owns mandatory closeout role checks, updates, verification and handoff. Follow them regardless of automatic skill selection; do not create duplicate authoritative procedures here.

Read [work records and archival](references/document-system.md#work-records-and-archival) for Case recording, investigation cleanup, automatic archival and plan consolidation, and [document checks](references/document-system.md#document-checks) for reference repair. Apply these details during startup/closeout when needed.

Documents under `project/` are excluded. A cleanup instruction grants no code, build, installation or remote-publication authority. Do not repeatedly request file-by-file approval for already authorized document updates or archival.

Follow root starter's mode boundary. During a job cycle, only the current root may add Ody harness/job cycle design issues and observed evidence to `ody_doc/03_defects_and_cases.md`, preserving existing content. Do not edit/delete/change status/clean up existing Cases, write or archive history, create/delete separate plans or update other Ody documents. Perform cleanup, archival and the automatic criteria below only after formal release in maintenance.

## Avoid indefinite active retention

- Archive completed or nearly completed items with only real-host acceptance remaining, preserving actual results and remaining conditions. Do not accumulate completed-item notices or empty plans in the active list.
- Automatically archive an unresolved Case without additional approval when sufficient user review and at least five substantive agent reviews are evidenced. Unidentified causes or unverified live behavior alone do not justify manufacturing a sixth review or new reproduction to keep it active.
- Count reviews that actually compared evidence and judged it in existing conversations, Cases or verification records. Reprinting, status reads and repeated identical checks are not separate substantive reviews. Record needed counts/evidence briefly in the existing Case, not a separate counter or observer.
- Judge sufficient user review from repeated review, correction, installation or cleanup instructions concerning the result; require no fixed approval phrase or extra confirmation. Never invent a missing review count. A direct archival instruction or investigation closure with no further evidence/actionable next step can also justify cleanup. Do not perform work merely to reach five reviews.
- Use accurate status: verified repair is `RESOLVED`; investigation closed at observation limits is `CLOSED — investigation closed at observation limits`; pending live acceptance names its conditions. Never convert original FAIL/UNRUN, unverified work or unknown causes into PASS or a confirmed cause.
- Do not carry closed items into 04's pending work or 05's current-issue list. When actual recurrence or new evidence changing the judgment enables concrete action, register the issue under the current sequence and link its history according to [starter's Case reporting and numbering rules](../../starter.md#case-report-and-numbering). If the active list is empty, the next number is Case1. Historical OPEN text alone does not restart work.

Report current remaining Cases, archival results and actual instruction changes briefly. Do not revive unsupported historical causes as permanent unresolved tasks.
