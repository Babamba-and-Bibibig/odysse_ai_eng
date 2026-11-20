# Ody

**A development workflow management tool that connects planning, approval, implementation, verification, and reporting for development work in Codex.**

[Korean edition](https://github.com/Babamba-and-Bibibig/odysse_ai_kor) · [English edition](https://github.com/Babamba-and-Bibibig/odysse_ai_eng)

**Source available · Non-commercial use only.** You may use it for personal non-commercial projects, learning, and research. Commercial use, including internal company work and paid client work, is not permitted. See [LICENSE](LICENSE) for the exact terms.

## What you can do with Ody

- **Review the plan before implementation.** Ody organizes the request and presents an overall plan, then works within the scope approved by the user.
- **Divide the work by role.** Planning, implementation, code review, fixes, verification, and reporting have separate roles, and Orchestra, the coordinator, reviews their actual returned outputs.
- **Check the evidence behind the results.** Instructions, role outputs, decisions, code changes, and check results are recorded with their connections and provided in HTML reports. Failures and checks that were not run are recorded distinctly.
- **Carry important original text forward through long tasks.** Ody's **Ody Short-Term Memory** selectively saves important instructions, decisions, and results, then restores them after conversation context compaction.
- **Manage the product independently.** Product code and documentation belong in a separate Git repository in `project/`. The product must be buildable, runnable, and maintainable without Ody.

Ody is a tool used alongside Codex. It does not guarantee correct AI judgments or a defect-free product, and it indicates a job cycle completed through reporting separately from successful product checks. Model use is subject to the usage limits, pricing, and access conditions of your Codex account.

## Core structure

```text
User request → Coordinator's plan → User approval
             → Implementation, review, fixes, and verification by role → HTML report → End
```

A **hook** is a connection that calls Ody when an event occurs in Codex, such as a session starting, user input, or tool execution. Codex runs the AI and tools, while Ody manages the connections between defined stages, permissions, and records.

| Component | Role |
| --- | --- |
| Codex and Orchestra | Interpret user requests, create the overall plan, delegate roles, and review and deliver actual results |
| Ody engine | Connect work stages, approvals, roles, execution boundaries, and reporting |
| `.xavi/` | Local work records, database, installation state, and update backups. Do not delete arbitrarily. |
| `project/` | The product the user will develop and its independent Git repository |
| `project/doc/` | Product-specific startup and wrap-up instructions, plus documents for goals, issues, changes, and next tasks |
| `starter.md`·`ody_doc/` | Documentation for Ody's own operation, structure, and maintenance |

**Manage one product per Ody folder.** Perform product work inside `project/`, and distinguish changes to the Ody engine from changes to the product.

## Before installation

### 1. Environment and tools

| Item | Requirements |
| --- | --- |
| Operating system and shell | macOS or Linux, Bash. Native Windows execution is outside the supported scope. |
| Rust/Cargo | Rust **1.88 or later**. The source is built on this computer. |
| Python | **3.9 or later**. Used by the installation and update tools. |
| Basic development tools | Git, a C compiler (`cc`), `shasum`, `sed`, `od`, and `tr`. Linux also requires `sha256sum`. |
| Codex | A local app or CLI with an active login. The environment must support project hooks and subagents. |
| Network | Required for the initial dependency download, GitHub downloads and updates, and Codex use. |

For the required tools, follow the [Rust installation guide](https://www.rust-lang.org/tools/install), [Python downloads](https://www.python.org/downloads/), [Codex guide](https://developers.openai.com/codex/), and your operating system's instructions for installing development tools. macOS requires Xcode Command Line Tools; Linux requires your distribution's C build tools. The Ody installer does not automatically install the toolchain itself.

Check these in the terminal you will use for installation.

```sh
git --version
rustc --version
cargo --version
python3 --version
cc --version
command -v bash shasum sed od tr
```

On Linux, also check `command -v sha256sum`. If you use the CLI, check `codex --version` and your login status. Version numbers alone do not confirm that Ody's hooks actually load or that the entire workflow succeeds.

### 2. Codex settings and model access

You must open the **Ody repository root** as the working folder in Codex. Codex does not read a project's settings or hooks while the project is untrusted, so review the contents before marking the folder as trusted. [Official configuration guide](https://learn.chatgpt.com/docs/config-file/config-basic#configuration-precedence)

If the settings below are disabled, apply them to your user configuration at `~/.codex/config.toml` or this repository's `.codex/config.toml`. **Merge the entries into the corresponding existing sections; do not replace the entire configuration file.** If they are already enabled, there is no need to add duplicates.

```toml
[features]
hooks = true
multi_agent = true
```

`hooks` enables Ody event integration, and `multi_agent` enables role-based sub-agent execution. [Official configuration reference](https://learn.chatgpt.com/docs/config-file/config-reference)

Run `./ody models` in the Ody folder to view the current configuration file and models for each role. Replace the two arguments in `./ody models --set ASTRA_MODEL SOL_MODEL` with actual model names; they apply starting with the next sub-agent created from this folder. Use `./ody models --reset` to restore the distribution defaults. Personal choices are stored in `.xavi/subagent-models.json` and persist after updates. If an existing installation receives this feature for the first time and you have preserved its Ody documents, you must also merge the operational skill's Delegation section with the new version.

Planning, review and verification use the first model; implementation, correction and reporting use the second. Reasoning effort is the degree of reasoning a model performs before answering. Both groups default to `high`. `./ody models --effort high medium` sets high for the first group and medium for the second. Check current values with `./ody models` and supported levels with `./ody models --help`. The models you use must be supported by your Codex host and account. [Role-based creation guidance](skills/ody_skills/SKILL.md#delegation)

If organizational policy blocks project hooks, subagents, or required file access, check those permissions first. Installing Ody does not require blanket disabling of approval procedures or the sandbox. Keep your personal authentication, MCP, and plugin settings intact.

### 3. Working folder and existing materials

- If you are starting a new product, use the downloaded Ody folder as it is. The installer preserves the default product documentation and prepares Git in `project/`.
- If you are bringing in an existing product, back it up first and confirm that `project/` is the product's **independent Git repository**. The installer does not initialize Git on its own in a folder containing existing files but no Git repository.
- Do not copy `.xavi/`, `.codex/hooks.json`, installation receipts, or authentication files from another Ody installation. Perform a fresh installation in the intended folder.
- A basic installation does not require separate MCP server configuration. Product work that uses external services may require additional tools and permissions for those services.

## Download and installation

### 1. Download your language edition

Run **only one** of the following. Both editions provide the same functionality; their documentation and user guidance are in different languages.

Korean edition:

```sh
git clone https://github.com/Babamba-and-Bibibig/odysse_ai_kor.git
cd odysse_ai_kor
```

English edition:

```sh
git clone https://github.com/Babamba-and-Bibibig/odysse_ai_eng.git
cd odysse_ai_eng
```

### 2. Build and install

Run this from the root of the downloaded repository.

```sh
bash ./start.command
```

This single command performs **source build → bundled skill linking → repository checks → Ody executable and hook installation**. You do not need to run `cargo build` separately beforehand. The first build may take time because it downloads dependencies and compiles the source.

Check for the installation completion message. If installation fails, identify the first failed stage and its error; do not delete `.xavi/` or personal settings and retry. Follow the [installation and troubleshooting guide](ody_doc/hook-installation.md#hook-install-quick-start) for detailed procedures.

### 3. Check hooks in Codex and open a new session

Open the **same Ody root folder where you installed Ody** in Codex. After the first installation or a hook configuration change, a new session must reload the settings.

If Codex asks you to review and trust new hooks, inspect their contents and approve them. In the CLI, you can use `/hooks` to inspect and trust installed project hooks. After completing hook trust, check the startup guidance in a new session. Successful installation and actual hook execution in Codex must be checked separately. [Official hook trust guide](https://learn.chatgpt.com/docs/hooks#review-and-trust-hooks)

If you use the CLI, run `codex` from the repository root. To query installation status directly, run the following in a terminal in the same folder.

```sh
./target/release/ody hook status --repo-root "$PWD"
```

Check `configured=true` and the installation target folder. This checks the installation configuration; it is not real-world verification of every feature. If you configured a different build path, use the actual executable path described in [installation verification](ody_doc/hook-installation.md#hook-install-verification).

## Start your first task

The following are **requests to enter in the Codex chat, not terminal commands**.

First, have Codex read Ody's operating instructions.

```text
Read starter.md
```

Next, describe the product you want to build and its completion criteria. Below is an example of a small first task.

```text
job_cycle start) Build a personal to-do list web app in project/.
It needs to support adding tasks, marking them complete, deleting them, and keeping the list after a page refresh.
First explain the implementation plan and how you will check it, then wait for my approval.
```

Review the plan, then approve it when Ody is waiting at the **plan approval stage**.

```text
job_cycle continue) Proceed according to the plan you presented.
```

Role-specific work, checks, and reporting follow. If you receive questions or requests for actual execution permissions, review and answer them. The `계속` (“continue”) marker is for plan approval, not a command to enter at every stage. Normal completion does not require a separate end marker. For recovery and manual termination, follow the [job cycle instructions](JOB_CYCLE_FLOW.md#cycle-flow-1-1).

Review the task results and HTML report links for **changes, check results, failures, items not run, and remaining work**. Product documentation is maintained in `project/doc/`.

To start the report server directly, run the following from the Ody root and open the printed local URL in your browser.

```sh
./target/release/ody report start --repo-root "$PWD"
```

On a remote Linux environment without a GUI, use an SSH tunnel to forward the printed port to your local computer and view the report there. Reports may contain original task text or product information, so do not upload them as-is to a public server.

<a id="업데이트와-로컬-자료"></a>

## Updates and replacing an existing README

Run this from the **root of the distribution** you are using.

```sh
./ody update -ody_doc
```

Along with the latest Ody source, this command updates **this README, root instructions, Ody's default documentation, and bundled skill documentation** to the official distribution versions. It is not an option for replacing only the README. First review any content you have written in the existing documents. Files are backed up to `.xavi/updates/<id>/before/` before they are changed.

| Command | Update scope |
| --- | --- |
| `./ody update` | Ody source and package information. Preserves the existing README and Markdown documents |
| `./ody update -ody_doc` | Source and Ody's default documentation, including the README |
| `./ody update -project_doc` | Source and the nine default product documents. Choose this only if you also intend to reset the product documentation |

`-ody_doc` alone does not reset the product code or documentation in `project/`. Additional user files, the product's Git repository, personal settings, and work records are preserved. If an update is rejected because of local Ody source changes, review those changes first. Use `./ody update -ody_doc --force` only if you also intend to back up those changes and replace them with the official source.

If an older update tool does not recognize the new option, you can run the official tool once with the following commands. First confirm that `git remote get-url origin` points to the **official repository for your current language edition** listed above. Keep the existing SSH/HTTPS URL and authentication method.

```sh
(
  set -e
  git fetch --no-tags --no-recurse-submodules origin main
  ody_updater=$(mktemp ./.ody-update.XXXXXX)
  trap 'rm -f -- "$ody_updater"' EXIT
  git show FETCH_HEAD:ody > "$ody_updater"
  python3 "$ody_updater" update -ody_doc
)
```

For the detailed scope of required builds, updates to an existing installation, backups, and recovery, see [Recipient update tool](#수신자-업데이트-도구) below.

## Records and privacy

Ody keeps local records of user requests, role outputs, tool execution, changes, and check results. Original task text and product code may contain sensitive information. **Local records do not mean that task content sent to the AI never leaves your computer.** Also review the data processing terms of Codex and connected external tools.

- Do not put passwords, API keys, or authentication files in conversations, reports, or public repositories.
- Do not distribute `.xavi/`, personal `.codex/` settings, or product secrets to others.
- When asking about an error, provide the OS, tool versions, command run, and first error encountered, and redact personal paths, authentication values, and client data.
- If installation or an update stops, consult the [troubleshooting guide](ody_doc/hook-installation.md#hook-install-troubleshooting). Deleting all existing records and settings is not a recovery method.

## Find documentation

| What you want to know | Document |
| --- | --- |
| Starting Ody operations and the scope of permissions | [starter.md](starter.md) |
| The 10-stage workflow, approval, recovery, and termination | [JOB_CYCLE_FLOW.md](JOB_CYCLE_FLOW.md) |
| Components and ownership boundaries | [00 Basic structure](ody_doc/00_base_code_structrue.md) |
| Goals, supported scope, and working principles | [01 Goals and criteria](ody_doc/01_full_implementation_plan.md) |
| Recent changes, current issues, and next tasks in your installation | [02 Recent changes](ody_doc/02_recent_changes.md) · [03 Current cases](ody_doc/03_defects_and_cases.md) · [04 Next tasks](ody_doc/04_next_session_work.md) |
| Core behavior to preserve during modifications and updates | [05 Protection criteria](ody_doc/05_read_before_path_that.md) |
| Getting started with product documentation | [project/doc/starter.md](project/doc/starter.md) |

## Terms of use

The original work is subject to the [OdysseAI Non-Commercial License 1.0](LICENSE). Non-commercial viewing, learning, execution, copying, modification, and redistribution are permitted. Use for commercial products, services, paid hosting, paid client work, or internal operations of a for-profit business is not permitted. Use for a commercial purpose is not permitted even if provided free of charge.

Redistribution must retain the license and existing notices and identify modifications. Third-party components are subject to their respective terms in [THIRD_PARTY_NOTICES](THIRD_PARTY_NOTICES). Existing rights in copies previously distributed under a different license remain unchanged. The full English license text governs the exact terms; this work is not provided under an unrestricted open-source license.

<a id="수신자-업데이트-도구"></a>

## Recipient Update Tool

`./ody update` at the distribution root runs as a program and does not call a model. By default, it updates only Ody source and package configuration/metadata, preserving all of `project/` and distribution-owned Markdown documents. `-project_doc` updates exactly the nine base project documents to barebones versions; `-ody_doc` does the same for distribution-owned Ody base documents, including README, root instructions, roles, and skills. The two options may be combined. Additional user documents, product code, and project Git are outside its scope.

It checks the official same-language remote, manifest, paths, hashes, and permissions; the default command rejects local source changes. `./ody update --force` backs up and then replaces the contents, deletions, permissions, and same-path staged changes of non-document source managed by the previous official distribution. To update Ody documents too, use `./ody update -ody_doc --force`. Document selection and preservation of the project and additional files remain separate; this does not disable protections for user-file conflicts at new paths, Git divergence, installation tampering, another update's lock, or links.

Work-cycle termination is not a prerequisite for updating. Connections, reservations, DBs, and records are preserved; even `context_invalid` with only cycle-data errors can be updated once installation integrity is confirmed. Before and after building, compare the installation ID, executable, hooks, and stable gate; the formal installer preserves normal cycle progression and connection changes using the latest values under a lock. Apply only selected files after Git fetch; do not replace the worktree using pull/reset/clean/stash. Actual pre-change files and permissions are kept in `.xavi/updates/<id>/before/`, the root Git index in `index.before`, and forcibly replaced staged source differences in `staged.patch`. Even if working files already match the official contents, perform backup and index cleanup when only staged source differs. An interrupted file application is verified and recovered on rerun; an interrupted installation retains the new source and resumes the same candidate through the formal installer. If an installation exists, complete the required Rust build first; when forcibly restoring local compilation inputs for the same official version, also rebuild the official candidate to align the payload with the source. This tool does not perform initial installation or project initialization. Do not run this distribution tool on the developer's actual installation.

The new manifest's `compilation_inputs` lists build inputs analyzed from the final public source. The updater compares both the previous and new lists, so it performs required builds even when only documents embedded in the executable change. It reuses builds for ordinary non-dependency document changes and makes conservative decisions for old manifests without lists, unknown dependencies, and user build scripts. File-to-directory and directory-to-file transitions at selected distribution-owned paths are also backed up and recoverable; reject transitions that conflict with user files below them, empty directories, preserved documents, or staged paths. Actual lookup, build-decision, backup, application, and recovery steps and waits are shown on stderr.

If an old version requires cycle termination before fetch or does not recognize `--force` or the new path-transition/compilation-input contracts, publishing a new version alone cannot change that running code. Run the [official temporary updater in README](#%EC%97%85%EB%8D%B0%EC%9D%B4%ED%8A%B8%EC%99%80-%EB%A1%9C%EC%BB%AC-%EC%9E%90%EB%A3%8C) once, adding the required document options and `--force` to that command. Verify the official `origin` for the language, then use `git fetch --no-tags --no-recurse-submodules origin main` to retain the existing SSH/HTTPS authentication method. Do not provide a command hard-coded to an HTTPS address for an installation using SSH. Do not manually edit the existing `ody` or remove connections; a normal update also replaces the tool itself. Afterwards, the same options are available with the normal `./ody update`.

The formal setup-plan/setup performs the installed hook receipt v1→v2 transition under a journal and lock. It preserves installation identity, original user hooks, connections, and DBs while transitioning once to the new gate path and wrapper; subsequent payload updates retain them. Before installation completes, read-only gate-to-payload checks and each candidate's `installed_hooks` checks verify the actual wrapper, isolated SessionStart/UserPromptSubmit, document/source renames, and tampering rejection. Wrappers cached by an existing Codex session must be reloaded in a new session. Entry checks on an actual user installation do not synthesize events.
