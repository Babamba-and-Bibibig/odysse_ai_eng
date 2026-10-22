# Per-check evidence and selective execution in Stage 8

This guide defines Ody's selective-verification input/return contract and separate product-verifier integration. An engine update does not modify product scripts. Preserve existing free-form input and V1/V2 CHECK returns. Apply the new contract only when root explicitly supplies `schema: "ody.stage8-work-request.v1"` in current work input to `cycle dispatch`. Follow [WORKFLOW.md](../WORKFLOW.md) for authority, stages and closeout, and [05-09](05_read_before_path_that.md#guard-05-09), [05-10](05_read_before_path_that.md#guard-05-10) and [05-12](05_read_before_path_that.md#guard-05-12) for common safeguards.

## Compose fresh current input

Retain the complete Stage4-approved required inventory with stable IDs. Define each check's acceptance conditions, related product/executable/verifier-branch/shared-helper/fixture/configuration inputs, external-state dependencies and rerun-expansion conditions. The AI reads actual changed hunks and callers to judge impact. Program validation of provenance, identity and current authority, or matching hashes, does not replace substantive review.

Root composes a fresh object using the following fields, without spreading or appending a previous object. The program generates `binding`; callers must not copy it from an old plan. Reject extra fields nesting historical instructions or reuse contracts inside this explicit contract, without retrospectively filtering stored originals.

| Field | Contents |
| --- | --- |
| `schema` | `ody.stage8-work-request.v1` |
| `current_task` | Current verification work within the approved purpose/scope |
| `change_summary` | Actual failure, exact correction, impact review and unknowns |
| `frozen_inputs` | Whole-attempt `{key, sha256}` array. `source` covers the complete product-source manifest, `envelope` the entire verifier/configuration, and `binary` the executable to use or explicit absence. Additional inputs are allowed. Compute actual identities with tools. |
| `checks` | Complete required inventory of check objects below |
| `execution_order` | Only IDs selected as `execute`, once each in actual execution order |
| `verification_evidence_files` | Optional array of current-attempt relative evidence filenames under the existing contract |
| `runtime_paths` | Optional string `TMPDIR`/`runtime_root` and string-array `input_roots`/`output_roots`, retaining existing current-attempt path authority |

After execution Pre or an actual return, do not omit, add or duplicate required items under the same approval. Existing formal Revise may correct omitted instructions before execution; selection itself grants no editing authority.

Each `checks` object contains `id`, `acceptance`, `inputs`, `environment_sensitive`, `action`, `reason` and `reviewed_changes`.

- `inputs` is the check's actual related `{key, sha256}` array. When hashing an independent branch within one verifier file, identify its scope in `key`. Include shared helpers in every consuming check. Freeze the whole-file envelope separately from per-check dependencies; a partial branch change never reduces whole-input protection.
- `action` is `{"kind":"execute"}`, `{"kind":"adopt","source":{...}}` or `{"kind":"undetermined"}`. Explain the semantic reason and necessary scope in `reason`. Undetermined is not PASS and returns UNRUN.
- Adoption `source` contains `record_id`, `order`, `payload_sha256` and `envelope_sha256` from the official return that directly executed the original success, including initial AgentReturn and explicit DelegatedFollowup Returned RuntimeBoundary records. Reuse the object from current `verification_view.checks[].origin` exactly. Select the original check with the same ID, never another check's PASS or a chain through another adoption.
- `reviewed_changes` lists evidence IDs actually reviewed from the origin through the current cutoff. Current `changes_to_review` supplies code evidence, implementation/correction returns, user input and plan/approval changes in order. Read necessary originals for new hunks and meaning; copying IDs is not review.
- Set `environment_sensitive: true` for external-server, GUI or OS-state checks and execute them currently. Do not infer external-state validity or freshness from file hashes, or conceal actual dependencies by setting false.

Identical related inputs do not permit adoption when a FAIL followed the original PASS. A→B→A likewise requires a direct actual success after that failure. Do not automatically adopt an earlier scope's success after approval/plan changes. Read and preserve historical contracts lacking per-check input evidence without synthesizing it. Execute needed current checks or review actual evidence through the existing free-form path.

Select the current return through existing explicit follow-up/interruption relationships. Actual FAIL retained in recovery ReturnProof also blocks older PASS, with its direct source in current `reuse_blocked_by`. Do not silently ignore unreadable newer verification evidence. ReturnProof is neither an official PASS source nor the currently adopted matrix and must not replace an official return.

Validate selection before execution and store `ody.stage8-work-plan.v1` in the existing InjectionBundle, bound to the current cycle, attempt, owner, approval/plan and cutoff. Preparation functions and current-view queries are reads: they create no new state, delegation or progress notification. Actual dispatch storage/execution retains existing authority and event boundaries. Refresh current commands after state changes. Preserve historical input bodies; use `--instruction-content references`, known return hashes and necessary `full_context_argv` for already-reviewed material. Save Stage8→7 memory once per actual transition, containing current failure, corrections, remaining checks and original references.

## Separate product-verifier integration

Modify a product verifier only within a job cycle approved for that product. Ody maintenance and release updates do not change `project/`. Do not include personal verifiers in Ody releases. Adapt the following to the product's existing commands and storage.

1. `prep` creates a new attempt directory, freezes the complete input snapshot and reads the current plan. It neither resets all prior successes to UNRUN nor invokes format/regression/release. Leave only new-execution targets pending execution.
2. Establish existing-executable availability from its actual hash, related source/configuration/build evidence and current plan. Separate `binary_available` from `release_ran_this_attempt`; do not require this attempt's `release.status` PASS before every check. Select a new build only when needed. Write new build outputs separately without overwriting the binary already frozen for checks. If subsequent checks need the new artifact as their binary, prepare a new attempt freezing its actual hash. Do not require that process for retries that can use the existing binary.
3. Make format, regression and release within `static` individually callable. If approved as one required bundle, root retains that requirement and first specifies a subcheck plan. Partial execution is not a newly successful execution of the entire bundle.
4. Link separate `adopted` entries to original returns/checks, inputs and change review. Do not copy `.status` files or put adoption in `executed`. Identify adoption in the complete required matrix.
5. Compare the same attempt's complete source/envelope/binary snapshots before and after every actual execution. Reject intermediate changes and reassess impact in a new attempt. Per-check hashes never replace whole-input protection.
6. Run only `execution_order`. Stop subsequent new execution at the first required FAIL and leave it UNRUN. Distinguish already-reviewed valid adopted PASS, original FAIL and remaining UNRUN. Never automatically pass live checkpoints, approvals or actual-result review.

A change limited to log preparation/append may freeze a new complete envelope and select that branch plus remaining required checks. Shared-helper or product/binary/fixture/config changes require rechecking related items. When impact is uncertain, state the reason and necessary checks. Add neither automatic all-reuse nor automatic all-rerun rules.

## Returns, recovery and reporting

Retain existing correlation and the `CHECK id PASS|FAIL|UNRUN` table for every required check. Detail JSON remains `xavi.stage8-report-evidence.v1`, preserving `scope`, `limitations`, `checks`, `artifacts` and each check's `id`, `name`, `method` and `actual_result`. Add one of these `basis` objects to each check:

```json
{"kind":"executed"}
{"kind":"adopted","source":{"record_id":"original-return","order":42,"payload_sha256":"<actual hash>","envelope_sha256":"<actual hash>"}}
{"kind":"unrun"}
```

The additional `verification` object has this form:

```json
{
  "schema": "ody.stage8-execution.v1",
  "frozen_before": [{"key":"source","sha256":"<actual hash>"},{"key":"envelope","sha256":"<actual hash>"},{"key":"binary","sha256":"<actual hash>"}],
  "frozen_after": [{"key":"source","sha256":"<actual hash>"},{"key":"envelope","sha256":"<actual hash>"},{"key":"binary","sha256":"<actual hash>"}],
  "executed": ["C17", "C18"]
}
```

Hashes above are placeholders. Use actual tool-computed 64-character values in input/returns. `frozen_before/after` must match the plan's entire inventory. `executed` is a prefix of planned execution order, containing no new execution after the first FAIL. Explain unrun reasons in actual-result details. Adoption retains its original direct source and PASS without claiming current execution. Bind each retained artifact to its declared path and actual SHA-256; an empty array is allowed.

Returns require formal storage and root review. Same-attempt follow-ups must preserve existing individual FAIL and remaining UNRUN. Keeping the overall result FAIL does not permit changing a failed item to PASS or executing remaining checks. Explanation/evidence-only corrections to the same results are allowed. Preserve rejected actual final returns as existing recovery evidence without replacing original FAIL. Necessary reruns require a new attempt after formal judgment.

Do not change normal transitions, unresolved-effect recovery or actual Stop/FinalClose. Report input and HTML distinguish newly executed, adopted prior PASS and UNRUN counts, preserving direct sources and all historical failures. Missing legacy counts mean neither zero nor all-new execution; do not retroactively add null fields to historical frozen inputs. Counts measure check items, not product coverage, model responses or token savings. Unit tests, input size and installation success establish neither real-task savings nor complete root-cause resolution.
