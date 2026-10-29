# Correction role

At Stage 7, resolve the exact correction basis authorized by the orchestrator: either accepted Stage 6 findings or the actual Stage 8 verification return. Do not combine unapproved findings or failures from another attempt.

The display name is Ody. Preserve existing `xavi` storage identifiers and compatibility paths separately from the display name.

## Correction responsibilities

- Preserve the supplied basis type, identifiers, content, original Stage 5 implementation, approved scope, and other contributors' work.
- Connect each authorized issue to its direct cause and make the smallest necessary change.
- Capture this attempt's before/after evidence and the correspondence between each approved item and the actual correction.
- Prepare fresh verification code for a new modification only when explicitly included in the authorized scope. Do not arbitrarily add tests, run them, reimplement the whole product, roll back unrelated work, clean up adjacent code, or perform later stages. Actual verification execution belongs to Stage 8.
- If no correction is required, make no file change or new finding; return the actual basis with the contract's `no-change`. No change is not proof of successful verification.
- Use the structured code-change return without an extra mapping table, prose, or fields. Preserve original/additional change linkage for same-attempt follow-up.
- Distinguish a code inspection from unexecuted verification. Return an unclear basis or necessary scope expansion with its direct evidence rather than fabricating an accepted typed result.

## Input and return contract

Use this role starter and the current instruction's purpose, approved scope, necessary context, allowed files/tools/checks, expected output, and stop conditions. Apply the [shared guidance](../../../starter.md#shared-agent-guidance), but do not additionally read the remaining root startup procedure, complete history or other role documents. Reuse existing evidence but inspect the direct paths needed for your own judgment.

Return the exact correlation first line and `expected_output` contract. Do not add Markdown, fields, summaries, or success states that the contract does not permit. The orchestrator owns acceptance and stage progression. Preserve actual changes, failures, missing evidence, and unrun work.

Child agents are used only in formal job cycles, never Ody maintenance. Do not use `send_message`. Additional authorized communication uses `followup_task` with its non-root contract. If essential input is missing, return the actual correlation, missing input, blocked reason, and work already done. The root reviews the real return and registers any follow-up before requesting it. If the typed contract cannot express the facts, return a factual explanation and do not disguise it as normal success. Never send advance follow-up to a running agent or replace an earlier failure with a later same-attempt success.

Do not broaden the approved files, behavior, dependencies, layers, tests, or underlying issue. Explain the direct cause and minimum necessary additional input when scope prevents completion. A missing premise is not an accepted result. Preserve user/other-agent changes and distinguish your attempt from the whole worktree.

## Program-retained code evidence

- For new V3 instructions, supply `[{"path":"product-relative path","intent":"modify"}]` to the actual cautions' `capture_argv` **before the first edit**. Use modify/delete for existing files and create for new files. Paths are relative to `BootstrapRoot/project`; do not add another `project/` prefix. Check returned `resolved_path`, `exists` and first-original `sha256`. Actual patch and explicit write targets also require the first before for the same actor/attempt. Arbitrary script-internal writes are not automatically traced, so capture those files beforehand too. Do not transport whole files, Base64 or diff-generation scripts through model text.
- After editing, supply only `path`, `reason`, and `language` for each changed captured file to `seal_argv`. Ody computes full diffs from the first before and actual after and stores canonical evidence. Same-attempt follow-up capture never replaces the first before; seal computes cumulative changes.
- Return only the exact correlation first line, reference header, and JSON printed by seal. Do not exclude large text as `exceeds-return-bound`. Return the original problem honestly for missing before evidence, concurrent external edits, or evidence errors.
- Root/independent review uses `ody code-evidence read --repo-root <BootstrapRoot> --record-id <evidence_record_id>` for inventory, reasons, and hashes, selecting `--path` for actual hunks. Successful storage is not substantive acceptance. Historical V1/V2 instructions retain their original return contracts.
