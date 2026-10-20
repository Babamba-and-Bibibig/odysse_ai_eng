# Read before changing sensitive behavior

This public guide records behavior to preserve, not private development history or new authority. Cycle-control and progress-report guards explicitly unlock at guard completion so duplicated/inherited descriptors cannot prolong completed work; live/new-owner exclusivity remains intact. Do not apply this lifetime rule to report-server lifecycle locks intentionally handed to workers. Reuse only successful validation/decoding from the exact borrowed immutable snapshot/prefix; independent reads, changed heads and actual byte/diff checks remain mandatory. Before a related change, identify the direct producer, stored representation, caller, and consumer in [the source map](00_base_code_structrue.md). Read the relevant item; do not reload every historical document. Register an actual defect and concrete plan in 03 before implementation, update only affected guards with real findings, and distinguish source checks from live host verification.

Assign new Case numbers from the current active list under [starter's Case reporting and numbering rules](../starter.md#case-report-and-numbering), starting at Case1 when the list is empty. Distinguish historical evidence by its original number, date and history link; restarting numbering does not justify deleting it or treating it as a new issue.

## Protected behavior

- [05-01. Distinct inputs can share a session and turn](#guard-05-01)
- [05-02. New authority preserves earlier execution facts](#guard-05-02)
- [05-03. Workspace observation and execution authority differ](#guard-05-03)
- [05-04. Distinguish actual Stop, terminal evidence and detachment](#guard-05-04)
- [05-18. Separate host request observation, display and decision](#guard-05-18)
- [05-19. Separate automatic product closeout from manual Ody closeout](#guard-05-19)
- [05-05. Management documents do not grant product write authority](#guard-05-05)
- [05-06. Reuse validated prefixes without weakening integrity](#guard-05-06)
- [05-07. Reporter formatting and acceptance are separate checks](#guard-05-07)
- [05-08. Publication, server access, and rendering are distinct](#guard-05-08)
- [05-09. Avoid redundant instruction and waiting traffic](#guard-05-09)
- [05-10. Distinguish required check failures from helper errors](#guard-05-10)
- [05-11. Actual evidence and reporter summaries have different authority](#guard-05-11)
- [05-12. Recovery preserves original identity and FAIL](#guard-05-12)
- [05-13. Storage races do not authorize execution replay](#guard-05-13)
- [05-14. Bind observed UUIDs and resumption to real delegation](#guard-05-14)
- [05-15. Transport filtering preserves evidence identity](#guard-05-15)
- [05-16. Distribute source separately from user state](#guard-05-16)
- [05-17. Session registration order is not execution order](#guard-05-17)

<a id="guard-05-01"></a>

## 05-01. Distinct inputs can share a session and turn

Deduplicate by exact original bytes and provenance, not session/turn alone. Preserve raw hashes, receipt order, current authority, cycle locks, and head checks. Input attachment does not approve or complete a stage/attempt. Refresh the next control operation after attachment; do not reuse an earlier snapshot command. Raw receipt alone is not successful canonical attachment.

<a id="guard-05-02"></a>

## 05-02. New authority preserves earlier execution facts

Initial review, execution, judgment, and follow-up must select the same current root including valid UserContinuation. Supersede only unexecuted Pending admissions from the earlier head. A new owner reviews/revises an unexecuted old instruction. Late Post and returns from started work retain their original lineage. Do not discard Executing, PartialOrUnknown, or newly issued Pending state or infer retry authority.

<a id="guard-05-03"></a>

## 05-03. Workspace observation and execution authority differ

Keep a bound cycle across ordinary session restarts until actual termination. Observe in-scope events before formal binding without granting execution authority. Never synthesize a turn/root at SessionStart. Automatically hand off only ordinary session interruptions; do not unconditionally resume Blocked/error states. Their permitted recovery or exceptional failure termination follows [05-04](#guard-05-04), while intentional interrupted handoff retains its manual recovery/end boundary. Bind root input only inside verified BootstrapRoot/ProjectRoot, preserving legacy missing-cwd reads. Revisited sessions create new segments, not rewritten first observations. Exact replay selects cycle and destination canonical record. Maintenance mode must not depend on product Git state; lookup/setup failure is not maintenance.

<a id="guard-05-04"></a>

## 05-04. Distinguish actual Stop, terminal evidence and detachment

Complete through Stage 10 by default; preserve genuine work and delegate/user/host-approval waits. Apply [WORKFLOW](../WORKFLOW.md) §3.10 and the [goals](01_full_implementation_plan.md) fatal-error exception when actual progress and permitted recovery are impossible and completion would trap the job cycle in futile repeated failures/denials. Report the error, checked recovery, preserved work and remaining work; the current root appends the issue and observed evidence to the Case. Do not manufacture retries or waiting time. A factual failure diagnosis consumed after actual Stop is not independent abandonment authority.

At the actual current formal root Stop, preserve exact root/session/turn, original Stage/attempt, reviewed prefix, Stop bytes, reason, FAIL/UNRUN and unfinished work. Normal FinalClose and permitted failure termination bind History kind 7/8 and automatically detach without an extra end marker. Failure termination is not user termination or successful Stage 10; do not invent a Stage 9 publication or Stage 10 timeline. An ExecutionEndProof alone must preserve available RuntimeRecovery and root review. Exact approval/pending-permission WorkRemaining remains Block; timeout and `stop_hook_active=true` grant no authority. Intentional interrupted handoff and actual user-input waits remain distinct.

Preserve XFT1/XTP4, action 31, older codecs, immutable FinalClose/frozen delivery and historical user-end containment/reconciliation. `persist_terminal_bound` must match each termination's exact prepared basis, not merely its anchor/summary. Partial storage or release failure is recovered from the same evidence, never invented input, Stop, timestamps, direct DB edits or forced Unbound. A frozen response is not the result of a later unapplied request; after confirmed release, distinguish approved Ody maintenance from a product change requiring Start.

<a id="guard-05-05"></a>

## 05-05. Management documents do not grant product write authority

All direct patches remain DirectWrite. During a job cycle, the Ody document-write exception permits only the durable current root's addition of harness/job cycle design issues and observed evidence to `ody_doc/03_defects_and_cases.md`, preserving all existing content. Reject removed lines, file Add/Delete/Move, existing Case rewrites/status changes, other Ody documents/history/plans, mixed targets, hard links and path aliases. The wider exact management-document list remains for Git reads, not broad patch authority. Closeout and archival instructions do not expand this exception; defer them until formal release and maintenance. Prior declared-evidence reads grant neither writes nor execution.

`workspace_scope::verification_browser` and `Scope::command` distinguish only supported command names, installation paths, and their matching canonical paths for Chrome/Safari and Linux Chrome/Chromium from ordinary work files. Preserve the current actor/Stage checks in app `product_effect::pre` and the current Stage8 verification delegate's authority. Do not extend this exception to other apps, entire system directories, local aliases, or ordinary file reads/writes. Preserve argument, redirect, cwd, and declared runtime checks, and the prohibition on product writes and execution in normal mode. Source support for a browser path does not establish actual browser acceptance.

Normal maintenance permits reading documents, source, listings, sizes, and hashes under `project/`, but prohibits product writes, execution, testing, builds, installation, and child agents. Preserve the mode selected from the installed association, path checks in `workspace_scope`, and current actor/Stage checks in app `product_effect::pre` together. An early Continue for an unbound association or QueueOnly/Interrupt branches must not bypass these boundaries. Allowing read targets, cwd, and cd does not exempt subsequent commands, redirects, or executables from their checks.

In maintenance, classify only recognized line-printing `sed` programs as reads. Do not extend the read exception to file writes, execution, script files, or execution through `rg` options `--pre` and `--hostname-bin`. Do not mistake search option `-i` for file modification. Permit ordinary symlink reads while retaining the prohibition on writes and execution against resolved project targets. Read access does not also authorize Git commands without a read classification or arbitrary interpreter execution. Checks of working directories and explicit paths do not constitute isolation of arbitrary script bodies.

Do not blanket-block external read materials or working directories needed for Ody investigation by root prefix; external writes follow existing host permission procedures. Read access grants neither task approval, host permission, nor authority to create new verification evidence. Distinguish declared-evidence reads from new-output permission limited to the current verification delegate; retain exact declarations and current delegate/orchestrator authority. Program work in a job cycle remains limited to the approved product root. Ody document patches are limited to the current-root additive Case exception above; separate pending project-document closeout is limited to its nine exact product documents. Distinguish source changes, checks, installation, and actual host activation.

Validate installed skills using the actual `SKILL.md` at a registered location and the resolved package boundary. The exception permits only documents, references, and metadata within the same skill. For plugins, it covers the skill under marketplace/plugin/version/skills, not the entire cache. It does not permit files resolving outside the package, external reads through internal symlinks, writes, execution, redirects, or mixed commands. Explicit rg/grep/ls link-follow options are not part of the job cycle skill-read exception. Preserve symlinks for registered skill folders themselves, ordinary product-internal searches, normal-mode reads, and existing actor/mode boundaries.

`installed_cargo_path` distinguishes the exact cargo entry point under host CARGO_HOME or HOME/.cargo/bin as an execution tool. Resolving through rustup does not make it an external work file; existing gates still check cargo-name/argument effects and current actor/Stage authority. Do not extend the exception to direct rustup execution, arbitrary aliases/executables, ordinary file reads/writes, out-of-product arguments, redirects, cwd, or product execution during maintenance.

Identify the actual Python `-c` after valueless leading `-B`, but do not open an inline-data exception for `-c` after a module, script, or `--`. Do not mistake path-shaped data inside JSON objects/arrays or document bodies for file access, or blanket-exempt every JSON-shaped argument. Preserve explicit path options, redirects, command-specific cwd, and executable checks. Distinguish source checks, installation, and actual host acceptance.

Read current, historical and terminal Ody DB records and stored originals in their original locations in both modes. Prohibit direct DB/WAL/SHM/journal writes while preserving Ody's formal storage paths. Check whether directory targets of file mutations contain Ody DBs; do not turn this into cwd/mkdir restrictions or protection for product-test `validation` DBs. SQLite reads require `-readonly -safe -init /dev/null` and one DB/query argument. `-readonly` alone is insufficient; `-nonce`, `-cmd`, another init file or CLI options in the query position are not read exceptions. SQLite enforces SQL/dot-command writes and file I/O restrictions. Do not interpret SQL bodies as paths or reject dot-prefixed lines inside SQL strings with a separate parser. Preserve executable, redirect and subsequent-command checks; do not describe this as isolation of arbitrary program internals. Preserve quoted nonexpanding `$.` as literal, distinct from actual variable/command substitution.

Single public cycle queries, trace list/show and `code-evidence read` after the exact project prefix retain their respective authority/workspace/cycle checks. Do not extend these exceptions to mutations, capture/seal, pipes, redirects or additional commands. Official mutations require the supplied executable/argv as standalone submissions, not direct DB writes or compound-command admission. Read common documents, instructions and evidence by absolute path. Official-document Git queries use `-C <BootstrapRoot>` and exact documents after `--`; body diffs require `--no-ext-diff --no-textconv`. Unparsed shell bodies, configuration injection, symlinks, arbitrary root Git and mixed writes are not exceptions. Preserve empty arguments and ordinary backslashes inside double quotes according to actual shell argv.

Evidence reads, new files, parent preparation and runtime use the same path resolution. Resolve only leading relative `..` from an existing plain cwd within BootstrapRoot; reject internal declaration `..`, symlinks and missing-parent bypasses. Preserve filename bytes; do not extend whole-evidence-file trimming restrictions to valid trailing spaces in parent/runtime directory names. A single-file declaration does not grant directory-wide or arbitrary Python-argument reads. Exact declared reads remain authorized when the file or parent does not yet exist; preserve the real tool's NotFound without treating access as existence evidence or allowing creation. Retain actor/attempt, parent, symlink and alias checks. Recognize rg/grep output/context options and confirmed stdin-only readers without hiding real file operands, redirects or file-list modes. Distinguish current/historical reads from current Test new-file writes and immutable prior evidence.

Notices preserve actual actor, tool/call, action, cwd and decision/reason. Their first sentence identifies purpose, observed state and the next check. Prioritize explicit errors/denials and describe status only from actual structured fields such as exit code or execution session. Do not infer success from string/null Bash responses or reinterpret JSON inside output as host status. Distinguish abbreviated commands from raw trace and do not expose admission tokens. Preserve trace failures, denial reasons and exact-replay notification suppression; display must not become a control decision.

<a id="guard-05-06"></a>

## 05-06. Reuse validated prefixes without weakening integrity

Reuse successful replay/authority results only while a validation frame borrows the same immutable root snapshot and exact prefix. Discard them when the frame ends; independent reads and changed heads require validation. Share immutable projections and use copy-on-write for local follow-up changes. Preserve DB head, lineage, tamper rejection, and historical readers. Keep xavi schema/hash domains, metadata namespaces, source references, and compatibility labels; display localization does not authorize rewriting stored bytes or weakening decoders.

Reuse validation of large code snapshots/diffs only for the exact next record in the same immutable root allocation. Retain successful results only; do not carry addresses or results across independent allocations, stack candidates, failures, or subsequent reads. Hash comparisons must not replace regenerating the diff from actual before/after bytes or become a long-lived cache.

<a id="guard-05-07"></a>

## 05-07. Reporter formatting and acceptance are separate checks

Validate the exact first correlation line, frozen contract version, input file path/hash/length, cycle/attempt/cutoff, and output cardinality. Historical *_KO field names are protocol identifiers; values and the fixed locale belong to the edition. Preserve raw source evidence separately from translated explanations. A valid envelope does not prove faithful content, complete coverage, acceptance, publication, or closure. A reviewed follow-up preserves the original rejected return.

<a id="guard-05-08"></a>

## 05-08. Publication, server access, and rendering are distinct

Preserve immutable artifact hashes and exact Project History bindings. Publication does not prove that the loopback server is reachable or that a browser rendered correctly. Match executable, instance, port, current publication, and lifecycle lock ownership before start/stop/replacement. Do not remove unknown state or another process. Keep unavailable access as an honest disclosure; never replay a completed FinalClose just to improve its stored access result.

`parse_http_request` and `allowed_report_origin` in `project_report_runtime.rs` require a single Host identifying 127.0.0.1/localhost and the actual server port. For existing native requests, an omitted Host port is interpreted as the actual local port. Origin, when present, must identify the same HTTP address and port. Reject missing, duplicate, or malformed headers and external origins before any evidence loader or stop action. Do not assume that loopback binding alone blocks access from external pages. Browser opening is the explicit `report open` path, using macOS Chrome or the designated Linux Chrome/Chromium paths, with private-window arguments separate from the URL argument. A headless host uses the URL returned by `report start`; follow the README for a same-port SSH tunnel to a remote environment. Server access does not prove visible browser rendering. Do not feed server/browser operational results back into development evidence or alter finalized development results or publications because of operational errors.

<a id="guard-05-09"></a>

## 05-09. Avoid redundant instruction and waiting traffic

Consume prepared fields, known hashes, exact stored-source judgments, and current argv rather than retransmitting known content. Missing semantic context still requires reading. Current-root issued instructions need no redundant self-Approve; actual Revise and stale-owner checks remain. Delegate with the configured explicit model/effort and role-only context. Wait for actual returns with wait_agent; timeout, silence, and a self-created observer are not retry authority or independent work. Memory saves/restores are scoped, hashed notes, never current execution authority. Codex owns compaction; do not add automatic compaction or alter Codex. Preserve provider usage, cached-input inclusion, reasoning-output inclusion, exact cutoffs, and unobserved timing. Do not claim measured savings from smaller output alone.

For approved browser checks across viewports/languages, handle child cwd, TMPDIR, raw capture, and owned server/browser cleanup inside a fixed driver in the declared current runtime. Keep the required current `cd` prefix and interpreter/exact driver path for external invocation. Do not repeat whole-shell approvals for each item because of outer environment assignments or redirects. Actual host approval remains required; limit `prefix_rule` to the interpreter and exact driver path. Reuse only the same approved scope; expanded scope needs separate permission. Do not add wrappers, gates, observers, or time limits for simple checks. Preserve the first actual FAIL, required live review, valid prior PASS, and original instruction bytes.

Verify the actual product URL, verification session, platform-correct keyboard input, and focus. Fix an explicit target only when using CDP; other control protocols use their own session/page identity. Do not select an arbitrary first page or add unrequested English words or exact animated scroll coordinates as assertions. For user corrections during execution, distinguish intended changes from actual application and use the formal return/follow-up procedure. Instruction-delivery checks or limited execution results do not establish complete real-task acceptance or efficiency savings.

Before dispatch, return review or follow-up, load and apply [ody-job-cycle Delegation](../skills/ody_skills/SKILL.md#delegation). Actual Stage 6/8 creation arguments explicitly use `model="gpt-6-astra"`, `reasoning_effort="high"`, `fork_turns="none"`; other roles use `model="gpt-6.1-sol"`, `reasoning_effort="high"`, `fork_turns="none"`. Project `[agents]` defaults remain sol/high for other roles. Report unavailable combinations without substitution. Configuration or skill registration does not prove actual execution, review or verification quality.

PermissionRequest observes a host permission request; approval UI display, decision and user response require separate evidence. Do not turn request-to-Post intervals into pure user approval waiting, click counts or model processing time. Do not assign unobserved intervals or add observation services, short polling or redispatch. Stop identical denials under unchanged conditions and notify the user first.

Root Stage8 input guidance and actual Test cautions share `VERIFICATION_EVIDENCE_PATH_CONTRACT`. Before dispatch, declare every required new preparation, raw-output and final-record file in top-level `verification_evidence_files` and compare with the effective list. Empty lists, prose and directory names grant no writes. Preserve free-form input, historical instruction bytes and exact replay; add no JSON gate or arbitrary default evidence files.

<a id="guard-05-10"></a>

## 05-10. Distinguish required check failures from helper errors

After an actual required-check failure, retain FAIL and stop remaining checks as UNRUN. Planned negative tests use their expected outcomes. A helper reader/recording error alone must not kill a healthy process or bypass a required live checkpoint. Preserve the original error and correction; if required evidence cannot be recovered, report failure/unrun truthfully. Await completion is not exit-code success. Inspect each result before dependent signals or checks. Do not change code/tests/fixtures and rerun failed checks within the same attempt.

Derive assertions from approved semantics and required order. Accept both valid `clone && cd` and sequential commands on separate lines; do not make one newline form a product requirement. Reuse reviewed drivers and correct confirmed errors only in a newly authorized attempt. After settled scrolling in a fixed viewport, recompute coordinates and directly inspect consecutive images from the heading through the last required text/caption. DOM bounds, section padding and arbitrary alignment are not substitutes for complete images or product acceptance. Reuse PASS only after checking current-file identity and original evidence; preserve FAIL/UNRUN, unreviewed items and current runtime ownership. Evidence-only organization neither requires whole-product reruns nor permits PASS without evidence.

After navigation/reload, confirm the destination/same-document transition and app readiness. Keep review stdin open through the native session, using TTY when needed. Retain EOF before/during review so active and subsequent waits fail for missing input. Throughout the connection lifetime, propagate unexpected close/error, disconnect or owned-browser exit to pending/subsequent protocol requests and active/subsequent review waits. Preserve partial results before owned cleanup and distinguish normal cleanup from failure. Add no time expiry to execution authority, approval or review input. Instruction-delivery checks do not establish live browser acceptance.

<a id="guard-05-11"></a>

## 05-11. Actual evidence and reporter summaries have different authority

Stage 5/7 code changes, Stage 6 findings, Stage 8 matrices, and ordered root decisions own their facts. Reporter summaries explain them but cannot invent files, verdicts, or acceptance. Bind details to exact source records and authority owners; CoveredBy fragments cannot duplicate owned presentation. Retain binary file inventory with per-file diff limitations. Validate declared artifact path/hash together and display immutable originals safely. Never rewrite historical publications to repair the current view.

New Stage 5/7 V3 instructions preserve bytes or absence for product-relative files through exact capture argv before the first edit, then generate full diffs by sealing actual after files. The AI supplies per-file reasons and a short `XAVI_STAGE_CODE_CHANGE_REFERENCE_V1` reference, not rewritten file bodies, Base64, or hunk JSON. Preserve typed validation before storage and do not encode an absent optional language as invalid null. Validate the currently executing delegate, installation/workspace, cycle, injection/binding, attempt, and paths. Root read authority is not capture/seal authority. A follow-up reservation without an actual Pre, or failed delivery, must not open change recording. Repeated capture or follow-up edits never replace the first before. Do not infer missing evidence, uncaptured changes, or concurrent external authorship from HEAD, the current worktree, or another delegate. Preserve symlink-escape, system-storage, and Bound cross-cycle read restrictions.

Acceptance, diagnostics, replay, reporting, and progress reads resolve the same canonical stored reference. Link an initial return to binding and a follow-up return to its actual followup Pre. Validate exact return order/record/source/hash, the same cycle/attempt/delegate, a seal preceding the return, and subsequent capture/seal relationships. Do not accept temporary identities, inline JSON, or missing/tampered references, or let the newest seal change a historical return's cutoff. Root/independent review uses `code-evidence read --repo-root <BootstrapRoot> --record-id <evidence_record_id>` for inventory, reasons, and hashes, and `--path` for actual hunks. A compact reference or matching hashes do not replace substantive review.

Preserve historical V1/V2 originals, codecs, hashes, replay, publications, file inventory, binary/line limitations, Stage7 correction bases, and FAIL/UNRUN. New V3 does not omit diffs because of text size. Reducing duplicate snapshots in Stage9 input must retain full comparisons in the final manifest/HTML. Do not reconstruct historical empty inventories from current files or prose, turn unavailable Stage5 material into no implementation, or promote the final Stage7 title into the whole-task title.

Historical supplementation adds separate actual bytes only for a terminal job cycle during unbound Ody maintenance, bound to the exact original source and before/after hashes. Preserve atomic publication of a complete file, same-byte replay, rejection of different-content overwrites, and revalidation on read. Do not alter the original limitation, return, judgment, immutable publication, or FinalClose. Missing/tampered supplements limit that read; they do not establish completion or new success. Direct tests, historical report supplementation, and byte sizes do not prove new real-task PASS or provider-token/total-time savings.

Use the exact current code-evidence binding record selected by `executing_code_binding`. A formal Start preceding Post can itself become the binding once Post is attached; do not search only for `RuntimeIdentityBinding`. Raw Start alone grants no authority and must not produce a synthetic binding. Reject missing Post, another injection/actor, completed returns and unexecuted/failed follow-ups; preserve first before, seal and return cutoff. Review fills only the stored implementation return's record binding into actual cautions' `code_evidence_read_argv`, adding necessary `--path`. Do not require executable rediscovery or manual path/hash transcription, and do not rewrite historical instructions.

<a id="guard-05-12"></a>

## 05-12. Recovery preserves original identity and FAIL

Validate root NonExecutionProof/RootReview under root authority and child ReturnProof/ExecutionEndProof under original child/parent lineage. A completed follow-up PASS rejected because the same attempt already has FAIL may support a reviewed new attempt, never overwrite the FAIL. Late old returns are not a new attempt success. PID absence, Stop, elapsed time, and fabricated proof are not execution completion. Do not ingest new returns into a terminal cycle; retain original observations and complete genuine terminal binding separately.

For an actual delegated-wait notification in the current formal root turn, verify PostToolUse, the exact wait tool and `timed_out:false`/`message:Wait completed.` in an object or serialized JSON object before using existing native-source/proof recovery. Progress notifications can also release a wait; the notification itself is not completion/failure proof. Recover without an observer at this boundary, adding no synchronous App Server interruption query. Preserve actual interruption observation at Stop/explicit recovery. Timeout, new input, child notifications, other tools and terminal state grant no new recovery/retry authority. Repeated notifications reuse the same proof/ledger prefix; submissions follow the supplied `evidence_ids` contract.

The native reader preserves the selected current turn's `task_complete.error` as ExecutionEndProof ahead of any partial final. Only proofs matching current injection, original Pre/Post, consumed followup Pre and child/turn feed recovery, next-operation and RetryStage. Even before a reserved interruption-based Continue executes, honor an exact predecessor's late completion proof and deny new calls from the stale reservation. Do not extend that exception to unused ordinary return-review reservations; preserve consumed-Pre exact replay and historical compatibility. An inactive App Server thread's `failed`/`systemError` observation alone does not establish native completion or Ended. Recheck immediately before original-parent Continue; another root does not inherit parent authority over the old child tree.

Recovery-failure termination requires the current formal root, review after the current execution Pre, this actual recovery failure and no executable operation in the same snapshot. Apply [WORKFLOW](../WORKFLOW.md) §3.10/§5.2's fatal-error exception, report preserved results and remaining work, and append the issue/evidence to the Case before the actual Stop's terminal processing. Do not manufacture repetitions or waiting time. Preserve available evidence and report unsaved processing if recording or closure is blocked. Normal WorkRemaining, running work, pre-review state, ordinary approval waits and unrelated/superseded roots or children gain no termination authority. A current ExecutionEndProof alone does not bypass available RuntimeRecovery and root review. Keep original FAIL/UNRUN and unknown-effect retry prohibitions; document changes do not prove runtime repair. Subsequent maintenance/new-task approval remains separate.

<a id="guard-05-13"></a>

## 05-13. Storage races do not authorize execution replay

Own raw rows/head and finish read transactions before expensive validation; do not omit replay/integrity checks. Distinguish confirmed rollback and exact readback from unresolved effects. Missing rows, unchanged head, or quick_check cannot clear an older unknown effect. Reconcile the same observed event against a fresh validated snapshot without spawning or rerunning work. Only exact typed conflicts permit corresponding reconciliation. Validate fresh dispatch/logical IDs before execution; code-generated Known dispatch IDs must reach actual argv. IDs alone are not authority.

<a id="guard-05-14"></a>

## 05-14. Bind observed UUIDs and resumption to real delegation

A task name in spawn Post is not a UUID. Preserve actual Start bytes/agent_id before formal binding and correlate later through the original parent dispatch/call/turn/child. Do not assume Post/Start arrival order. Same-worker continuation needs an actual interrupted turn, current-root review, original parent session, and a final pre-call state check. Consume a late original final first. Internal recovery signals or expired waits do not substitute for user input or Ended/RetryStage evidence.

<a id="guard-05-15"></a>

## 05-15. Transport filtering preserves evidence identity

New storage omits collaboration transport message bodies and encrypted_content, not every JSON message recursively. Keep separately registered plaintext instructions, reviews, judgments, and actual finals. Preserve historical DB/native/publication bytes and use compatible readers. Original hook/input hashes and retained payload hashes are different authorities; never trust self-asserted external digests. Preserve xavi_original_tool_input_hash and exact call/turn/final correlation. Filtered bytes cannot reconstruct the original. Do not hide corruption or ambiguity in selected evidence.

<a id="guard-05-16"></a>

## 05-16. Distribute source separately from user state

Ship selected source and fresh localized documents, never developer Git history, projects, DBs, installed hooks, credentials, machine paths, memory, caches, or logs. Both editions derive from one engine revision with reviewed language sources and recorded hashes. Do not hand-edit generated editions or treat unreviewed new code or text as fully translated. The launcher builds source before installing hooks. Source update, compiled executable, installed payload, host hook loading, and actual behavior are separate results. Preserve existing user state and lifecycle receipts during updates; never copy developer installation identity. Honor the noncommercial license and third-party terms.

The launcher checks required tools, source files, and output paths for the required regular-file/directory types, then builds locally with `cargo build --release --locked`. Finish the build and executable checks before Git preparation, product preparation, or hook installation. Do not fall back to an existing executable after a failed build or change installation settings first. Do not supply or automatically install toolchains or prebuilt executables. A successful build or source publication does not establish an installed payload update or host loading.

Release preparation fixes the current source, instructions, language materials, permissions, and review rules, including uncommitted changes. Mark preparation complete only after both language candidates pass required review and checks. Publication requires the stored passing candidates to match the current inputs. Do not bypass post-review changes or a recent failure using an earlier success or a hash update. Manual diagnostics do not replace publication review; do not describe developer `git push` as automatically publishing editions.

Keep unpublished commit history, metadata, Git index contents, exact bytes, and executable modes within the reviewed source boundary. Check both remotes before publication and distinguish actual partial success, failure, and retries. Reject history containing deleted private files or private authors even if current files are clean. Do not publish developer history, private tags, or automatically accompanying tags, and do not force-push. Review source paths using NUL-delimited Git names, including non-ASCII filenames.

Preserve the review baseline, checked inputs, and both candidates before writing automatic materials; retain transactional boundaries for stored materials, state, and events. After interruption, recover the same review as complete only when actual files exactly match the stored checked inputs. Re-review partial writes or additional changes against the original baseline and retain earlier errors. Compare deleted language materials against the previous publication and its recorded hashes; presence in current HEAD is not prior approval. Release review records are private publishing materials, not public source or a user's canonical job cycle database.

Translation review processes both languages together using Codex with an existing ChatGPT login, without adding a separate API billing path. Reject API-key login before model requests and do not pass API-key environment values to child processes. Send only necessary changes, context, and deduplicated text; reuse completed results for identical inputs and rules. Preserve actual failures, per-language publication outcomes, and reported usage. Do not invent unmeasured savings or infer efficiency acceptance for an entire job cycle. Do not add review expiration or forced retries.

Limit translation inputs to new text, public documents, language materials, and affected contextual replacements. Exclude the developer's actual `project/` from release inputs and change detection; do not add continuous file watching. Code/permission changes without translation targets still undergo candidate checks and are not recorded as general AI code review. Preserved IDs and per-language `null` reuse existing values. Narrow document context only when section correspondence is certain, including the insertion boundary at its end; otherwise retain full context. Response validation rejects duplicate/missing IDs, changed replacement arguments, and edits to document text not supplied. Reusing an approved translation requires identical translation inputs, release rules, and model settings, plus local response validation against current files. A subsequent build failure need not trigger another translation request, but current candidate checks remain mandatory. Do not record historical usage again as a new call; manual `prepare`/`check` cannot bypass publication review.

Apply new translations only to exact strings and actual syntax ranges. Substring replacement or naive quote scanning must not damage machine identifiers, code escapes, or nested templates. Treat HTML, CSS, and JavaScript embedded in Rust as build inputs; small example checks do not replace translation consistency checks for the complete source. English inputs are `job_cycle start)`, `job_cycle continue)`, `job_cycle end)`, and `job_cycle restart)`; the concept name is **job cycle**. Preserve commands, paths, schema keys, original evidence, and historical input compatibility while localizing UI text, help, errors, HTML, and AI instructions. Release preparation alone must not replace compatibility markers in an active installation.

`skills/link.py` adds only standard links without overwriting existing skills, parent-directory links or MCP settings. Relative links use the actual discovery directory, preserving shared-folder arrangements. `start.command` registers skills after a successful build; public releases include only exact bundled files. Do not expand Git/publication scope to personal `skills/`, `.agents/` materials or credentials; preserve them during updates.

Connect bundled skill documents to both source allowlists and bilingual public-document review/application boundaries. Supply both editions for new guides without reviewing all personal skills. Changed tests' `test_message_references` are read-only references for current messages/catalog values, not new strings or editable paths and not authority for unrelated baseline audits.

After postprocessing fails following approval, `resume` compares saved inputs/baseline with the actual approval event's request key, translation module and reuse provenance, then resumes without a new Codex call. If approval evidence is missing or translation instructions/call modules changed, report instead of automatically recalling Codex. Current local postprocessing repairs may apply, but later source/instruction changes and user-edited translations must not be overwritten or folded into old approval. Preserve original failure/usage provenance and later development changes separately. Retain current candidate checks, translation-asset conflict checks and prepublication file matching. Differences between recovery candidates and current files remain unreviewed for the next review. Store the starting review, originals, baseline and current resume work inputs in one transaction so failures leave no incomplete latest record. JavaScript analysis must finish printing its entire JSON response before successful exit; do not force an exit that truncates large pipe output.

For the project document templates, connect only the nine documents in the shared source `templates/project-doc/` through `REVIEW_DOCUMENTS` and `public_document_path` to review, bilingual materials, and the release's `project/doc/`. `render_tree` must reject any missing document or empty body among the nine, as well as Korean materials that do not match the shared source. English materials must use the results of formal translation review; `validate_public_path` and the generated `.gitignore` must allow exceptions only for those exact nine paths. Do not mix in product code, existing development documents, or DBs, or permit publication of all of `project/`. Re-review changes to shared rules, and do not reset user-specific content at runtime. Verify inclusion in the manifest, actual Git index/commits, and a fresh clone, together with preservation of existing files. See the [project document starter guide](../project/doc/starter.md) for document responsibilities.

<a id="guard-05-17"></a>

## 05-17. Session registration order is not execution order

Validate actual cycle/segment progression and each session work sequence, including A→B→A revisits. The predecessor must be the exact immediately preceding segment of the same cycle; reject duplicates, gaps, and branching. Keep concrete integrity diagnostics within the safe text rendering boundary. A UI relationship check is neither an AI judgment nor execution authority.

<a id="guard-05-18"></a>

## 05-18. Separate host request observation, display and decision

Observe exact parent/child and the unique latest active/inProgress turn with waitingOnApproval through existing Stop/recovery reads, not new polling. This is not interruption/completion proof. Correlate request hashes and actor/turn with the unique original Pre; a received Post or ambiguous candidates cannot identify a current pending request. For write_stdin without a new Pre, preserve actual approval_id, parent_call_id, native session, distinct request count and last observed identity without exposing stdin contents or claiming that the last request is a pending UI item. Prefix approval does not prove individual stdin approval/display.

Keep exact approval/pending-permission WorkRemaining blocked. Report confirmed invisible prompts and check the supported host response path without self-approval, reissue, retries or invented UI causes. Actual completion supersedes wait observation and proceeds to formal return review. Detachment proves neither host cancellation nor process cleanup; require separate supported authority and acknowledgement, preserving late events under their original execution.

<a id="guard-05-19"></a>

## 05-19. Separate automatic product closeout from manual Ody closeout

Root starter/ender and ody_doc/ are manual Ody maintenance; automatic handling covers only the product's nine `project/doc/` documents. Consume actual starter/ender bodies and keep product facts separate from harness Cases and DB execution evidence. New start receipts use `<cycle-id>-project-documents-start-v1`; read a legacy fixed receipt only for its original cycle, preserving raw global identity/hash checks and stored rows.

Before normal FinalClose admission and commit, or permitted failure/user termination after real work, preserve original reason/owner/head and require product-document closeout. Only its current root may add/update the nine exact files; deletion, movement, mixed paths, links, new implementation/checks/delegation and Ody document writes gain no authority. `finish` checks all files' actual hashes, updated/unchanged reasons, actual 02 changes and consumption of the current ender hash. After editing/restoring ender, use the supplied exact cycle/session/turn `project-docs status` before finish. Later file changes invalidate completion.

Late heads must belong to the same canonical prefix and retain authorized original termination intent while requiring fresh review. Real supplementary input follows formal handoff; revoke the old turn and never convert an old session's user-end text into a new session's approval. Normal-to-failure transition requires separate failure review, not a normal completion receipt. Document completion is not FinalClose: deliver the supplied exact summary and let actual Stop recheck head/hashes and commit; normal closure retains protected-command and no-tools-after-success rules. Distinguish no-work omission, unconfigured files, lost initialized files, actual updates, installation and real product acceptance. Do not reorder by first session registration, hide history, or rewrite immutable evidence to make the view appear valid.
