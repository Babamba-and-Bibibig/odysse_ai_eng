# Codex skills and MCP

Keep using your existing Codex skills, plugins and MCP servers. Ody does not replace
your user configuration, change `CODEX_HOME`, copy credentials or install extra servers.

## Skills

Codex discovers user skills in `~/.agents/skills` and repository skills in
`.agents/skills`. Existing installed skills need no copy into this folder.

To add a skill here, place or symlink its complete folder at `skills/<name>/`, with
`SKILL.md` containing YAML `name` and `description`. Then run from the Ody root:

```sh
python3 skills/link.py
```

This creates relative links at `.agents/skills/<name>`. The Ody start command also
runs it after a successful build. Existing entries are preserved; conflicts are
reported instead of overwritten. Refresh Codex's skill list or open a new session
if needed. Use the skill by its declared name, for example `$ody-job-cycle`.
Codex can also select relevant skills from their descriptions.

Ody's source policy includes these skills:

- `ody_skills/` declares `$ody-job-cycle` for authorized job cycle operations.
- `$ody-maintenance-docs` manages Ody case records and archival.
- `$ody-edit-guidelines` guides defect investigation and scoped changes.
- `$ody-orchestration` guides evidence-based problem solving in authorized cycles.
- `$ody-shell-environment` resolves current absolute paths and zsh/bash invocation.

Mandatory session-start and closeout procedures stay in `starter.md` and
`ender.md`. These skills preserve the existing maintenance, product and cycle
authority boundaries.
Other skill folders remain local and are excluded from Ody's public release.
The linker only registers folders containing
`SKILL.md`; it does not run their scripts or introduce another skill loader.
If `.agents` or `.agents/skills` already links to another directory, the helper
keeps that arrangement and adds missing links in the configured directory.

<a id="mcp"></a>

## MCP

MCP servers already registered in your Codex user configuration remain available
under Codex's usual authentication, trust and permission rules. Check with
`codex mcp list` or Codex's MCP settings. Ody's hooks are stored separately in
`.codex/hooks.json`; setup does not overwrite `config.toml`.

For a server from another client, reuse its command/arguments or HTTP URL in Codex's
standard configuration. Registration is required; copying files does not register
a server. Local server files may live in `skills/mcp/<server>/`.

```sh
codex mcp add <name> -- <command> <arguments...>
codex mcp add <name> --url <server-url>
codex mcp login <name>
```

The angle-bracket values are placeholders; choose one registration form. Login is
only needed for servers using OAuth. For Ody-project-only servers, add a
`[mcp_servers.<name>]` table to `.codex/config.toml`, using the server's actual
`command`/`args` or `url`. Existing personal registration uses
`~/.codex/config.toml` (or your configured `CODEX_HOME`). Keep credentials in your
existing local authentication/environment setup. Ody does not migrate another
client's configuration automatically. Skills and MCP do not override job cycle scope
or host permissions.

Official references: [skills](https://learn.chatgpt.com/docs/build-skills#where-codex-loads-local-skills),
[MCP](https://learn.chatgpt.com/docs/extend/mcp#configure-with-configtoml).
