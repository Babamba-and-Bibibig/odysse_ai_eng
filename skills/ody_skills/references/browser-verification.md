# Browser verification in an authorized Ody job cycle

Read this when preparing, reviewing or correcting Stage 8 browser checks. It complements the current dispatch and WORKFLOW §3.8; it authorizes no new checks, product edits, packages or general test framework.

## Prepare against the actual environment

- Reuse the supplied driver and valid results. Before execution, check syntax, actual selectors/storage keys, navigation readiness, output slots and lifecycle handling. Correct only a supported setup/measurement error in a new authorized attempt. A source change or unresolved concern can invalidate reuse; elapsed time alone does not.
- Separate Node and page contexts. Create needed document tokens in Node and assign them to the page; do not assume `crypto.randomUUID()` exists on `about:blank`. Distinguish a new document from same-document transition using observed navigation and destination readiness. An old heading or fixed sleep is insufficient.
- Select the explicitly created product target. Validate URL, language and destination DOM. Prepare the owned target before navigation or after an image-review checkpoint when needed; never force focus or bring it forward during the measured keyboard sequence.
- Use platform-correct keyboard input. CDP DOM `key/code`, Windows virtual codes and optional native virtual codes are distinct; do not copy Windows codes into native fields without verified mapping. Read focus after input dispatch completes, not through indefinitely suspended `requestAnimationFrame` in a hidden page.
- Distinguish bounded technical readiness from human approval/review. Record real render/navigation readiness failures and evidence. Add no expiry to host approval, image-review input or delegated execution authority.

## Judge native modal focus from actual targets

- Native modal focus may move to browser UI. `document.activeElement` can return BODY/HTML when no element has focus; `document.hasFocus()` alone cannot distinguish that default from background-control escape.
- Record direction/key index, active target/tag/id/href/tabIndex, `:focus`, document focus/visibility, dialog open/`:modal`, containment and actual `focusin` targets. Check that background controls cannot take focus while the modal is open before keyboard traversal.
- For a non-focusable BODY/HTML default, confirm the dialog stays modal, no actual background control receives focus and the next normal key returns inside. Never manufacture that return with `focus()` or `bringToFront`. Actual background access, failed return or missing evidence remains failure under the current stop contract.
- Verify close/Escape and return to the invoking control. If all content fits the approved viewport, state that fact; do not claim inner overflow scrolling was exercised or add a viewport to inflate coverage.

References: [W3C native dialog technique](https://www.w3.org/WAI/WCAG22/Techniques/html/H102), [MDN activeElement](https://developer.mozilla.org/en-US/docs/Web/API/Document/activeElement), [CDP key input](https://chromedevtools.github.io/devtools-protocol/tot/Input/#method-dispatchKeyEvent).

## Capture and finish once

- Cover the required first heading through final text/caption at a fixed viewport, excluding empty padding. Plan slots from that range. Account for the already visible viewport and clamped scroll position; omit duplicate bottom captures. Recompute coordinates after settled scrolling.
- Directly inspect required new images at live checkpoints. Reuse reviewed unchanged images; DOM bounds or filenames alone do not prove coverage. Preserve raw logs and actual samples in declared files; return only needed measurements.
- Keep review stdin open and propagate connection/owned-process failures. Stop after the first required failure, preserve partial results and clean only owned resources. Wait for child `close` and stdout/stderr consumption before closing capture descriptors; `exit` alone can leave pending writes.
- Separate helper failures, product failures, approval waits, image-review waits and final-return preparation. A nonzero helper is not automatically product failure. Do not investigate host updater paths or claim the environment stayed unchanged solely from successful driver exit.
