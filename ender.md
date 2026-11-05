# Ody Bootstrap session closeout guidelines

**Perform this document's mandatory procedure when the user explicitly instructs you to read `ender.md` for closeout.** Do not leave this to automatic skill selection. The purpose is to reconfirm document existence and roles, and accurately update the necessary documents to reflect the work actually performed this session.

That instruction includes authority for necessary updates to 00–05 and history, verification, and handoff, so do not request additional file-by-file edit instructions or approval of proposed edits. Ordinary work completion, Case resolution, response completion, Stage 10 completion, session restart, or review/editing of this document itself does not trigger closeout.

**Preserve the current mode's write boundaries.** During a job cycle, Ody documents may be read, and the current orchestrator may only append Ody harness/job cycle design issues to `ody_doc/03_defects_and_cases.md`, preserving its existing content. Modifying, deleting, or changing the status of existing Cases, and writing to `ody_doc/03_case_history.md`, are not permitted. Closeout of other Ody documents and Case transfers take place in normal maintenance only after formal cycle termination and detachment have been verified. Do not expand this document's update authority into a job cycle write exception, or arbitrarily terminate or switch a cycle to perform document closeout.

## 1. Reconfirm document existence and roles

**At every closeout, reconfirm that the documents below exist and verify their roles. Do not update them based only on memory from the beginning of the session.** After confirming their roles, actually read each document's portions relevant to this work. Do not infer the contents of missing documents; report necessary omissions.

| Document | Purpose and role | Update criterion |
| --- | --- | --- |
| [00](ody_doc/00_base_code_structrue.md) | Current system map, layers, authority, core logic, callers/consumers, and dependency boundaries | Update when actual structure or confirmed responsibility descriptions change. Do not accumulate progress history, check counts, or installation state. |
| [01](ody_doc/01_full_implementation_plan.md) | Confirmed goals, acceptance conditions, and common criteria for work judgments, verification, and reporting | Update when user decisions change goals, acceptance conditions, or common criteria. Keep individual work status and unapproved designs distinct from 03. |
| [02](ody_doc/02_recent_changes.md) | Purpose of recent modifications, material changes, and directly confirmed results | Briefly record the latest work's results and remove stale summaries. |
| [03](ody_doc/03_defects_and_cases.md) | Current Cases, plans, and progress with concrete next actions remaining | Update actual remaining actions and remove closed items. Do not retain items indefinitely merely because they are unconfirmed. |
| [Case history](ody_doc/03_case_history.md) | Causes, changes, evidence, and limits of completed, withdrawn, transferred-pending-verification, or investigation-closed Cases | Briefly record the transfer/change basis for relevant items from this work. Do not turn historical judgments into current tasks. |
| [04](ody_doc/04_next_session_work.md) | Purpose, starting point, and permitted scope of the actually designated next task | Organize around one next task. If none is designated, state that explicitly. |
| [05](ody_doc/05_read_before_path_that.md) | Core logic, reasons, and protected behavior that later changes could break or reintroduce problems in | Inspect this session's complex, important, or sensitive logic and record core changes/issues with concrete regression risks. |

Check roles and relevant portions in the order 00→01→02→03→history→04→05. For history, read only the index and entries relevant to this work; do not add all historical detail to mandatory reading. Check lengths and output limits first, split reads accordingly, and do not repeatedly print unrelated material already read. Do not duplicate the same detailed explanation across documents. The root directly updates 00–05 and history.



## 2. Evidence of actual changes and update decisions

- Establish the actual work's purpose, changes, verification results, and necessary unfinished work. Check the Git branch, HEAD, and status when they affect this update or handoff. Do not present historical figures or plans as current execution results.
- Decide `UPDATE`, `NO CHANGE`, or `DEFERRED: reason` for each document. Preserve documents with no actual changes, defer only parts with unclear evidence, and continue supported updates. Do not invent work or verification that was not performed merely to fill sections.
- Check 00 against actual code, calls, structure, and confirmed responsibility boundaries, and 01 against user-confirmed goals, acceptance conditions, and shared work criteria. Also review each document's role and change scope. Do not change goals for implementation convenience, incomplete implementation, or an assignee's proposal. Apply user-requested corrections to role or design explanations even without source changes.

Closeout is limited to document updates. Apart from necessary read-only checks, do not start new implementation, builds/tests, retries, installation, runtime execution, or delegation. Do not modify, delete, reset, or stage existing source, DBs, hook settings, or user changes in the name of closeout. Do not commit or push without separate user instructions.

## 3. Mandatory checks for Cases, handoff, and protection entries

Review 03 and history together to distinguish concrete remaining actions from items ready for transfer. Apply the [documentation management skill](skills/ody-maintenance-docs/SKILL.md) to related Case cleanup, automatic transfer, and individual-plan consolidation. Handle items the user has designated for cleanup or that meet the automatic transfer criteria without additional approval; do not accumulate individual completion-notice rows or completed plans in the current list. Distinguish `CLOSED` from resolution-verified `RESOLVED`, and never turn original FAIL/UNRUN or unverified work into PASS.

Organize 04 around the one actually designated next task. If none is designated, state that explicitly; do not automatically promote old handoffs, history, or unconfirmed incidents into next tasks.

**Immediately before closeout, check for and address missing 05 protection entries for complex, critical, or sensitive logic from this session.** Briefly record files/functions, changes, purposes and reasons, behavior that must be preserved together, and changes likely to reintroduce the problem. Do not accumulate trivial changes, complete change lists, unsupported future concerns, or incident history. Retain valid protections after Case closure and link detailed evidence to history. Use `NO CHANGE` only when nothing relevant applies or has changed.

## 4. Apply, verify, and hand off

After applying the items classified as `UPDATE` to the actual documents, check the following.

- Does the content fit each document's role, with no contradictory states across 02, current Cases, history, and 04?

- Are necessary protections retained in 05, with numbering, anchors, and plan links connected before and after transfer?
- Are implementation, compilation, checks, installation, and live observations distinguished, without presenting unverified results as complete?
- Have document cleanup and actual job-cycle termination/report delivery been kept distinct, without reviving a completed investigation as the next execution task?
- Are changed paragraphs, directly linked references, local links/anchors, and `git diff --check` correct?

For documentation-only changes, finish with checks of paragraphs, links, the diff, and whitespace. Correct omissions and contradictions introduced by this update without expanding into unrelated existing problems. Finally, briefly report the changed documents and material content, actual remaining actions, and whether a next task was designated. If everything is unchanged, do not write files.
