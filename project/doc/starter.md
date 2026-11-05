# Project Documentation Startup Guide

This documentation system manages the goals, structure, changes, issues, and next task for one product under `project/`. The initial distribution contains only document roles and management procedures; there are no product requirements, implementation, or verification results yet. Populate the content using the current user's actual request and verified facts. Do not report the scaffold's existence as product implementation or completed verification of automatic documentation processing.

| Document | Role and When to Read |
| --- | --- |
| [starter](starter.md) | Startup sequence, scope, and document ownership. Read in full when starting work |
| [ender](ender.md) | Document review and updates before the final handoff or error termination of actual work |
| [00](00_base_code_structrue.md) | Actual code structure and run/check procedures. Check before changing related files |
| [01](01_full_implementation_plan.md) | User goals, approved scope, plans, and completion criteria |
| [02](02_recent_changes.md) | Recent actual changes, checks, and remaining conditions |
| [Current Cases](03_defects_and_cases.md) | Product issues that still require specific fixes or actions |
| [Case History](03_case_history.md) | Causes, actions, verification, and limitations of completed or transferred incidents |
| [04](04_next_session_work.md) | The next task designated by the user and its exact starting point |
| [05](05_read_before_path_that.md) | Core product behaviors to preserve before making changes |

1. First check document lengths and the output limits of the reading and result-delivery tools. Divide long content into nonoverlapping sections, record the last position, and retrieve only the truncated portions as needed.
2. Check the current state in 00–05 and compare it against the actual request and approved scope. Read history only when needed for a related recurrence or decision, and do not unnecessarily output the same content again.
3. When the first product request arrives, record confirmed goals and completion criteria in 01, and the structure actually created and run procedures in 00. If there is no request, do not invent product requirements, technologies, or a next task. If work is approved, do not stop merely because the documents are in their initial state.
4. When an actual product issue occurs, record its symptoms, evidence, fix scope, and verification plan in 03. Distinguish registration of a new issue from additional records for an existing incident, and distinguish the scope resolved this time from remaining verification. Move completed, largely resolved, or awaiting only real-world verification entries to the history, preserving their original FAIL/UNRUN and conditions, and remove them from the current list. If the active list is empty, the next new issue is Case1; connect past incidents through dates and history links.
5. Work within the approved product scope, preserving existing user changes and evidence of actual failures and unrun checks. If actual work has been done, read ender and update the necessary documents before the normal final handoff or error termination. If no work has been done, updates may be skipped.

The base path for this folder is the product root `project/`. The Ody work cycle delivers `project/doc/starter.md` at startup and, after actual work, requires the documentation processing in `project/doc/ender.md` before normal or error termination. Verify project documentation processing, cycle termination, and Ody's own documentation closeout separately.

Record only product facts in product documents. Do not copy Ody harness maintenance Cases, execution controls, raw DB content, or personal authentication information. Ody's root starter/ender and `ody_doc/` belong to a separate manual maintenance system. This scaffold is initial material; do not reset it by overwriting it on every run.
