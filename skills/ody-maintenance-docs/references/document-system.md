# Detailed Ody maintenance document cleanup

Follow [starter.md](../../../starter.md#documentation-and-startup) for document roles, ownership, reading and required pre-edit checks, and [ender.md](../../../ender.md) for mandatory closeout updates, verification and handoff. This reference supplies details for Case cleanup and reference repair.

## Work records and archival

Before changing code, hooks, execution settings, schemas, build/installation scripts or tests, register the actual symptom, expected/actual behavior, cause evidence and uncertainty, edit location/purpose/scope/preserved behavior, caller/consumer/storage impact, sequence, focused verification and completion criteria in the relevant Case in 03. Prefer a related Case in the current active list; a title or verbal mention is not a plan. Follow [starter's Case rules](../../../starter.md#case-report-and-numbering) for historical links, numbering and reporting scope. Do not repeatedly approve already authorized work or treat investigation/planning as new implementation authority. Delegation includes the Case, plan, approved scope and formal Stage.

Keep the whole Case in 03 when practical. During a job cycle, preserve existing Case content and add only Ody issues/observed evidence; do not edit/delete/change Case status, write/archive history or create/edit separate plans. In maintenance, reuse one existing root `Case_<번호>_plan.md` when detail is needed; explain the reason and exact path before a new separate file. Assign the next number from the current active list; restart at Case1 when all entries have been archived and the list is empty. Preserve historical numbers, dates and anchors, and do not arbitrarily renumber active Cases. Before execution, reconcile links, Case, scope and actual code, including missing files, numbering mismatches and scope conflicts.

Keep incident/evidence in the Case, common execution judgment in starter/JOB_CYCLE_FLOW, repeated operational techniques in the relevant operating skill and document-management criteria here. If the current mode prohibits an update, record its exact unapplied target and proposed correction in an allowed document and report it. Documentation alone does not prove skill consumption or prevented live recurrence.

For an actual blocker, preserve purpose, stop point, sequence, current state, exact identities, minimal original text, retained materials, unknown effects, attempted recovery/results, facts/assumptions/unknowns, agent mistakes, candidate repair, reproduction and completion criteria. Identify unreadable materials and why. Later success or user termination never erases earlier failures. Apply [the skill's criteria](../SKILL.md) for active retention/archival; 04 contains only an actual user-designated next task.

For archival, briefly integrate symptoms, cause or observation limits, actual changed files, verification and closure reason into history. Link necessary evidence without copying conversations, large plans or logs. Remove the active entry, reconcile relevant 02/04 and retain only valid protections in 05. Delete a separate plan after integrating its essentials; move necessary numbering/anchors and repair references. Preserve historical OPEN/FAIL/UNRUN as past facts, not current execution tasks.

## Document checks

Use `git -C <BootstrapRoot>` and exact files after `--`. For whitespace append `diff --check -- <document>`; for bodies use `diff --no-ext-diff --no-textconv -- <document>`. Read exact absolute paths without applying the product shell prefix.

Compare changed passages, direct references, local links/anchors and old links to deleted plans. Reconcile 02, active Cases, history and 04; retain 05 protections without managing the same closed incident repeatedly. Fix omissions introduced here without unrelated baseline repairs.

Documentation-only work ends with passage, reference, diff and whitespace checks; add no product build/test/server/full-app checks. Distinguish implementation, compilation, verification, installation and real-host observation. Document/skill cleanup is not actual recovery, a host UI repair or job cycle termination.
