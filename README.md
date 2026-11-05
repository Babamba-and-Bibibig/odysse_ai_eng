# Ody

This document introduces Ody's purpose, terms of use, and entry points for building from source and installing. For starting and operating actual work, [starter.md](starter.md) links to the applicable instructions.

**Source available · Noncommercial only / Source available · Noncommercial only**

Ody is a tool that links and records development task instructions, worker returns, review and verification judgments, and reports.

## Terms of Use / License

Original Ody materials are governed by the [OdysseAI Non-Commercial License 1.0](LICENSE).
Noncommercial viewing, study, execution, copying, modification, and redistribution are permitted. Use for commercial products or services,
paid hosting, subscriptions or access, paid client work, consulting or contract work, internal operations of a for-profit business,
or selling or monetizing the code or derivative services is prohibited. Even if provided free of charge,
commercial use is not permitted. The full English license governs the exact scope and conditions.

Original Ody materials are licensed under the linked license for noncommercial use only.
Commercial products or services, paid client work, and internal operations of a for-profit
business are prohibited. Permitted redistribution must include the license, retain existing
notices, identify modifications, and preserve the noncommercial restriction.

Third-party components are subject to their own terms. [THIRD_PARTY_NOTICES](THIRD_PARTY_NOTICES) provides
the original licenses and sources of current dependencies. These terms do not change existing rights
for copies previously distributed under another license. Ody is not offered under an unrestricted open-source license.

Third-party terms remain separate. Copies previously distributed under another license
retain the rights granted with those copies. See the full license for all terms.

## Building and Installing from Source

Build directly from the source at this repository's root in an environment with Rust/Cargo, Git, and the Codex app or CLI available.

```sh
cargo build --release -p ody-bootstrap
```

To install, run `start.command` from the repository you built. This command checks existing installation information
and installs or updates local executables and hooks. Preserve existing `.xavi/` records and settings, and user data in `project/`.
Build artifacts and the developer's DB or installation state are not included in the source distribution.

For manual installation after hook code changes, installation-result checks, new-session conditions, and troubleshooting,
follow [Hook Installation After Changes](ody_doc/hook-installation.md) in order.

Follow [starter.md](starter.md) for Ody maintenance and project work procedures, and the
[basic structure document](ody_doc/00_base_code_structrue.md) for system architecture.

The [work-cycle guide](JOB_CYCLE_FLOW.md) owns formal ten-stage operation; the Korean and English distributions provide the same document as `JOB_CYCLE_FLOW.md`. 

<a id="업데이트와-로컬-자료"></a>

## Updates and Local Data

For distribution updates and selective document resets and backups, follow the [recipient update instructions in distribution management](#%EC%88%98%EC%8B%A0%EC%9E%90-%EC%97%85%EB%8D%B0%EC%9D%B4%ED%8A%B8-%EB%8F%84%EA%B5%AC). Development workspace installation and recipient distribution updates are separate operations.

Running `./ody update --force` from the distribution root backs up local changes to source managed by the existing distribution and replaces it with official source. To update the Ody base documents as well, run:

```sh
./ody update -ody_doc --force
```

`--force` replaces only the contents, deletions, permissions, and staged changes of existing distribution source. It preserves the entire project and additional user files; replacing the nine base project documents requires the separate `-project_doc` option. The force option does not bypass user-file conflicts at new public paths, links, installation tampering, active locks, or divergent Git history. Pre-change files are kept in `.xavi/updates/<id>/before/`, the original Git index in `index.before`, and replaced staged source differences in `staged.patch`. Even when restoring modified source from the same official version, if an installation exists, build the required official executable first.

If the installed updater does not recognize `--force`, obtain the official updater as a temporary file and run it once. First, from **the root of the Korean or English distribution you use**, run `git remote get-url origin` to confirm the official repository for that language. The Korean repository is `Babamba-and-Bibibig/odysse_ai_kor`, and the English repository is `Babamba-and-Bibibig/odysse_ai_eng`; the commands below retain the existing SSH or HTTPS address and authentication method of `origin`. Do not manually overwrite files or initialize the project. After success, `--force` becomes available with the normal `./ody update` command.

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

<a id="수신자-업데이트-도구"></a>

## Recipient Update Tool

`./ody update` at the distribution root runs as a program and does not call a model. By default, it updates only Ody source and package configuration/metadata, preserving all of `project/` and distribution-owned Markdown documents. `-project_doc` updates exactly the nine base project documents to barebones versions; `-ody_doc` does the same for distribution-owned Ody base documents, including README, root instructions, roles, and skills. The two options may be combined. Additional user documents, product code, and project Git are outside its scope.

It checks the official same-language remote, manifest, paths, hashes, and permissions; the default command rejects local source changes. `./ody update --force` backs up and then replaces the contents, deletions, permissions, and same-path staged changes of non-document source managed by the previous official distribution. To update Ody documents too, use `./ody update -ody_doc --force`. Document selection and preservation of the project and additional files remain separate; this does not disable protections for user-file conflicts at new paths, Git divergence, installation tampering, another update's lock, or links.

Work-cycle termination is not a prerequisite for updating. Connections, reservations, DBs, and records are preserved; even `context_invalid` with only cycle-data errors can be updated once installation integrity is confirmed. Before and after building, compare the installation ID, executable, hooks, and stable gate; the formal installer preserves normal cycle progression and connection changes using the latest values under a lock. Apply only selected files after Git fetch; do not replace the worktree using pull/reset/clean/stash. Actual pre-change files and permissions are kept in `.xavi/updates/<id>/before/`, the root Git index in `index.before`, and forcibly replaced staged source differences in `staged.patch`. Even if working files already match the official contents, perform backup and index cleanup when only staged source differs. An interrupted file application is verified and recovered on rerun; an interrupted installation retains the new source and resumes the same candidate through the formal installer. If an installation exists, complete the required Rust build first; when forcibly restoring local compilation inputs for the same official version, also rebuild the official candidate to align the payload with the source. This tool does not perform initial installation or project initialization. Do not run this distribution tool on the developer's actual installation.

The new manifest's `compilation_inputs` lists build inputs analyzed from the final public source. The updater compares both the previous and new lists, so it performs required builds even when only documents embedded in the executable change. It reuses builds for ordinary non-dependency document changes and makes conservative decisions for old manifests without lists, unknown dependencies, and user build scripts. File-to-directory and directory-to-file transitions at selected distribution-owned paths are also backed up and recoverable; reject transitions that conflict with user files below them, empty directories, preserved documents, or staged paths. Actual lookup, build-decision, backup, application, and recovery steps and waits are shown on stderr.

If an old version requires cycle termination before fetch or does not recognize `--force` or the new path-transition/compilation-input contracts, publishing a new version alone cannot change that running code. Run the [official temporary updater in README](#%EC%97%85%EB%8D%B0%EC%9D%B4%ED%8A%B8%EC%99%80-%EB%A1%9C%EC%BB%AC-%EC%9E%90%EB%A3%8C) once, adding the required document options and `--force` to that command. Verify the official `origin` for the language, then use `git fetch --no-tags --no-recurse-submodules origin main` to retain the existing SSH/HTTPS authentication method. Do not provide a command hard-coded to an HTTPS address for an installation using SSH. Do not manually edit the existing `ody` or remove connections; a normal update also replaces the tool itself. Afterwards, the same options are available with the normal `./ody update`.

The formal setup-plan/setup performs the installed hook receipt v1→v2 transition under a journal and lock. It preserves installation identity, original user hooks, connections, and DBs while transitioning once to the new gate path and wrapper; subsequent payload updates retain them. Before installation completes, read-only gate-to-payload checks and each candidate's `installed_hooks` checks verify the actual wrapper, isolated SessionStart/UserPromptSubmit, document/source renames, and tampering rejection. Wrappers cached by an existing Codex session must be reloaded in a new session. Entry checks on an actual user installation do not synthesize events.
