# OdysseAI

<img align="right" src="https://odysse-ai.win/brand_img.png" alt="OdysseAI" width="108">

**What did Codex change, why, and how much did it check?**

**Ody is a development harness for use with Codex.** Approve a plan before changing code. After the work, check the **HTML report** for the reasons behind each file's changes, check results, and remaining issues.

**[For noncommercial use only](#license-terms)** · You may modify this repository's source code and work instructions to suit your project.

[한국어](https://github.com/Babamba-and-Bibibig/odysse_ai_kor) · [English](https://github.com/Babamba-and-Bibibig/odysse_ai_eng) · [Official site](https://odysse-ai.win/)

**[Installation](#install) · [Short-term memory](#memory) · [First request](#first-task) · [Reports](#report) · [Updates](#업데이트와-로컬-자료)**

> **Before you start**
>
> Ody is a personal project I created while learning development. I am currently focusing on another project and taking a break from Ody development. During this time, **updates, bug fixes, and individual support are not provided.**
>
> Start with a [small example](#first-task). If code or commands are unfamiliar, ask Codex, “Which files will change, and how can I undo the changes?” Review the changes yourself, and feel free to adapt the parts you need to your project.

## From request to reviewing results

| Stages | What happens? |
| --- | --- |
| **1–3** | **Plan approval** · Describe the behavior you want and the check criteria. Codex proposes a plan and waits for approval. |
| **4–8** | **Implementation and checks** · Agents handle detailed planning and implementation. Code is revised and checked following review by a separate agent. |
| **9–10** | **Report and delivery** · Stage 9 publishes the HTML report and starts the server. Stage 10 delivers the results and report URL. |

Product development takes place in a **work cycle**. To change Ody's own tools or instructions, make a separate request in **normal mode**. You can add project-specific rules to [AGENTS.md](AGENTS.md) or replace it with a file you already use.

[Guide to the 10 stages](JOB_CYCLE_FLOW.md#cycle-flow-3) · [Feature tour (Korean)](https://odysse-ai.win/?page=features&lang=ko) · [Feature tour (English)](https://odysse-ai.win/?page=features&lang=en)

<a id="install"></a>

## Installing from GitHub

**Currently, only macOS is supported.** Install Codex and sign in. Installation requires Bash, Git, Rust 1.88 or later and Cargo, Python 3, and a C compiler (`cc`).

<details>
<summary>Codex settings and recommended environment to check before starting</summary>

- Suitable for projects that require repeated edits and checks. The procedures and usage costs may be burdensome for short, one-off tasks. Codex Pro 200 or higher is recommended.
- Turn off Codex's global memory and do not use `MEMORY.md`, so records from different projects do not mix.
- For the main agent coordinating the work (the orchestrator), `gpt-6-Astra / High` or higher is recommended. Do not use Ultra for either the orchestrator or subagents.
- After installation, use `./ody models` in the Ody folder to check or change subagent settings. The defaults are `gpt-6.3-astra / high` for Stages 4, 6, and 8, and `gpt-6.1-sol / high` for Stages 5, 7, and 9.

</details>

**1. Choose the Korean or English repository.** Use a dedicated folder for each project. Paste your chosen command below into a terminal to clone the repository, then compile and install Ody on your Mac. The first run may download required libraries.

If you have already cloned the repository, run only `bash start.command` from the Ody folder containing `start.command` and `starter.md`. If installation fails, resolve the error first.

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

**2. Open the cloned Ody folder in Codex.** Check the folder trust settings. If the terminal tells you to open a new session, open one in the same folder. [Installation verification and troubleshooting](ody_doc/hook-installation.md#hook-install-quick-start)

> **Open the Ody folder in Codex; put product files in `project/` inside it.** Do not copy `.xavi` or `.codex` from another project.

**3. When starting a session,** send **“Read starter.md”** in Codex chat. Reading the [startup instructions](starter.md) lets you check the current state. Product work starts only after you send the first request below.

**When ending a session,** send **“Read ender.md”** to request [Ody document updates](ender.md). Project documents are read automatically when a work cycle starts. If actual work took place, the necessary documents are updated before termination.

<details>
<summary>If you have existing project files</summary>

During initial installation, the installer creates a separate Git repository if `project/` is empty or contains only the [nine default documents](project/doc/starter.md) in their original state. If installation stops because existing files have no independent repository, preserve the files and check the Git association.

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

## Terms of use

Ody's code and documents may be used, copied, modified, and redistributed only for noncommercial purposes. They may not be used for commercial products or services, paid commissions, or the internal operations of for-profit companies. When redistributing, retain these terms and existing copyright and attribution notices, and disclose your modifications.

## Third-party notices

The libraries used by Ody are subject to their respective licenses. See the [list of third-party components and licenses](THIRD_PARTY_NOTICES).

<a id="업데이트와-로컬-자료"></a>

## Recipient update tool

> **Update notice** · The update feature remains available. However, new versions are unlikely because I am focusing on another project.

If you are using an older version, run one of the following commands from the Ody folder. It retrieves source and package information already published in the GitHub repository for the same language.

- `./ody update` preserves existing Markdown documents, including README, and all of `project/`.
- `./ody update -ody_doc` replaces README, root instructions, Ody's default documents, and bundled skill documents with their latest versions. It leaves `project/` unchanged.
- `./ody update -project_doc` **resets the nine default documents** in `project/doc/`. Use it only if you intend to reset the product's goals, change records, and issue records. Product code, project Git, and documents you added yourself are preserved.

The two document options can be used together. Files are backed up to `.xavi/updates/<id>/before/` before replacement. If the update stops because of local changes or an older tool version, see the [update and recovery guide](ody_doc/hook-installation.md#recipient-update-recovery).
