# Installing after hook changes

This document explains **how to apply Ody code changes to the Ody installation you actually use**. In particular, after changing hook code, do not stop at saving the source or building it: complete the installation and verification below. People can follow these steps directly in a terminal; AI assistants must also apply the execution instructions in the final section.

Use the single Ody folder containing this document as the installation target. Do not install another copy or language edition instead. Replace only `/path/to/ody` in the commands with **the actual absolute path of the Ody folder you intend to install**. Run the remaining commands in a terminal in that folder. Paths containing spaces work when enclosed in quotation marks.

<a id="hook-install-quick-start"></a>
## 1. What to run first, in order

Once the changes and necessary checks are complete, and those changes are saved in the current folder, proceed in the following order. You do not need to commit before installing. The installer builds the current files.

### Step 1: Go to the correct Ody folder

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

This single command both **builds the current source and updates the actual installation**. Source code must be converted into files the computer can run; this process is called a **build**. Here, it produces a **release build**, optimized for use. The first build downloads and compiles the required libraries, so it may take longer than subsequent builds. Do not judge it as failed or forcibly terminate it based on elapsed time alone.

If an error occurs along the way, do not proceed to the success checks. Distinguish whether the error occurred during the build, skill linking, installation planning, or application of settings. Section 8 provides detailed guidance.

### Step 3: Check the installation completion output

You must see a message confirming that installation and hook configuration checks are complete. One of the following messages then appears. The English edition displays an English sentence with the same meaning.

| Final notice | Meaning and next action |
| --- | --- |
| The updated executable will be used starting with the next hook invocation. | The executable payload was updated while retaining the existing entry configuration. The new executable is used when a hook is actually invoked next. |
| A notice to open a fresh session and check actual hook loading and the first response | This was a first installation or a change to managed hook configuration. Open a fresh session as described in section 6. |
| The existing installation and associations were retained. | The installer retained the existing state, for example when the same executable is already installed. In section 4, verify that this build matches the installed copy. |

### Step 4: Run the installation verification below

Run the verification code in section 4. If it succeeds, you have also **confirmed the actual installation update**. If you were instructed to start a new session, the host checks in section 6 are also required. If Git commits, pushes, or distribution to others were requested, perform section 7 separately.

## 2. Why building alone does not apply the changes

A **hook** connects Ody so that Codex calls it when events occur, such as session startup, user input, or tool use. An external program that calls Ody, such as Codex, is called a **host** here.

An Ody installation connects the following components.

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

## 3. What to check before installing

### Required programs

This installer assumes an environment that can run Bash. Do not paste Bash commands directly into Windows PowerShell. First confirm that Ody and host hook execution are supported in that environment.

The current installation script checks Git, Cargo/Rust, Python 3, a C compiler, basic system commands, and the Codex app or CLI. The repository's minimum Rust version is governed by `rust-version` in `Cargo.toml`; it is currently 1.88. The installer does not automatically install the toolchain itself.

Rust is the programming language used to implement Ody, and Cargo is the tool that manages Rust builds and required libraries. A compiler is a program that converts source code into executable code.

Check the necessary commands only if a tool-related error occurs.

```bash
git --version
rustc --version
cargo --version
python3 --version
cc --version
```

### Change verification and installation permissions

- Complete the verification required for the code changes first. Follow the [protected-behavior guidance](05_read_before_path_that.md#fresh-verification) for check scope and fresh verification code. The installation checks in this document do not replace tests of the changed functionality itself.
- If valid check results exist for the same source and only installation remains, do not repeat unrelated full checks merely because you are installing.
- If only documents changed and they are not embedded in the executable, the document changes themselves do not require rebuilding. Changes to Rust code or materials embedded in the executable through mechanisms such as `include_str!` require a build and installation. If the user requested an installation update, perform that installation.
- First confirm the target: an update to this folder's installation or an installation from another folder. The original development folder and a downloaded distribution folder are separate installation targets.
- If the user's instructions already approve installation, do not repeatedly request approval for the same installation. If the execution tool requires permission to write protected paths, follow that tool's permission procedure. Do not redirect user configuration elsewhere or unconditionally add `sudo` to avoid this issue.

### Data to preserve

Preserve the database (DB, which stores work data) and records in `.xavi/`, existing installation identity, user-added hooks, current work associations, and the product files and Git repository in `project/`. Do not overwrite an existing installation ID with a newly created one or copy another folder's receipt. The installer is designed to retain existing installation relationships when updating the same folder.

Do not unconditionally end or disconnect an existing job cycle merely because it exists. Let the official installer determine whether installation is allowed and assess the current connection; if it refuses, inspect the actual error. Do not delete or terminate the user's work to force installation.

<a id="hook-install-verification"></a>
## 4. Verify that the latest build is actually installed

### 4.1 Quickly check the status only

After the installation command succeeds, run this in the same folder.

```bash
./target/release/ody hook status --repo-root "$PWD"
```

A single line of **JSON** is printed. JSON is a data format that pairs item names with values.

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

### 4.2 Check content matching and actual entry together

Copy and run the entire code block below. This code does not change the installation or create fake session events or job cycles. It compares the build file with the installed copy using a **SHA-256 hash** calculated from the executable's contents, and performs a read-only check that the actual gate can enter the payload.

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

This check provides evidence that **this release file matches the actual installed copy and that the actual entry path works**. It does not prove that the host has already read the new settings or that every changed feature works correctly. The final English sentence explains this verification boundary.

## 5. What the official installer does internally

Ordinary users only need to run the command in section 1. The following sequence is for explaining results or locating errors. Do not manually substitute for these internal steps in an arbitrary order.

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
## 6. When is a new Codex session needed?

Changing the installed contents and having the host read the hook settings are separate matters. Use the installer's final guidance to decide.

| Change result | How it takes effect |
| --- | --- |
| `payload_updated` retaining the existing gate and wrapper | The new payload is used starting with the next hook invocation. This result alone does not always require a fresh session. |
| First installation `installed` or managed configuration change `configuration_updated` | `fresh_session_required=true`. Open a fresh session because an existing session may retain the previous configuration. |
| Existing installation retained, such as `already_configured` | Check installation state and hashes. Do not unnecessarily repeat installation or session restarts. |

If instructed to start a new session, check in the following order.

1. Preserve current work and installation results. Do not delete existing work records to check a fresh session.
2. Open **the same folder just installed** in Codex and check the folder-trust settings required by the host.
3. Open a fresh session in that folder. Opening a new terminal window is not the same as creating a fresh Codex session.
4. Start with an ordinary message and check the first response and any actual hook errors. Do not start a new product job cycle solely to verify installation.
5. Record loading and first-invocation verification as complete only when actual host observations are available. Otherwise, distinguish completed installation and read-only entry checks from the fresh host observations still outstanding.

The installer does not observe the new session in the host interface for you. AI assistants must not invent successful host responses they have not observed either. When checking how an actual hook was called after an ordinary payload update, also use saved actual observations.

## 7. Finish installation, commits, pushes, and distribution separately

| Operation | What changes | What this alone does not complete |
| --- | --- | --- |
| Build | An executable produced from the current source | Installation for actual use, Git records or public distribution |
| Installation | This Ody folder's actual hook executable and installation associations | Development Git commit, remote push or another folder's installation |
| Commit | A local Git record grouping changed files | Transfer to a remote repository or installation |
| Push | Commits on the specified Git remote | Installation on another person's computer or creation of Korean/English distributions |
| Korean/English distribution | Reviewed public source for both language editions | Replacement of the user's current Ody installation |

The installation command does not automatically commit or push to Git. Conversely, obtaining the latest changes through Git does not automatically update the installed copy. If both changes and installation were requested, verify both results. If commits and pushes were also requested, review and include even the final documentation changes.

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

<a id="recipient-update-recovery"></a>

### Updating and recovering an existing distribution

Run `./ody update` from the root of the distribution you use to update the program while preserving existing documents and `project/`. To also obtain Ody documents such as the new README, run `./ody update -ody_doc`. This option also replaces the root instructions and bundled skill documents. Files are backed up to `.xavi/updates/<id>/before/` before they are changed.

Cloning with `umask 077` may give regular files permissions of 0600 and executables permissions of 0700. The updater preserves clone permissions applied consistently across the source. If only one file's permissions or executable attribute differs, or its contents have changed, review the changes first.

If an older version treats these clone permissions as local changes or does not recognize a new option, you can run the official tool once with the following commands after a fixed version is published. First, verify that `git remote get-url origin` points to the official remote for your current language edition (`Babamba-and-Bibibig/odysse_ai_kor` for Korean or `Babamba-and-Bibibig/odysse_ai_eng` for English). Keep the existing SSH/HTTPS URL and authentication method. Append `-ody_doc` to the final execution command only if you also intend to reset the documentation.

```sh
(
  set -e
  git fetch --no-tags --no-recurse-submodules origin main
  ody_updater=$(mktemp ./.ody-update.XXXXXX)
  trap 'rm -f -- "$ody_updater"' EXIT
  git show FETCH_HEAD:ody > "$ody_updater"
  python3 "$ody_updater" update
)
```

<a id="hook-install-troubleshooting"></a>
## 8. What to check when something fails

When an error occurs, first check **the folder where you ran the command, the command itself, the first step that failed, and the actual error text**. Resolve the cause before repeating the command under the same conditions. Do not consider installation successful without an installation success message.

| Symptom | What to check first and how to respond |
| --- | --- |
| `No such file or directory` or a missing installation script | Check `pwd` and the folder contents. Check whether you ran it from a product folder, build folder, or another copy. For a distribution, use the installation command name provided with that edition. |
| An error saying Git, Cargo, Rust, Python, or a compiler is missing | Check the relevant version in section 3 and prepare the required programs. If a library download fails, inspect the actual network, proxy, or execution-tool permission error. |
| Build failure | Start with the first compilation error. Fix it, then rerun the official installation command. Do not proceed using an old executable left behind. |
| The build succeeds, but `target/release/ody` is reported missing | Check Cargo's actual output path and current build settings, including `.cargo/config.toml` and `CARGO_BUILD_TARGET`. Do not arbitrarily copy another executable to manufacture installation success. |
| A skill-linking error in `.agents/skills` | Check whether the path is a regular directory and whether it is writable. Do not delete existing user skills. Distinguish a notice about preserving an existing skill with the same name from an actual termination error. |
| Write access denied to `.codex` or the installation path | Check the execution tool's protected-path procedures and host permission procedures. If actual installation permission already exists, handle only the tool permission. Do not unconditionally run as administrator. |
| An error saying `project/` contains existing files but no independent Git repository | Check the existing product's storage location and Git connection. Do not delete product files or arbitrarily initialize a repository to pass the check. |
| An error saying the installation candidate has changed | Check whether the source, executable, or settings changed after the plan was calculated. If another installation is in progress concurrently, check its actual work status. Do not reuse the previous candidate hash. |
| An error saying the settings differ from the original or installed contents | Check for user hook edits or changes by other tools. Preserve user changes and compare them with the installation state. Do not overwrite the entire `.codex` configuration. |
| An executable is modified or missing | Investigate the actual mismatch between the installed files and the receipt. Do not merely change the receipt's hash or copy installed files from another folder. |
| Installation lock or partial installation state | Check whether an installation is running and whether official resumption is possible. Do not delete lock, staging, or pending files merely because they are old. Preserve the exact original and candidate. |
| `configured=true`, but the new code does not seem to be applied | Use section 4.2 to compare the new release file's hash with the installed copy's hash. Then check whether the host uses the same folder and whether you missed guidance to start a new session. |
| `uninstall_required=true` appears | Do not uninstall based on this alone. It may appear even in a normal installation. Updating does not unconditionally require uninstalling first. |
| The installation entry check passes, but the changed feature fails | Installation-path checks and feature checks are different. Investigate actual feature inputs, errors, and related code. Do not present installation success as completion of the feature fix. |

Do not delete all of `.xavi/`, delete installation receipts, reset user settings, transplant another installation ID, or force-push to a remote for troubleshooting. These actions are not part of the standard installation procedure. Determine why the official installer refuses and use an allowed recovery path.

## 9. How to judge and communicate completion

Separate the results according to the scope actually requested. The following is a format example; fill it in with actual verified values.

```text
Target: Ody folder where installation actually took place
Change verification: checks performed and actual results
Build: success/failure
Installation: success/failure, whether the existing installation identity was retained
Content comparison: release file and installed copy SHA-256 match/mismatch
Entry verification: actual gate -> payload, hook_entry=ready, mutated=false
Host: new session unnecessary/required, whether actually observed
Git: if requested, commit and actual push results, remaining changes
Distribution: if requested, actual preparation/publication results for each language
Remaining work: items not actually verified or that failed
```

Do not artificially create session events during installation checks as a substitute for host observations. Do not copy a developer's previous installation results as proof of another user's successful installation. Report builds, installation, host loading, feature verification, Git changes, and distribution only to the extent each was actually verified.

<a id="hook-install-ai"></a>
## 10. Execution instructions to give an AI assistant

You can provide the following with an installation request. These instructions do not require obtaining approval again for an installation already requested. They clarify the target, actual results, and preservation of user data.

```text
Apply the approved changes in this Ody folder to the actual installation.

1. Check the current folder and Git changes, and read this entire document and the mandatory instructions for your current role.
2. Distinguish source changes, checks, and actual installation. Complete the verification required for the approved changes.
3. Run bash ./start.command, the official installation command in the same folder.
   This command builds the current source in release mode, then installs it while preserving installation identity and user data.
4. Do not stop merely because the build succeeds. Check the installation command's actual completion and error output.
5. Use section 4.2 of this document to verify matching hashes for the release file and installed copy, and actual gate entry.
6. If instructed that a new session is required, communicate that condition precisely.
   Do not invent successful new host sessions or changed-feature results you have not directly observed.
7. If commits and pushes were requested, review even the final documentation changes and include only the relevant changes.
   Verify the remote as well, and disclose any remaining uncommitted changes.
8. If distribution was also requested, follow the official review and publication procedure for each language.
   Do not describe a development Git push or a test-environment installation as a real-use installation or public distribution.
9. Do not manually reset installation IDs, receipts, locks, databases, user hooks, or product data.
10. Continue work already approved, and handle execution-tool protected-path permissions through official procedures.
    If blocked by an actual error, first explain the failed step, evidence, preserved results, and remaining actions.
```

The authoritative references for installation behavior are `start.command` at the repository root, `apps/ody-bootstrap/src/codex_hook_entrypoint.rs`, and `systems/project-system/src/project_codex_hooks.rs`. When the installer changes, check this document's commands, output interpretation, verification, and new-session conditions against the actual code as well.
