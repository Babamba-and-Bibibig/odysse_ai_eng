# Ody — English edition

This document guides English-edition prerequisites, installation, starting a task, updates and terms of use. Read it for first use or environment updates; begin the AI’s work procedure with [starter.md](starter.md).

**Source available · Noncommercial only**

Ody connects a Codex development task to its plan, delegated work, review, tests, evidence, and HTML report. This repository is the English source edition. It contains no developer projects, databases, credentials, machine settings, or installation state.

## Requirements

- macOS or Linux, Git, Rust/Cargo with Rust 1.88 or newer, a C compiler, Bash, Python 3, and `shasum`.
- A trusted Codex workspace with the hook events and native multi-agent tools used by [JOB_CYCLE_FLOW.md](JOB_CYCLE_FLOW.md). Ody requires these capabilities; a successful Rust build does not establish that a different Codex host supports them.
- Access to the role-specific models and reasoning settings specified in [Delegation](skills/ody_skills/SKILL.md#delegation). Actual creation arguments must follow that contract; report unavailable settings rather than substituting another combination.

The distribution contains source only. `start.command` builds it on your computer; compiled executables, Rust toolchains, databases, and developer settings are never shipped. Native Windows is currently unsupported because the runtime uses Unix filesystem and process APIs. WSL is a Linux environment, but its complete Codex workflow has not been validated.

Release builds were checked with Rust 1.88 on macOS ARM64 and Debian 12 ARM64. Both language editions passed focused Linux report HTTP, browser argument/authority, and hook-command checks. Other CPU architectures, desktop browser rendering, and a complete job cycle on a new user's Codex host remain unverified.

### Linux: one-time preparation

On Debian/Ubuntu, install the basic tools once:

```sh
sudo apt update
sudo apt install -y build-essential pkg-config git curl ca-certificates python3 ripgrep libdigest-sha-perl
```

If Rust is missing, use the [official Rust installer](https://rust-lang.org/tools/install/), then open a new terminal or load its environment:

```sh
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
. "$HOME/.cargo/env"
```

Install and sign in to [Codex CLI](https://developers.openai.com/codex/cli) if needed. Ody does not require a separate web server, Node.js, or a browser installation to build and serve reports. On other Linux distributions, install the equivalent packages. On macOS, install Apple's command-line developer tools (`xcode-select --install`) and ensure the commands in Requirements are available.

## Build and install

Clone this repository into the directory that will remain your Ody workspace, then run:

```sh
bash start.command
```

This command checks the required tools, builds the locked source into this workspace's `target/release/ody`, prepares an independent `project/` repository if needed, and installs Ody hooks. It initializes the repository when the project directory is empty or contains only the nine default `doc/` files whose hashes exactly match the release manifest, preserving those documents. A failed build stops before installation settings change. It creates your local `.xavi/` and `.codex/` state; those directories are not supplied by the publisher. In Codex, trust this workspace and review the installed hooks with `/hooks` as described in the [official hook guide](https://learn.chatgpt.com/docs/hooks). Follow the fresh-session notice, then ask Codex to read `starter.md`. A successful install does not by itself prove that the host has loaded the hooks and native subagent tools.

For a build without installation, use `cargo build --release --locked -p ody-bootstrap`.

For manual installation after changing hook code, checking installation results, fresh-session conditions and troubleshooting,
follow [Installing after hook changes](ody_doc/hook-installation.md) in order.

A `project/` without its own Git repository is not adopted automatically if default documents were changed or removed, or if extra files or linked files are present. Preserve your files and prepare their repository deliberately. Rerunning the launcher retains an existing independent repository and user documents without resetting them to templates. Never copy another user's `.xavi/`, `.codex/`, installation receipt, or databases into this workspace.

### Open an HTML report

After a job cycle has published a report, its final response includes a local URL. Open that URL in your browser; no extra server configuration is needed. You can also start the report server and obtain its `project_report_url` without a GUI:

```sh
./target/release/ody report start --repo-root .
```

On a desktop, `./target/release/ody report open --repo-root .` opens a private Chrome/Chromium window. Linux searches the standard `/usr/bin/google-chrome`, `/usr/bin/google-chrome-stable`, `/usr/bin/chromium`, and `/usr/bin/chromium-browser` paths. Use your existing browser with the URL if these are unavailable; installing another browser is optional. macOS uses the standard Google Chrome application path. Reports are produced by the job cycle; these commands do not invent a report for an empty workspace.

For a remote Linux machine, choose the same free port on both ends. Run this on the Linux machine:

```sh
./target/release/ody report start --repo-root . --port 43123
```

Then run `ssh -N -L 127.0.0.1:43123:127.0.0.1:43123 user@server` on your own computer and open the returned `http://127.0.0.1:43123/index.html` URL there. Replace `user@server` with your SSH destination. If a server is already running on another port, use the port in its returned URL for both sides of the tunnel. The report server stays on loopback; keep the matching port so its Host/Origin checks remain valid. Stop it with `./target/release/ody report stop --repo-root .` when finished.

## Start a task

Ask Codex to read `starter.md` first. Reading that file does not start a job cycle. When ready, send a real task containing the exact start marker:

```text
job_cycle start) Describe the product task, constraints, and required checks here.
```

Review the overall plan. The exact continuation marker is `job_cycle continue)` and applies only to Stage 3 plan approval or correction. Ody keeps working through the report and final delivery once the task is approved. If a blocked cycle requires manual handoff, use `job_cycle restart)` as instructed. To request termination, include the exact contiguous marker `job_cycle end)`; surrounding explanation and follow-up requests remain part of the actual input.

Full authority, role, recovery, and final-delivery rules are in [JOB_CYCLE_FLOW.md](JOB_CYCLE_FLOW.md), the public counterpart of the original ten-stage guide. Both languages preserve the same rules; developer history and personal work state are excluded. This replaces the former WORKFLOW.md filename. `starter.md` links directly to the new guide. The product you develop belongs in `project/`; Ody's code, reports, and execution records belong to the Ody workspace.

## Updates and local data

Keep raw evidence and existing installation state within the same language edition. Cross-edition data migration is not provided.

Run these commands in a regular terminal from your edition folder. The updater uses the official repository for the same language without calling an AI model.

```sh
./ody update
./ody update -project_doc
./ody update -ody_doc
./ody update -project_doc -ody_doc
```

The default updates **Ody source and package configuration only**, preserving the entire project and Ody documents. `-project_doc` resets only the nine initial project documents; `-ody_doc` resets only release-owned Ody documents, including the README, startup/closeout/workflow instructions, role guides, and skill documents. These options **replace the selected documents with barebone templates**. Additional user documents, product code, and the project's Git repository are preserved. Original files are backed up under `.xavi/updates/<id>/before/`, with the original root Git index in `index.before` beside that directory.

You can update without ending the job cycle. Bound and pending cycles, databases, personal settings, and records are preserved. The default command stops on local Ody source edits without automatic overwrites. Conflicts, installation drift, another update's locks, or a different language remote also stop the update. When Ody is already installed, the updater completes any required build before refreshing that installation while retaining its identity. It does not perform a first installation or initialize a project. Rerun the same command after an interruption; keep backups and existing locks. Use `./ody`; `/ody` would name a file at the OS root.

From the distribution root, run `./ody update --force` to back up local changes to source managed by the existing release and replace it with official source. To update the default Ody documents as well, run:

```sh
./ody update -ody_doc --force
```

`--force` replaces only content changes, deletions, permission changes, and staged changes in existing release source. It preserves the entire project and additional user files; replacing the nine default project documents requires selecting `-project_doc` separately. Force does not bypass collisions between new public paths and user files, links, installation tampering, active locks, or diverged Git history. Original files are saved under `.xavi/updates/<id>/before/`, the original Git index in `index.before`, and replaced staged source differences in `staged.patch`. Even when restoring modified source for the same official version, any required official executable is built first if an installation already exists.

If the installed updater does not recognize `--force`, retrieve the official updater into a temporary file and run it once. From the **root of the Korean or English distribution you are using**, first run `git remote get-url origin` to verify that it is the official repository for that language. The Korean repository is `Babamba-and-Bibibig/odysse_ai_kor`, and the English repository is `Babamba-and-Bibibig/odysse_ai_eng`. The commands below retain the existing `origin` SSH or HTTPS URL and authentication method. This does not manually overwrite files or initialize the project. After success, `--force` is available with the normal `./ody update` command.

```sh
(
  set -e
  git fetch --no-tags --no-recurse-submodules origin main
  ody_updater=$(mktemp ./.ody-update.XXXXXX)
  trap 'rm -f -- "$ody_updater"' EXIT
  git show FETCH_HEAD:ody > "$ody_updater"
  python3 "$ody_updater" update -ody_doc --force
)
```

Safe new files and directories listed in the official `distribution/source-manifest.json` automatically enter the update inventory. Adding, renaming or deleting release files does not require changing the updater or running a separate command. Collisions with user-owned paths stop without overwriting them; document options and backup rules still apply.

If the update migrates the older stable-gate contract, close the existing Codex instance and start it again in this folder. The installer checks actual gate→payload entry without mutation, but it cannot replace hook commands cached by a running Codex instance. Installation identity, original user hooks, associations and databases are preserved.

If the tool is missing or an older updater rejects a new release path such as `JOB_CYCLE_FLOW.md` or asks you to formally end the bound job cycle, verify that origin is the **official repository for the same language**, then run the latest official updater once with the commands below. The older updater stops before receiving new code, so this entry route is needed. You do not edit existing files or end the cycle. Run these commands from the edition folder:

```sh
git fetch --no-tags origin main &&
ody_bootstrap_file=$(mktemp ./.ody-update.XXXXXX) &&
git show FETCH_HEAD:ody > "$ody_bootstrap_file" &&
python3 "$ody_bootstrap_file" update
```

To update Ody documents too, use `python3 "$ody_bootstrap_file" update -ody_doc` as the last command. After success, use `./ody update`. You may remove the one-time `.ody-update.*` file after checking it. Git fetch receives the release commit, but the updater does not apply unselected documents to your working folder.

`distribution/source-manifest.json` identifies the engine source and generated files. [Architecture](ody_doc/00_base_code_structrue.md), [protected behavior](ody_doc/05_read_before_path_that.md), and [current Cases](ody_doc/03_defects_and_cases.md) support independent maintenance.

## License

The original Ody materials are licensed under [OdysseAI Non-Commercial License 1.0](LICENSE). Noncommercial study, use, modification, and redistribution are permitted under its terms. Commercial products or services, paid customer work, and internal operations of a for-profit business are prohibited. The English license text is authoritative. Third-party components retain their own terms; see [THIRD_PARTY_NOTICES](THIRD_PARTY_NOTICES). Earlier copies distributed under different terms retain the rights previously granted.

This is source-available software with a noncommercial restriction, not an unrestricted open-source license.
