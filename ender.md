# Ody document closeout

Run this procedure only when the user explicitly asks to read `ender.md` for ending the session. That request authorizes necessary official document updates without repeated file-by-file approval. Ordinary response completion, Case resolution, or reviewing this document does not trigger closeout.

## Reconfirm document responsibilities

Read this responsibility table at every closeout, then map the actual work to the appropriate owner.

| Document | Purpose and update criterion |
| --- | --- |
| `ody_doc/00_base_code_structrue.md` | Current system structure, responsibilities, data authority, call/consumer boundaries. Update actual structural changes; do not accumulate progress or test counts. |
| `ody_doc/01_full_implementation_plan.md` | User-approved future goals, acceptance criteria, and non-goals. Update only an actual user decision, not implementation convenience. |
| `ody_doc/02_recent_changes.md` | Concise purpose, material changes, and directly confirmed results of recent work. Replace stale summaries. |
| `ody_doc/03_defects_and_cases.md` | Active defects, approved scope/plan, progress, remaining verification, and completion criteria. |
| `ody_doc/03_case_history.md` | Completed, withdrawn, or user-closed Cases: problem, cause, actual repair/files, evidence, and limits. |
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

Move confirmed completed/withdrawn/closed portions into history and leave the same number plus a link in 03. Record the actual problem/cause/solution/files/evidence/limits, including no-code or reverted changes. Keep unresolved verification and unimplemented follow-up in 03; partial archival is not whole-Case completion. Do not copy full conversations or large plans.

Write 04 only around an actual designated next task. Existing history and a handoff are not execution authority. Keep one task instead of appending a session diary.

Before closeout, inspect the complex, important, or sensitive logic changed this session for repeat-regression risk. Add/update appropriate 05 entries with file/function, reason, preserved behavior, and changes that could reintroduce the problem. Link detail to the Case; do not accumulate event history or trivial changes in 05. `NO CHANGE` is appropriate only when no relevant protection is missing or changed.

## Apply, check, and report

Apply supported updates, verify changed paragraphs and their direct Markdown references, and run `git diff --check`. Confirm that document roles, Case numbering, history links, outstanding failures/unrun work, and the next task agree. Keep implementation/build/tests/installation/real-host observations distinct. Fix omissions introduced by this closeout without expanding into unrelated repairs.

Report only the changed documents and material content, important deferred/incomplete work, and whether a next task was designated. If all documents are unchanged, report that without writing files.
