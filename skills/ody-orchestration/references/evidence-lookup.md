# Frame problems through DB queries and delegate only necessary work

The orchestrator follows **query → interpret → instruct → review the actual return**. This does not prescribe a separate runner or new DB functionality. Use currently permitted reads within a formal job cycle and follow the [existing diagnostic/SQL contract](../../../JOB_CYCLE_FLOW.md#cycle-flow-5-2-1). Do not reprint text already read for the same state.

## First decide what you need to verify

| Necessary judgment | Records to check first | Distinctions to preserve |
| --- | --- | --- |
| Current stage, worker, approval and permitted next action | Official status and supplied query paths for the current association | Historical instructions, raw trace or one direct-SQL row cannot create current execution authority. |
| What was instructed and which results were accepted | The relevant cycle's canonical instructions, actual returns, judgments and related record links | Original returns, summaries and acceptance judgments differ. |
| How projects, sessions, job cycles and termination connect | Relevant Project History links and canonical anchors | Similar events in other projects or old cycles are not current facts. |
| Which calls were rejected, started or completed | The cycle/worker/call's trace, execution receipts and the original command's actual result | Distinguish rejection, execution authority, host approval, execution start and completion. Missing intermediate records do not prove zero executions. |
| What actually changed and which checks failed | Currently permitted original changes, checks and observations referenced by the return | Summaries or PASS counts alone cannot establish actual contents or overall success. |

**canonical** means officially adopted and linked instructions and decision records; **trace** means records of actual observations and tool submissions. The DB provides evidence within the scope of what Ody has stored; it does not comprehensively reveal every assigned agent's thoughts, unsaved work, or real-time file state. Also distinguish records available at query time from new events that occur afterward.

## Read only the necessary evidence, in small steps

1. **Identify the target.** Use currently supplied BootstrapRoot, ProjectRoot, cycle, session/turn, worker, attempt, call IDs and DB/read paths. Do not select targets solely by display names, file creation times or the “newest DB.” Do not hard-code personal absolute paths or guessed DB names into instructions.
2. **Check answers already available.** Reuse the last verified state and record/event positions. Refresh relevant portions for new user input, an actual return, a state change or a concrete error. Do not create an observer repeatedly querying the DB or empty polling while only awaiting results.
3. **Narrow from index to body.** First obtain identifiers, kinds, order and body lengths from necessary official-query fields or the relevant DB cycle/record/event range. Read selected evidence's unread bodies/changes through currently permitted commands. Hashes establish identity, not substantive review. A BLOB payload does not justify guessing that it is JSON or text; use current official decoding/read paths.
4. **Connect the original incident.** Compare instruction → worker/attempt → actual call → rejection/start/completion → return → acceptance judgment as needed. Do not mix successes/failures from different attempts, inputs or versions. For records still being produced, record the query time and last verified order; do not fold later changes into the earlier query's facts.
5. **Judge before instructing.** Organize confirmed facts, excluded/remaining causes and missing evidence. The orchestrator completes factual queries the DB can answer. If new reproduction, code investigation, correction or verification is needed, give the current role only that question and necessary evidence. Link record identities, input scope and actual portions to read instead of copying entire historical delegations or DB originals.
6. **Return to current authority.** Queries do not approve state transitions, reruns or worker replacement. Judge effect-producing commands through current official state and the operating skill's recording/review procedures. Query the original execution for unknown effects, use the original native session for an ongoing own command, and use existing event waiting when only a worker's result remains.

<a id="denied-read-scope"></a>

## What an access denial proves

Listing directory contents, reading a known file, copying/writing files, and querying historical DB records are separate actions. Preserve the denied command, target, current assignee/stage, and reason, and describe the failure only for that action. For example, even if listing a backup folder is denied, read the file directly to verify it if its exact document path is already known and the current read contract permits it. Do not repeat the listing or use another language or tool to circumvent the same denial. If no path is known, do not arbitrarily explore the entire folder.

If direct file reading is also denied, record that separate denial as well and request only the exact material or permission needed. Do not start by demanding a new path or termination of the entire task merely because the cause is unknown; continue independent work that is currently possible. Reading a document does not grant write or assignment authority over the copy destination. Historical DB records must also be assessed separately under that DB's official read contract; do not treat successful file reading as authorization to access them.

## When using SQL directly

Use a single non-interactive query in the form `sqlite3 -readonly -safe -init /dev/null '<DB>' '<SELECT>'` with the exact DB path currently permitted. This notation describes the format before the actual path and query are filled in. Quote DB/SQL values correctly, and do not concatenate dynamic values into shell code. Only when the schema is unknown, check the relevant tables and columns once, then reuse the structure verified for this version. Instead of `SELECT *`, a full dump, or exploration of unrelated cycles, select the necessary columns and set conditions, ordering, and a row limit appropriate to the output budget. A row limit alone does not make large body output small.

The following query starting points were verified in the development-version source on 2026-10-29. Do not assume that the names below necessarily exist in other installed versions.

| Data | Current structures available for selection and their use |
| --- | --- |
| canonical DB | `cycle_heads(cycle_id, last_order, state_hash)` and the following fields in `canonical_sources`: `cycle_id`, `record_id`, `cycle_order`, `source_ref`, `stage`, `role`, `kind`, `captured_at`, and runtime identity fields. First select the relevant cycle/record and the required order range. Use `length(payload)` and `hex(payload_hash)` only to check length/identity; follow the official read path for interpreting BLOB bodies and relationships and verifying integrity. Do not assign names to integer kind/role values by guessing. |
| raw trace DB | The following fields in `development_trace_entries`: `cycle_id`, `event_id`, `id`, `kind`, `role_name`, `summary`, `body`, `metadata_json`, `sequence_no`, `content_hash`. Narrow the query by the relevant cycle and event/assignee associations, and read only the necessary body sections. Do not assume that canonical `cycle_order` and trace `id/sequence_no` use the same ordering system. |
| Project History | Links among the project, formal session, logical cycle, session segment, and canonical anchor. Cross-check identifiers provided by the current official query, and do not treat summary projections as substitutes for canonical originals or current permissions. |

Record query errors while distinguishing SQL syntax, path, permission, locking, and missing-data issues. Do not modify, copy, or initialize the DB, or clean up the journal/WAL, to make a query succeed. Do not repeat the same failure or use direct DB reads to bypass official integrity or authorization denials. Do not conclude that “nothing was executed” or that “the assigned agent failed” solely because no rows were read.

## When additional instructions are needed

A subordinate agent is not necessarily limited to speaking only once. Ody provides a formal path for giving follow-up instructions to the same agent after reviewing its actual return. However, do not default to informal questions that ask the agent to explain information already present in the records. For new observations that the DB cannot provide or actual omissions in a return, use the existing omission-reporting, return-review, and follow-up instruction contracts to define a concrete task and completion criteria. Do not insert new modification work into a running agent's task or bypass this through `send_message`. Keep the existing Stage 8 input-review notification exception within its original scope in the operating skill.
