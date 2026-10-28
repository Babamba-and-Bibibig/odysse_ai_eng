# Installing after hook changes

This document explains **how to apply changes to Ody code to the Ody installation you actually use**. In particular, after changing hook code, do not stop at saving the source or building it: complete the installation and checks below. People can follow these steps directly in a terminal; AI assistants also apply the execution instructions in the final section.

Use the single Ody folder containing this document as the installation target. Do not install another copy or language edition instead. Replace only `/path/to/ody` in the commands with **the actual absolute path of the Ody folder you intend to install**. Run the remaining commands in a terminal in that folder. Paths containing spaces work when enclosed in quotation marks.

<a id="hook-install-quick-start"></a>
## 1. Run these steps first

Once the changes and required checks are complete and the changes are saved in the current folder, proceed in this order. You do not need to commit before installing. The installer builds the current files.

### Step 1: Enter the correct Ody folder

```bash
cd -P "/path/to/ody"
pwd -P
git status --short --branch
```

Check that `pwd` identifies the folder you intend to install. It must contain `Cargo.toml`, `start.command`, `apps/ody-bootstrap/` and `systems/`. Do not run installation commands inside `project/` or `target/`. Preserve other people's work if it appears in Git's change list. Installation does not require deleting changes or forcing a reset.

### Step 2: Run the official installation command

```bash
bash ./start.command
```

This single command performs both **a build of the current source and an update of the actual installation**. Source must be converted into a file the computer can execute; this process is called a **build**. Here it produces a **release build** optimized for use. The first build may take longer than later builds because it downloads and compiles the required libraries. Do not judge it a failure or forcibly terminate it based on elapsed time alone.

If an error occurs along the way, do not proceed to the success checks. Distinguish a build error from a skill-linking error or an error in the installation plan or configuration application. Section 8 explains how to respond.

### Step 3: Check the installation-completion output

There must be a message confirming that installation and hook-configuration checks are complete. One of the following notices appears next. The English edition displays English wording with the same meaning.

| Final notice | Meaning and next action |
| --- | --- |
| The updated executable will be used starting with the next hook invocation. | The executable payload was updated while retaining the existing entry configuration. The new executable is used when a hook is actually invoked next. |
| A notice to open a fresh session and check actual hook loading and the first response | This was a first installation or a change to managed hook configuration. Open a fresh session as described in section 6. |
| The existing installation and associations were retained. | The installer retained the existing state, for example when the same executable is already installed. In section 4, verify that this build matches the installed copy. |

### Step 4: Run the installation verification below

Run the verification code in section 4. If it succeeds, **verification of the actual installation update** is complete. If a fresh-session notice appeared, the host check in section 6 is also required. If Git commit/push or distribution to other people was requested, perform section 7 separately.

## 2. Why building alone does not apply changes

A **hook** connects events in Codex, such as session startup, user input or tool use, to an invocation of Ody. An external program that invokes Ody, such as Codex, is called the **host** here.

An installed Ody connects the following components.

| Component | Purpose |
| --- | --- |
| Development source | Rust code and related materials edited by people. Saving them alone does not change the installed executable. |
| `target/release/ody` | The executable built from the source in the current folder. Its existence alone does not mean the installation update is complete. |
| Managed hook configuration and wrapper | Determine which command the host invokes. A **wrapper** is a short command that connects to the actual Ody entry command. |
| stable gate | A stable entry executable receiving host invocations. It normally remains unchanged while the actual processing payload behind it is updated. |
| payload | The installed executable that performs actual hook processing. This is what ordinary code changes need to update. |
| Installation receipt | Installation-management data recording installation identity, file paths and hashes, existing configuration and associations. Do not edit it arbitrarily to make an installation appear consistent. |

The invocation flow is **host → managed hook command → stable gate → currently installed payload**. Installed executables use installation paths under `.xavi/codex-hooks/`. Read the exact paths from the installation state. The name `xavi` remains in paths for compatibility with existing installations; do not manually rename it to `ody`.

Therefore, even successful `cargo build`, `cargo test`, Git commit or Git push operations may leave the payload unchanged. The official installation command makes the installer inspect the new executable's contents and apply it while preserving installation relationships. Do not report creating or running `target/debug/ody` as an actual release installation.

## 3. What to check before installation

### Required programs

This installer assumes an environment capable of running Bash. Do not paste Bash commands directly into Windows PowerShell. First check whether that environment supports Ody and host hook execution.

The current installation script checks Git, Cargo/Rust, Python 3, a C compiler, basic system commands, and the Codex app or CLI. The repository's minimum Rust version is governed by `rust-version` in `Cargo.toml`; it is currently 1.88. The installer does not automatically install the toolchain itself.

Rust is the programming language used to implement Ody, and Cargo is the tool that manages builds of Rust code and the libraries it needs. A compiler is a program that converts source into executable code.

Check the necessary commands only when a tool-related error occurs.

```bash
git --version
rustc --version
cargo --version
python3 --version
cc --version
```

### Change verification and installation permission

- Complete the verification required for the code changes first. Follow the [protected-behavior guidance](05_read_before_path_that.md#fresh-verification) for check scope and fresh verification code. The installation checks in this document do not replace tests of the changed functionality itself.
- If valid check results exist for the same source and only installation remains, do not repeat unrelated full checks merely because you are installing.
- If only documents changed and they are not embedded in the executable, the document changes themselves do not require rebuilding. Changes to Rust code or materials embedded in the executable through mechanisms such as `include_str!` require a build and installation. If the user requested an installation update, perform that installation.
- First confirm the target: an update to this folder's installation or an installation from another folder. The original development folder and a downloaded distribution folder are separate installation targets.
- If the user's instructions already approve installation, do not repeatedly request approval for the same installation. If the execution tool requires permission to write protected paths, follow that tool's permission procedure. Do not redirect user configuration elsewhere or unconditionally add `sudo` to avoid this issue.

### Materials to preserve

Preserve the database (DB, which stores work data) and records in `.xavi/`, existing installation identity, user-added hooks, current work associations, and the product files and Git repository in `project/`. Do not overwrite an existing installation ID with a newly created one or copy another folder's receipt. The installer is designed to retain existing installation relationships when updating the same folder.

Do not unconditionally end or unbind an existing job cycle merely because it exists. Let the official installer assess whether installation is allowed and inspect current associations; if it refuses, examine the actual error. Do not delete or terminate the user's work to force installation.

<a id="hook-install-verification"></a>
## 4. Verify that the latest build is actually installed

### 4.1 Quickly inspect status

After the installation command succeeds, run this in the same folder.

```bash
./target/release/ody hook status --repo-root "$PWD"
```

It prints one line of **JSON**, a data format that pairs field names with values.

| Field | How to read it |
| --- | --- |
| `repository_root` | Must identify the Ody folder just installed. |
| `status` | Is `configured` for a properly configured installation. |
| `configured` | Is `true` for a properly configured installation. |
| `installation_id` | An update of an existing installation must retain the same installation identity. Do not make it match another folder's value. |
| `executable_sha256` | Identifies the contents of the currently installed executable. Compare it with the new release file below. |
| `stable_gate_path` | The path of the actual installed entry executable. The check below uses this path. |
| `bound_cycle_id`, `pending_cycle_id` | Current active and pending associations. Do not clear them to manufacture installation success. |
| `uninstall_required` | A management indicator that an installation remains present. `true` does not mean you must remove it before updating. |

**Do not conclude that the latest source is installed from `configured=true` alone.** An older executable may also be properly configured. Compare the contents of the new build and installed copy.

### 4.2 Check matching contents and actual entry together

Copy and run the entire code block below. It does not change the installation or create fake session events or job cycles. It compares the build file and installed copy using a **SHA-256 hash** calculated from the executable's contents, then checks read-only whether the actual gate can enter its payload.

```bash
python3 - <<'PY'
import hashlib
import json
import subprocess
from pathlib import Path

root = Path.cwd().resolve()
binary = root / "target/release/ody"
if not binary.is_file():
    raise SystemExit("FAIL: target/release/ody is missing; finish the installer first.")

def read_json(command):
    result = subprocess.run(command, text=True, capture_output=True)
    if result.returncode != 0:
        raise SystemExit(result.stderr.strip() or result.stdout.strip() or "FAIL: command failed")
    return json.loads(result.stdout)

status = read_json([str(binary), "hook", "status", "--repo-root", str(root)])
if status.get("repository_root") != str(root) or status.get("configured") is not True:
    raise SystemExit("FAIL: this repository's installed hook is not configured.")

digest = hashlib.sha256()
with binary.open("rb") as stream:
    for block in iter(lambda: stream.read(1024 * 1024), b""):
        digest.update(block)
if digest.hexdigest() != status.get("executable_sha256"):
    raise SystemExit("FAIL: the installed executable differs from target/release/ody.")

gate = status.get("stable_gate_path")
if not gate:
    raise SystemExit("FAIL: the installed stable gate path is missing.")
entry = read_json([gate, "hook", "dispatch-project", "--repo-root", str(root),
                   "--check-only", "true"])
if entry.get("hook_entry") != "ready" or entry.get("mutated") is not False:
    raise SystemExit("FAIL: the installed gate cannot enter its payload read-only.")

print("PASS: installed executable matches the release build.")
print("PASS: installed gate -> payload is ready; mutated=false.")
print("Host session loading and the changed feature must be assessed separately.")
PY
```

This check provides evidence that **this release file matches the actual installed copy and the actual entry path works**. It does not prove that the host has already read the new configuration or that every changed feature works correctly. The final English sentence explains that verification boundary.

## 5. What the official installer does internally

Ordinary users need only run the command in section 1. Use the following sequence to explain results or locate an error. Do not manually substitute these internal steps in an arbitrary order.

1. **Check the target and tools:** Verify the source folder, required files and commands, and output paths.
2. **Build the current source:** Use the current folder's `Cargo.toml` and `Cargo.lock` to run `cargo build --release --locked`, then check `target/release/ody`. `--locked` prevents arbitrary changes to the dependency lock file during installation. Do not install an older executable instead if the build fails.
3. **Link skills:** Use `skills/link.py` to link repository skills into `.agents/skills/`. Do not overwrite existing user skills or the configuration for MCP (Model Context Protocol), a protocol for connecting external tools.
4. **Check repository and product areas:** Check the Ody folder and the independent Git repository in `project/`. A first installation may prepare an empty product folder or one containing only default documents exactly matching the originals. Do not forcibly reset existing user materials.
5. **Read the existing installation:** Use `hook status` to check the current installation ID and state. Prepare a new ID only when no installation exists.
6. **Calculate the exact candidate:** Use `hook setup-plan` to obtain the installation candidate and `candidate_sha256` for this executable and configuration. This planning command is read-only.
7. **Install the candidate:** Invoke `hook setup` with the same executable, passing the installation ID and candidate hash. If materials change in between, do not force installation using the outdated plan. Ordinary payload updates retain the existing gate, wrapper and associations.
8. **Check actual entry:** Before the installation command returns success, run the `--check-only true` probe from the installed gate into its payload. Do not report success merely because the receipt file is valid.
9. **Check final status and provide next steps:** Check `hook status` again and explain whether the update is used from the next hook invocation or requires a fresh host session.

Do not copy and reuse installation-plan hashes, installation IDs or executable paths from earlier responses. Use values calculated by the current tool from the current files. Directly replacing files in `.xavi/codex-hooks/` or editing only receipt hashes can break the relationship between the official installation and actual files.

<a id="hook-install-session"></a>
## 6. When is a fresh Codex session required?

Changing the installed payload and having the host read hook configuration are different operations. Follow the installer's final notice.

| Change result | How it takes effect |
| --- | --- |
| `payload_updated` retaining the existing gate and wrapper | The new payload is used starting with the next hook invocation. This result alone does not always require a fresh session. |
| First installation `installed` or managed configuration change `configuration_updated` | `fresh_session_required=true`. Open a fresh session because an existing session may retain the previous configuration. |
| Existing installation retained, such as `already_configured` | Check installation state and hashes. Do not unnecessarily repeat installation or session restarts. |

If you receive a fresh-session notice, check in this order.

1. Preserve current work and installation results. Do not delete existing work records to check a fresh session.
2. Open **the same folder just installed** in Codex and check the folder-trust settings required by the host.
3. Open a fresh session in that folder. Opening a new terminal window is not the same as creating a fresh Codex session.
4. Start with an ordinary message and check the first response and any actual hook errors. Do not start a new product job cycle solely to verify installation.
5. Record loading and first-invocation verification as complete only when actual host observations are available. Otherwise, distinguish completed installation and read-only entry checks from the fresh host observations still outstanding.

The installer does not observe a fresh session in the host UI on your behalf. AI assistants must not invent successful host responses they have not observed. Also use saved actual observations when checking how hooks were invoked after an ordinary payload update.

## 7. Complete installation, commit, push and distribution separately

| Operation | What changes | What this alone does not complete |
| --- | --- | --- |
| Build | An executable produced from the current source | Installation for actual use, Git records or public distribution |
| Installation | This Ody folder's actual hook executable and installation associations | Development Git commit, remote push or another folder's installation |
| Commit | A local Git record grouping changed files | Transfer to a remote repository or installation |
| Push | Commits on the specified Git remote | Installation on another person's computer or creation of Korean/English distributions |
| Korean/English distribution | Reviewed public source for both language editions | Replacement of the user's current Ody installation |

The installation command does not automatically commit or push Git changes. Conversely, receiving the latest changes through Git does not automatically update the installed copy. If both changes and installation were requested, verify both results. If commit and push were also requested, include the final document changes after reviewing them.

When commit and push are approved, the default sequence is below. Replace `<CHANGED_FILES>` with the actual changed files and `<CHANGE_PURPOSE>` with a sentence describing the purpose of the change. This is an example to run after checking the target files, not a command to copy and execute unchanged.

```text
git diff --check
git diff -- <CHANGED_FILES>
git add -- <CHANGED_FILES>
git diff --cached --stat
git commit -m "<CHANGE_PURPOSE>"
git push
git status --short --branch
```

Do not use `git add .` to include unrelated user changes indiscriminately. Check the actual branch and remote before pushing. After a successful push, verify that the remote branch points to this commit. If document closeout occurred after the commit, check the change list again. Do not conceal remaining files and claim everything was included.

In a development environment operating source distributions in both languages, follow the official translation-review and publication procedures. Do not use this installation guide alone as a basis for directly editing generated edition files or manually manipulating review records or manifests to distribute them. In a recipient environment, follow the update instructions in that edition's [README](../README.md) and verify installation application using this document's procedure.

<a id="hook-install-troubleshooting"></a>
## 8. What to check after failure

When an error occurs, first identify **the folder used, command run, first failing step and actual error wording**. Resolve the cause before repeating execution under the same conditions. Without an installation-success message, do not assume success.

| Symptom | First checks and response |
| --- | --- |
| `No such file or directory` or missing installation script | Check `pwd` and the folder contents. Determine whether you ran it in a product folder, build folder or another copy. For a distribution, use the installation command name supplied by that edition. |
| Missing Git, Cargo, Rust, Python or compiler | Check the relevant version in section 3 and prepare the necessary program. For library-download failures, inspect the actual network, proxy or execution-tool permission error. |
| Build failure | Start with the first compilation error. Fix it, then rerun the official installation command. Do not proceed with an older executable left behind. |
| Build succeeds but `target/release/ody` is reported missing | Check Cargo's actual output path and current build settings such as `.cargo/config.toml` and `CARGO_BUILD_TARGET`. Do not arbitrarily copy another executable to manufacture installation success. |
| Skill-linking error under `.agents/skills` | Check whether the path is a regular directory and whether writing is permitted. Do not delete existing user skills. Distinguish a notice preserving an existing same-name skill from an actual terminating error. |
| Write denied under `.codex` or an installation path | Check the execution tool's protected-path and host-permission procedures. If actual installation permission already exists, handle only the tool permission. Do not unconditionally run with administrator privileges. |
| Existing files in `project/` but no independent Git repository | Check where the existing product is stored and how it is connected to Git. Do not delete product files or arbitrarily initialize them to pass the check. |
| Installation candidate changed | Check whether source, executable or configuration changed after planning. If another installation is running concurrently, check its actual work state. Do not reuse the previous candidate hash. |
| Configuration differs from its original or installed contents | Check for user hook edits or changes by another tool. Preserve user changes and compare them with installation state. Do not overwrite the entire `.codex` configuration. |
| Installed executable modified or missing | Investigate the actual mismatch between installed files and the receipt. Do not edit only receipt hashes or copy installation files from another folder. |
| Installation lock or partial installation | Check for a running installation and whether official resumption is possible. Do not delete lock, staging or pending files merely because they are old. Preserve the exact originals and candidate. |
| `configured=true` but the new code appears inactive | Use section 4.2 to compare hashes of the new release file and installed copy. Then check whether the host uses the same folder and whether a fresh-session notice was missed. |
| `uninstall_required=true` appears | Do not uninstall based on this alone. It may appear for a normal installation. Updating does not unconditionally require removal first. |
| Installation-entry check passes but the changed feature fails | Installation-path checks and feature checks are different. Investigate actual feature inputs, errors and related code. Do not turn installation success into a claim that the feature fix is complete. |

Do not troubleshoot by deleting all of `.xavi/`, deleting installation receipts, resetting user configuration, transplanting another installation ID or force-pushing a remote. These are not default installation steps. Determine why the official installer refuses and use an authorized recovery path.

## 9. How to assess and communicate completion

Distinguish results according to the scope actually requested. The following is a format example; fill it with actual verified values.

```text
Target: the Ody folder actually installed
Change verification: checks performed and actual results
Build: success/failure
Installation: success/failure, whether existing installation identity was retained
Content comparison: release file and installed-copy SHA-256 match/mismatch
Entry check: actual gate -> payload, hook_entry=ready, mutated=false
Host: fresh session unnecessary/required, whether actually observed
Git: if requested, commit and actual push results, remaining changes
Distribution: if requested, actual preparation/publication results by language
Remaining work: items not actually verified or that failed
```

Do not manufacture session events during installation checks as a substitute for host observations. Do not copy a developer's previous installation results as another user's installation success. Report build, installation, host loading, feature verification, Git application and distribution only to the extent each was actually checked.

<a id="hook-install-ai"></a>
## 10. Execution instructions to give an AI assistant

You can include the following with an installation request. These instructions do not require renewed approval for installation already requested. They clarify the target, actual results and preservation of user materials.

```text
Apply the approved changes in this Ody folder through actual installation.

1. Check the current folder and Git changes, and read this entire document and the mandatory instructions for your current role.
2. Distinguish source changes, checks and actual installation. Complete the verification required for the approved changes.
3. Run bash ./start.command, the official installation command in the same folder.
   It builds the current source in release mode, then installs while preserving installation identity and user materials.
4. Do not stop at a successful build. Check the installation command's actual completion or error output.
5. Use section 4.2 of this document to verify matching hashes between the release file and installed copy, and actual gate entry.
6. If a notice requires a fresh session, communicate that condition accurately.
   Do not invent successful fresh host sessions or changed-feature results that you did not directly observe.
7. If commit and push were requested, review through the final document changes and include only the relevant changes.
   Verify the remote too, and disclose any remaining uncommitted changes.
8. If distribution was also requested, follow the official per-language review and publication procedures.
   Do not describe a development Git push or test-environment installation as an installation for actual use or public distribution.
9. Do not manually reset installation IDs, receipts, locks, databases, user hooks or product materials.
10. Continue work already approved, and handle the execution tool's protected-path permissions through the official procedure.
    If an actual error blocks progress, first explain the failing step, evidence, preserved results and remaining actions.
```

Installation behavior is governed by `start.command` at the repository root, `apps/ody-bootstrap/src/codex_hook_entrypoint.rs` and `systems/project-system/src/project_codex_hooks.rs`. When the installer changes, check this document's commands, output interpretation, verification and fresh-session conditions against the actual code as well.
