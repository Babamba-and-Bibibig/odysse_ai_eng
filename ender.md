# Ody Bootstrap session closeout guidelines

**Perform this document's mandatory procedure when the user explicitly instructs you to read `ender.md` for closeout.** Do not leave this to automatic skill selection. The purpose is to reconfirm document existence and roles, and accurately update the necessary documents to reflect the work actually performed this session.

That instruction includes authority for necessary updates to 00–05 and history, verification, and handoff, so do not request additional file-by-file edit instructions or approval of proposed edits. Ordinary work completion, Case resolution, response completion, Stage 10 completion, session restart, or review/editing of this document itself does not trigger closeout.

Respect the [write boundaries for the current mode](starter.md#mode-and-exit). During a work cycle, only the current orchestrator may add Ody issues and observed evidence to 03. Editing or transferring existing Cases and all other documentation closeout are handled in maintenance after official termination and disconnection. Do not terminate a cycle or change modes to close out documentation.

## 1. Reconfirm document existence and roles

The orchestrator rechecks document existence and roles against the [document-role table](starter.md#documentation-and-startup). Report the paths and impact of missing material. Apply the [shared reading guidelines](starter.md#shared-agent-guidance) to reuse bodies already checked and inspect only sections relevant to this work.

Compare in the order 00 → 01 → 02 → 03 → Case history → 04 → 05. Consult a history list if one exists, locating only the relevant event by date, number, or anchor. The orchestrator directly incorporates the evidence for changes into the owning document and leaves only necessary references in other documents.



## 2. Evidence of actual changes and update decisions

- Check the purpose, changes, verification results, and necessary unfinished items of the actual work. Check Git branch, HEAD, and status when they affect this update or handoff. Do not use historical figures or plans as current execution results.
- For each document, decide among `UPDATE`, `NO CHANGE`, and `Deferred: reason`. Preserve documents with no actual changes, defer only parts whose evidence is unclear, and continue confirmed updates. Do not invent unperformed work or verification to fill content.
- Do not change goals for implementation convenience or an assignee's suggestion. Incorporate user-requested corrections to role or design explanations even when no source code changes.

Closeout is limited to document updates. Apart from necessary read-only checks, do not start new implementation, builds/tests, retries, installation, runtime execution, or delegation. Do not modify, delete, reset, or stage existing source, DBs, hook settings, or user changes in the name of closeout. Do not commit or push without separate user instructions.

## 3. Mandatory checks for Cases, handoff, and protection entries

Review 03 and history together to distinguish concrete remaining actions from items ready for transfer. Apply the [documentation management skill](skills/ody-maintenance-docs/SKILL.md) to related Case cleanup, automatic transfer, and individual-plan consolidation. Handle items the user has designated for cleanup or that meet the automatic transfer criteria without additional approval; do not accumulate individual completion-notice rows or completed plans in the current list. Distinguish `CLOSED` from resolution-verified `RESOLVED`, and never turn original FAIL/UNRUN or unverified work into PASS.

Organize 04 around the one actually designated next task. If none is designated, state that explicitly; do not automatically promote old handoffs, history, or unconfirmed incidents into next tasks.

**Immediately before closeout, check for and address missing 05 protection entries for complex, critical, or sensitive logic from this session.** Briefly record files/functions, changes, purposes and reasons, behavior that must be preserved together, and changes likely to reintroduce the problem. Do not accumulate trivial changes, complete change lists, unsupported future concerns, or incident history. Retain valid protections after Case closure and link detailed evidence to history. Use `NO CHANGE` only when nothing relevant applies or has changed.

## 4. Apply, verify, and hand off

After applying the items classified as `UPDATE` to the actual documents, check the following.

- Does the content fit each document's role, with no contradictory states across 02, current Cases, history, and 04?

- Do the necessary protections in 05 remain, and do numbers, anchors, and plan links remain connected before and after transfer?
- Are implementation, compilation, verification, installation, and live observation distinguished, without describing unconfirmed results as complete?
- Have documentation organization, actual work-cycle termination, and report provision remained distinct, without reviving a finished investigation as the next execution?
- Have changed paragraphs, references, tracking status, links, and whitespace been checked under the [document-check procedure](skills/ody-maintenance-docs/references/document-system.md#문서-확인)?


Correct only omissions and contradictions in this update. Briefly report the documents changed, key content, actual remaining actions, and whether a next task has been designated. If everything is unchanged, do not write any files.
