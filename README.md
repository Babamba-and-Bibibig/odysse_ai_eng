# OdysseAI

<img align="right" src="https://odysse-ai.win/brand_img.png" alt="OdysseAI" width="140">

To modify a feature built with Codex later, you need to know which files changed, why they changed, and how far verification went. **Ody** is a harness that connects a single development request from plan approval through implementation, checks, and reporting. You can adapt the work instructions to your project.

**Official getting-started guide**　[한국어](https://odysse-ai.win/?page=start&lang=ko) · [English](https://odysse-ai.win/?page=start&lang=en)

## Start with a small first task

1. **Choose one feature to review.** Open the installed Ody folder in Codex, and write the desired behavior and conditions to check on the line after `job_cycle start)`.
2. **Read the plan and define the scope.** If you agree with the proposed changes and verification methods, send `job_cycle continue)`. Ody proceeds with implementation, independent review, corrections, and checks within the approved scope.
3. **Review the results in the HTML report.** See which files changed and why, which checks passed or failed, and what could not be checked, then decide on the next task.

[Official website](https://odysse-ai.win/) · [Korean edition](https://github.com/Babamba-and-Bibibig/odysse_ai_kor) · [English edition](https://github.com/Babamba-and-Bibibig/odysse_ai_eng)

<a id="업데이트와-로컬-자료"></a>

## Recipient update tool

To update only the source in an existing installation, run `./ody update`. To also update Ody's default documents, including the README, run `./ody update -ody_doc`. If local changes or an older tool stop the update, see the [update and recovery guide](ody_doc/hook-installation.md#recipient-update-recovery).
