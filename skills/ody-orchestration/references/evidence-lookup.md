# Frame problems through DB queries and delegate only necessary work

The orchestrator follows **query → interpret → instruct → review the actual return**. This does not prescribe a separate runner or new DB functionality. Use currently permitted reads within a formal job cycle and follow the [existing diagnostic/SQL contract](../../../JOB_CYCLE_FLOW.md#cycle-flow-5-2-1). Do not reprint text already read for the same state.

## First identify the judgment needed

| Necessary judgment | Records to check first | Distinctions to preserve |
| --- | --- | --- |
| Current stage, worker, approval and permitted next action | Official status and supplied query paths for the current association | Historical instructions, raw trace or one direct-SQL row cannot create current execution authority. |
| What was instructed and which results were accepted | The relevant cycle's canonical instructions, actual returns, judgments and related record links | Original returns, summaries and acceptance judgments differ. |
| How projects, sessions, job cycles and termination connect | Relevant Project History links and canonical anchors | Similar events in other projects or old cycles are not current facts. |
| Which calls were rejected, started or completed | The cycle/worker/call's trace, execution receipts and the original command's actual result | Distinguish rejection, execution authority, host approval, execution start and completion. Missing intermediate records do not prove zero executions. |
| What actually changed and which checks failed | Currently permitted original changes, checks and observations referenced by the return | Summaries or PASS counts alone cannot establish actual contents or overall success. |

**Canonical** means officially accepted/linked instruction and judgment records; **trace** means actual observations and tool submissions. The DB provides evidence within what Ody stored, not an exhaustive view of every worker's thoughts, unsaved work or live file state. Also distinguish records at query time from subsequent new events.

## Read the necessary evidence in small selections

1. **Identify the target.** Use currently supplied BootstrapRoot, ProjectRoot, cycle, session/turn, worker, attempt, call IDs and DB/read paths. Do not select targets solely by display names, file creation times or the “newest DB.” Do not hard-code personal absolute paths or guessed DB names into instructions.
2. **Check answers already available.** Reuse the last verified state and record/event positions. Refresh relevant portions for new user input, an actual return, a state change or a concrete error. Do not create an observer repeatedly querying the DB or empty polling while only awaiting results.
3. **Narrow from index to body.** First obtain identifiers, kinds, order and body lengths from necessary official-query fields or the relevant DB cycle/record/event range. Read selected evidence's unread bodies/changes through currently permitted commands. Hashes establish identity, not substantive review. A BLOB payload does not justify guessing that it is JSON or text; use current official decoding/read paths.
4. **Connect the original incident.** Compare instruction → worker/attempt → actual call → rejection/start/completion → return → acceptance judgment as needed. Do not mix successes/failures from different attempts, inputs or versions. For records still being produced, record the query time and last verified order; do not fold later changes into the earlier query's facts.
5. **Judge before instructing.** Organize confirmed facts, excluded/remaining causes and missing evidence. The orchestrator completes factual queries the DB can answer. If new reproduction, code investigation, correction or verification is needed, give the current role only that question and necessary evidence. Link record identities, input scope and actual portions to read instead of copying entire historical delegations or DB originals.
6. **Return to current authority.** Queries do not approve state transitions, reruns or worker replacement. Judge effect-producing commands through current official state and the operating skill's recording/review procedures. Query the original execution for unknown effects, use the original native session for an ongoing own command, and use existing event waiting when only a worker's result remains.

## Direct SQL

Use a single noninteractive query in the form `sqlite3 -readonly -safe -init /dev/null '<DB>' '<SELECT>'` against the exact currently permitted DB path. This is a format illustration before substituting actual paths and queries. Quote DB/SQL values correctly; do not concatenate dynamic values as shell code. Inspect relevant tables/columns once only when the schema is unknown, then reuse the structure verified for this version. Instead of `SELECT *`, full dumps or unrelated-cycle exploration, choose necessary columns, conditions, ordering and row limits fitting the output budget. A row-count limit alone does not bound large body output.

The following query starting points were identified in development source dated 2026-10-29. Do not assume these names necessarily exist in other installed versions.

| Material | Available structure and use |
| --- | --- |
| Canonical DB | `cycle_heads(cycle_id, last_order, state_hash)` and `canonical_sources` fields `cycle_id`, `record_id`, `cycle_order`, `source_ref`, `stage`, `role`, `kind`, `captured_at`, and runtime identity fields. First select the relevant cycle/record and necessary order range. Use `length(payload)` and `hex(payload_hash)` only for length/identity; official read paths own BLOB-body/relationship interpretation and integrity validation. Do not guess names for integer kind/role values. |
| Raw trace DB | `development_trace_entries` fields `cycle_id`, `event_id`, `id`, `kind`, `role_name`, `summary`, `body`, `metadata_json`, `sequence_no`, `content_hash`. Narrow by the cycle and event/worker relationship and read only needed body portions. Do not assume canonical `cycle_order` and trace `id/sequence_no` share an ordering system. |
| Project History | Links among projects, formal sessions, logical cycles, session segments and canonical anchors. Compare identifiers supplied by current official queries; do not substitute summary projections for canonical originals or current authority. |

Record query errors separately as SQL-format, path, permission, locking or missing-material problems. Do not modify, copy or initialize the DB, or clean journals/WAL to make a query succeed. Do not repeat the same failure or bypass official integrity/authority denials with direct DB reads. No returned rows alone establishes neither “nothing executed” nor “worker failure.”

## When additional instructions are necessary

Delegates are not necessarily limited to speaking once. Ody provides formal follow-up to the same worker after actual return review. Nevertheless, informal questions asking workers to re-explain recorded information are not the default route. For new observations unavailable from the DB or actual return omissions, formulate concrete tasks and completion conditions through existing omission-report, return-review and follow-up contracts. Do not insert new correction work into an active assignment or bypass the route with `send_message`. Preserve Stage 8's existing input-review notification exception within the operating skill's original scope.

## Verification scope

During this document's preparation, `apps/ody-bootstrap/src/project_context.rs::resolve_restart_pointer`, `canonical_cycle_entrypoint.rs`, `systems/evidence-db/src/canonical_evidence/sqlite_canonical_evidence_store.rs`, `project_history/schema_definition.rs`, `development_trace/sqlite_raw_evidence_reader.rs`, `systems/project-system/src/codex_hook/workspace_scope.rs::readonly_sqlite_database/ody_database` and the existing job cycle contract were compared statically. No actual user DB was opened and no complete job cycle was executed for verification. No new query engine, DB tables, permissions, observers or continuous model calls were added.
