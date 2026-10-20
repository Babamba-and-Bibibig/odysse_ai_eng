# Ody document closeout

When the user explicitly asks to read `ender.md` for session closeout, perform this mandatory procedure without relying on automatic skill selection. That request authorizes necessary document updates, verification and handoff without repeated file-by-file approval. Ordinary response completion, Case resolution, Stage 10 completion, restart or review/editing of this document does not trigger closeout.

Preserve current-mode write boundaries. During a job cycle, the current root may only append Ody harness/job cycle design issues and observed evidence to `ody_doc/03_defects_and_cases.md`, preserving existing content. Do not change existing Cases or write history or other Ody documents. Perform broad document closeout and archival only after verified formal detachment in maintenance; closeout instructions do not authorize arbitrary cycle termination or mode switching.

## Reconfirm document responsibilities

At every closeout, verify the listed documents exist and reconfirm their roles, then read the portions relevant to this work. Do not rely only on startup memory or infer missing contents; report necessary missing documents. Read in order 00→01→02→03→history→04→05, limiting history to its index and relevant entries. Check lengths/output limits and avoid reprinting unrelated material.

| Document | Purpose and update criterion |
| --- | --- |
| `ody_doc/00_base_code_structrue.md` | Current system structure, responsibilities, data authority, call/consumer boundaries. Update actual structural changes; do not accumulate progress or test counts. |
| `ody_doc/01_full_implementation_plan.md` | User-approved future goals, acceptance criteria, and non-goals. Update only an actual user decision, not implementation convenience. |
| `ody_doc/02_recent_changes.md` | Concise purpose, material changes, and directly confirmed results of recent work. Replace stale summaries. |
| `ody_doc/03_defects_and_cases.md` | Current Cases with concrete remaining actions, scope, plan and progress; remove archived entries rather than retaining completed-item notices. |
| `ody_doc/03_case_history.md` | Completed, withdrawn, acceptance-pending or investigation-closed Cases: actual changes, evidence, causes or observation limits, and archival reasons. |
| `ody_doc/04_next_session_work.md` | One genuinely user-designated next task, its first step and scope; otherwise state that none is designated. |
| `ody_doc/05_read_before_path_that.md` | Selected complex/sensitive behavior that later changes could break. Check for omissions before every closeout; retain protections after Case closure. |

The root owns these updates. Do not duplicate the same explanation or detailed evidence across documents. Move misplaced information to its correct owner instead of updating it in the wrong place.

## Establish actual changes

Review relevant portions in order 00→01→02→03→history→04→05. Include history in the update decision, but read only relevant entries. Reuse previously inspected evidence; do not reread unrelated history. Establish the work's purpose, actual changes, verified results, and remaining work. Check Git state only when it affects the update or handoff.

Decide `UPDATE`, `NO CHANGE`, or `DEFERRED: reason` for each document. Preserve unchanged documents and do not invent activity to fill sections. Defer only the uncertain part while completing supported updates.

Closeout permits needed read-only checks, not new implementation, build/tests, retry, installation, runtime execution, delegation, DB changes, or cleanup of user files. Do not stage, commit, or push without the user's separate instruction.

## Reconcile responsibilities and evidence

For 00 and 01, independently verify both the factual change and the document's role. Structure must match source/direct callers and approved boundaries; goals must match the actual user decision. Do not mix current status into goals or progress into architecture. A user-requested correction to design explanations can require a document update even without a code change.

Consider 03 and history together. Do not manufacture a new Case for closeout, attach unrelated work to an existing Case, renumber records, or reopen a user-closed Case. Distinguish `CLOSED` from verified `RESOLVED`; neither transforms unverified work into PASS.

Apply [ody-maintenance-docs](skills/ody-maintenance-docs/SKILL.md) to Case cleanup, automatic archival and plan consolidation within the current mode. Keep 03 for concrete remaining actions, not completed-item notices or indefinitely unresolved investigations. Archive completed/near-complete items with actual results and remaining acceptance conditions. A sufficiently user-reviewed unresolved Case with at least five evidenced substantive agent reviews is archived without another approval; never manufacture reviews to reach that count. Preserve original FAIL/UNRUN, unknown causes and unverified conditions. Distinguish verified `RESOLVED`, investigation-closed `CLOSED` and pending real-host acceptance. Integrate essential facts and references into history, remove archived active entries and consolidated plans, and repair numbering/anchors/links without copying full conversations or large plans. Do not move a closed investigation into 04 or a current-issue list in 05.

Write 04 only around an actual designated next task. Existing history and a handoff are not execution authority. Keep one task instead of appending a session diary.

Before closeout, inspect the complex, important, or sensitive logic changed this session for repeat-regression risk. Add/update appropriate 05 entries with file/function, reason, preserved behavior, and changes that could reintroduce the problem. Link detail to the Case; do not accumulate event history or trivial changes in 05. `NO CHANGE` is appropriate only when no relevant protection is missing or changed.

## Apply, check, and report

Apply supported updates, verify changed paragraphs and their direct Markdown references, and run `git diff --check`. Confirm that document roles, Case numbering, history links, outstanding failures/unrun work, and the next task agree. Keep implementation/build/tests/installation/real-host observations distinct. Fix omissions introduced by this closeout without expanding into unrelated repairs.

Report only the changed documents and material content, important deferred/incomplete work, and whether a next task was designated. If all documents are unchanged, report that without writing files.
