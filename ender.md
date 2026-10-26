# Ody document closeout

When the user explicitly asks to read `ender.md` for closeout, perform this document's mandatory procedure without relying on automatic skill selection. Its purpose is to reconfirm document existence and responsibilities and accurately update the necessary documents from the work actually performed this session.

That request authorizes necessary updates to 00–05 and history, verification and handoff without repeated file-by-file edit instructions or approval of proposed edits. Ordinary work completion, Case resolution, response completion, Stage 10 completion, session restart or review/editing of this document does not trigger closeout.

Preserve current-mode write boundaries. During a job cycle, the current root may only append Ody harness/job cycle design issues and observed evidence to `ody_doc/03_defects_and_cases.md`, preserving existing content. Do not change existing Cases or write history or other Ody documents. Perform broad document closeout and archival only after verified formal detachment in maintenance; closeout instructions do not authorize arbitrary cycle termination or mode switching.

## Reconfirm document responsibilities

At every closeout, verify the listed documents exist and reconfirm their roles, then read the portions relevant to this work. Do not rely only on startup memory or infer missing contents; report necessary missing documents. Read in order 00→01→02→03→history→04→05, limiting history to its index and relevant entries. Check lengths/output limits and avoid reprinting unrelated material.

| Document | Purpose and update criterion |
| --- | --- |
| `ody_doc/00_base_code_structrue.md` | Current system map, layers, authority, core logic, callers/consumers and dependency boundaries. Update when actual structure or confirmed responsibility descriptions change; do not accumulate progress, test counts or installation state. |
| `ody_doc/01_full_implementation_plan.md` | User-confirmed goals, acceptance criteria and common investigation, verification and reporting principles. Update when those confirmed criteria change; keep individual execution status/plans in 03. |
| `ody_doc/02_recent_changes.md` | Concise purpose, material changes, and directly confirmed results of recent work. Replace stale summaries. |
| `ody_doc/03_defects_and_cases.md` | Current Cases with concrete remaining actions, scope, plan and progress; remove archived entries rather than retaining completed-item notices. |
| `ody_doc/03_case_history.md` | Causes, changes, evidence and limits of completed, withdrawn, transferred-pending-verification or investigation-closed Cases. Briefly record relevant archival/change evidence without turning historical judgments into current tasks. |
| `ody_doc/04_next_session_work.md` | One genuinely user-designated next task, its first step and scope; otherwise state that none is designated. |
| `ody_doc/05_read_before_path_that.md` | Selected complex/sensitive behavior that later changes could break. Check for omissions before every closeout; retain protections after Case closure. |

The root owns these updates. Do not duplicate the same explanation or detailed evidence across documents. Move misplaced information to its correct owner instead of updating it in the wrong place.

## Establish actual changes

Review relevant portions in order 00→01→02→03→history→04→05. Include history in the update decision, but read only relevant entries. Reuse previously inspected evidence; do not reread unrelated history. Establish the work's purpose, actual changes, verified results, and remaining work. Check Git state only when it affects the update or handoff.

Decide `UPDATE`, `NO CHANGE`, or `DEFERRED: reason` for each document. Preserve unchanged documents and do not invent activity to fill sections. Defer only the uncertain part while completing supported updates.

Closeout is limited to document updates. Apart from necessary read-only checks, do not start new implementation, builds/tests, retries, installation, runtime execution or delegation. Do not modify, delete, reset or stage existing source, DBs, hook settings or user changes in the name of closeout. Do not commit or push without the user's separate instruction.

## Reconcile responsibilities and evidence

For 00, check actual code, calls, structure and confirmed responsibility boundaries; for 01, check user-confirmed goals, acceptance conditions and common work criteria. Also review each document's role and change scope. Do not change goals for implementation convenience, incomplete implementation or a delegate's proposal. Apply user-requested corrections to responsibility or design explanations even without source changes.

Review 03 and history together to distinguish concrete remaining actions from items ready for transfer. Apply [ody-maintenance-docs](skills/ody-maintenance-docs/SKILL.md) to related Case cleanup, automatic archival and individual-plan consolidation. Handle items directly designated for cleanup or meeting the automatic archival criteria without additional approval; do not accumulate individual completion-notice rows or completed plans in the current list. Distinguish `CLOSED` from resolution-verified `RESOLVED`, and never turn original FAIL/UNRUN or unverified work into PASS.

Organize 04 around the one actually designated next task. If none is designated, state that explicitly; do not automatically promote old handoffs, history or unresolved observations into next tasks.

Before closeout, inspect the complex, important, or sensitive logic changed this session for repeat-regression risk. Add/update appropriate 05 entries with file/function, reason, preserved behavior, and changes that could reintroduce the problem. Link detail to the Case; do not accumulate event history or trivial changes in 05. `NO CHANGE` is appropriate only when no relevant protection is missing or changed.

## Apply, check, and report

Apply supported updates, verify changed paragraphs and their direct Markdown references, and run `git diff --check`. Confirm that document roles, Case numbering, history links, outstanding failures/unrun work, and the next task agree. Keep implementation/build/tests/installation/real-host observations distinct. Fix omissions introduced by this closeout without expanding into unrelated repairs.

Report only the changed documents and material content, important deferred/incomplete work, and whether a next task was designated. If all documents are unchanged, report that without writing files.
