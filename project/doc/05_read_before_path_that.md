# Core Product Behaviors to Preserve Before Making Changes

## Role and Usage

Record the rationale for safeguards so that, when modifying complex, critical, or sensitive product behavior, the intent and contracts of earlier fixes are brought back into consideration rather than broken. Before related changes, check the relevant entry and its direct callers and consumers; when a core change occurs, update the entry as part of the same work.

For each entry, record the actual files, functions, reasons for the fix, behaviors that must also be preserved, changes that must not be reverted, verification evidence, and [related history](03_case_history.md). Do not accumulate simple change lists, speculative risks, or lists of currently unresolved Cases. Preserve valid safeguards and the evidence from that time even when Cases are transferred or numbering restarts.

## Current Safeguards

There is no product implementation or verified core safeguard yet. Register safeguards when evidence from actual implementation or issue fixes becomes available. Do not copy Ody's internal safeguard rules as though they were facts about this product's implementation.
