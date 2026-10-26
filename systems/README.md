# Reusable Ody tools

Keep repeated execution code in `systems/<name>/`, brief instructions in `skills/<name>/SKILL.md`, and tool state in `.xavi/tools/<name>/`, separate from the product `project/`.

| Tool | Invocation | Instructions |
| --- | --- | --- |
| Codex public-reset report | `python3 systems/codex-reset-report/report.py` | Usage below |
| Ody input preparation and output paging | Current official executable's `assist` commands | [Assistance guide](../skills/ody_skills/references/assistance.md) |

The reset tool's `enable`/`disable` controls hourly display during activity in the current Ody installation. `status` reads local state only. It creates neither a monitoring process nor scheduled model calls; repeated activity in the same hour starts no network request/subprocess. Distinguish announcements, site forecasts, low-confidence average estimates and confirmed completion. Query failure is not completion. Public resets are not personal account limits.

Source: [Codex Resets API](https://codex-resets.com/api/docs).
