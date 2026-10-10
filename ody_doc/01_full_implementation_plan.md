# Product goals and acceptance criteria

Ody supports the user's approved ten-stage workflow, connecting real instructions, returns, judgments, changes, checks, and reports to their evidence. The AI retains substantive judgment; deterministic storage and comparison belong to code.

1. Keep the five ownership areas and independent product repository described in [00](00_base_code_structrue.md).
2. Complete approved job cycles through reporting and exact final delivery while preserving explicit user waits, interruption, termination, and uncertain execution effects.
3. Preserve actual failures, UNRUN items, original evidence, durable order, source linkage, and the distinction between a return and its acceptance.
4. Present useful structured development results alongside precise access to their original evidence. Derived explanations never replace that evidence.
5. Reduce unnecessary rereading, transcription, repeated queries, and model round trips without removing required review, authority, or evidence. Measure actual usage before claiming savings.
6. Supply this independently usable English source edition. Use the concept name **job cycle** and the inputs `job_cycle start)`, `job_cycle continue)`, `job_cycle end)`, and `job_cycle restart)`. Keep its functional behavior aligned with the Korean edition while preserving commands, schemas, raw evidence, and historical input compatibility. Provide UI text, help, errors, HTML reports, AI instructions, and required documents in English; source developer comments may remain English. Do not add a runtime language toggle.
7. Distribute source and database-creation/migration code, not publisher databases, projects, settings, receipts, credentials, machine paths, or build artifacts. Users build and install locally.
8. Apply the original-material noncommercial terms consistently while preserving independent third-party terms and previously granted rights.

Acceptance distinguishes source changes, focused tests, compilation, installation, actual host behavior, browser rendering, and complete real tasks. A successful build or local test does not prove cross-platform or end-to-end support. Record unknown/unrun conditions instead of inventing success or estimated efficiency.

Local source builds on macOS and Linux are part of this edition; the launcher builds before installing. Users must first prepare Rust 1.88 or later and required OS tools, including a C compiler. Favor minimal setup on Linux; HTML reports can be opened using the local URL returned by `report start`. For a headless remote environment, use an SSH tunnel with the same port and follow the edition's README guidance. Published binaries, automatic binary downloads, GitHub Actions, signed/notarized applications, and native Windows support are outside its scope. Record the exact tested OS and architecture, and distinguish those checks from a complete Codex job cycle. New providers, architecture changes, and unrelated automation require actual user-approved scope.

Use [03](03_defects_and_cases.md) for active work and [04](04_next_session_work.md) for a user-designated next task. This goals document does not grant execution authority.
