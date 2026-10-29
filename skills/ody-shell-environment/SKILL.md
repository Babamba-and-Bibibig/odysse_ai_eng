---
name: ody-shell-environment
description: Check absolute paths and the actual shell in the current user's environment to construct Ody commands for zsh/bash. Use when preparing environment-dependent commands or after cwd, quoting or shell differences cause failure. Does not change existing mode, worker or host authority.
---

# Paths and shells for the current environment

Determine actual command locations and the execution shell from current observations. Supported shells are **zsh and bash**. Reuse values verified in the same session; recheck only necessary values after an environment change or actual mismatch. Do not prepend environment queries to every command.

## Shell selection

- Follow the user's shell choice when specified; otherwise use the tool's current execution environment. The tool name `Bash`, the account's default shell and the actual interpreter for this command may differ.
- First check environment context and the tool's `shell` setting. Only if insufficient, distinguish the actual interpreter using `${ZSH_VERSION-}` and `${BASH_VERSION-}` in a permitted read call; use `${SHELL-}` only as a hint about the default login shell. If the current tool is unverified, these variables alone do not establish its actual shell.
- When explicit selection is necessary, pass the **absolute executable path** verified through the current PATH with, for example, `command -v zsh` or `command -v bash` to the tool's shell field. Distinguish function/alias output from actual executables. Do not reuse usernames, installation prefixes or paths from a previous computer.
- If the current default shell is another type, explicitly select an available zsh/bash appropriate to the task in the call. If neither can be verified, report that execution did not occur and identify the necessary environment. Changing the account's default shell or installing a shell is not automatic work under this skill.
- For commands needing no initialization, use supported settings such as `login: false` so login scripts do not change cwd/PATH. If existing work depends on a login environment, establish the required environment first. Do not arbitrarily edit initialization files or overwrite PATH/HOME wholesale to make commands succeed.

## Construct paths and commands

- Prefer BootstrapRoot, ProjectRoot and tool/document paths supplied by current task context and formal queries. Perform necessary `pwd -P` or path checks only when values are absent or conflict. Distinguish original invocation paths from actual symlink targets; do not automatically replace an executable's invocation name with its target name.
- Determine command cwd, file-argument bases and output locations together. Use a verified absolute path for a structured tool's `workdir`. When relative paths are necessary, specify which received cwd they use. A `cd` in a command also changes the base for subsequent relative paths.
- For Ody product commands, use the exact `project_shell_prefix`/`shell_command_prefix` supplied by formal queries. The general form is `cd -- '<실제 ProjectRoot>' && <명령>`. When the hook omits workdir, this prefix supplies the location to both command execution and checks. Do not infer the product directory from a missing workdir.
- Read common documents through supplied absolute paths; keep official Ody control commands as standalone invocations of the supplied executable/argv. Do not append a product prefix, `pwd` or pipes to official commands. Follow [starter](../../starter.md) and the job cycle's [command guidance](../ody_skills/SKILL.md) for detailed boundaries.
- For tools accepting argv, pass values as separate arguments. Apply shell quoting only when a shell string is needed. Preserve spaces, single quotes, dollars, backticks and trailing spaces in paths; `JSON.stringify` is not shell quoting. Within ordinary single-quoted strings, join an internal `'` using `'\''`. Quote variable paths as in `"$ody_project_root"`; do not reuse system variables such as HOME or CODEX_HOME as task variables.
- When both shells must produce the same result, prefer common behavior such as `cd --`, `&&`, direct argv and quoted variables. If code needs shell-specific array indexing, word splitting or globbing, write it for the selected shell. Do not assume cd inside parentheses, pipes or background execution changes the parent shell's location. If necessary, divide compound flows into calls with explicit cwd while preserving original execution counts, authority and side effects.

## Failures and rechecking

For cwd problems, compare **workdir requested from the tool → host cwd/workdir received by the hook → cwd applied by checks → location reported by actual execution**, using evidence from the same call. Do not fabricate missing originals or claim verification of PWD/CDPATH or initialization behavior the shell/host did not supply.

Correct paths, quoting and shell selection using the existing denial reason. Distinguish pre-execution rejection from already-started execution and unknown effects; fixing the location alone does not authorize replaying the latter. Judge new environment discovery, installation or expanded permissions against original approved scope. [05-05](../../ody_doc/05_read_before_path_that.md#guard-05-05) owns mode/worker boundaries; this skill creates no separate permission, time-limit or monitoring procedure.
