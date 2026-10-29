---
name: ody-edit-guidelines
description: During Ody defect investigation, correction planning, implementation and review, distinguish local corrections from exhaustive investigation of causal patterns, and compare 05's protected behavior, the complete flow and approved scope. Immediately report uncertainty about correction scope or conflicts with existing behavior and obtain necessary decisions. Do not automatically apply exhaustive investigation to simple wording or formatting changes.
---

# Change judgment and work guidelines

## When to apply and governing criteria

- Read and apply this guide when starting defect investigation, correction planning, implementation or review. Reapply the judgments below for each correction unit, without reprinting the same text already in context every time. Reread necessary text after a new session, context loss or a guidance change.
- **A minimal correction is the smallest change that fully resolves confirmed causes while preserving required existing behavior.** It does not mean leaving the same defect in other paths to minimize file or line counts. Decide investigation scope and change scope separately.
- Follow [starter's authority and scope](../../starter.md), [01's work principles](../../ody_doc/01_full_implementation_plan.md#work-principles), the current Case and user instructions. Do not expand investigation-only approval into implementation. This skill itself creates neither approval/delegation authority nor new execution barriers.

## Distinguish local corrections from exhaustive investigation

Before editing, separate symptoms, actual inputs/execution facts, expected behavior, failure boundaries and candidate causes. Describe the causal pattern as **which judgment, transformation, storage or delivery goes wrong under which conditions**, not as a particular error string or filename. Label an unconfirmed cause as a candidate and obtain evidence that distinguishes it.

| Available evidence | Investigation and correction scope |
| --- | --- |
| An error concerns one datum, branch or setting, and the related caller/consumer paths plus a minimal search for the same pattern confirm no other impact | Finish with a local correction and necessary regression checks. Reuse available evidence without adding unrelated whole-code reading or cleanup. |
| The same cause may apply, or actually recurs, in shared functions, policies, duplicated implementations, multiple entry points or state/platform branches | Find candidates for that pattern throughout the repository and exhaustively trace actual contracts and call flows. Include every path confirmed to contain the same defect in the correction scope. |
| Candidates share syntax or names but differ in input purpose, authority, state or side effects | Compare each candidate's meaning. Do not bulk-change places without evidence of the same defect; record why they remain unchanged. |
| Evidence is insufficient, or two corrections differently affect protected behavior, compatibility, authority or performance | Continue obtaining available evidence. Immediately report points requiring a user-intent or permitted-scope decision, and hold only that change until the decision. |

Do not choose the first row merely because the change looks simple or reproduction succeeded in one place. Expand to exhaustive investigation if another occurrence or shared cause emerges. If that investigation finds only one defective location, only that location needs correction.

## Find every relevant pattern and compare meanings

1. **Declare the search scope.** Identify the current Case's target functionality without using the discovery location as its boundary. Use `rg --files` and searches for symbols, errors, input/output fields and equivalent processing to find related candidates throughout the repository. Also check sources excluded by default searches, configuration, scripts, templates, indirect calls and registration paths. Trace generated outputs and distribution copies to their canonical sources and generation paths. Record excluded areas and why they remain unchecked; do not claim exhaustive coverage of inaccessible scope.
2. **Expand from string searches to actual flows.** Connect input production → interpretation/normalization → policy/authority judgment → execution → storage/query → return/user guidance. Compare all affected direct/indirect callers and consumers, alternative entry points, synchronous/asynchronous paths, and normal/error/retry/recovery paths. Where language, host or installation-environment branches exist, identify their common contract and differences. Do not exclude semantically equivalent implementations merely because keywords do not match.
3. **Verify 05 itself.** Read the registration criteria, inventory and relevant entries in [05's protected behavior](../../ody_doc/05_read_before_path_that.md), recognizing that historical records may contain errors, omissions or outdated judgments. Cross-check current user requirements, actual code/call flows, original evidence and necessary execution/check results. Matching documentation and code may both be wrong. Separately judge the protective purpose's validity, implementation constraints' suitability and post-change impact. Do not treat 05 as an absolute rule overriding current user requirements. If an error is confirmed, record evidence, impact and replacement behavior, align the item and necessary implementation within approved scope, and immediately report unresolved conflicts using the procedure below.
4. **Judge each candidate.** Classify it as `same cause confirmed / retained because meaning differs / additional evidence needed`. Briefly record location/call path, evidence, related 05 entries, correction/retention/hold judgment and necessary checks in the current Case. Group many equivalent candidates by path list and shared evidence, recording exceptions individually. Do not create a separate large report or duplicate originals.
5. **Close the actual investigation scope.** Connect discovered entry points, callers and consumers with each candidate's judgment and check unresolved paths. Do not declare exhaustive investigation complete while unresolved candidates remain. Distinguish executing infinite combinations of every language and environment from exhaustively investigating this cause's applicable paths in maintained source.

## Immediately report ambiguities and obtain decisions

- Do not wait until the final report when new evidence changes correction scope or protected behavior. Briefly and concretely explain **current situation/confirmed evidence / unknowns / conflicting requirements or 05 entries / before-and-after behavior, risks and costs of each option / recommendation and required user decision**. Use a question tool when available; do not repeatedly ask for an identical decision already approved.
- Investigate facts that code can determine first. Report straightforward uncertainty that further investigation can soon resolve as progress and continue. When user intent, approval boundaries or a choice between incompatible behaviors is needed, wait only on changes dependent on that decision and continue independent approved work. Silence is not consent.
- Multiple file changes needed to fully correct one Case's cause may remain within one Case. If separate causes, another Case or feature expansion are necessary, report the evidence and prerequisite dependencies. Do not arbitrarily skip numbering order or pack multiple complex Cases into one session. Nor should you defer decisions by repeating only queries and explanations.

## Correction, verification and completion judgments

- Resolve every confirmed occurrence of the same cause within approved scope. Determine whether one shared correction fixes all paths or semantic differences require separate corrections. Do not automatically merge everything into a shared function or apply global replacement. Check whether new abstractions, exceptions, allowlists, observers or blocking rules are actually necessary to remove the defect.
- Review performance, stability and overall logical consistency together. Check the costs of added queries, decoding, copying and waiting; side effects and recovery before/after failure; preservation of existing success/failure evidence; and consistent producer/consumer interpretations of state, paths and authority. Reduced display must not remove originals or authority judgments.
- Search and review again after changes to connect every discovered affected path with a correction or reason for retention. Select representative executions distinguishing the actual cause and before/after behavior, counterexamples preserving semantically different paths, and relevant 05 protection checks. Follow [05's verification for new modifications](../../ody_doc/05_read_before_path_that.md#fresh-verification); do not automatically repeat unrelated full suites or identical checks whose results remain valid.
- Record actual investigation scope, excluded/unverified areas, per-candidate judgments, actual changes, commands/results/unrun work, remaining decisions and next work in the current Case. Distinguish static investigation, test execution, installation and live verification. Do not claim completion while paths with the same cause remain unresolved, or claim that writing documentation/skills alone proves recurrence prevention or cost savings.

## Short judgment examples

- If a runtime path is denied, do not merely add that language's installation path to an allowlist. Check whether executable files are being confused with input files and compare other consumers in preparation, execution and hooks. Permission for external execution and permission to read/write entire external directories are separate contracts.
- If inputs and exclusion lists use the same check, do not remove every protected-path denial. Distinguish actual reads from naming targets not to read, and judge each caller accordingly.
- Even when the same body repeats, distinguish duplication for the same recipient/state, a new worker's mandatory first reading and preservation of original failure evidence. Investigate output paths without deleting required initial delivery, new input or official records.
- For incorrect wording on one screen, inspect shared strings and usage paths to establish local impact, then correct only that wording. Do not use it to justify unrelated structural changes.
