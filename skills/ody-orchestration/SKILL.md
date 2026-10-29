---
name: ody-orchestration
description: When project problems arise in an authorized Ody job cycle, the orchestrator first queries DB and official evidence to frame the failure, delegates only missing investigation/correction to the current role, and judges next actions from actual returns and the complete flow. Also applies to task division and result integration. Grants no maintenance delegation, stage changes, execution or recovery authority.
---

# Orchestrator problem solving and delegation judgments

## Application and responsibility

Apply when problems arise, writing solution instructions, dividing work or deciding whether to accept/reject returns. Do not reprint the same already-read text at every query or wait. The [job cycle principles](../../JOB_CYCLE_FLOW.md#cycle-flow-2-3) own purpose and roles; the [operating skill](../ody_skills/SKILL.md#delegation) owns exact model, execution, recording, follow-up and waiting procedures. This skill supports **substantive judgment** within that contract. Read [evidence and applicability limits](references/research-basis.md) only when research background is needed.

The orchestrator follows the user's intended outcome through completion. Delegation does not transfer responsibility, authorize implementing in a worker's place, or make stage progression itself success. Do not hide failures; distinguish established facts from unknowns and seek permitted recovery and completion within approved scope. A document or return saying “complete” alone does not justify accepting success.

## 1. Establish the failure boundary first

- Compare user expectations and actual observations using the same inputs, environment and version. Distinguish pre-execution rejection, post-execution functional failure, helper failure, uncertain effects and normal approval/return waits. An error message alone cannot identify the product, Ody or a worker as the cause.
- Extract **trigger conditions, expected/actual results, actual execution scope, candidate causes and unknowns** from existing official evidence. Preserve failed results and usable preparation. Do not describe a chosen helper as a required product dependency.
- Distinguish an unknown cause from inability to progress. Identify permitted next actions in the current state; query the original result for uncertain-effect execution. Without new evidence for the same denial, do not repeat commands or termination requests. Follow the operating skill for exact recovery and waiting procedures.

## 2. Check records before asking the worker again

The orchestrator queries and interprets the DB and official records needed for problem solving itself. Establish the currently connected project, cycle and worker, reusing already-available results for the same state. Retrieve only missing items through official status/read commands, canonical records, Project History and the relevant trace. If direct SQL is necessary, query only needed columns/rows under the existing read-only contract. Use the [DB query and evidence procedure](references/evidence-lookup.md) when choosing query locations, inspecting bodies or incorporating new inputs.

Do not call a worker merely to re-explain instructions/results already in records. Distinguish **questions existing records answer / questions needing new observations / work needing correction or verification**, and assign only the latter two as formal tasks for the current role. Formal follow-up after return is possible, so do not assume workers are technically one-shot; nevertheless, question round trips are not the default solution. Distinguish missing records, ongoing work, unrun work and unknown effects. Do not turn DB reads into unchanged-state polling or a source of execution authority.

## 3. Formulate the question the current stage must answer

A **hypothesis** is an unconfirmed causal explanation; **discriminating evidence** is an actual observation distinguishing candidate causes. Instead of merely saying “fix it,” specify which hypothesis to examine with which input, call path and counterexample, and the correction/verification scope permitted for each finding. Do not repeat investigation when the cause is already established.

- Assign only work the current role may perform. A planner's proposal is not implementation authority; an implementer's self-check does not replace independent Review or Verification judgments. The orchestrator also must not modify the product in place of Code or Correction.
- **Separate investigation scope from correction scope.** If a shared policy, duplicated implementation or multiple entry points may share a cause, require exhaustive investigation of that pattern's candidates, callers and consumers. Compare actual meanings and correct only paths confirmed to contain the same defect within approved scope. Avoid both symptom-only patches and unrelated wholesale redesign.
- Link protected behavior and relevant 05 entries in the instruction. Compare 05 itself with current requirements, code, original evidence and check results rather than treating it as absolute truth. If a solution changes authority, product behavior or plan scope, concretely report the conflict and obtain necessary user decisions. Do not repeatedly seek approval for already-approved technical judgments.

## 4. Divide work only when necessary and fill the existing delegation contract

A **dependency** means one task needs another task's result. Handle tasks sequentially when they depend on earlier judgments, shared state or changes to the same files. Split only independent investigation/review supported by the current stage's delegation contract. Do not omit required roles/stages merely because one worker seems more efficient. Worker counts and query counts are not fixed targets.

Include the failure facts above, questions to solve, permitted files/tools, changes to preserve, completion/stop conditions and necessary evidence in the [existing initial-instruction items](../../JOB_CYCLE_FLOW.md#cycle-flow-4-1). Create no separate JSON format, state or role. When splitting, identify each worker's question and change ownership, shared interfaces and the order in which results are needed. In a shared workspace, saying “read-only” does not create separate file-write isolation; confirm actual permitted scope and do not treat overlapping writes as independent work.

Provide new workers with complete required initial inputs, shared guidance, their role starter and actual failure evidence, or exact currently permitted read paths. Do not nest long background or entire earlier delegation texts already delivered. Reference locations and hashes identify material; they do not prove reading or understanding. Do not arbitrarily summarize or reconstruct Ody's fixed instruction/input/return formats or identifiers.

## 5. Review actual returns and judge the complete result

- First establish that the return corresponds to the current instruction, inputs and attempt. Review actual corrections, evidence, check results, unrun work and remaining risks. Distinguish resolved, unresolved and insufficiently evidenced requirements. Summaries, hashes or PASS counts cannot replace substantive review of originals.
- Check why the problem disappeared, whether other paths with the same cause remain, and whether protected behavior and input→processing→storage→consumption flow are correct. Combining individual worker successes does not establish integrated success. Perform checks within the current stage and [new-modification verification rules](../../ody_doc/05_read_before_path_that.md#fresh-verification); do not reproduce an entire real job cycle to judge documentation.
- When returns conflict, align inputs, versions, assumptions and observation scope first, then identify the smallest evidence that distinguishes the conflict. Do not accept based on majority, confidence or another model's agreement alone. Request necessary supplementation through existing omission, return-review and follow-up procedures. Do not automatically add a separate adjudicator.
- Link acceptance/rejection reasons and next actions to existing official records. Wait for the actual return instead of inserting new correction tasks into ongoing work. Process exceptional input-review notifications only for the original worker, content and route supplied by the current contract.

## 6. Report and finish responsibly

Answer user questions directly, prioritizing changed facts and necessary decisions. When a decision is needed, explain the current situation, evidence, unknowns, conflict, effects of each option and recommendation. Wait only on dependent changes and continue independent approved work. Judge termination through the current contract and official evidence; do not portray failed/unrun work as success.

Distinguish normal workload, Ody disruptions, operational/helper errors and unconfirmed causes. Do not mix failed samples into successful-performance samples. Delivered bytes, duplication counts and actually observed tokens are different measurements. Do not invent unmeasured cause-specific costs or savings rates, or transfer research figures into Ody performance claims.
