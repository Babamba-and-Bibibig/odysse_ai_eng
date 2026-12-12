# Project Documentation Startup Guide

This documentation system manages the goals, structure, changes, issues, and next task for one product under `project/`. The initial distribution contains only document roles and management procedures; there are no product requirements, implementation, or verification results yet. Populate the content using the current user's actual request and verified facts. Do not report the scaffold's existence as product implementation or completed verification of automatic documentation processing.

| Document | Role and when to read |
| --- | --- |
| [starter](starter.md) | Startup order, scope and document ownership. Read in full when starting work |
| [ender](ender.md) | Document review/updates before final delivery at normal closeout of actual work |
| [00](00_base_code_structrue.md) | Actual code structure and execution/check methods. Check before changing related files |
| [01](01_full_implementation_plan.md) | User goals, approved scope, plans and completion criteria |
| [02](02_recent_changes.md) | Recent actual changes, checks and remaining conditions |
| [Current Cases](03_defects_and_cases.md) | Product problems with concrete modifications/actions remaining |
| [Case History](03_case_history.md) | Causes, actions, verification and limitations of completed/archived events |
| [04](04_next_session_work.md) | User-specified next task and exact starting point |
| [05](05_read_before_path_that.md) | Core product behavior to preserve before changes |

1. First check document lengths and the output limits of reading/result-delivery tools. Divide long bodies into nonoverlapping ranges, record the last position and supplement only truncated portions.
2. Compare 00's structure, relevant goals in 01, 02, the current Case list, 04 and relevant protections in 05 against the actual request and approved scope. Read only the relevant History sections when recurrence or judgment evidence is needed.
3. On the first product request, record confirmed goals and completion criteria in 01 and actually created structure and execution methods in 00. Without a request, do not invent product requirements, technologies or next tasks. If approved work exists, do not stop merely because the documents are in their initial state.
4. When an actual product problem arises, record symptoms, evidence, modification scope and the verification plan in 03. Distinguish registering a new problem from adding records to an existing event, and this task's resolution scope from remaining verification. Move completed items, items largely resolved and items with only real-world validation remaining to History, preserving original FAIL/UNRUN and conditions, and remove them from the current list. When the active list is empty, the next new problem is Case1; connect historical events through dates and History links.
5. Work within the approved scope, preserving existing changes and actual failure/nonexecution evidence. Follow [ender](ender.md) at normal closeout. Do not require document closeout when ending through a Stage3 plan correction, user termination or an Ody failure blocking progress.

The base path for this folder is the product root `project/`. Read `project/doc/starter.md` at job-cycle intake. Verify product-document processing, cycle termination and closeout of Ody's own documents separately.

Record only product facts in product documents. Do not copy Ody harness maintenance Cases, execution controls, raw DB content, or personal authentication information. Ody's root starter/ender and `ody_doc/` belong to a separate manual maintenance system. This scaffold is initial material; do not reset it by overwriting it on every run.
