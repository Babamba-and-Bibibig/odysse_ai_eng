# Reusable Ody tools

Keep repeated execution code in `systems/<이름>/` and usage instructions for provided skills in `skills/<이름>/SKILL.md`. For tools without a skill, use the direct commands below.
Store each tool's execution state in `.xavi/tools/<이름>/`, separate from the product `project/`.

| Tool | Invocation | Usage guide |
| --- | --- | --- |
| Codex public-reset report | `python3 systems/codex-reset-report/report.py` | `report` queries public forecasts; `enable`, `disable`, and `status` manage local display settings/status |
| Ody input preparation and output paging | The current official executable's `assist` commands | [ody-job-cycle usage](../skills/ody_skills/references/assistance.md) |

This tool's `enable`/`disable` controls hourly display during activity in the current Ody installation.
`status` reads local state only. It creates neither a separate monitoring process nor scheduled model calls.
Repeated activity within the same hour starts no network request or subprocess.
Site source: [Codex Resets API](https://codex-resets.com/api/docs).
