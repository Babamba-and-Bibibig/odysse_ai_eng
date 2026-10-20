# Project Document Starter Guide

This document system manages the goals, structure, changes, issues, and next task for one product under `project/`. The initial release contains only document responsibilities and maintenance procedures; there are no product requirements, implementation, or verification results yet. Fill in the documents using the current user's actual requests and verified facts. Do not report the existence of templates as product implementation or completed verification of automatic document processing.

| Document | Responsibility and When to Read |
| --- | --- |
| [starter](starter.md) | Starting order, scope, and document ownership. Read in full when starting work |
| [ender](ender.md) | Document review and updates before final handoff or error termination after actual work |
| [00](00_base_code_structrue.md) | Actual code structure and execution/checking procedures. Check before changing related files |
| [01](01_full_implementation_plan.md) | User goals, approved scope, plans, and completion criteria |
| [02](02_recent_changes.md) | Recent actual changes, checks, and remaining conditions |
| [Current Cases](03_defects_and_cases.md) | Product issues that still require specific fixes or actions |
| [Case History](03_case_history.md) | Causes, actions, verification, and limits of completed or transferred incidents |
| [04](04_next_session_work.md) | User-designated next task and its exact starting point |
| [05](05_read_before_path_that.md) | Core product behavior to preserve before changes |

1. First check document lengths and the output limits of reading and result-delivery tools. Divide long text into non-overlapping ranges, record the last position, and retrieve only truncated portions as needed.
2. Check the current state in 00–05 against the actual request and approved scope. Read history only when relevant recurrence or decision evidence requires it; do not unnecessarily output the same text again.
3. When the first product request arrives, record confirmed goals and completion criteria in 01, and the structure actually created and execution procedures in 00. Without a request, do not invent product requirements, technologies, or a next task. If work is approved, do not stop merely because the documents are in their initial state.
4. When an actual product issue occurs, record symptoms, evidence, fix scope, and the verification plan in 03. Distinguish new issue registration from additional records for an existing incident, and this task's resolution scope from remaining verification. Transfer completed, mostly resolved, or awaiting-only-real-world-verification entries to history while preserving their original FAIL/UNRUN and conditions, then remove them from the current list. If the active list is empty, the next new issue is Case1; connect historical incidents using dates and history links.
5. Work within the approved product scope and preserve existing user changes and evidence of actual failures or unrun checks. If actual work occurred, read ender and update the necessary documents before normal final handoff or error termination. Updates may be skipped if no work occurred.

Paths in this folder are based on the product root `project/`. An Ody job cycle delivers `project/doc/starter.md` at the start and requires the document processing specified in `project/doc/ender.md` after actual work, before normal or error termination. Verify project document processing, job cycle termination, and closeout of Ody's own documents separately.

Record only product facts in product documents. Do not copy Ody harness maintenance Cases, execution controls, raw DB contents, or personal credentials. Ody's root starter/ender and `ody_doc/` use a separate manual maintenance system. These templates are initial materials, not content to overwrite and reset on every run.
