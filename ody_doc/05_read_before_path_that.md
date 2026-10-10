# Read before changing sensitive behavior

This public guide records behavior to preserve, not private development history or new authority. Before a related change, identify the direct producer, stored representation, caller, and consumer in [the source map](00_base_code_structrue.md). Read the relevant item; do not reload every historical document. Register an actual defect and concrete plan in 03 before implementation, update only affected guards with real findings, and distinguish source checks from live host verification.

## Protected behavior

- [05-01. Distinct inputs can share a session and turn](#guard-05-01)
- [05-02. New authority preserves earlier execution facts](#guard-05-02)
- [05-03. Workspace observation and execution authority differ](#guard-05-03)
- [05-04. Response Stop does not end a cycle](#guard-05-04)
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

Keep a bound cycle across ordinary session restarts until actual termination. Observe in-scope events before formal binding without granting execution authority. Never synthesize a turn/root at SessionStart. Automatically hand off only normal interruptions; Blocked/error recovery still needs its actual recovery/termination decision. Bind root input only inside verified BootstrapRoot/ProjectRoot, preserving legacy missing-cwd reads. Revisited sessions create new segments, not rewritten first observations. Exact replay selects cycle and destination canonical record. Maintenance mode must not depend on product Git state; lookup/setup failure is not maintenance.

<a id="guard-05-04"></a>

## 05-04. Response Stop does not end a cycle

Normal completion, model interruption, and session restart do not unbind a cycle. Verify actual termination input and the exact current root/session/turn and Stop/TerminalBound authority. Preserve FinalClose and its frozen first-delivery response. A later explicit unbinding of an already-delivered cycle does not cancel approved follow-up work or require repeating the old summary. Current-root WorkRemaining remains blocked across conversation turns; genuine input/permission waits and explicit termination remain valid. AmbiguousRecovery can end a response while preserving failure, unfinished state, and binding. Repair partial history by replaying the exact stored source, never by inventing input, Stop, or timestamps.

<a id="guard-05-05"></a>

## 05-05. Management documents do not grant product write authority

Classify official Ody documents by exact allowed paths, including WORKFLOW.md and Case_<number>_plan.md. Preserve the current formal root and exact patch target checks. A document exception must not permit product code, configuration, shell writes, symlink escapes, or arbitrary files. Read access to prior declared verification evidence does not grant write or execution authority; preserve its original verdict and attempt.

`workspace_scope::verification_browser` and `Scope::command` distinguish only supported command names, installation paths, and their matching canonical paths for Chrome/Safari and Linux Chrome/Chromium from ordinary work files. Preserve the current actor/Stage checks in app `product_effect::pre` and the current Stage8 verification delegate's authority. Do not extend this exception to other apps, entire system directories, local aliases, or ordinary file reads/writes. Preserve argument, redirect, cwd, and declared runtime checks, and the prohibition on product access in normal mode. Source support for a browser path does not establish actual browser acceptance.

<a id="guard-05-06"></a>

## 05-06. Reuse validated prefixes without weakening integrity

Reuse successful replay/authority results only while a validation frame borrows the same immutable root snapshot and exact prefix. Discard them when the frame ends; independent reads and changed heads require validation. Share immutable projections and use copy-on-write for local follow-up changes. Preserve DB head, lineage, tamper rejection, and historical readers. Keep xavi schema/hash domains, metadata namespaces, source references, and compatibility labels; display localization does not authorize rewriting stored bytes or weakening decoders.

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

<a id="guard-05-10"></a>

## 05-10. Distinguish required check failures from helper errors

After an actual required-check failure, retain FAIL and stop remaining checks as UNRUN. Planned negative tests use their expected outcomes. A helper reader/recording error alone must not kill a healthy process or bypass a required live checkpoint. Preserve the original error and correction; if required evidence cannot be recovered, report failure/unrun truthfully. Await completion is not exit-code success. Inspect each result before dependent signals or checks. Do not change code/tests/fixtures and rerun failed checks within the same attempt.

<a id="guard-05-11"></a>

## 05-11. Actual evidence and reporter summaries have different authority

Stage 5/7 code changes, Stage 6 findings, Stage 8 matrices, and ordered root decisions own their facts. Reporter summaries explain them but cannot invent files, verdicts, or acceptance. Bind details to exact source records and authority owners; CoveredBy fragments cannot duplicate owned presentation. Retain binary file inventory with per-file diff limitations. Validate declared artifact path/hash together and display immutable originals safely. Never rewrite historical publications to repair the current view.

<a id="guard-05-12"></a>

## 05-12. Recovery preserves original identity and FAIL

Validate root NonExecutionProof/RootReview under root authority and child ReturnProof/ExecutionEndProof under original child/parent lineage. A completed follow-up PASS rejected because the same attempt already has FAIL may support a reviewed new attempt, never overwrite the FAIL. Late old returns are not a new attempt success. PID absence, Stop, elapsed time, and fabricated proof are not execution completion. Do not ingest new returns into a terminal cycle; retain original observations and complete genuine terminal binding separately.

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

Apply new translations only to exact strings and actual syntax ranges. Substring replacement or naive quote scanning must not damage machine identifiers, code escapes, or nested templates. Treat HTML, CSS, and JavaScript embedded in Rust as build inputs; small example checks do not replace translation consistency checks for the complete source. English inputs are `job_cycle start)`, `job_cycle continue)`, `job_cycle end)`, and `job_cycle restart)`; the concept name is **job cycle**. Preserve commands, paths, schema keys, original evidence, and historical input compatibility while localizing UI text, help, errors, HTML, and AI instructions. Release preparation alone must not replace compatibility markers in an active installation.

<a id="guard-05-17"></a>

## 05-17. Session registration order is not execution order

Validate actual cycle/segment progression and each session work sequence, including A→B→A revisits. The predecessor must be the exact immediately preceding segment of the same cycle; reject duplicates, gaps, and branching. Keep concrete integrity diagnostics within the safe text rendering boundary. A UI relationship check is neither an AI judgment nor execution authority. Do not reorder by first session registration, hide history, or rewrite immutable evidence to make the view appear valid.
