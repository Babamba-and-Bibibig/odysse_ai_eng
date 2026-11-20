# Executable input assistance

Use the installed executable supplied in current actionable `assistance.argv_prefix`; invoke it as one standalone command. Implementation is compiled from `systems/ody-assist/`, so a Python wrapper is unnecessary. The current root and assigned worker may transform already-observed JSON, including managed Stage 8. Other actors, arbitrary file inputs, redirects and extra commands receive no new permission.

`<installed-ody> assist <operation> --input-json <JSON> --max-bytes <budget>`

For input larger than the host's command-line capacity, use `--input-stdin true` instead of `--input-json`, send the already-observed JSON through the native command's standard input, and close input with EOF. Keep the same command session until it finishes. This does not authorize shell redirects, file reads or another interpreter; use only a standard-input surface already permitted for the current actor.

Choose needed fields before paging, then measure the actual serialized selection inside the tool. Set the budget within the remaining **combined** delivery capacity: individually fitting replies can overflow when returned together with JSON escaping, metadata and wrapper text. The response contains `text`, `sha256`, `byte_length`, `offset`, and `next_offset`; `--max-bytes` covers this reply's complete serialized JSON and final newline, not the outer tool's other results. Bytes are not token counts; also respect the actual inner and final token limits, splitting the selection when capacity is uncertain. Return only needed values or unread text; keep originals and computed comparisons in tool variables.

Continue the same source with `--offset <next_offset> --sha256 <sha256>` while `next_offset` is not null. Track the source/hash and the range actually reviewed; a hash alone is not a read receipt. On source change, use the new hash and its own ranges, preserving the earlier evidence; do not apply an old cursor to new text. A missing or denied source is not already reviewed. Read required text through its actual end, including a long single line or an unexpected extra line; do not use a guessed line count as completeness. Reassemble split JSON inside the tool before interpreting it. If only delivery was truncated, recover the missing required range from the captured same-source result or supplied exact `output read` reference rather than repeating the full response. A helper does not make a previously denied source readable.

| Operation | Actual input and use |
| --- | --- |
| `page` | `{"text":<already obtained exact UTF-8>}`. Read all required text in nonoverlapping byte ranges, including a long single line. |
| `select` | `{"documents":[{"id":<source>,"value":<observed JSON>}],"pointers":["/metadata/actor", ...]}`. Use explicit JSON pointers; absent and null are separate. Unselected nested bodies are omitted. |
| `commands` | The inner actionable `status.next_operation`. Consume original argv/bindings, state, cwd prefix and execution conditions. Do not infer extra `--help`, `--version`, Git or interpreter permissions. |
| `delegation` | Exact `cycle prompt --format fields` result. For Stage 6/7 supply `evidence:[{source:<actual source reference>,text:<actual findings or implementation return>}]` and the supplied `code_evidence_read_argv`. New Stage 7 prompts already carry the exact correction return in `cautions`; the helper extracts it and the supplied read argv when explicit values are absent. Review `missing`, read the actual basis, and send the preserved fields/evidence once. IDs alone are insufficient. Existing Stage7 `correction_source` remains authoritative; do not invent `correction_bases` in that work-input envelope. |
| `definition` | `{"definition":<proposed actual managed definition>}`. At preparation, inspect the actual schema/example and validate the proposed definition once when needed: `definition.frozen` is an object containing `source`, `envelope` and `binary` arrays, with the actual required inputs in all three (including the binary), and each check's `dependencies` is an array. Read these groups, commands and acceptance before making the semantic environment decision. Correct the identified field after rejection; do not resubmit unchanged input or repeat validation at every step. This does not capture files, prepare a product or alter a locked definition. |
| `verification` | Pass `{verification_view: prep, selections}` for the actual preparation object with top-level `checks`, or use `status.next_operation.verification_view` in that field. A `review` wrapper is invalid. Inspect `missing_reviewed_changes`, full observed checks and `input_review`. Write your own impact reasons; missing review does not imply Execute. Preserve actual `rerun_request` and engine candidates/blockers. Later input uses the supplied official `verification review-inputs` operation. |
| `diagnostic` | `{"facts":[{source,actor,stage,attempt,command,proposal,outcome,error,return,execution_receipt,limitations}]}`; include only facts actually available. The helper leaves cause unassessed. Distinguish a proposed/rejected call, process result and adopted return in the report. |
| `case-append` | `{"existing":<exact current Case file>,"addition":<new problem block>}`. Recheck `before_sha256`, apply the prepared append-only `patch` once through the current root's existing allowed patch tool, and verify unchanged existing bytes plus `after_sha256`. The helper does not write. A changed original requires re-preparation, not deletion/cleanup of prior text. |

If the host truncates a large hook context, its first line supplies `output read` argv. This reads the exact **Ody-produced response for that call** from its own hash-bound store, with original workspace/session/agent attribution. Continue with the returned hash/cursor. Keep the original response's control, source and version meanings; a newer `cycle status` is not the old call. Do not read arbitrary `hook_outputs` paths or widen temporary-directory access. A cache error means that exact fallback is unavailable, not that the original source was corrupt.

<a id="displaying-a-current-status"></a>

### Displaying a current status

In the same tool call that received a complete, successfully parsed status, keep it in a tool variable and return the decision view below. Use the current object for commands. After a return, input, or transition, use the new head and its argv. For document diffs first use `git -C <root> ls-files --error-unmatch -- <exact path>` to establish which repository tracks the file.

```js
function decisionView(status, reviewed) {
    const op = status.next_operation;
    if (op?.view !== "actionable") return status;
    const view = { ...op };
    for (const key of ["refresh_argv", "refresh_argv_bindings", "details_argv", "details_argv_bindings"]) {
        delete view[key]; // Available from the retained current status.
    }
    if (op.guidance_sha256 && reviewed?.guidance_sha256 === op.guidance_sha256 &&
        typeof reviewed.project_shell_command_usage === "string" &&
        op.project_shell_command_usage === reviewed.project_shell_command_usage &&
        op.assistance && JSON.stringify(op.assistance) === JSON.stringify(reviewed.assistance)) {
        delete view.project_shell_command_usage;
        delete view.assistance;
    }
    return { ...status, next_operation: view };
}
```

Pass `reviewed` from the original two guidance fields actually read in full in this receiver's current context. Promote them to reviewed only after the bounded outer delivery is confirmed complete. Missing data, truncation or compaction starts with no reviewed fields. The guidance digest binds both values to the cycle, receiver, turn and compaction epoch. A digest alone is insufficient. Store the whole current status separately before selecting or paging the decision view to fit the combined output budget. A failure, partial result, reused-field receipt or terminal control retains its original meaning. Consume exact command fields from the retained current object when needed.

<a id="usage-and-cost"></a>

## Usage and cost

Use this section when explaining usage or cost from existing observations; it adds no collection or accounting process. Distinguish normal task work, Ody disruptions, operator/helper errors and unobserved portions. Report official totals with their provider/source, actor coverage, interval/cutoff and aggregation basis. Do not add cumulative snapshots or subtotals already included in a total. `cached_input` and `cache_write_input` are within `input`, `reasoning_output` is within `output`, and `total = input + output`; do not add these components again. These relationships do not prove billing, unique-call coverage or cause attribution.

Without event-level measurements, report the categories and mark their tokens, time and savings unmeasured. Counts of proposals/rejections are not counts of executed tests or independent bugs. Requested wait timeouts, output bytes and fewer calls do not establish elapsed time, token or monetary savings. Missing values remain unknown, not zero or an inferred share; unavailable usage does not block delivery or closure.

For a requested investigation of a supplied total, first bind the original cycle, installed revision, covered sessions, interval and distinct response IDs. Read those originals selectively once and associate each response's input/cached/output/total with its actual tool events. Classify preparation, review, execution or own-command waiting only where the evidence distinguishes them; leave overlapping or missing boundaries unclassified. Do not mix per-response values with cumulative snapshots, count the same response in multiple role totals, or substitute current maintenance costs for the recipient's run. If originals are absent, retain the reported total as reported and the reconciliation as unperformed. Do not add a collector, observer, accounting API or estimated savings to fill that gap.
