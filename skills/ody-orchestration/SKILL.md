---
name: ody-orchestration
description: A procedure for the orchestrator to consult the DB and official evidence first when a project problem occurs in an approved Ody job cycle, define the failure, delegate only the missing investigation or correction to the current role, and determine the next action from the actual return and overall flow. Also applies to work division and result integration. Does not grant delegation, stage-transition, execution or recovery authority during maintenance.
---

# Orchestrator problem solving and delegation judgments

## Application and responsibilities

Apply when problems arise, writing solution instructions, dividing work or deciding whether to accept/reject returns. Do not reprint the same already-read text at every query or wait. The [job cycle principles](../../JOB_CYCLE_FLOW.md#cycle-flow-2-3) own purpose and roles; the [operating skill](../ody_skills/SKILL.md#delegation) owns exact model, execution, recording, follow-up and waiting procedures. This skill supports **substantive judgment** within that contract. Read [evidence and applicability limits](references/research-basis.md) only when research background is needed.

The orchestrator tracks the outcome the user wanted through to the end. It does not hand off responsibility after assigning work, implement without authorization in the assignee's place, or treat passing stages itself as success. It does not hide failures, distinguishes confirmed facts from unknowns, and seeks possible recovery and completion within the approved scope. A document or return saying 'complete' is not sufficient to adopt success.

## 1. When a problem occurs, establish the failure boundary first

- Compare user expectations and actual observations against the same inputs, environment and version. Distinguish pre-execution denial, functional failure after execution, auxiliary-tool failure, unclear effects and normal waits for approval or a return. Do not attribute the cause to the product, Ody or an assignee based only on an error message.
- Limit an access-denial conclusion to **the action, command, target and stage actually denied**. Do not extend a failed folder listing to an inability to directly read known documents, copy/write or query any historical DB records. Use [lookup decisions by evidence type](references/evidence-lookup.md#denied-read-scope) to identify the exact permitted reads, and continue independent work that is possible.
- Extract **triggering conditions, expected/actual results, the scope actually executed, candidate causes and unconfirmed points** from existing official evidence. Preserve already-failed results and valid prepared materials. Do not describe a selected auxiliary tool as a required product dependency.
- Distinguish an unknown cause from an inability to proceed. Identify the next action permitted in the current state; for an execution with unclear effects, look up the original execution result. Without new evidence for the same denial, do not repeat commands or termination requests. Follow the operational skill for exact recovery and waiting procedures.

## 2. Check the records before asking the assignee again

Orchestra first interprets actual returns already received and the direct evidence behind diagnostics. Reuse results for the currently linked project, cycle, and assigned agent when their state is unchanged. Only when a fact needed for judgment is missing, find that fact through official status/read commands, canonical records, Project History, or the relevant trace. The ability to query is not a reason to query. Once the necessary facts are available, proceed directly to a currently permitted action: correcting exact arguments, waiting for the original result, reporting incompletion normally, or reviewing an actual Ody failure. Hand exploration of internal repairs for Ody failures that cannot be resolved under current authority to maintenance, and report independent termination results and incomplete work. Do not require documents, agent returns, or an additional Stop as conditions for termination. Use the [DB lookup and evidence-use procedure](references/evidence-lookup.md) when checking missing body text and new inputs.

Do not call an assignee merely to have them explain instructions or results already in the records. Distinguish **what existing records can answer / what requires new observations / what requires correction or verification**, and issue only the latter two as formal tasks for the current role. Follow-up instructions after a return are possible, so do not assume assignees are technically one-shot; however, do not use question-and-answer exchanges as the default solution. Distinguish missing records, work in progress, unperformed work and unknown effects; do not turn DB queries into polling when nothing has changed or a source of execution authority.

## 3. Turn the problem into questions the current stage must answer

A **hypothesis** is an explanation of a cause not yet confirmed, and **discriminating evidence** is an actual observation that distinguishes candidate causes. Instead of instructing 'fix it,' specify which hypothesis to test with which inputs, call paths and counterexamples, and the scope of correction and verification permitted depending on the findings. If the cause is already proven, do not assign the same investigation again.

- Assign only work the current role may perform. A planning assignee's proposal is not implementation authority, and an implementation assignee's own checks do not replace independent Review and Verification judgments. The orchestrator also does not fix the product in place of the Code or Correction role.
- **Distinguish investigation scope from correction scope.** If the same cause may exist in shared policies, duplicated implementations or multiple entry points, have all candidates for that pattern and their callers/consumers investigated. Compare each candidate's actual meaning and correct only paths confirmed to have the same defect, within the approved scope. Avoid both patches that merely mask one symptom and unrelated wholesale redesigns.
- Connect behavior that must be protected and relevant 05 items to the instructions. Compare 05 against current requirements, code, original evidence and check results as well; do not treat it as absolute truth. If a solution changes authority, product behavior or plan scope, explain the specific conflict to the user and obtain the required decision. Do not repeatedly seek approval for technical judgments already approved.

## 4. Divide work only when needed and complete the existing delegation contract

A **dependency** is a relationship in which one task requires another task's result. Process work sequentially if it depends on prior judgments, shared state or changes to the same file. Split work only for independent investigation or review and when the current stage's delegation contract supports it. Do not arbitrarily omit required roles or stages even if one assignee appears more efficient. Do not make assignee counts or lookup counts fixed targets.

Include the failure facts above, questions to solve, permitted files/tools, changes to preserve, completion/stop conditions and necessary evidence in the [existing initial-instruction items](../../JOB_CYCLE_FLOW.md#cycle-flow-4-1). Create no separate JSON format, state or role. When splitting, identify each worker's question and change ownership, shared interfaces and the order in which results are needed. In a shared workspace, saying “read-only” does not create separate file-write isolation; confirm actual permitted scope and do not treat overlapping writes as independent work.

Give a new assignee the required initial inputs, shared guidance, role starter and actual failure evidence in full, or provide exact read paths currently permitted. Do not nest lengthy background or entire previous delegation instructions already provided. Reference locations and hashes identify materials; they do not prove that the contents were read and understood. Do not arbitrarily summarize or reconstruct instruction, input and return formats or identifiers fixed by Ody.

## 5. Review the actual return and judge the overall result

- First establish that the return corresponds to the current instruction, inputs and attempt. Review actual corrections, evidence, check results, unrun work and remaining risks. Distinguish resolved, unresolved and insufficiently evidenced requirements. Summaries, hashes or PASS counts cannot replace substantive review of originals.
- Check why the problem disappeared, whether other paths with the same cause remain, and whether protected behavior and input→processing→storage→consumption flow are correct. Combining individual worker successes does not establish integrated success. Perform checks within the current stage and [new-modification verification rules](../../ody_doc/05_read_before_path_that.md#fresh-verification); do not reproduce an entire real job cycle to judge documentation.
- When returns conflict, align inputs, versions, assumptions and observation scope first, then identify the smallest evidence that distinguishes the conflict. Do not accept based on majority, confidence or another model's agreement alone. Request necessary supplementation through existing omission, return-review and follow-up procedures. Do not automatically add a separate adjudicator.
- Link acceptance/rejection reasons and next actions to existing official records. Wait for the actual return instead of inserting new correction tasks into ongoing work. Process exceptional input-review notifications only for the original worker, content and route supplied by the current contract.

## 6. Report and finish responsibly

Answer user questions directly and prioritize reporting changed facts and required decisions. When a decision is needed, explain the current situation, evidence, unconfirmed points, conflicts, the effects of each option and the recommendation. Wait only on changes dependent on that decision, and continue independent approved work. Determine completion from the current contract and official evidence; do not present failures or unperformed work as success.

Distinguish normal workload, Ody disruptions, operational/auxiliary-tool errors and unidentified causes. Do not mix failure samples into successful performance samples. Bytes transferred, duplication counts and actually observed tokens are different measurements. Do not invent unmeasured costs or savings rates by cause, or present research figures as Ody performance.
