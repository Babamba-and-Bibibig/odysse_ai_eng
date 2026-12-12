# OdysseAI

<img align="right" src="https://odysse-ai.win/brand_img.png" alt="OdysseAI" width="108">

**What did Codex change, why, and how much did it check?**

**Ody is a development harness for use with Codex.** Its source code is public so you can adapt the work instructions and tools for each project. Approve the plan before code changes begin, then use the **HTML report** to review the reasons for each file's changes, check results and remaining issues.

[한국어](https://github.com/Babamba-and-Bibibig/odysse_ai_kor) · [English](https://github.com/Babamba-and-Bibibig/odysse_ai_eng) · [Official site](https://odysse-ai.win/) · [Getting started (Korean)](https://odysse-ai.win/?page=start&lang=ko) · [Get started (English)](https://odysse-ai.win/?page=start&lang=en)

**[Installation](#install) · [Short-term memory](#memory) · [First request](#first-task) · [Reports](#report) · [Updates](#업데이트와-로컬-자료)**

## From request to reviewing results

| Stages | What happens? |
| --- | --- |
| **1–3** | **Plan approval** · Describe the behavior you want and the check criteria. Codex proposes a plan and waits for approval. |
| **4–8** | **Implementation and checks** · Agents handle detailed planning and implementation. Code is revised and checked following review by a separate agent. |
| **9–10** | **Report and delivery** · Stage 9 publishes the HTML report and starts the server. Stage 10 delivers the results and report URL. |

Product development takes place in a **work cycle**. To change Ody's own tools or instructions, make a separate request in **normal mode**. You can add project-specific rules to [AGENTS.md](AGENTS.md) or replace it with a file you already use.

[Guide to the 10 stages](JOB_CYCLE_FLOW.md#cycle-flow-3) · [Feature tour (Korean)](https://odysse-ai.win/?page=features&lang=ko) · [Feature tour (English)](https://odysse-ai.win/?page=features&lang=en)

<a id="install"></a>

## Installing the source distribution

**Currently, only macOS is supported.** Install Codex and sign in. Building from source requires Bash, Git, Rust 1.88 or later with Cargo, Python 3, and a C compiler (`cc`). Libraries may be downloaded during the first build.

<details>
<summary>Codex settings to check before starting and recommended usage environment</summary>

- Suitable for projects that require repeated revisions and checks. For brief, one-off tasks, the process and usage may be burdensome. Codex Pro 200 or higher is recommended.
- Turn off Codex's global memory and do not use `MEMORY.md` to keep records from different projects separate.
- For the main agent coordinating the work (the orchestrator), `gpt-6-Astra / High` or higher is recommended. Do not use Ultra for either the orchestrator or sub-agents.
- After installation, you can check or change sub-agent settings with `./ody models` in the Ody folder. The defaults are `gpt-6.3-astra / high` for stages 4, 6 and 8, and `gpt-6.1-sol / high` for stages 5, 7 and 9.

</details>

**1. Install in a folder dedicated to the project.** Choose one language below. If you have already cloned the repository, run `bash start.command` from the Ody root containing `start.command` and `starter.md`. If installation fails, resolve the error first.

<details>
<summary><strong>Korean edition</strong> · View installation commands</summary>

```bash
git clone https://github.com/Babamba-and-Bibibig/odysse_ai_kor.git &&
  cd odysse_ai_kor &&
  bash start.command
```

</details>

<details>
<summary><strong>English edition</strong> · View installation commands</summary>

```bash
git clone https://github.com/Babamba-and-Bibibig/odysse_ai_eng.git &&
  cd odysse_ai_eng &&
  bash start.command
```

</details>

**2. Open the Ody folder in Codex.** Check the folder trust setting and, if the installer instructs you to, open a new session in the same folder. [Installation checks and troubleshooting](ody_doc/hook-installation.md#hook-install-quick-start)

> **Open Ody in Codex; place product files in `project/` inside it.** Do not copy `.xavi` or `.codex` from another project.

**3. When starting a session,** send **“Read starter.md”** in Codex chat. Reading the [startup instructions](starter.md) lets you check the current state. Product work starts only when you send the first request described below.

**When ending a session,** send **“Read ender.md”** to request an [Ody document update](ender.md). Project documents are read automatically when a work cycle starts, and if actual work took place, the necessary documents are updated before it ends.

<details>
<summary>If you have existing project files</summary>

During initial installation, if `project/` is empty or contains only the [nine default documents](project/doc/starter.md) in their original state, the installer creates a separate Git repository. If installation stops because existing files are present without an independent repository, preserve the files and check their Git connection.

</details>

<a id="memory"></a>

## Ody short-term memory

As a conversation grows longer, Codex compresses earlier content. **Ody short-term memory** selects important requests, decisions, changes and check results and saves them in this installation folder. It restores the records needed to continue work in the same session after compression. You can use it even with Codex's global memory turned off.

The default is **on**. Run one of the following commands from the Ody root.

| Command | Action |
| --- | --- |
| `./ody memory status` | Checks the setting for this installation. |
| `./ody memory off` | Stops new saves, restoration and related notices. Existing records are preserved. |
| `./ody memory on` | Turns short-term memory back on. Save notices appear starting with the next request. |

The setting applies only to this installation and persists across sessions. Official work-cycle records and HTML reports continue to be generated.

<a id="first-task"></a>

## Start with a small first task

In a new project, send the example below **as a single message in Codex chat**. Put the command on the first line, then describe the desired behavior and check criteria on the following lines.

```text
job_cycle start)
Please create a to-do list that can be opened in a browser.
Let me hide completed items and show them again.
Check that after adding A, B and C, completing B and hiding completed items,
only A and C are visible, and that showing completed items again restores the order A, B, C.
```

At **stage 3**, check that the plan includes checks for both **hiding items and restoring their order**. To approve the plan, send the single line below as a new message. From stage 4, the cycle proceeds through stage 10 in order; you do not need to approve each stage again.

```text
job_cycle continue)
```

<details>
<summary>When you need to correct the plan, reconnect or end manually</summary>

- **Correct the plan** · At stage 3, write the changes on the line after `job_cycle continue)` and follow the subsequent instructions.
- **Reconnect** · Use `job_cycle restart)` only when you are not automatically reconnected to an ongoing cycle. It cannot return to a previous stage or reopen an ended cycle.
- **End manually** · The cycle ends automatically after the final response at stage 10 finishes, or if the cycle itself can no longer proceed. If automatic termination is not processed, you can end the current cycle manually with `job_cycle end)`. Project check failures alone do not require ending the cycle.

[Control commands and conditions for use](JOB_CYCLE_FLOW.md#cycle-flow-1-1)

</details>

<a id="report"></a>

## Reading the report

**Some checks may have failed even when the cycle has finished.** Project issues are recorded in the report and carried through to delivery at stage 10. Check failures alone do not require recovery or termination. If a problem with the cycle itself causes it to end early, a report may not be published.

| Example check result | What was checked |
| --- | --- |
| ✅ **Passed** | Hiding B left only A and C visible. |
| ❌ **Failed** | Showing B again displayed A, C, B instead of A, B, C. |
| ⏸ **Not run** | The same behavior was not checked in Safari. |

In this example, the next issue to fix is **the order when B is shown again**. Review the relevant file, the reasons for the changes and the check evidence in the report, then request a fix in a new work cycle.

<details>
<summary>Reopening the report from the terminal</summary>

Run the command below in the Ody folder, then open the `project_report_url` URL from its output in a browser.

```bash
./target/release/ody report start --repo-root "$PWD"
```

</details>

<a id="license-terms"></a>

## Third-party notices

See the [third-party component notices](THIRD_PARTY_NOTICES) for the libraries used by Ody and their licenses.

<a id="업데이트와-로컬-자료"></a>

## Recipient update tool

Run these commands from the Ody root of the language edition you use. All three commands update the program and package information.

- `./ody update` preserves existing Markdown documents, including the README, and all of `project/`.
- `./ody update -ody_doc` also replaces the README, root-level instructions, Ody default documents and bundled skill documents with the official distribution versions. It leaves `project/` unchanged.
- `./ody update -project_doc` **resets the nine default documents** in `project/doc/`. Use it only if you intend to reset the product goals, change history and issue records. Product code, project Git and documents you added yourself are preserved.

The two document options can be used together. Files are backed up to `.xavi/updates/<id>/before/` before replacement. If the update stops because of local changes or an older tool version, see the [update and recovery guide](ody_doc/hook-installation.md#recipient-update-recovery).
