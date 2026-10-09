# Ody — English edition

**Source available · Noncommercial only**

Ody connects a Codex development task to its plan, delegated work, review, tests, evidence, and HTML report. This repository is the English source edition. It contains no developer projects, databases, credentials, machine settings, or installation state.

## Requirements

- macOS, Git, Rust/Cargo with Rust 1.85 or newer, and Python 3 for evidence processing.
- A trusted Codex workspace with the hook events and native multi-agent tools used by [WORKFLOW.md](WORKFLOW.md). Ody requires these capabilities; a successful Rust build does not establish that a different Codex host supports them.
- Access to the configured agent model. The supplied role instructions use `gpt-6.1-sol` with `high` reasoning. If unavailable, resolve the model setting explicitly instead of silently substituting another model.

This initial source edition targets the macOS workflow. Windows support, signed binaries, and verification on other hosts are not claimed. You build the executable locally; there are no binary downloads or automatic installations.

## Build and install

Clone this repository into the directory that will remain your Ody workspace, then run:

```sh
cargo build --release -p ody-bootstrap
bash start.command
```

The installer uses this workspace's `target/release/ody`, creates an empty independent `project/` repository if needed, and installs Ody hooks. It creates your local `.xavi/` and `.codex/` state; those directories are not supplied by the publisher. Follow the installer's fresh-session notice when applicable, trust this workspace in Codex, and ask Codex to read `starter.md`.

An existing nonempty `project/` without its own Git repository is not adopted automatically. Preserve your files and prepare their repository deliberately. Never copy another user's `.xavi/`, `.codex/`, installation receipt, or databases into this workspace.

## Start a task

Ask Codex to read `starter.md` first. Reading that file does not start a job cycle. When ready, send a real task containing the exact start marker:

```text
job_cycle start) Describe the product task, constraints, and required checks here.
```

Review the overall plan. The exact continuation marker is `job_cycle continue)` and applies only to Stage 3 plan approval or correction. Ody keeps working through the report and final delivery once the task is approved. If a blocked cycle requires manual handoff, use `job_cycle restart)` as instructed. To terminate a cycle, the entire message after trimming whitespace must be `job_cycle end)`.

Full authority, role, recovery, and final-delivery rules are in [WORKFLOW.md](WORKFLOW.md). The product you develop belongs in `project/`; Ody's code, reports, and execution records belong to the Ody workspace.

## Updates and local data

Keep using this language edition. Preserve your changes and local data before updating the source. Build the updated source and run `bash start.command` again. The installer reuses the existing installation identity when supported. An update is not permission to delete databases, replace local configuration, or rewrite history. Do not swap language editions over an existing installation or translate stored evidence.

`distribution/source-manifest.json` identifies the engine source and generated files. [Architecture](ody_doc/00_base_code_structrue.md), [protected behavior](ody_doc/05_read_before_path_that.md), and [current limitations](ody_doc/03_defects_and_cases.md) support independent maintenance.

## License

The original Ody materials are licensed under [OdysseAI Non-Commercial License 1.0](LICENSE). Noncommercial study, use, modification, and redistribution are permitted under its terms. Commercial products or services, paid customer work, and internal operations of a for-profit business are prohibited. The English license text is authoritative. Third-party components retain their own terms; see [THIRD_PARTY_NOTICES](THIRD_PARTY_NOTICES). Earlier copies distributed under different terms retain the rights previously granted.

This is source-available software with a noncommercial restriction, not an unrestricted open-source license.
