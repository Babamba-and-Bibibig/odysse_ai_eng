# Per-check evidence and selective execution in Stage 8

**Purpose and use:** Explain Stage 8 input, execution-receipt, result-assembly and historical-result reading contracts. Read relevant sections when planning, preparing or reviewing verification, or changing related code. JOB_CYCLE_FLOW.md owns formal stages; 05 owns common safeguards and fresh verification code rules. This document grants no separate execution authority.

This guide covers selective verification and separate product-verifier integration. Use `ody.stage8-work-request.v2` for local verification whose exit code represents the complete check verdict. Root supplies definitions, complete required inventory and selections; Ody captures actual inputs and compares them before planning/execution. Preserve legacy v1/free-form input and historical V1/V2 CHECK returns, but **a job cycle that selected v2 cannot disable protection through strings, v1 or another schema.** Engine updates do not automatically modify product verifiers. Follow [JOB_CYCLE_FLOW.md](../JOB_CYCLE_FLOW.md) for authority, stages, default completion and its fatal-error exception, and closeout; follow [05-09](05_read_before_path_that.md#guard-05-09), [05-10](05_read_before_path_that.md#guard-05-10) and [05-12](05_read_before_path_that.md#guard-05-12) for common safeguards.

Adopt/Execute and historical product-verifier guidance here describe stored compatibility and reading valid results for the same modification. Verification of a new modification follows [05’s fresh verification code rule](05_read_before_path_that.md#fresh-verification); historical tests or PASS cannot substitute for it.

## V2 inputs and actual execution

Fresh requests contain `schema`, `current_task`, `change_summary`, `definition`, `selections` and `execution_order`; `verification_evidence_files` and existing `runtime_paths` are optional. `definition.version` is 1 for literal argv, or 2 for [attempt bindings](#attempt-bound-argv). `frozen` requires all three groups: `source`, `envelope`, `binary`. Each group and each check's `dependencies` is an `{id,source}` list.

- File: `{"id":"config","source":{"kind":"file","path":"config.json","allow_missing":false}}`. Paths are ProjectRoot-relative; use `allow_missing:true` only when absence is intentionally an input.
- Section: `{"id":"check-a","source":{"kind":"section","path":"verify.rs","begin":"// CHECK A BEGIN","end":"// CHECK A END"}}`. Each exact delimiter line must occur once; hash actual bytes including both lines. Line numbers are not accepted. Use a whole file when location/whitespace affects meaning.
- Tree: `{"id":"whole-source","source":{"kind":"tree","path":".","exclude":["target"]}}`. Source freezing requires the complete ProjectRoot tree. Exclusions are approved outputs, never a way to hide inputs. Exclude internal `.git`/`.xavi` storage; reject symlinks and parent traversal.

Each `definition.checks` item has `id`, `acceptance`, `dependencies`, `command` and `environment_sensitive`. Command form is `{"program":"/exact/tool/path","args":["literal","arguments"],"cwd":".","environment":{}}`. Programs are absolute or ProjectRoot-relative. For a name without `/`, specifying `environment.PATH` searches that PATH; relative/empty PATH entries are relative to the command cwd. Without PATH, preserve the existing ProjectRoot-relative meaning. Use `./프로그램` to explicitly identify a project file. Collect both the actual invocation path and symlink-target identity, and execute the invocation path captured immediately before execution unchanged. Only declared environment is passed, so specify required PATH, settings and toolchain selection. Root defines code, helper, fixture, configuration and location dependencies by reviewing actual call relationships. Ody does not automatically infer semantic dependencies.

The tool binds the definition to actual file/section/tree, command, environment and executable bytes. Only when the selected Cargo proxy matches the actual file/content of Rustup independently discovered through the host PATH does it use host Rustup's fixed `which` query to collect selected Cargo, rustc and applicable fmt/clippy/rustdoc identities. The command's PATH or filename alone cannot authorize automatic execution. Limit the query environment to HOME/CARGO_HOME/RUSTUP_HOME/RUSTUP_TOOLCHAIN and values prohibiting automatic installation. Honor `+toolchain` and actual cwd. Do not execute compiler-version queries; detect changes by reading selected compiler driver/LLVM files. Share file hashes within the same pass. An unverified proxy may still be selected as an ordinary execution tool, but receives no automatic metadata query. Explicitly review additional wrappers, plugins, shared libraries and external-state dependencies; if current inputs cannot establish them, retain `environment_sensitive:true` or an undetermined judgment. If subsequently included compiler-runtime identity differs from an existing snapshot, use formal changed-input review without rewriting historical definitions, receipts or replay materials.

`selections` contains `{id,action,reason,reviewed_changes}` exactly once for every required ID. Actions are `{"kind":"execute"}`, `{"kind":"adopt","source":<direct original SourceRef>}` or `{"kind":"undetermined"}`. Put only execution IDs in `execution_order`. Never submit arbitrary hashes or stored plans as fresh requests. Using the installed Ody absolute executable, `verification prepare --repo-root <BootstrapRoot> --input-json <새 요청>` shows direct PASS candidates, change-review references and unverified run IDs. Prepare also exposes the same `dispatch_preflight.valid/error` and `definition_locked_by` used by actual dispatch. Delegation Pre may lock the definition before any individual check starts. Successful JSON output is not execution permission; retain `execution_authorized:false`. Submit fresh current input through formal `cycle dispatch` stdin; dispatch recaptures and validates current state and actual inputs.

Root identifies prerequisite artifacts, responsible role/permitted stage, actual completion evidence and known host conditions in `current_task`. Authorized Implementation/Correction or an explicitly reviewed complete check adapter performs product preparation. V2 Test must not run mkdir, redirects, Add File or product prep outside the runner; evidence declarations grant no such authority. Missing preparation returns UNRUN with its exact cause. Root reviews the valid matrix and selects `verification-correction-required → Stage 7`. Do not manufacture FAIL to obtain correction authority. Request required host permission on exact `run_argv` before its first start; `environment_sensitive` controls reuse, not host authority.

A genuine definition, required-inventory, dependency or command change requires review of a valid FAIL/UNRUN return or explicit changed-input review after all checks passed, followed by `verification-plan-revision-required → Stage 2` and fresh Stage 3 user approval. The new judgment uses wire32 without reinterpreting historical values or bytes. Preparation correction retaining the definition follows Stage 7. Never restart started, completed or uncertain-effect reservations through changed permissions or commands.

A reusable valid PASS blocks unjustified Execute. Root reviews changes and chooses Adopt or necessary new execution. Explicit reruns use selection `rerun_request` referencing an actual UserBoundary SourceRef (`record_id`, `order`, `payload_sha256`, `envelope_sha256`). Root must interpret the original as a rerun request for that check; arbitrary user messages are not authority. The request must follow the original PASS and is consumed once per check at reservation. Actual NotStarted permits retaining it in a formal new attempt; unknown effects or actual start do not permit another execution under the same request. After actual delegation Pre, definitions, commands and required inventory are fixed under the same approval. Ordinary file-content changes use fresh snapshots; genuine definition changes require the valid FAIL/UNRUN or explicit changed-input review, Stage 2 plan revision and fresh Stage 3 approval described above. Existing Revise for unexecuted instructions remains available.

The current Test actor invokes only the injected absolute `verification run --repo-root ... --injection-record-id ... --check-id ...` as a standalone command. Never execute the embedded command separately. Before storing a single SQLite reservation, the runner checks scope, actor/injection, effect authority, PASS necessity, whole inputs, order and earlier FAIL. A job cycle/attempt/check identifies one execution even across tool IDs; only the successful new reservation commit starts it. Redelivery queries the original receipt. Do not expand path/host authority; prepare only declared tmp/runtime and new output files. Start no subsequent check after the first FAIL.

`verification status --repo-root ... --run-id ...` reports the last actual observation. `start-unconfirmed` means start is unknown after reservation; `completion-unobserved` means completion is unknown after spawn. Neither authorizes rerun. `not-started` requires observed setup/spawn failure; do not restart that reservation, but use formal return review and a new attempt. Judge host approval waits/denials from host evidence. Never synthesize completion/failure from PID absence, expiry or response loss, or turn receive windows into execution limits.

`verification result --repo-root ... --injection-record-id ... --scope <실제 범위> --limitations <한계>` checks final whole inputs and actual output hashes even for all-Adopt attempts and assembles the exact correlated return. The AI supplies explanatory text only. PASS means **exit 0 from a program covering complete acceptance conditions**, not preparation, screenshot creation or browser startup. If required manual/live judgment lacks an adapter that includes it, or evidence is missing, leave UNRUN/undetermined.

Execution/final-input receipts use existing canonical `VerificationExecution` control (code 14), bound to original injection/binding/attempt; late observations retain original ownership. Acceptance, current views, judgment alternatives, next-operation and report replay validate the same evidence. Missing output may still preserve actual abnormal-exit FAIL and remaining UNRUN when valid before/after inputs exist; include `observation_error` and surviving hashes. Never certify exit 0 with observation errors as PASS or hide errors. Explanation corrections preserve FAIL/UNRUN and grant no rerun authority. There is no automatic restart/expiry for unknown processes. Input comparison is neither file locking nor a sandbox for arbitrary program internals.

<a id="input-review-and-confirmed-no-commit"></a>

## Input review and confirmed-no-commit reconciliation

Preserve actual new conversation originals as canonical UserBoundary sources. The current root reads pending originals and exact references using `verification review-inputs --repo-root <BootstrapRoot> --injection-record-id <현재 주입>`, then records every input through the selected boundary with `--input-json '{"through":"<마지막 입력 record_id>","decision":"continue-unchanged","reason":"<범위·수용 조건·입력에 미치는 실제 영향 판단>"}'`. Use `change-required` for material changes; do not classify meaning by keywords. Test has read-only access.

New review is a separate canonical control, `VerificationInputReview` (wire16, `ody.verification-input-review.v2`), bound to the current root, original injection and exact references to original inputs. Construct author identity from formal `RecoveryAuthority` and the current root boundary's actual session/turn, preserving exact original-user-source references in `root` and `inputs`. Do not modify existing instructions, adoption review, approval or attempt. Pending review waits before new reservations and first result sealing; unchanged review permits only unreserved checks in the same attempt. Assemble and return an already-sealed result read-only through the original result command even while new-input review remains pending. Root cannot judge that return before reviewing new inputs. This grants no rerun of executed PASS/FAIL or unknown-effect reservations. Retain source/envelope/binary, acceptance and preceding-FAIL checks.

Read historical `ody.verification-input-review.v1` using its original runtime-copy and reference contract. Do not correct v1 records that copied user identity as author into valid root identity; common recovery continues to classify them as `Ambiguous`. V1 with valid root identity retains `Exact`. Do not change existing record bytes, hashes or terminal state.

When a storage/query response provides `notify_current_worker`, root delivers its target/body through existing `followup_task`. Pre checks the current root/session/turn, original worker of the same Stage8, stored review and unsealed/unreturned state. Host-encrypted body text proves neither sentence equality nor instruction authority. Treat the message only as a wake-up signal and reread stored review for the same injection. `send_message` is prohibited. The post-storage response reads a fresh snapshot and provides no notification if newer unreviewed input or sealing exists; Pre checks the state again at that time.

Only the current worker with pending review and unsealed/unreturned status waits for native events. If already sealed, return existing results without awaiting notification. If review finished before waiting, the hook skips the wait call and directs immediate reading of original `review-inputs`. Continue only unreserved checks within existing execution authority when `assignment_sealed:false`, `assignment_returned:false` and review found no impact. Wait-denial guidance does not instruct creating FAIL, sealing or final return. Duplicate notifications may repeat reads but create neither reservations nor execution authority. Late notification Post retains only raw observation linked to the historical review/worker; it proves neither successful delivery nor resumption. A Post with an actual ordinary-followup Pre follows that original contract. Actual host delivery and wake-up confirmation remain separate from code inspection.

Review input during checks, immediately before sealing and after sealing/before final judgment. Root may review input after actual return, but must not restart the original worker. On `change-required`, stop remaining execution and preserve the original matrix through `verification-plan-revision-required → Stage2 → fresh Stage3 approval`. Explicit semantic-change evidence permits the same revision path even after all original requirements PASS, without fabricating FAIL. Review every further input while preserving an earlier material-change judgment.

New `ody.verification-run.v2` receipts apply review boundaries at execution/sealing. Current managed judgments require new-input review for both v1 and v2 receipts. Preserve historical `ody.verification-run.v1` originals, hashes, replay rules and acceptance. Stage9 validates acceptance against the exact prefix immediately before its Stage8 judgment; subsequent questions do not retroactively revoke it. Redelivery of an already-stored identical observation queries its original receipt and grants no execution authority.

After a lost review-storage response, only an exact same-root/injection/input-end/decision/reason request returns the existing review record. Do not overwrite it with a different decision or reason; later new input remains unreviewed. Reading `last_review_record_id` and `notify_current_worker` can reconfirm and communicate the stored fact. A new formal root may communicate it, but must check its current root/turn and the original running worker without borrowing the earlier author's authority. Do not provide a notification target while unreviewed input remains or the assignment is already sealed/returned.

Reconsider a storage append once against a fresh fully validated snapshot only for typed `StaleHead + ConfirmedNoCommit`. Recheck current role, injection, attempt, inputs and prior results; query an already-stored reservation without new execution. New user input requires input-review waiting, not a new attempt. Return a second conflict as `reservation-not-committed` and current state. Unknown effects, other Storage errors and observation failure after actual start do not authorize rerun. Only the single new reservation-commit winner spawns; reconciliation of observation appends does not spawn.

<a id="attempt-bound-argv"></a>

## Attempt-specific argv without changing the definition

In `definition.version:2`, `command.argument_bindings` addresses only explicitly empty whole string slots at zero-based argv positions. Example: `args:["scripts/verify.sh","--attempt","","--output-root",""]`, `argument_bindings:{"2":{"kind":"attempt-id"},"4":{"kind":"runtime-directory","path":"adapter/output"}}`. Binding rules are part of the immutable definition.

- `attempt-id`: `<cycle-id>-stage8-attempt<sequence>`.
- `runtime-directory`: `<BootstrapRoot>/.xavi/validation/<cycle-id>/stage8-attempt<sequence>/runtime/<path>`. Relative `path` cannot contain empty components, `.`, `..`, an absolute path, backslashes or control characters. The runner prepares that current-attempt directory and applies existing scope/effect checks to actual argv.

Resolve bindings only from the original injection's cycle/attempt and stored BootstrapRoot. Bind whole slots, never substrings, environment, executables or dependency paths. Unbound literal commands retain existing argv, environment and cycle-ID contracts without new path-generation restrictions. Product adapters must support independent new-attempt outputs; bindings cannot hide semantic inputs as output paths or overwrite original FAIL evidence. Actual receipts store the resolved command/environment and compare them with recalculation from the original definition/attempt; status exposes the command hash. Preserve version1 serialization and replay. Changing locked version1 to version2 also requires plan revision and reapproval above.

## Legacy v1 contracts and historical records

The v1 input/return and separate integration guidance below retain historical originals, hashes and replay. Legacy free-form paths are available only before v2 selection. Never promote v1 hashes or unsupported historical PASS to v2 measurements.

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

<a id="result-assembly"></a>

Assemble final machine returns by invoking injected `result_argv` unchanged and submitting exact output. **V2 uses actual receipts and `--scope/--limitations`, not the manual observations below.** Legacy free-form/selective v1 supplies these observations to `verification result --repo-root <BootstrapRoot> --injection-record-id <현재 주입> --input-json '<JSON>'`. This command neither executes checks, creates attempts, appends canonical records nor writes files.

```json
{
  "schema": "ody.stage8-result-input.v1",
  "scope": "Actually observed check coverage",
  "limitations": "Actual limitations and unrun coverage",
  "checks": [
    {"id":"C01","state":"FAIL","name":"Check name","method":"Actual method/target","actual_result":"Actual failure versus expectation"},
    {"id":"C02","state":"UNRUN","name":"Remaining check","method":"Planned method, not run","actual_result":"Not executed after the first required failure"}
  ],
  "artifacts": ["execution/terminal.stdout"]
}
```

`scope/limitations/name/method/actual_result` are strings, not arrays. Supply every required ID and actual state; compare free-form inventory with the original instruction. `artifacts` accepts only actually created declared filenames or exact complete BootstrapRoot-relative paths. Use `[]` when absent without turning missing evidence into success. The program resolves declared paths and hashes regular-file bytes, rejecting undeclared/duplicate/symlink artifacts and altered previously returned files. Selective v1 additionally supplies `verification: {frozen_before, frozen_after, executed}` with actually measured whole-input identities and execution order. Use the value structure in the return example below; the assembler inserts `schema`. Never copy planned hashes as observations. Basis, direct adoption sources and correlation come from stored injection, not caller input.

Before output, the assembler applies the existing return validator and same-attempt FAIL preservation. Correct observation-input formatting only; never recreate execution or logs. After a final return, assembly requires current formal follow-up execution authority. Assembly replaces neither final-return storage nor root review and changes no historical contract or original replay.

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
