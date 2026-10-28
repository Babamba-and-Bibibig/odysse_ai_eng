(() => {
  "use strict";

  const loading = document.getElementById("report-loading");
  const error = document.getElementById("report-error");
  const root = document.getElementById("report-root");
  const reportContent = document.getElementById("report-content");
  const skipLink = document.querySelector('.skip-link[href="#report-content"]');
  const publicationId = /^publication-v1-[0-9a-f]{64}$/;
  const digest = /^[0-9a-f]{64}$/;
  const stageNames = [null, "Initial developer request", "Work planning", "Developer plan review and approval", "Detailed implementation planning", "Code implementation", "Independent code review", "Review corrections", "Testing and verification"];
  const acceptedKinds = { 1: "request-accepted", 2: "plan-ready-for-approval", 3: "approved", 4: "accepted-for-codegen", 5: "accepted-for-review", 6: "accepted-fix-list", 7: "accepted-for-test", 8: "accepted-for-report" };
  const stage1ThroughStage8Statuses = { complete: "Complete", failed: "Failed", interrupted: "Interrupted", blocked: "Blocked", incomplete: "Incomplete", unavailable: "Unavailable" };
  const segmentEntryOrigins = { "normal-advance": "Normal progress", "fresh-start": "Start", restarted: "Restart", correction: "Correction", "resumed-wait": "Resume from waiting" };
  const segmentBoundaryKinds = { "in-progress": "In progress", waiting: "Waiting", interrupted: "Interrupted", failed: "Failed", blocked: "Blocked" };
  const segmentSuccessorKinds = new Set(["same-stage-restart", "next-stage", "correction-route", "same-attempt-continuation"]);
  const checkLabels = { pass: "PASS", fail: "FAIL", unrun: "UNRUN" };
  const severityLabels = { blocker: "BLOCKER", high: "HIGH", medium: "MEDIUM", low: "LOW" };
  const lineKindLabels = { context: "CONTEXT", addition: "ADD", deletion: "DELETE" };
  const evidenceLabels = { observed: "Observed", unavailable: "Unavailable", missing: "Missing", "not-observed": "Not observed", "not-provider-attested": "Not provider-attested", "not-applicable": "Not applicable", unknown: "Unknown" };
  let state = null;
  const internalDisplayValues = new Set();
  let orderedInternalDisplayValues = [];

  // Only values identified by the report schema are internal; code hunks stay verbatim.
  function collectInternalDisplayValues(value, key = "") {
    if (typeof value === "string" && value.length >= 8 && key !== "check_id" && key !== "finding_id"
      && (/(?:^|_)(?:id|sha256|hash|digest|source_ref)$/.test(key) || key === "asset_version")) {
      internalDisplayValues.add(value);
    } else if (Array.isArray(value)) value.forEach((item) => collectInternalDisplayValues(item, key));
    else if (isRecord(value)) Object.entries(value).forEach(([name, item]) => collectInternalDisplayValues(item, name));
  }

  function displayText(value) {
    let result = String(value);
    for (const internal of orderedInternalDisplayValues) result = result.replaceAll(internal, "Internal evidence");
    // Human prose may cite a digest absent from structured references. Only explicitly labelled
    // verification values are presentation metadata; arbitrary literals and code remain intact.
    return result.replace(/(?:SHA[- ]?256|hash|해시)(?:값)?(?:은|는)?\s*[:=]?\s*[0-9a-f]{64}/gi, "Verification value");
  }

  skipLink.addEventListener("click", (event) => {
    event.preventDefault();
    reportContent.focus();
  });

  function node(tag, className, text) {
    const element = document.createElement(tag);
    if (className) element.className = className;
    if (text !== undefined && text !== null) element.textContent = className === "code-line-text" ? String(text) : displayText(text);
    return element;
  }

  function add(parent, tag, className, text) {
    const element = node(tag, className, text);
    parent.append(element);
    return element;
  }

  function values(value) {
    return Array.isArray(value) ? value : [];
  }

  function isRecord(value) {
    return value !== null && typeof value === "object" && !Array.isArray(value);
  }

  function text(value, fallback = "No record in this snapshot") {
    return typeof value === "string" && value.length > 0 ? value : fallback;
  }

  function positiveInteger(value) {
    return Number.isSafeInteger(value) && value > 0;
  }

  function nonnegativeInteger(value) {
    return Number.isSafeInteger(value) && value >= 0;
  }

  function nonemptyString(value) {
    return typeof value === "string" && value.length > 0 && !value.includes("\0");
  }

  function sha256(value) {
    return typeof value === "string" && digest.test(value);
  }

  function ordinalId(prefix, ...ordinals) {
    if (ordinals.some((value) => !positiveInteger(value))) return null;
    return `${prefix}-${ordinals.join("-")}`;
  }

  function whitelistedClass(prefix, value, whitelist) {
    return `${prefix}-${Object.prototype.hasOwnProperty.call(whitelist, value) ? value : "unknown"}`;
  }

  function dataUrl() {
    const named = /^\/publications\/([^/]+)(?:\/index\.html)?\/?$/.exec(
      window.location.pathname,
    );
    if (!named) return "/report.json";
    if (!publicationId.test(named[1])) throw new Error("Invalid publication identifier.");
    return `/publications/${encodeURIComponent(named[1])}/report.json`;
  }

  function stageTitle(number) {
    return `Stage ${number} — ${stageNames[number] || "Record"}`;
  }

  function sequenceNumber(value) {
    if (positiveInteger(value)) return value;
    if (!isRecord(value) || !positiveInteger(value.value)) return null;
    if (value.kind === "observed") return value.value;
    return value.kind === "legacy-derived" && nonemptyString(value.basis) ? value.value : null;
  }

  function validSequence(value) {
    return isRecord(value) && ((value.kind === "observed" && positiveInteger(value.value)) || (value.kind === "legacy-derived" && positiveInteger(value.value) && nonemptyString(value.basis)) || (value.kind === "unavailable" && nonemptyString(value.reason)));
  }

  function reportInputKey(identity) {
    if (!isRecord(identity)) return null;
    if (identity.kind === "first-class-segment" && nonemptyString(identity.segment_id)) {
      return `first:${identity.segment_id}`;
    }
    if (
      identity.kind === "legacy-range" &&
      nonemptyString(identity.cycle_id) &&
      nonemptyString(identity.provenance) &&
      nonemptyString(identity.derivation_basis) &&
      positiveInteger(identity.start_order) &&
      positiveInteger(identity.end_order) &&
      identity.start_order <= identity.end_order
    ) {
      return `legacy:${identity.cycle_id}:${identity.start_order}:${identity.end_order}`;
    }
    return null;
  }

  function validReference(reference) {
    return Boolean(
      isRecord(reference) &&
        positiveInteger(reference.record_order) &&
        nonemptyString(reference.record_id) &&
        nonemptyString(reference.source_ref) &&
        sha256(reference.payload_sha256),
    );
  }

  function sameReference(left, right) {
    return Boolean(
      validReference(left) &&
        validReference(right) &&
        left.record_order === right.record_order &&
        left.record_id === right.record_id &&
        left.source_ref === right.source_ref &&
        left.payload_sha256 === right.payload_sha256,
    );
  }

  function recordIntegrity(index, message, logicalAttempt = null, fatal = true) {
    if (logicalAttempt && !logicalAttempt.issues.includes(message)) {
      logicalAttempt.issues.push(message);
    }
    if (!index.integrityErrors.some((entry) => entry.message === message && entry.logicalAttempt === logicalAttempt)) {
      index.integrityErrors.push({ logicalAttempt, message, fatal });
    }
  }

  function requiredArray(owner, key, path, index) {
    if (isRecord(owner) && Array.isArray(owner[key])) return owner[key];
    recordIntegrity(index, `${path} must be an array.`);
    return [];
  }

  function requiredObjects(owner, key, path, index) {
    return requiredArray(owner, key, `${path}.${key}`, index).filter((item, ordinal) => {
      if (isRecord(item)) return true;
      recordIntegrity(index, `${path}.${key}[${ordinal}] must be an object.`);
      return false;
    });
  }

  function validateReferenceFields(value, path, index) {
    if (Array.isArray(value)) {
      value.forEach((item, ordinal) => validateReferenceFields(item, `${path}[${ordinal}]`, index));
      return;
    }
    if (!isRecord(value)) return;
    for (const [key, child] of Object.entries(value)) {
      const childPath = `${path}.${key}`;
      if (["reference", "source_reference", "authority_record"].includes(key)) {
        if (child !== null && !validReference(child)) recordIntegrity(index, `${childPath} is invalid.`);
      } else validateReferenceFields(child, childPath, index);
    }
  }

  function requireReference(index, reference, path) {
    if (!validReference(reference)) recordIntegrity(index, `${path} is invalid.`);
  }

  function validateEvidence(evidence, path, index) {
    if (!Object.prototype.hasOwnProperty.call(evidenceLabels, evidence.availability) || ["unknown", "unavailable"].includes(evidence.availability)) recordIntegrity(index, `${path}.availability is invalid.`);
    if (!Object.prototype.hasOwnProperty.call(evidence, "reference")) recordIntegrity(index, `${path}.reference is missing.`);
    else if (evidence.reference !== null) requireReference(index, evidence.reference, `${path}.reference`);
  }

  function isPreC15Attempt(attempt) {
    const markers = ["attempt_fragment_role", "orchestra_decision", "orchestra_decisions", "delegated_instruction", "code_changes", "review_findings"];
    return isRecord(attempt) && markers.every((key) => !Object.prototype.hasOwnProperty.call(attempt, key));
  }

  function validateNativeAttemptShape(attempt, stage, path, index) {
    const decisions = requiredObjects(attempt, "orchestra_decisions", path, index);
    const rawEvidence = requiredObjects(attempt, "raw_evidence", path, index);
    const disclosures = requiredObjects(attempt, "disclosures", path, index);
    for (const key of ["attempt_fragment_role", "orchestra_decision", "delegated_instruction", "code_changes", "review_findings", "orchestration_exchange", "stage8_check_matrix", "derived_developer_presentation"]) {
      if (!Object.prototype.hasOwnProperty.call(attempt, key) || (attempt[key] !== null && !isRecord(attempt[key]))) {
        recordIntegrity(index, `${path}.${key} must be an object or null.`);
      }
    }
    decisions.forEach((decision, ordinal) => requireReference(index, decision.source_reference, `${path}.orchestra_decisions[${ordinal}].source_reference`));
    if (decisions.some((decision, ordinal) => ordinal > 0
      && decision.source_reference?.record_order <= decisions[ordinal - 1].source_reference?.record_order)) {
      recordIntegrity(index, `${path} decision order differs from stored record order.`);
    }
    rawEvidence.forEach((evidence, ordinal) => validateEvidence(evidence, `${path}.raw_evidence[${ordinal}]`, index));
    if (isRecord(attempt.orchestra_decision)) requireReference(index, attempt.orchestra_decision.source_reference, `${path}.orchestra_decision.source_reference`);
    disclosures.forEach((disclosure, ordinal) => requiredObjects(disclosure, "references", `${path}.disclosures[${ordinal}]`, index).forEach((reference, referenceOrdinal) => requireReference(index, reference, `${path}.disclosures[${ordinal}].references[${referenceOrdinal}]`)));
    const changes = attempt.code_changes;
    if (isRecord(changes)) {
      if (stage !== 5 && stage !== 7) recordIntegrity(index, `${path}.code_changes is restricted to Stage 5/7.`);
      const bases = requiredObjects(changes, "correction_bases", `${path}.code_changes`, index);
      if (stage === 5 && bases.length > 0) recordIntegrity(index, `${path}.code_changes.correction_bases must be empty at Stage 5.`);
      if (stage === 7 && bases.length === 0) recordIntegrity(index, `${path}.code_changes.correction_bases cannot be empty at Stage 7.`);
      bases.forEach((basis, ordinal) => {
        const basisPath = `${path}.code_changes.correction_bases[${ordinal}]`;
        const stage6Finding = basis.kind === "stage6-finding" && positiveInteger(basis.review_attempt_sequence) && nonemptyString(basis.review_return_record_id) && nonemptyString(basis.finding_id);
        const stage6NoFindings = basis.kind === "stage6-no-findings" && positiveInteger(basis.review_attempt_sequence) && nonemptyString(basis.review_return_record_id);
        const stage8Verification = basis.kind === "stage8-verification" && positiveInteger(basis.verification_attempt_sequence) && nonemptyString(basis.verification_return_record_id);
        if (!stage6Finding && !stage6NoFindings && !stage8Verification) recordIntegrity(index, `${basisPath} is invalid.`);
      });
      const files = requiredObjects(changes, "files", `${path}.code_changes`, index);
      const fileDiffContract = changes.format === "xavi.stage-code-change-set.v2";
      const unavailable = isRecord(changes.unavailable_reason);
      if ((!fileDiffContract && changes.format !== "xavi.stage-code-change-set.v1") || !Object.prototype.hasOwnProperty.call(changes, "unavailable_reason") || !["changed", "no-change", "unavailable"].includes(changes.outcome) || (changes.outcome === "changed") !== (files.length > 0) || (changes.outcome === "unavailable") !== unavailable || (unavailable && (!["binary-change", "unrepresentable-lines", "exceeds-return-bound"].includes(changes.unavailable_reason.code) || !nonemptyString(changes.unavailable_reason.detail) || (fileDiffContract && changes.unavailable_reason.code === "binary-change")))) recordIntegrity(index, `${path}.code_changes outcome shape is invalid.`);
      files.forEach((file, fileOrdinal) => {
        const filePath = `${path}.code_changes.files[${fileOrdinal}]`;
        if (!nonemptyString(file.path) || !nonemptyString(file.language) || !nonemptyString(file.reason) || !["added", "modified", "deleted"].includes(file.change_kind)) recordIntegrity(index, `${filePath} metadata is invalid.`);
        const hashShape = (file.change_kind === "added" && file.before_sha256 === null && sha256(file.after_sha256)) || (file.change_kind === "modified" && sha256(file.before_sha256) && sha256(file.after_sha256)) || (file.change_kind === "deleted" && sha256(file.before_sha256) && file.after_sha256 === null);
        if (!hashShape) recordIntegrity(index, `${filePath} hash is invalid.`);
        const hunks = requiredObjects(file, "hunks", filePath, index);
        const missingDiff = file.diff_unavailable_reason;
        const declaredMissingDiff = isRecord(missingDiff)
          && ["binary-change", "unrepresentable-lines", "exceeds-return-bound"].includes(missingDiff.code)
          && nonemptyString(missingDiff.detail);
        if (fileDiffContract ? !(hunks.length > 0 && missingDiff === null || hunks.length === 0 && declaredMissingDiff)
          : (hunks.length === 0 || Object.prototype.hasOwnProperty.call(file, "diff_unavailable_reason"))) {
          recordIntegrity(index, `${filePath} per-file change hunks or unavailability reason is invalid.`);
        }
        hunks.forEach((hunk, hunkOrdinal) => {
          const hunkPath = `${filePath}.hunks[${hunkOrdinal}]`;
          const lines = requiredObjects(hunk, "lines", hunkPath, index);
          if (lines.length === 0 || ![hunk.old_start, hunk.old_count, hunk.new_start, hunk.new_count].every(nonnegativeInteger)) recordIntegrity(index, `${hunkPath} range is invalid.`);
          lines.forEach((line, lineOrdinal) => {
            const oldValid = line.old_line === null || positiveInteger(line.old_line);
            const newValid = line.new_line === null || positiveInteger(line.new_line);
            const numberShape = (line.kind === "context" && line.old_line !== null && line.new_line !== null) || (line.kind === "addition" && line.old_line === null && line.new_line !== null) || (line.kind === "deletion" && line.old_line !== null && line.new_line === null);
            if (!lineKindLabels[line.kind] || !oldValid || !newValid || !numberShape || typeof line.text !== "string" || /[\0\r\n]/.test(line.text)) recordIntegrity(index, `${hunkPath}.lines[${lineOrdinal}] is invalid.`);
          });
        });
      });
      requireReference(index, changes.source_reference, `${path}.code_changes.source_reference`);
    }
    const review = attempt.review_findings;
    if (isRecord(review)) {
      if (stage !== 6) recordIntegrity(index, `${path}.review_findings is restricted to Stage 6.`);
      const findings = requiredObjects(review, "findings", `${path}.review_findings`, index);
      if (review.format !== "xavi.stage-review-finding-set.v1" || (review.outcome === "findings") !== (findings.length > 0) || !["findings", "no-findings"].includes(review.outcome)) recordIntegrity(index, `${path}.review_findings outcome and findings disagree.`);
      const findingIds = new Set();
      findings.forEach((finding, ordinal) => {
        const findingPath = `${path}.review_findings.findings[${ordinal}]`;
        if (!nonemptyString(finding.finding_id) || findingIds.has(finding.finding_id) || !severityLabels[finding.severity] || ![finding.problem, finding.impact, finding.minimum_fix].every(nonemptyString)) recordIntegrity(index, `${findingPath} metadata is invalid.`);
        findingIds.add(finding.finding_id);
        requiredObjects(finding, "locations", findingPath, index).forEach((location, locationOrdinal) => {
          const bothNull = location.line_start === null && location.line_end === null;
          const bothOrdered = positiveInteger(location.line_start) && positiveInteger(location.line_end) && location.line_start <= location.line_end;
          if (!nonemptyString(location.path) || (!bothNull && !bothOrdered)) recordIntegrity(index, `${findingPath}.locations[${locationOrdinal}] is invalid.`);
        });
      });
      requireReference(index, review.source_reference, `${path}.review_findings.source_reference`);
    }
    if (isRecord(attempt.stage8_check_matrix)) {
      if (stage !== 8) recordIntegrity(index, `${path}.stage8_check_matrix is restricted to Stage 8.`);
      const rows = requiredObjects(attempt.stage8_check_matrix, "rows", `${path}.stage8_check_matrix`, index);
      if (!checkLabels[attempt.stage8_check_matrix.outcome] || typeof attempt.stage8_check_matrix.detailed_raw_evidence !== "string") recordIntegrity(index, `${path}.stage8_check_matrix outcome or raw evidence is invalid.`);
      rows.forEach((row, ordinal) => {
        if (!nonemptyString(row.check_id) || !checkLabels[row.state]) recordIntegrity(index, `${path}.stage8_check_matrix.rows[${ordinal}] is invalid.`);
      });
    }
    if (isRecord(attempt.orchestration_exchange)) Object.entries(attempt.orchestration_exchange).forEach(([key, evidence]) => {
      if (isRecord(evidence)) validateEvidence(evidence, `${path}.orchestration_exchange.${key}`, index);
      else recordIntegrity(index, `${path}.orchestration_exchange.${key} must be an evidence object.`);
    });
    if (isRecord(attempt.delegated_instruction) && attempt.delegated_instruction.availability === "available") {
      requireReference(index, attempt.delegated_instruction.instruction && attempt.delegated_instruction.instruction.source_reference, `${path}.delegated_instruction.instruction.source_reference`);
    }
    if (isRecord(attempt.derived_developer_presentation)) requiredObjects(attempt.derived_developer_presentation, "raw_source_evidence", `${path}.derived_developer_presentation`, index).forEach((evidence, ordinal) => validateEvidence(evidence, `${path}.derived_developer_presentation.raw_source_evidence[${ordinal}]`, index));
    validateReferenceFields(attempt, path, index);
  }

  function decodedStages(owner, path, index) {
    const decoded = [];
    const stageNumbers = new Set();
    for (const stage of requiredArray(owner, "stages", `${path}.stages`, index)) {
      if (!isRecord(stage) || !positiveInteger(stage.stage) || stage.stage > 8) {
        recordIntegrity(index, `${path} has an invalid Stage value.`);
        continue;
      }
      if (stageNumbers.has(stage.stage)) {
        recordIntegrity(index, `${path} contains duplicate Stage ${stage.stage}.`);
        continue;
      }
      stageNumbers.add(stage.stage);
      const attempts = [];
      const sequences = new Set();
      for (const attempt of requiredArray(stage, "attempts", `${path}.Stage ${stage.stage}.attempts`, index)) {
        if (!isRecord(attempt) || !positiveInteger(attempt.sequence)) {
          recordIntegrity(index, `${path} Stage ${stage.stage} has an invalid attempt.`);
        } else if (sequences.has(attempt.sequence)) {
          recordIntegrity(index, `${path} Stage ${stage.stage} contains duplicate attempt ${attempt.sequence}.`);
        } else {
          sequences.add(attempt.sequence);
          attempts.push(attempt);
        }
      }
      decoded.push({ stage: stage.stage, attempts });
    }
    return decoded;
  }

  function normalizeLegacyReport(data, index) {
    const overview = isRecord(data.project_overview) ? data.project_overview : {};
    if (!isRecord(data.project_overview)) {
      recordIntegrity(index, "Missing old-V1 project_overview.");
    }
    const formalSessions = requiredArray(overview, "formal_sessions", "project_overview.formal_sessions", index);
    const logicalCycles = requiredArray(overview, "logical_cycles", "project_overview.logical_cycles", index);
    return {
      ...data,
      project_roadmap: {
        schema: "xavi-project-roadmap-v1",
        formal_sessions: formalSessions,
        cycles: logicalCycles.map((cycle, ordinal) => {
          const value = isRecord(cycle) ? cycle : {};
          if (!isRecord(cycle)) {
            recordIntegrity(index, `project_overview.logical_cycles[${ordinal}] is not an object.`);
          }
          return {
            logical_cycle_id: value.logical_cycle_id,
            project_cycle_sequence: value.project_cycle_sequence,
            presentation_label: null,
            summary_availability: "unavailable",
            overview_status: value.status,
            report_status: null,
            stage1_through_stage8_status: "unavailable",
            user_request: null,
            human_summary: {},
            stages: [],
            final_close: null,
            disclosures: [],
            stage9_publication: value.stage9_publication,
          };
        }),
      },
    };
  }

  function selectedDecision(attempt) {
    return isRecord(attempt && attempt.orchestra_decision)
      ? attempt.orchestra_decision
      : null;
  }

  function effectiveDecision(attempt) {
    const current = Array.isArray(attempt && attempt.orchestra_decisions)
      ? attempt.orchestra_decisions
      : [];
    return current.length > 0 ? current[current.length - 1] : selectedDecision(attempt);
  }

  function advancesDecision(number, decision) {
    if (!isRecord(decision) || decision.kind !== acceptedKinds[number] || !isRecord(decision.next)) {
      return false;
    }
    if (number === 8) return decision.next.kind === "enter" && decision.next.stage === 9;
    if (number === 2) {
      return decision.next.kind === "wait" && decision.next.resume_at_stage === 3;
    }
    return decision.next.kind === "enter" && decision.next.stage === number + 1;
  }

  function finalizeAttempt(index, logicalAttempt) {
    const physicalKeys = new Set();
    for (const fragment of logicalAttempt.fragments) {
      const key = JSON.stringify([
        fragment.cycleId,
        fragment.reportInputKey,
        fragment.stage,
        fragment.sequence,
      ]);
      if (physicalKeys.has(key)) {
        recordIntegrity(index, "Duplicate physical fragment key.", logicalAttempt);
      }
      physicalKeys.add(key);
      if (!fragment.reportInputKey) {
        recordIntegrity(index, "Cannot construct a stable report-input key.", logicalAttempt);
      }
    }
    const preC15Attempt = logicalAttempt.fragments.every((fragment) => isPreC15Attempt(fragment.attempt));
    const roles = logicalAttempt.fragments.map((fragment) => {
      const role = fragment.attempt.attempt_fragment_role;
      if (role === null || role === undefined) return "legacy";
      return role.kind === "authority" || role.kind === "covered-by" ? role.kind : "unknown";
    });
    const roleless = roles.filter((role) => role === "legacy").length;
    if (roleless === roles.length) {
      if (preC15Attempt && logicalAttempt.fragments.length === 1 && logicalAttempt.issues.length === 0) {
        logicalAttempt.mode = "legacy-single";
        logicalAttempt.primary = logicalAttempt.fragments[0].attempt;
      } else {
        logicalAttempt.mode = "legacy-collision";
        const recoverable = preC15Attempt && logicalAttempt.fragments.length > 1 && logicalAttempt.issues.length === 0;
        recordIntegrity(index, "legacy fragment authority unavailable", logicalAttempt, !recoverable);
      }
      return;
    }
    logicalAttempt.mode = "typed-v2";
    if (roleless > 0) {
      recordIntegrity(index, "Roleless legacy fragments are mixed with typed V2 fragments.", logicalAttempt);
      return;
    }
    const authorities = logicalAttempt.fragments.filter(
      (fragment) => fragment.attempt.attempt_fragment_role.kind === "authority",
    );
    const covered = logicalAttempt.fragments.filter(
      (fragment) => fragment.attempt.attempt_fragment_role.kind === "covered-by",
    );
    if (authorities.length !== 1 || authorities.length + covered.length !== roles.length) {
      recordIntegrity(index, "Typed V2 does not have exactly one Authority or contains an unknown role.", logicalAttempt);
      return;
    }
    const authority = authorities[0];
    const owner = authority.attempt.attempt_fragment_role.owner;
    if (!owner || !validReference(owner.authority_record)) {
      recordIntegrity(index, "Missing stable authority record.", logicalAttempt);
      return;
    }
    if (
      owner.logical_cycle_id !== authority.cycleId ||
      owner.stage !== authority.stage ||
      owner.attempt_sequence !== authority.sequence ||
      owner.owner_report_input_key !== authority.reportInputKey
    ) {
      recordIntegrity(index, "Authority owner does not exactly match the logical key.", logicalAttempt);
    }
    const lineage = values(owner.lineage_report_input_keys);
    const physicalInputKeys = logicalAttempt.fragments.map((fragment) => fragment.reportInputKey);
    if (
      lineage.length !== physicalInputKeys.length ||
      new Set(lineage).size !== lineage.length ||
      lineage.some((key) => !nonemptyString(key) || !physicalInputKeys.includes(key))
    ) {
      recordIntegrity(index, "Authority lineage differs from the exact set of physical report-input keys.", logicalAttempt);
    }
    for (const fragment of covered) {
      const role = fragment.attempt.attempt_fragment_role;
      if (
        role.owner_report_input_key !== owner.owner_report_input_key ||
        !sameReference(role.authority_record, owner.authority_record)
      ) {
        recordIntegrity(index, "CoveredBy reference does not match Authority.", logicalAttempt);
      }
      if (
        fragment.attempt.derived_developer_presentation !== null ||
        fragment.attempt.stage8_check_matrix !== null ||
        fragment.attempt.delegated_instruction !== null ||
        fragment.attempt.code_changes !== null ||
        fragment.attempt.review_findings !== null ||
        fragment.attempt.orchestra_decision !== null ||
        values(fragment.attempt.orchestra_decisions).length > 0
      ) {
        recordIntegrity(index, "A CoveredBy fragment owns Authority-only presentation or typed evidence.", logicalAttempt);
      }
    }
    const currentDecision = effectiveDecision(authority.attempt);
    if (!currentDecision || !sameReference(owner.authority_record, currentDecision.source_reference)) {
      recordIntegrity(index, "Authority record and effective decision source reference do not match exactly.", logicalAttempt);
    }
    if (logicalAttempt.issues.length > 0) return;
    const recordId = owner.authority_record.record_id;
    if (index.authorityAttempts.has(recordId)) {
      recordIntegrity(index, "Duplicate authority record ID.", logicalAttempt);
      return;
    }
    logicalAttempt.primary = authority.attempt;
    index.authorityAttempts.set(recordId, logicalAttempt);
  }

  function validateDirectionalSegments(index) {
    const cycleSequences = new Map();
    const sessionWorkSequences = new Map();
    // Session registration order is stable across revisits; cycle/segment order is chronological.
    for (const segment of index.cycles.flatMap((cycle) => cycle.segments)) {
      const previousWork = sessionWorkSequences.get(segment.session);
      if (previousWork !== undefined && previousWork >= segment.sessionWorkSequence) {
        recordIntegrity(index, `Session ${segment.session.sequence} work order differs from actual progression.`);
      }
      sessionWorkSequences.set(segment.session, segment.sessionWorkSequence);
      if (!cycleSequences.has(segment.cycle.id)) cycleSequences.set(segment.cycle.id, new Set());
      const sequences = cycleSequences.get(segment.cycle.id);
      if (sequences.has(segment.cycleSegmentSequence)) {
        recordIntegrity(index, `${cycleLabel(segment.cycle)} contains duplicate segment sequence ${segment.cycleSegmentSequence}.`);
      }
      sequences.add(segment.cycleSegmentSequence);
      const predecessorId = segment.continuedFromSegmentId;
      if (predecessorId === null) {
        if (segment.cycleSegmentSequence !== 1) {
          recordIntegrity(index, `Segment ${segment.id} has a broken predecessor chain.`);
        }
        continue;
      }
      if (predecessorId === segment.id) {
        recordIntegrity(index, `Segment ${segment.id} points to itself as predecessor.`);
        continue;
      }
      const predecessor = index.segmentsById.get(predecessorId);
      if (!predecessor) {
        recordIntegrity(index, `Segment ${segment.id} is missing predecessor ${predecessorId}.`);
        continue;
      }
      if (predecessor.cycle !== segment.cycle) {
        recordIntegrity(index, `Segment ${segment.id} has a predecessor in a different cycle.`);
        continue;
      }
      if (predecessor.cycleSegmentSequence + 1 !== segment.cycleSegmentSequence) {
        recordIntegrity(index, `Segment ${segment.id} preceding work interval differs from actual progression.`);
      }
      if (index.successorMap.has(predecessorId)) {
        recordIntegrity(index, `Segment ${predecessorId} branches to multiple successors.`);
      } else {
        index.successorMap.set(predecessorId, segment);
      }
    }
  }

  function buildReportIndex(input) {
    collectInternalDisplayValues(input);
    orderedInternalDisplayValues = [...internalDisplayValues].sort((left, right) => right.length - left.length);
    const source = isRecord(input) ? input : {};
    const legacyMode = !Object.prototype.hasOwnProperty.call(source, "project_roadmap");
    const index = {
      data: source,
      legacyMode,
      cycles: [],
      cyclesById: new Map(),
      cyclesBySequence: new Map(),
      sessions: [],
      sessionsBySequence: new Map(),
      segmentsById: new Map(),
      cycleOccurrences: new Map(),
      successorMap: new Map(),
      searchEntries: [],
      publicationDetailCache: new Map(),
      authorityAttempts: new Map(),
      integrityErrors: [],
    };
    if (!isRecord(input)) recordIntegrity(index, "The report root must be an object.");
    const data = legacyMode ? normalizeLegacyReport(source, index) : source;
    index.data = data;
    if (data.schema !== "xavi-project-report-data-v1") {
      recordIntegrity(index, "Unsupported report data schema.");
    }
    if (!nonemptyString(data.project_id)) {
      recordIntegrity(index, "Invalid report project_id.");
    }
    if (!legacyMode && !validFrontend(data.frontend)) {
      recordIntegrity(index, "Invalid native report frontend identity.");
    }
    const roadmap = isRecord(data.project_roadmap) ? data.project_roadmap : {};
    if (!isRecord(data.project_roadmap) || roadmap.schema !== "xavi-project-roadmap-v1") {
      recordIntegrity(index, "Unsupported roadmap schema.");
    }
    const roadmapCycles = requiredArray(roadmap, "cycles", "project_roadmap.cycles", index);
    const availablePublicationOwners = new Map();
    for (const [ordinal, cycleRoadmap] of roadmapCycles.entries()) {
      const path = `project_roadmap.cycles[${ordinal}]`;
      if (!isRecord(cycleRoadmap) || !nonemptyString(cycleRoadmap.logical_cycle_id) || !positiveInteger(cycleRoadmap.project_cycle_sequence)) {
        recordIntegrity(index, `${path} has an invalid cycle identity.`);
        continue;
      }
      if (cycleRoadmap.presentation_label !== null && !nonemptyString(cycleRoadmap.presentation_label)) {
        recordIntegrity(index, `${path}.presentation_label is invalid.`);
      }
      if (index.cyclesById.has(cycleRoadmap.logical_cycle_id)) {
        recordIntegrity(index, `Duplicate roadmap cycle ID: ${cycleRoadmap.logical_cycle_id}`);
        continue;
      }
      if (index.cyclesBySequence.has(cycleRoadmap.project_cycle_sequence)) {
        recordIntegrity(index, `Duplicate roadmap cycle sequence: ${cycleRoadmap.project_cycle_sequence}`);
      }
      if (!legacyMode && !validPublication(cycleRoadmap.stage9_publication)) {
        recordIntegrity(index, `${path} has an invalid publication state.`);
      }
      const availableReference = cycleRoadmap.stage9_publication && cycleRoadmap.stage9_publication.availability === "available"
        ? cycleRoadmap.stage9_publication.reference
        : null;
      if (validPublicationReference(availableReference)) {
        const owner = availablePublicationOwners.get(availableReference.publication_id);
        if (owner && owner !== cycleRoadmap.logical_cycle_id) {
          recordIntegrity(index, `Available publication ${availableReference.publication_id} is linked to multiple cycles.`);
        }
        availablePublicationOwners.set(availableReference.publication_id, cycleRoadmap.logical_cycle_id);
      }
      const compactDecoded = decodedStages(cycleRoadmap, path, index);
      const compactByNumber = new Map(compactDecoded.map((stage) => [stage.stage, stage]));
      const cycle = {
        ordinal: ordinal + 1,
        id: cycleRoadmap.logical_cycle_id,
        sequence: cycleRoadmap.project_cycle_sequence,
        title: cycleRoadmap.presentation_label,
        roadmap: cycleRoadmap,
        compactStages: Array.from({ length: 8 }, (_, offset) => compactByNumber.get(offset + 1) || { stage: offset + 1, attempts: [] }),
        stageMaps: new Map(),
        occurrences: [],
        segments: [],
      };
      index.cycles.push(cycle);
      index.cyclesById.set(cycle.id, cycle);
      index.cyclesBySequence.set(cycle.sequence, cycle);
      index.cycleOccurrences.set(cycle.id, cycle.occurrences);
    }

    const roadmapSessions = requiredArray(roadmap, "formal_sessions", "project_roadmap.formal_sessions", index);
    for (const [sessionIndex, sessionRoadmap] of roadmapSessions.entries()) {
      const sessionPath = `project_roadmap.formal_sessions[${sessionIndex}]`;
      if (!isRecord(sessionRoadmap) || !positiveInteger(sessionRoadmap.project_session_sequence) || !nonemptyString(sessionRoadmap.runtime_session_id)) {
        recordIntegrity(index, `${sessionPath} has an invalid identity.`);
        continue;
      }
      const sequence = sessionRoadmap.project_session_sequence;
      if (index.sessionsBySequence.has(sequence)) {
        recordIntegrity(index, `Duplicate roadmap session sequence: ${sequence}`);
        continue;
      }
      const session = {
        sequence,
        runtimeSessionId: sessionRoadmap.runtime_session_id,
        roadmap: sessionRoadmap,
        occurrences: [],
      };
      index.sessions.push(session);
      index.sessionsBySequence.set(sequence, session);
      const occurrenceCycleIds = new Set();
      const sessionWorkSequences = new Set();
      const relationships = requiredArray(sessionRoadmap, "cycles", `${sessionPath}.cycles`, index);
      for (const [cycleIndex, relationship] of relationships.entries()) {
        const path = `${sessionPath}.cycles[${cycleIndex}]`;
        const cycle = isRecord(relationship) && nonemptyString(relationship.logical_cycle_id)
          ? index.cyclesById.get(relationship.logical_cycle_id)
          : null;
        if (!cycle) {
          recordIntegrity(index, `${path} references a nonexistent roadmap cycle.`);
          continue;
        }
        if (relationship.project_cycle_sequence !== cycle.sequence) {
          recordIntegrity(index, `${path} cycle sequence differs from its cycle identity.`);
        }
        if (occurrenceCycleIds.has(cycle.id)) {
          recordIntegrity(index, `${path} contains duplicate cycle relationships.`);
        }
        occurrenceCycleIds.add(cycle.id);
        const occurrence = { session, cycle, relationship, segments: [] };
        session.occurrences.push(occurrence);
        cycle.occurrences.push(occurrence);
        for (const [segmentIndex, segmentRoadmap] of requiredArray(relationship, "segments", `${path}.segments`, index).entries()) {
          const segmentPath = `${path}.segments[${segmentIndex}]`;
          const continuationValid = segmentRoadmap && (segmentRoadmap.continued_from_segment_id === null || nonemptyString(segmentRoadmap.continued_from_segment_id));
          if (!isRecord(segmentRoadmap) || !nonemptyString(segmentRoadmap.segment_id) || !positiveInteger(segmentRoadmap.session_work_sequence) || !positiveInteger(segmentRoadmap.cycle_segment_sequence) || !continuationValid) {
            recordIntegrity(index, `${segmentPath} has an invalid identity or continuation.`);
            continue;
          }
          if (index.segmentsById.has(segmentRoadmap.segment_id)) {
            recordIntegrity(index, `Duplicate roadmap segment ID: ${segmentRoadmap.segment_id}`);
            continue;
          }
          if (sessionWorkSequences.has(segmentRoadmap.session_work_sequence)) {
            recordIntegrity(index, `Session ${sequence} contains duplicate work sequence ${segmentRoadmap.session_work_sequence}.`);
          }
          sessionWorkSequences.add(segmentRoadmap.session_work_sequence);
          const segment = {
            id: segmentRoadmap.segment_id,
            session,
            cycle,
            occurrence,
            roadmap: segmentRoadmap,
            sessionWorkSequence: segmentRoadmap.session_work_sequence,
            cycleSegmentSequence: segmentRoadmap.cycle_segment_sequence,
            continuedFromSegmentId: segmentRoadmap.continued_from_segment_id,
            physical: null,
            physicalProvenance: null,
          };
          occurrence.segments.push(segment);
          cycle.segments.push(segment);
          index.segmentsById.set(segment.id, segment);
        }
      }
    }
    index.sessions.sort((left, right) => left.sequence - right.sequence);
    index.cycles.sort((left, right) => left.sequence - right.sequence);
    for (const session of index.sessions) {
      session.occurrences.sort((left, right) => left.cycle.sequence - right.cycle.sequence);
      session.occurrences.forEach((occurrence) => occurrence.segments.sort((left, right) => left.sessionWorkSequence - right.sessionWorkSequence));
    }
    for (const cycle of index.cycles) {
      cycle.occurrences.sort((left, right) => left.session.sequence - right.session.sequence);
      cycle.segments.sort((left, right) => left.cycleSegmentSequence - right.cycleSegmentSequence);
    }
    validateDirectionalSegments(index);

    let physicalOrdinal = 0;
    function collect(segment, provenance, physicalSession) {
      if (!isRecord(segment) || !nonemptyString(segment.logical_cycle_id)) {
        recordIntegrity(index, `${provenance} contains an invalid physical segment.`);
        return;
      }
      const cycle = index.cyclesById.get(segment.logical_cycle_id);
      if (!cycle) {
        recordIntegrity(index, `${provenance} segment references nonexistent cycle ${segment.logical_cycle_id}.`);
        return;
      }
      const sequenceValues = [segment.project_cycle_sequence, segment.session_work_sequence, segment.cycle_segment_sequence];
      if (sequenceValues.some((value) => !validSequence(value))) {
        recordIntegrity(index, `${provenance} segment sequence evidence is invalid.`);
      }
      const projectCycleSequence = sequenceNumber(segment.project_cycle_sequence);
      const sessionWorkSequence = sequenceNumber(segment.session_work_sequence);
      const cycleSegmentSequence = sequenceNumber(segment.cycle_segment_sequence);
      const inputKey = reportInputKey(segment.input_identity);
      if (!inputKey) recordIntegrity(index, `${provenance} has an invalid report input identity.`);
      const identityKind = segment.input_identity && segment.input_identity.kind;
      const firstClassId = identityKind === "first-class-segment"
        ? segment.input_identity.segment_id
        : null;
      if (segment.input_identity && segment.input_identity.kind === "legacy-range" && segment.input_identity.cycle_id !== segment.logical_cycle_id) {
        recordIntegrity(index, `${provenance} legacy input cycle differs from the segment cycle.`);
      }
      let candidates = [];
      if (identityKind === "first-class-segment" && nonemptyString(firstClassId)) {
        const declared = index.segmentsById.get(firstClassId);
        if (declared) candidates = [declared];
      } else if (identityKind === "legacy-range" && physicalSession) {
        candidates = cycle.segments.filter((declared) =>
          declared.session === physicalSession &&
          declared.sessionWorkSequence === sessionWorkSequence &&
          declared.cycleSegmentSequence === cycleSegmentSequence
        );
      }
      if (candidates.length !== 1) {
        recordIntegrity(index, `${provenance} physical segment lacks exactly one roadmap counterpart.`);
        return;
      }
      const declared = candidates[0];
      if (declared.cycle !== cycle || declared.session !== physicalSession || projectCycleSequence !== cycle.sequence || declared.sessionWorkSequence !== sessionWorkSequence || declared.cycleSegmentSequence !== cycleSegmentSequence || (firstClassId && firstClassId !== declared.id)) {
        recordIntegrity(index, `${provenance} physical and roadmap segment identities do not match exactly.`);
      }
      const entrance = segment.entrance;
      const physicalPredecessor = entrance && entrance.kind === "origin"
        ? null
        : entrance && entrance.kind === "continued-from" && nonemptyString(entrance.segment_id)
          ? entrance.segment_id
          : undefined;
      if (physicalPredecessor === undefined || physicalPredecessor !== declared.continuedFromSegmentId) {
        recordIntegrity(index, `${provenance} continuation entrance does not exactly match the roadmap.`);
      }
      const expectedSuccessor = index.successorMap.get(declared.id) || null;
      const physicalExit = segment.exit;
      if (physicalExit && physicalExit.kind === "continues-to" && nonemptyString(physicalExit.segment_id)) {
        if (!expectedSuccessor || physicalExit.segment_id !== expectedSuccessor.id) {
          recordIntegrity(index, `${provenance} continuation exit does not exactly match the roadmap.`);
        }
      } else if (!physicalExit || !["in-progress", "incomplete", "stage9-snapshot-cutoff"].includes(physicalExit.kind) || expectedSuccessor) {
        recordIntegrity(index, `${provenance} terminal exit does not exactly match the roadmap successor.`);
      }
      if (declared.physical) {
        recordIntegrity(index, `${provenance} roadmap segment ${declared.id} has duplicate physical data.`);
      } else {
        declared.physical = segment;
        declared.physicalProvenance = provenance;
      }
      declared.stages = decodedStages(segment, `${provenance}.segment`, index);
      for (const decoded of declared.stages) {
        if (!cycle.stageMaps.has(decoded.stage)) cycle.stageMaps.set(decoded.stage, new Map());
        const stageMap = cycle.stageMaps.get(decoded.stage);
        for (const attempt of decoded.attempts) {
          if (!isPreC15Attempt(attempt)) validateNativeAttemptShape(attempt, decoded.stage, `${provenance}.segment.Stage ${decoded.stage}.attempt ${attempt.sequence}`, index);
          if (!stageMap.has(attempt.sequence)) {
            stageMap.set(attempt.sequence, {
              cycle,
              stage: decoded.stage,
              sequence: attempt.sequence,
              fragments: [],
              issues: [],
              mode: null,
              primary: null,
            });
          }
          physicalOrdinal += 1;
          stageMap.get(attempt.sequence).fragments.push({
            ordinal: physicalOrdinal,
            cycleId: cycle.id,
            reportInputKey: inputKey,
            stage: decoded.stage,
            sequence: attempt.sequence,
            segment,
            provenance,
            attempt,
          });
        }
      }
    }
    for (const [ordinal, sessionData] of requiredArray(data, "sessions", "sessions", index).entries()) {
      if (!isRecord(sessionData) || !validSequence(sessionData.project_session_sequence)) {
        recordIntegrity(index, `sessions[${ordinal}] has invalid project sequence evidence.`);
      }
      const sessionSequence = sequenceNumber(sessionData && sessionData.project_session_sequence);
      const physicalSession = sessionSequence ? index.sessionsBySequence.get(sessionSequence) : null;
      if (!physicalSession || !nonemptyString(sessionData && sessionData.session_id) || sessionData.session_id !== physicalSession.runtimeSessionId) {
        recordIntegrity(index, `sessions[${ordinal}] does not exactly match the roadmap session identity.`);
      }
      const provenance = `Formal session ${sessionSequence || ordinal + 1}`;
      for (const segment of requiredArray(sessionData, "segments", `sessions[${ordinal}].segments`, index)) {
        collect(segment, provenance, physicalSession || null);
      }
    }
    for (const [ordinal, group] of requiredArray(data, "unsequenced_legacy", "unsequenced_legacy", index).entries()) {
      const provenance = text(group && group.label, `Legacy group ${ordinal + 1}`);
      for (const segment of requiredArray(group, "segments", `unsequenced_legacy[${ordinal}].segments`, index)) {
        collect(segment, provenance, null);
      }
    }
    for (const cycle of index.cycles) {
      cycle.stages = [];
      for (let number = 1; number <= 8; number += 1) {
        const attempts = cycle.stageMaps.has(number)
          ? [...cycle.stageMaps.get(number).values()].sort((left, right) => left.sequence - right.sequence)
          : [];
        attempts.forEach((attempt) => finalizeAttempt(index, attempt));
        cycle.stages.push({ stage: number, attempts });
      }
      if (!legacyMode) {
        for (const logicalAttempt of cycle.stages[6].attempts) {
          const bases = logicalAttempt.primary && logicalAttempt.primary.code_changes && logicalAttempt.primary.code_changes.correction_bases;
          values(bases).forEach((basis) => {
            if (!resolveCorrectionBasis(cycle, basis)) recordIntegrity(index, `Stage 7 attempt ${logicalAttempt.sequence} correction basis does not exactly match the source.`, logicalAttempt);
          });
        }
      }
      index.searchEntries.push({
        label: cycleLabel(cycle),
        href: `#cycle/${cycle.sequence}`,
        searchText: [`Job cycle ${cycle.sequence}`, cycle.title || ""].join(" ").toLocaleLowerCase(),
      });
    }
    for (const session of index.sessions) {
      index.searchEntries.push({
        label: `Session ${session.sequence}`,
        href: `#session/${session.sequence}`,
        searchText: `session ${session.sequence}`.toLocaleLowerCase(),
      });
    }
    return index;
  }

  function selectTriggeringCycle(index, boundary) {
    const id = boundary && boundary.triggering_cycle_id;
    if (typeof id !== "string") {
      return { cycle: null, error: "Stage 9 boundary has no triggering cycle ID." };
    }
    const cycle = index.cyclesById.get(id);
    return cycle
      ? { cycle, error: null }
      : {
          cycle: null,
          error:
            "Stage 9 boundary does not exactly match the roadmap cycle. No substitution by final item or timestamp was made.",
        };
  }

  function exactAttempt(cycle, stageNumber, sequence) {
    if (!positiveInteger(sequence) || !cycle.stages || !cycle.stages[stageNumber - 1]) return null;
    const logical = cycle.stages[stageNumber - 1].attempts.find((attempt) => attempt.sequence === sequence);
    return logical && logical.primary ? logical.primary : null;
  }

  function resolveCorrectionBasis(cycle, basis) {
    if (!isRecord(basis)) return null;
    if (basis.kind === "stage6-finding" || basis.kind === "stage6-no-findings") {
      const attempt = exactAttempt(cycle, 6, basis.review_attempt_sequence);
      const review = attempt && attempt.review_findings;
      if (!isRecord(review) || !validReference(review.source_reference) || review.source_reference.record_id !== basis.review_return_record_id) return null;
      const findings = values(review.findings);
      if (basis.kind === "stage6-no-findings") {
        return review.outcome === "no-findings" && findings.length === 0 ? { stage: 6, sequence: basis.review_attempt_sequence } : null;
      }
      const matches = findings.map((finding, index) => ({ finding, index })).filter(({ finding }) => finding.finding_id === basis.finding_id);
      return review.outcome === "findings" && matches.length === 1
        ? { stage: 6, sequence: basis.review_attempt_sequence, findingIndex: matches[0].index }
        : null;
    }
    if (basis.kind === "stage8-verification") {
      const attempt = exactAttempt(cycle, 8, basis.verification_attempt_sequence);
      const returned = attempt && attempt.orchestration_exchange && attempt.orchestration_exchange.agent_return;
      const reference = returned && (returned.reference || returned.source_reference);
      return isRecord(attempt && attempt.stage8_check_matrix) && isRecord(returned) && returned.availability === "observed" && validReference(reference) && reference.record_id === basis.verification_return_record_id
        ? { stage: 8, sequence: basis.verification_attempt_sequence }
        : null;
    }
    return null;
  }

  function cycleLabel(cycle) {
    const prefix = `Job cycle ${cycle.sequence}`;
    if (!nonemptyString(cycle.title)) return `${prefix} - title unavailable`;
    return cycle.title === prefix || cycle.title.startsWith(`${prefix} -`)
      ? cycle.title
      : `${prefix} - ${cycle.title}`;
  }

  function stage1ThroughStage8StatusLabel(cycle) {
    const status = cycle.roadmap.stage1_through_stage8_status;
    return stage1ThroughStage8Statuses[status] || "Unavailable";
  }

  function validateCycleProgress(index, cycle, value) {
    if (!isRecord(value) || value.schema !== "xavi-operational-cycle-progress-v1"
      || value.project_id !== index.data.project_id || value.logical_cycle_id !== cycle.id
      || value.project_cycle_sequence !== cycle.sequence || !validReference(value.canonical_cutoff)
      || !Object.hasOwn(stage1ThroughStage8Statuses, value.development_status)
      || !["published", "not-published"].includes(value.report_status)
      || !["final-close", "user-terminated", "nonterminal"].includes(value.terminal_status)
      || !Array.isArray(value.stages) || value.stages.length !== 8) {
      throw new Error("Selected cycle and progress data differ in ownership or format.");
    }
    value.stages.forEach((stage, index) => {
      if (!isRecord(stage) || stage.stage !== index + 1 || !Array.isArray(stage.attempts)) throw new Error("Invalid stage information.");
      stage.attempts.forEach((attempt, position) => {
        const previous = stage.attempts[position - 1];
        if (!positiveInteger(attempt.attempt_sequence) || (previous && previous.attempt_sequence >= attempt.attempt_sequence)
          || typeof attempt.accepted !== "boolean" || (attempt.accepted && !validReference(attempt.source_reference))
          || !["observed", "not-observed"].includes(attempt.return_status)
          || (attempt.return_status === "observed" && !validReference(attempt.return_reference))
          || (attempt.changed_files !== null && (!Array.isArray(attempt.changed_files)
            || !attempt.changed_files.every(nonemptyString) || attempt.changed_file_count !== attempt.changed_files.length))) {
          throw new Error("Invalid stage return, acceptance, or change evidence.");
        }
        const matrix = attempt.stage8_matrix_result;
        if (matrix !== null && (stage.stage !== 8 || !isRecord(matrix) || !Object.hasOwn(checkLabels, matrix.outcome)
          || !Array.isArray(matrix.rows) || !matrix.rows.length
          || !matrix.rows.every((row) => nonemptyString(row.check_id) && Object.hasOwn(checkLabels, row.state)))) {
          throw new Error("Invalid verification result.");
        }
      });
    });
    return value;
  }

  function requestCycleProgress(cycles, routeToken) {
    const index = state.index;
    const pending = cycles.filter((cycle) => !cycle.progress && !cycle.progressError);
    if (!pending.length) return;
    Promise.allSettled(pending.map((cycle) => {
      if (!cycle.progressRequest) {
        cycle.progressRequest = fetch(`/api/operations/cycles/${encodeURIComponent(cycle.id)}/progress.json`, {
          headers: { Accept: "application/json" }, cache: "no-store",
        }).then((response) => {
          if (!response.ok) throw new Error(`Failed to load progress (HTTP ${response.status}).`);
          return response.json();
        }).then((value) => {
          cycle.progress = validateCycleProgress(index, cycle, value);
        }).catch((cause) => { cycle.progressError = cause.message; });
      }
      return cycle.progressRequest;
    })).then(() => {
      if (state.index === index && state.routeToken === routeToken) applyRoute(false);
    });
  }

  function renderCycleProgress(parent, cycle, stageNumber = null) {
    const section = add(parent, "section", "cycle-card");
    add(section, "h3", null, "Retrieved development progress");
    const progress = cycle.progress;
    if (!progress) add(section, "p", null, cycle.progressError || (cycle.progressRequest ? "Loading progress." : "Use the button below to retrieve progress."));
    else {
      add(section, "p", null, `Development ${stage1ThroughStage8Statuses[progress.development_status]} · report ${progress.report_status === "published" ? "published" : "unpublished"} · ${progress.terminal_status === "nonterminal" ? "in progress" : "cycle ended"}`);
      add(section, "p", "detail-notice", "The following content is stored development and verification history.");
      for (const stage of progress.stages.filter((stage) => stageNumber === null ? [5, 8].includes(stage.stage) : stage.stage === stageNumber)) {
        add(section, "h4", null, stageTitle(stage.stage));
        if (!stage.attempts.length) add(section, "p", null, "No execution record for this stage yet.");
        for (const attempt of stage.attempts) {
          add(section, "p", null, attempt.accepted ? "The orchestrator accepted the result." : attempt.return_status === "observed" ? "The actor returned a result; awaiting the orchestrator’s decision." : "Actor result return is unconfirmed.");
          if (attempt.changed_files !== null) {
            add(section, "p", null, `Changed files: ${attempt.changed_file_count}`);
            const files = add(section, "details");
            add(files, "summary", null, "View changed files");
            const list = add(files, "ul");
            attempt.changed_files.forEach((path) => add(list, "li", null, path));
          } else if (attempt.unavailable_reason) add(section, "p", null, attempt.unavailable_reason);
          if (attempt.stage8_matrix_result) renderStage8Matrix(section, attempt.stage8_matrix_result);
        }
      }
    }
    const refresh = add(section, "button", null, "Reload progress");
    refresh.type = "button";
    refresh.disabled = Boolean(cycle.progressRequest && !progress && !cycle.progressError);
    refresh.addEventListener("click", () => {
      cycle.progress = null; cycle.progressError = null; cycle.progressRequest = null;
      requestCycleProgress([cycle], state.routeToken + 1);
      applyRoute(false);
    });
  }

  const tokenCounters = ["input_tokens", "cached_input_tokens", "cache_write_input_tokens", "output_tokens", "reasoning_output_tokens", "total_tokens"];
  const tokenRoles = { planning: "Planning", codegen: "Implementation/correction", review: "Review", test: "Verification", "cycle-report": "Reporting" };
  const tokenReasons = {
    "query-failed": "Failed to retrieve usage. Try reloading.",
    "query-pending": "Some usage data is loading.",
    "source-unavailable": "Required source records are unreadable.",
    "source-ambiguous": "Usage cannot be attributed to exactly one target.",
    "source-unsafe-or-changed": "The source changed during retrieval or its identity cannot be confirmed.",
    "unsupported-consumed-grammar": "Cannot interpret the record in a supported format.",
    "malformed-or-ordinal": "Cannot verify source record format or order.",
    "turn-boundary-unavailable": "Cannot verify the selected execution’s start and end boundaries.",
    "exact-checkpoint-unavailable": "No exact cumulative usage baseline.",
    "selected-spawn-unavailable": "Cannot correlate the actor creation record exactly.",
    "selected-child-unavailable": "Records for the selected actor are incomplete.",
    "completion-proof-unavailable": "Insufficient completion evidence for the selected execution.",
    "canonical-runtime-join-unavailable": "Cannot verify that the work record belongs to the actual execution.",
    "counter-decreased-or-overflow": "Cannot calculate the cumulative usage increment exactly.",
    "conflicting-usage-evidence": "Per-response usage and cumulative records disagree.",
    "aggregation-basis-mismatch": "No common aggregation basis for summing usage.",
  };

  function validateUsage(usage) {
    if (!isRecord(usage) || !tokenCounters.every((key) => nonnegativeInteger(usage[key]))
      || usage.input_tokens + usage.output_tokens !== usage.total_tokens
      || usage.cached_input_tokens > usage.input_tokens || usage.cache_write_input_tokens > usage.input_tokens
      || usage.reasoning_output_tokens > usage.output_tokens) throw new Error("Cannot verify usage values.");
  }

  function validateTokenAvailability(value) {
    if (!isRecord(value)) throw new Error("Invalid usage response format.");
    if (value.kind === "Exact" && value.aggregation_basis === "provided-turn-total") validateUsage(value.usage);
    else if (value.kind === "Unavailable" && nonemptyString(value.reason_code) && !Object.hasOwn(value, "usage")) {
      if (value.known_usage !== undefined) validateUsage(value.known_usage);
    } else throw new Error("Cannot verify usage scope or aggregation basis.");
  }

  function validateOperationalTokens(index, target, kind, value) {
    if (!isRecord(value) || value.schema !== "xavi-operational-token-usage-v4"
      || value.project_id !== index.data.project_id || value.scope?.kind !== kind
      || !nonnegativeInteger(value.observed_at_unix_ms)
      || (kind === "segment" ? value.scope.segment_id !== target.id : value.scope.logical_cycle_id !== target.id)
      || !Array.isArray(value.roles) || !Array.isArray(value.parts)) throw new Error("The selected work and usage response have different ownership.");
    if (kind === "segment" && (value.logical_cycle_id !== target.cycle.id
      || value.project_session_sequence !== target.session.sequence)) throw new Error("Execution interval ownership differs.");
    validateTokenAvailability(value[kind]?.availability);
    validateTokenAvailability(value.orchestra?.availability);
    const roles = new Set();
    for (const role of value.roles) {
      if (!Object.hasOwn(tokenRoles, role.role) || roles.has(role.role)) throw new Error("Cannot verify actor role.");
      roles.add(role.role);
      validateTokenAvailability(role.availability);
    }
    for (const part of value.parts) {
      if (!positiveInteger(part.sequence) || !positiveInteger(part.project_session_sequence)) throw new Error("Cannot verify execution interval.");
      validateTokenAvailability(part.availability);
    }
    return value;
  }

  function tokenSources(target, kind) {
    if (kind === "session") return target.occurrences.flatMap((occurrence) => occurrence.segments);
    if (kind === "cycle" || kind === "occurrence") return target.segments;
    return [target];
  }

  function requestOperationalTokens(targets) {
    const index = state.index;
    const sources = new Set(targets.flatMap(([target, kind]) => tokenSources(target, kind)));
    const requests = [...sources].map((target) => {
      if (target.tokenRequest) return target.tokenRequest;
      if (target.tokenUsage || target.tokenError) return Promise.resolve();
      const request = fetch(`/api/operations/segments/${encodeURIComponent(target.id)}/token-usage.json`, {
        headers: { Accept: "application/json" }, cache: "no-store",
      }).then((response) => {
        if (!response.ok) throw new Error("Cannot read usage. Try reloading.");
        return response.json();
      }).then((value) => {
        if (state.index === index) target.tokenUsage = validateOperationalTokens(index, target, "segment", value);
      }).catch(() => {
        if (state.index === index) target.tokenError = "Cannot verify the usage response. Try reloading.";
      }).finally(() => {
        if (state.index !== index || target.tokenRequest !== request) return;
        target.tokenRequest = null;
        updateTokenViews();
      });
      target.tokenRequest = request;
      return request;
    });
    updateTokenViews();
    return Promise.allSettled(requests);
  }

  function refreshOperationalTokens(target, kind) {
    for (const source of tokenSources(target, kind)) {
      if (!source.tokenRequest) { source.tokenUsage = null; source.tokenError = null; }
    }
    return requestOperationalTokens([[target, kind]]);
  }

  function sumTokenAvailability(parts) {
    const usage = Object.fromEntries(tokenCounters.map((key) => [key, 0]));
    let known = parts.length === 0;
    let reason = null;
    for (const part of parts) {
      if (part.kind !== "Exact") reason ||= part.reason_code;
      const value = part.kind === "Exact" ? part.usage : part.known_usage;
      if (!value) continue;
      const next = Object.fromEntries(tokenCounters.map((key) => [key, usage[key] + value[key]]));
      if (!tokenCounters.every((key) => nonnegativeInteger(next[key]))) {
        reason = "counter-decreased-or-overflow";
        continue;
      }
      Object.assign(usage, next);
      known = true;
    }
    return reason ? { kind: "Unavailable", reason_code: reason, ...(known ? { known_usage: usage } : {}) }
      : { kind: "Exact", aggregation_basis: "provided-turn-total", usage };
  }

  function operationalTokenState(target, kind) {
    if (kind === "segment") return target;
    const sources = tokenSources(target, kind);
    const observations = sources.map((source) => source.tokenUsage);
    const observedTimes = observations.filter(Boolean).map((value) => value.observed_at_unix_ms);
    const combined = (select) => sumTokenAvailability(observations.map((value, i) => value ? select(value)
      : { kind: "Unavailable", reason_code: sources[i].tokenError ? "query-failed" : sources[i].tokenRequest ? "query-pending" : "source-unavailable" }));
    return {
      tokenRequest: sources.some((source) => source.tokenRequest),
      tokenUsage: {
        observed_at_unix_ms: observedTimes.length ? Math.min(...observedTimes) : null,
        [kind]: { availability: combined((value) => value.segment.availability) },
        orchestra: { availability: combined((value) => value.orchestra.availability) },
        roles: Object.keys(tokenRoles).map((role) => ({ role, availability: combined((value) =>
          value.roles.find((item) => item.role === role)?.availability || sumTokenAvailability([])) })),
        parts: observations.filter(Boolean).flatMap((value) => value.parts),
      },
    };
  }

  function tokenSummary(availability) {
    const usage = availability.kind === "Exact" ? availability.usage : availability.known_usage;
    if (!usage) return availability.reason_code === "query-failed" ? "Retrieval failed" : availability.reason_code === "query-pending" ? "Loading" : "Unavailable";
    return `${usage.total_tokens.toLocaleString("en-US")} tokens total · including ${usage.cached_input_tokens.toLocaleString("en-US")} cached input tokens${availability.kind === "Exact" ? "" : " · verified partial total"}`;
  }

  function updateSidebarTokens() {
    for (const { target, kind, label, refresh } of state.sidebarTokens?.values() || []) {
      const status = operationalTokenState(target, kind);
      const availability = status.tokenUsage?.[kind].availability;
      const prefix = kind === "session" ? "Session total for this report" : "Usage in this session";
      label.textContent = `${prefix} · ${availability ? tokenSummary(availability) : "Unavailable"}${status.tokenRequest ? " · Loading" : ""}`;
      refresh.disabled = Boolean(status.tokenRequest);
    }
  }

  function updateTokenViews() {
    updateSidebarTokens();
    for (const [section, update] of state.tokenViews || []) {
      if (!section.isConnected) state.tokenViews.delete(section);
      else update();
    }
  }

  function renderTokenAvailability(parent, label, availability) {
    add(parent, "h4", null, label);
    add(parent, "p", "status-badge", tokenSummary(availability));
    if (availability.kind === "Unavailable") add(parent, "p", "token-unavailable", tokenReasons[availability.reason_code] || "Some usage is unavailable.");
    const usage = availability.kind === "Exact" ? availability.usage : availability.known_usage;
    if (!usage) return;
    renderFacts(parent, "facts token-facts", [
      ["Input · includes cache", usage.input_tokens.toLocaleString("en-US")],
      ["Output · includes reasoning", usage.output_tokens.toLocaleString("en-US")],
      ["Cached input", usage.cached_input_tokens.toLocaleString("en-US")],
    ]);
  }

  function renderOperationalTokens(parent, target, kind) {
    const section = add(parent, "section", "cycle-card token-card");
    add(section, "h3", null, "Token usage");
    add(section, "p", "detail-notice", kind === "session"
      ? "Total job cycle usage across the sessions shown in this report."
      : "Sums the latest cumulative values supplied for the selected executions. Cached input and reasoning output are included in input and output respectively.");
    const body = add(section, "div", "token-values");
    const details = kind === "cycle" || kind === "occurrence" ? add(section, "details") : null;
    if (details) add(details, "summary", null, "Usage by orchestrator and role");
    const roles = details && add(details, "div");
    const refresh = add(section, "button", null, "Reload usage");
    refresh.type = "button";
    refresh.addEventListener("click", () => refreshOperationalTokens(target, kind));
    function update() {
      const status = operationalTokenState(target, kind);
      const value = status.tokenUsage;
      body.replaceChildren();
      if (status.tokenRequest) add(body, "p", "token-loading", "Loading usage.");
      if (value) {
        renderTokenAvailability(body, kind === "session" ? `Session ${target.sequence} total`
          : kind === "occurrence" ? "Cycle total in this session" : "Entire cycle total", value[kind].availability);
        if (value.observed_at_unix_ms !== null) add(body, "p", "detail-notice", `Retrieved at: ${new Date(value.observed_at_unix_ms).toLocaleString("en-US")}`);
        if (kind === "cycle") {
          for (const occurrence of target.occurrences) {
            const portion = operationalTokenState(occurrence, "occurrence").tokenUsage;
            renderTokenAvailability(body, `Session ${occurrence.session.sequence} portion`, portion.occurrence.availability);
            if (portion.parts.length > 1) portion.parts.forEach((part, i) => renderTokenAvailability(body, `Session ${occurrence.session.sequence} · execution ${i + 1}`, part.availability));
          }
        }
        if (kind === "occurrence" && value.parts.length > 1) {
          value.parts.forEach((part, i) => renderTokenAvailability(body, `Execution ${i + 1}`, part.availability));
        }
        if (roles) {
          roles.replaceChildren();
          renderTokenAvailability(roles, "Orchestrator", value.orchestra.availability);
          value.roles.forEach((role) => renderTokenAvailability(roles, tokenRoles[role.role], role.availability));
        }
      } else add(body, "p", "token-unavailable", status.tokenError || "Usage unavailable");
      refresh.disabled = Boolean(status.tokenRequest);
    }
    state.tokenViews.set(section, update);
    update();
  }

  function focusHeading(heading) {
    if (!heading) return;
    heading.focus();
    heading.scrollIntoView({ block: "start" });
  }

  function focusableHeading(parent, tag, textValue, id = null) {
    const heading = add(parent, tag, null, textValue);
    if (id) heading.id = id;
    heading.tabIndex = -1;
    return heading;
  }

  function routeAnchor(parent, label, href, className = null, cycleSequence = null) {
    const link = add(parent, "a", className, label);
    link.href = href;
    link.dataset.route = href;
    if (positiveInteger(cycleSequence)) link.dataset.cycleSequence = String(cycleSequence);
    return link;
  }

  function parseRoute(hash) {
    if (hash === "#project") return { kind: "project" };
    let match = /^#session\/([1-9][0-9]*)$/.exec(hash);
    if (match && positiveInteger(Number(match[1]))) return { kind: "session", sessionSequence: Number(match[1]) };
    match = /^#cycle\/([1-9][0-9]*)$/.exec(hash);
    if (match && positiveInteger(Number(match[1]))) return { kind: "cycle", cycleSequence: Number(match[1]) };
    match = /^#cycle\/([1-9][0-9]*)\/stage\/([1-8])$/.exec(hash);
    if (match && positiveInteger(Number(match[1]))) return { kind: "stage", cycleSequence: Number(match[1]), stageNumber: Number(match[2]) };
    return { kind: "invalid", raw: hash };
  }

  function updateRouteCurrent(route) {
    const activeHash = window.location.hash;
    root.querySelectorAll("a[data-route]").forEach((link) => {
      if (link.dataset.route === activeHash) {
        link.setAttribute("aria-current", "page");
      } else if (route.kind === "stage" && link.dataset.cycleSequence === String(route.cycleSequence)) {
        link.setAttribute("aria-current", "location");
      } else {
        link.removeAttribute("aria-current");
      }
    });
  }

  function renderTopMenu(currentState) {
    const menu = node("nav", "view-switcher");
    menu.setAttribute("aria-label", "Main report path");
    routeAnchor(menu, "Entire project", "#project", "view-link");
    const latestSession = currentState.index.sessions[currentState.index.sessions.length - 1];
    if (latestSession) routeAnchor(menu, `Session ${latestSession.sequence}`, `#session/${latestSession.sequence}`, "view-link");
    routeAnchor(menu, cycleLabel(currentState.triggeringCycle), `#cycle/${currentState.triggeringCycle.sequence}`, "view-link", currentState.triggeringCycle.sequence);
    return menu;
  }

  function validFrontend(frontend) {
    return isRecord(frontend) && ["asset_version", "shell_sha256", "styles_sha256", "script_sha256"].every((key) => sha256(frontend[key]));
  }

  function validAnchor(anchor) {
    return isRecord(anchor) && nonemptyString(anchor.record_id) && positiveInteger(anchor.cycle_order) &&
      sha256(anchor.envelope_sha256) && sha256(anchor.after_state_sha256) &&
      positiveInteger(anchor.prefix_digest_version) && sha256(anchor.prefix_sha256);
  }

  function validPublicationReference(reference) {
    const artifacts = reference && reference.artifact_set_v1_compatibility;
    return Boolean(isRecord(reference) && publicationId.test(reference.publication_id) &&
      positiveInteger(reference.renderer_format_version) && isRecord(artifacts) &&
      ["index_or_fixed_shell_sha256", "manifest_or_report_data_sha256", "bundled_or_fixed_styles_sha256", "bundled_or_fixed_script_sha256", "asset_version", "aggregate_sha256"].every((key) => sha256(artifacts[key])) &&
      validAnchor(reference.report_close_anchor) && sha256(reference.input_snapshot_sha256));
  }

  function validPublication(publication) {
    if (!isRecord(publication)) return false;
    if (publication.availability === "not-published-at-cutoff") return publication.reference === null;
    if (publication.availability === "available") return validPublicationReference(publication.reference);
    return publication.availability === "unavailable" && validPublicationReference(publication.reference) && nonemptyString(publication.reason);
  }

  function renderSidebar(index, currentState) {
    const aside = node("aside", "report-sidebar");
    currentState.sidebarTokens = new Map();
    function addUsage(parent, target, kind) {
      const row = add(parent, "div", "sidebar-token");
      const label = add(row, "span");
      const refresh = add(row, "button", null, "↻");
      refresh.type = "button";
      refresh.setAttribute("aria-label", `${kind === "session" ? `Session ${target.sequence}`
        : kind === "occurrence" ? `${cycleLabel(target.cycle)} in this session` : cycleLabel(target)} usage reload`);
      refresh.addEventListener("click", () => refreshOperationalTokens(target, kind));
      currentState.sidebarTokens.set(row, { target, kind, label, refresh });
    }
    const details = add(aside, "details", "hierarchy-navigation");
    details.open = !window.matchMedia("(max-width: 1100px)").matches;
    add(details, "summary", null, "Report navigation");
    const nav = add(details, "nav");
    nav.setAttribute("aria-label", "Browse sessions, job cycles, and stages");
    routeAnchor(nav, "Entire project", "#project", "sidebar-page-link");
    const search = add(nav, "section", "report-search");
    const searchLabel = add(search, "label", null, "Search sessions and job cycles");
    const searchInput = add(search, "input");
    searchInput.type = "search";
    searchInput.id = "report-search-input";
    searchInput.autocomplete = "off";
    searchLabel.htmlFor = searchInput.id;
    const searchResults = add(search, "ul", "search-results");
    searchResults.setAttribute("aria-live", "polite");
    function updateSearch() {
      searchResults.replaceChildren();
      const query = searchInput.value.trim().toLocaleLowerCase();
      if (!query) return;
      const matches = index.searchEntries.filter((entry) => entry.searchText.includes(query));
      if (matches.length === 0) {
        add(searchResults, "li", "summary-unavailable", "No matching session or job cycle");
        return;
      }
      matches.forEach((entry) => {
        const item = add(searchResults, "li");
        routeAnchor(item, entry.label, entry.href);
      });
      updateRouteCurrent(currentState.route || { kind: "project" });
    }
    searchInput.addEventListener("input", updateSearch);
    add(nav, "h3", "sidebar-group-heading", "Project relationships");
    const sessionList = add(nav, "ol", "hierarchy-list");
    if (index.sessions.length === 0) add(sessionList, "li", "summary-unavailable", "No records");
    for (const session of index.sessions) {
      const sessionItem = add(sessionList, "li");
      routeAnchor(sessionItem, `Session ${session.sequence}`, `#session/${session.sequence}`);
      addUsage(sessionItem, session, "session");
      const cycles = add(sessionItem, "ol");
      for (const occurrence of session.occurrences) {
        const item = add(cycles, "li");
        routeAnchor(item, cycleLabel(occurrence.cycle), `#cycle/${occurrence.cycle.sequence}`, null, occurrence.cycle.sequence);
        addUsage(item, occurrence, "occurrence");
        const stages = add(item, "details", "sidebar-stages");
        add(stages, "summary", null, "Stages");
        const list = add(stages, "ol");
        for (const stage of new Set(occurrenceStageAttempts(occurrence).map((attempt) => attempt.stage))) {
          routeAnchor(add(list, "li"), stageTitle(stage), `#cycle/${occurrence.cycle.sequence}/stage/${stage}`, null, occurrence.cycle.sequence);
        }
      }
    }
    updateSidebarTokens();
    return aside;
  }

  function fact(parent, label, value, mono = false) {
    add(parent, "dt", null, label);
    add(parent, "dd", mono ? "mono" : null, value);
  }

  function renderFacts(parent, className, entries) {
    const list = add(parent, "dl", className);
    for (const entry of entries) fact(list, ...entry);
    return list;
  }



  function renderPresentation(parent, presentation, stageNumber, showTitle = true) {
    if (!presentation || presentation.transformation_status !== "available" || !presentation.derived) {
      add(parent, "p", "summary-unavailable", "No work description recorded for this stage.");
      return;
    }
    const description = presentation.derived;
    if (showTitle) add(parent, "h4", "stage-one-line-summary", text(description.one_line_summary_ko));
    const fields = add(parent, "dl", "presentation-grid");
    for (const [label, keys] of [
      ["Background", ["rationale_ko"]],
      ["Work summary", ["work_performed_ko"]],
      ["Results and impact", ["result_and_impact_ko"]],
      ["Verification and remaining work", ["verification_ko", "remaining_and_next_ko"]],
    ]) {
      const field = add(fields, "div", "presentation-section");
      add(field, "dt", null, label);
      const content = add(field, "dd");
      for (const key of keys) add(content, "p", null, text(description[key]));
    }
  }

  function rawText(parent, value) {
    const pre = add(parent, "pre", "evidence-source");
    pre.textContent = value; // Original code and evidence never pass through prose redaction or HTML.
    return pre;
  }

  function disclosure(parent, label, open = false) {
    const details = add(parent, "details", "stage-detail");
    add(details, "summary", null, label);
    details.open = open;
    return details;
  }

  function requestEvidence(cycle, reference) {
    if (!validReference(reference)) return Promise.reject(new Error("No source reference for this material."));
    const publication = cycle.roadmap.stage9_publication;
    const named = publication?.availability === "available" && validPublicationReference(publication.reference)
      ? publication.reference.publication_id : null;
    const pagePublication = /^\/publications\/(publication-v1-[0-9a-f]{64})/.exec(window.location.pathname)?.[1];
    const selection = named || (cycle === state.triggeringCycle && pagePublication) || "current";
    const key = `${selection}/${cycle.id}/${reference.record_order}.json`;
    const cache = state.evidenceRequests;
    if (!cache.has(key)) {
      cache.set(key, fetch(`/api/evidence/${key}`, { headers: { Accept: "application/json" }, cache: "no-store" })
        .then((response) => {
          if (!response.ok) throw new Error("Cannot read the stored original linked to this publication.");
          return response.json();
        }).then(async (value) => {
          if (value.schema !== "xavi-report-evidence-v1" || value.cycle_id !== cycle.id || !sameReference(value.reference, reference)) {
            throw new Error("The original does not match the selected work’s evidence.");
          }
          const bytes = typeof value.text === "string" ? new TextEncoder().encode(value.text)
            : typeof value.payload_hex === "string" && /^(?:[0-9a-f]{2})+$/.test(value.payload_hex)
              ? Uint8Array.from(value.payload_hex.match(/../g), byte => parseInt(byte, 16)) : null;
          if (!bytes) throw new Error("Cannot verify the original storage format.");
          const hash = Array.from(new Uint8Array(await crypto.subtle.digest("SHA-256", bytes)), b => b.toString(16).padStart(2, "0")).join("");
          if (hash !== value.content_sha256 || (!value.filtered && hash !== reference.payload_sha256)) throw new Error("Original content hash mismatch.");
          return value;
        }).catch((cause) => { cache.delete(key); throw cause; }));
    }
    return cache.get(key);
  }

  function sourceDisclosure(parent, label, cycle, evidence) {
    const details = disclosure(parent, label);
    let loaded = false;
    details.addEventListener("toggle", async () => {
      if (!details.open || loaded) return;
      loaded = true;
      const body = add(details, "div", "evidence-body");
      add(body, "p", "detail-notice", "Loading stored original.");
      try {
        const value = await requestEvidence(cycle, evidence?.reference || evidence?.source_reference);
        body.replaceChildren();
        if (value.filtered) add(body, "p", "detail-notice", "This view omits delivery bodies under the display policy. Stored originals are preserved.");
        if (typeof value.prompt === "string") {
          add(body, "p", "detail-notice", "Original registered delivery instruction. See delivery records below for actual call observations.");
          rawText(body, value.prompt);
          storedSource(disclosure(body, "Complete original stored in the DB"), value);
        } else storedSource(body, value);
        for (const artifact of values(value.artifacts)) {
          const file = disclosure(body, `Verification file · ${artifact.path}`);
          if (artifact.availability === "available") rawText(file, artifact.text);
          else add(file, "p", "summary-unavailable", text(artifact.reason));
        }
      } catch (cause) {
        body.replaceChildren();
        add(body, "p", "summary-unavailable", cause.message);
        const retry = add(body, "button", null, "Reload");
        retry.type = "button";
        retry.addEventListener("click", () => { body.remove(); loaded = false; details.dispatchEvent(new Event("toggle")); });
      }
    });
    return details;
  }

  function storedSource(parent, value) {
    if (typeof value.text === "string") return rawText(parent, value.text);
    add(parent, "p", "detail-notice", "Binary original containing instruction context and contracts. Download the exact bytes whose hash was verified.");
    const button = add(parent, "button", null, "Download stored original");
    button.type = "button";
    button.addEventListener("click", () => {
      const bytes = Uint8Array.from(value.payload_hex.match(/../g), byte => parseInt(byte, 16));
      const url = URL.createObjectURL(new Blob([bytes], { type: "application/octet-stream" }));
      const link = document.createElement("a");
      link.href = url; link.download = `source-${value.reference.record_order}.bin`;
      link.click(); URL.revokeObjectURL(url);
    });
  }

  function evidenceLink(parent, label, cycle, stage, sequence, target = {}) {
    const button = add(parent, "button", "evidence-link", label);
    button.type = "button";
    button.addEventListener("click", () => {
      state.evidenceFocus = { stage, sequence, ...target };
      const hash = `#cycle/${cycle.sequence}/stage/${stage}`;
      if (location.hash === hash) applyRoute(true); else location.hash = hash;
    });
    return button;
  }

  function renderAttemptEvidence(parent, cycle, attempt, stage) {
    const focused = state.evidenceFocus?.stage === stage && state.evidenceFocus.sequence === attempt.sequence;
    const details = disclosure(parent, "Instruction, delivery, return, and decision evidence", focused && state.evidenceFocus.context);
    if (focused && state.evidenceFocus.context) details.dataset.evidenceFocus = "true";
    const instruction = attempt.delegated_instruction?.instruction;
    if (instruction) {
      renderFacts(details, "facts", [["Original objective", instruction.purpose], ["Approved scope", instruction.approved_scope], ["Completion criteria", instruction.success_criteria]]);
      rawText(disclosure(details, "Instruction context and constraints"), instruction.stage_work_information);
      rawText(disclosure(details, "Stop conditions"), instruction.stop_criteria);
    }
    const exchange = attempt.orchestration_exchange;
    if (exchange) {
      sourceDisclosure(details, "Original registered delivery instruction", cycle, exchange.injection);
      sourceDisclosure(details, "Actual original return", cycle, exchange.agent_return);
      for (const decision of values(attempt.orchestra_decisions)) {
        const judgment = disclosure(details, "Decision rationale recorded by the orchestrator");
        rawText(judgment, decision.rationale);
        sourceDisclosure(judgment, "Stored original linked to this decision", cycle, { source_reference: decision.source_reference });
      }
      const delivery = disclosure(details, "Delivery calls and receipt observations");
      sourceDisclosure(delivery, "Pre-delivery record", cycle, exchange.pre_hook);
      sourceDisclosure(delivery, "Post-delivery record", cycle, exchange.post_hook);
      add(delivery, "p", "detail-notice", "Call and receipt observations are distinct from the internal context actually read by the model. Unprovided internal content is not reconstructed.");
    }
    const history = disclosure(details, "Stored order of initial instructions, supplements, returns, and decisions");
    const labels = { "injection-bundle": "Instruction registration", "orchestra-judgment": "Orchestrator review and decision", "runtime-boundary": "Execution observation", "runtime-identity-binding": "Actor binding", "agent-return": "Actor return", "user-boundary": "User input" };
    values(attempt.raw_evidence).forEach((evidence, i) => {
      const kind = /^kind=([\w-]+)/.exec(evidence.detail || "")?.[1];
      sourceDisclosure(history, `${i + 1}. ${labels[kind] || "Work record"}`, cycle, evidence);
    });
    if (!values(attempt.raw_evidence).length) add(history, "p", "summary-unavailable", "The original record is not linked to this publication.");
  }

  function renderCodeHunks(parent, hunks) {
    for (const hunk of hunks) {
      const block = add(parent, "section", "code-hunk");
      add(block, "h6", null, `Before: from line ${hunk.old_start}, ${hunk.old_count} lines → after: from line ${hunk.new_start}, ${hunk.new_count} lines`);
      const lines = add(block, "ol", "code-lines");
      for (const line of hunk.lines) {
        const row = add(lines, "li", `code-line code-line-${line.kind}`);
        add(row, "span", "code-line-kind", { addition: "+ Added", deletion: "− Removed", context: "Unchanged" }[line.kind]);
        add(row, "span", "code-line-number", `Before ${line.old_line ?? "—"} / after ${line.new_line ?? "—"}`);
        add(row, "code", "code-line-text", line.text);
      }
    }
  }

  function renderCodeSupplement(parent, original, reference, supplement) {
    if (supplement?.availability !== "available") throw new Error(supplement?.reason || "No verified supplement is available.");
    if (supplement.source_payload_sha256 !== reference?.payload_sha256) throw new Error("The supplement refers to a different original return.");
    const file = values(supplement.files).find(file => file.path === original.path);
    if (!file || file.before_sha256 !== original.before_sha256 || file.after_sha256 !== original.after_sha256
      || file.change_kind !== original.change_kind || file.diff_unavailable_reason || !values(file.hunks).length) {
      throw new Error("The supplemental comparison's file or before/after hashes differ from the original record.");
    }
    add(parent, "p", "detail-notice", supplement.notice);
    renderCodeHunks(parent, file.hunks);
  }

  function renderChanges(parent, cycle, detailCycle, attempt, stage) {
    const section = add(parent, "section", "code-change-viewer");
    add(section, "h4", null, stage === 7 ? "Corrected files" : "Changed files");
    const changes = attempt.code_changes;
    for (const basis of values(changes?.correction_bases)) {
      const resolved = resolveCorrectionBasis(detailCycle, basis);
      if (resolved) evidenceLink(section, basis.kind === "stage6-finding" ? `View review finding ${basis.finding_id}`
        : resolved.stage === 8 ? "View verification supporting the correction" : "View review supporting the correction", cycle, resolved.stage, resolved.sequence, { finding: basis.finding_id });
    }
    if (!changes || changes.outcome !== "changed") {
      add(section, "p", "summary-unavailable", changes?.outcome === "no-change" ? "No files changed in this execution."
        : changes?.unavailable_reason?.code === "binary-change"
          ? "An earlier return could not represent binary files such as images, so the entire file list was recorded as unavailable. This does not mean no files changed."
          : "The return from that time has no structured file list; per-file changes cannot be displayed.");
      if (changes?.unavailable_reason?.detail) {
        const original = disclosure(section, "Original reason recorded in the return");
        rawText(original, changes.unavailable_reason.detail);
      }
      if (changes?.outcome === "unavailable") evidenceLink(section, "View instruction, actual return, and decision from that time", cycle, stage, attempt.sequence, { context: true });
      return;
    }
    const selector = add(section, "div", "code-file-selector");
    const panel = add(section, "div", "file-evidence-panel");
    if (state.evidenceFocus?.stage === stage && state.evidenceFocus.sequence === attempt.sequence
      && !state.evidenceFocus.context) panel.dataset.evidenceFocus = "true";
    const buttons = [];
    function select(file, index) {
      buttons.forEach((button, i) => button.setAttribute("aria-pressed", String(i === index)));
      panel.replaceChildren();
      add(panel, "h5", null, file.path);
      renderFacts(panel, "facts", [["Change type", { added: "Added", modified: "Correction", deleted: "Deleted" }[file.change_kind]], ["Reason for change · explanation recorded by the actor", file.reason]]);
      evidenceLink(panel, "View objective, instruction, actual return, and decision", cycle, stage, attempt.sequence, { path: file.path, context: true });
      const verification = detailCycle.stages[7].attempts.find(a => a.sequence > attempt.sequence);
      if (verification) evidenceLink(panel, "View subsequent verification records", cycle, 8, verification.sequence);
      if (stage === 5) {
        for (const review of detailCycle.stages[5].attempts) {
          for (const finding of values(review.primary?.review_findings?.findings)) {
            if (review.sequence > attempt.sequence && values(finding.locations).some(location => location.path === file.path)) {
              evidenceLink(panel, `View follow-up review ${finding.finding_id}`, cycle, 6, review.sequence, { finding: finding.finding_id });
            }
          }
        }
      }
      if (file.diff_unavailable_reason) {
        add(panel, "p", "detail-notice", file.diff_unavailable_reason.code === "binary-change"
          ? "This is a binary file such as an image. The file change is recorded; a line-by-line comparison is unavailable."
          : "This file change is recorded, but line-by-line comparison data was not provided.");
        renderFacts(panel, "facts", [["Reason for display limitation", file.diff_unavailable_reason.detail]]);
      } else add(panel, "p", "detail-notice", "Change hunks recorded in the return from that time. Old and new line numbers appear with removals (−) and additions (+). This does not imply that complete file contents were stored.");
      renderCodeHunks(panel, file.hunks);
      if (file.diff_unavailable_reason && file.diff_unavailable_reason.code !== "binary-change") {
        const button = add(panel, "button", "code-supplement-button", "Open supplemental comparison verified against before/after hashes");
        button.type = "button";
        const recovered = add(panel, "div", "code-supplement");
        button.addEventListener("click", async () => {
          button.disabled = true;
          recovered.replaceChildren();
          try {
            const value = await requestEvidence(cycle, changes.source_reference);
            renderCodeSupplement(recovered, file, changes.source_reference, value.code_diff_supplement);
          } catch (cause) { add(recovered, "p", "summary-unavailable", cause.message); }
          finally { button.disabled = false; }
        });
      }

    }
    changes.files.forEach((file, i) => {
      const button = add(selector, "button", "code-file-selector-button", file.path);
      button.type = "button";
      button.addEventListener("click", () => select(file, i));
      buttons.push(button);
    });
    const focus = state.evidenceFocus;
    const selected = focus?.stage === stage && focus.sequence === attempt.sequence
      ? changes.files.findIndex(file => file.path === focus.path) : -1;
    select(changes.files[Math.max(selected, 0)], Math.max(selected, 0));
  }

  function renderFindings(parent, cycle, detailCycle, attempt) {
    const section = add(parent, "section", "review-findings");
    add(section, "h4", null, "Review findings");
    const review = attempt.review_findings;
    if (!review || review.outcome === "no-findings") {
      add(section, "p", "summary-unavailable", review ? "No findings in this review." : "Review data is unavailable; the presence of findings cannot be determined.");
      return;
    }
    for (const finding of review.findings) {
      const focus = state.evidenceFocus;
      const entry = disclosure(section, `${finding.finding_id} · ${severityLabels[finding.severity]} · ${finding.locations.map(l => l.path).join(", ")}`,
        focus?.stage === 6 && focus.sequence === attempt.sequence && focus.finding === finding.finding_id);
      if (entry.open && !focus.context) entry.dataset.evidenceFocus = "true";
      renderFacts(entry, "facts", [["Problem and cause", finding.problem], ["Impact", finding.impact], ["Minimum requested correction", finding.minimum_fix]]);
      for (const location of finding.locations) {
        add(entry, "p", null, `${location.path}${location.line_start ? `:${location.line_start}–${location.line_end}` : " · line location unavailable"}`);
        const code = detailCycle.stages[4].attempts.filter(a => a.sequence < attempt.sequence
          && values(a.primary?.code_changes?.files).some(file => file.path === location.path)).at(-1);
        if (code) evidenceLink(entry, "View the reviewed change", cycle, 5, code.sequence, { path: location.path });
      }
      for (const correction of detailCycle.stages[6].attempts) {
        if (values(correction.primary?.code_changes?.correction_bases).some(basis => basis.kind === "stage6-finding"
          && basis.review_return_record_id === review.source_reference.record_id && basis.finding_id === finding.finding_id)) {
          evidenceLink(entry, "View correction for this finding", cycle, 7, correction.sequence);
        }
      }
      evidenceLink(entry, "View review instruction, return, and decision", cycle, 6, attempt.sequence, { finding: finding.finding_id, context: true });
    }
  }

  function stage8ReportDetails(matrix) {
    try {
      const detail = JSON.parse(matrix.detailed_raw_evidence);
      const rows = values(matrix.rows);
      if (detail.schema !== "xavi.stage8-report-evidence.v1"
        || !nonemptyString(detail.scope) || !nonemptyString(detail.limitations)
        || !Array.isArray(detail.checks) || detail.checks.length !== rows.length
        || !rows.every(row => detail.checks.filter(check => isRecord(check) && check.id === row.check_id).length === 1)
        || !detail.checks.every(check => ["name", "method", "actual_result"].every(key => nonemptyString(check[key])))) return null;
      return detail;
    } catch { return null; }
  }

  function renderStage8Matrix(parent, matrix, cycle, attempt) {
    const section = add(parent, "section", "check-matrix");
    if (state.evidenceFocus?.stage === 8 && state.evidenceFocus.sequence === attempt?.sequence) section.dataset.evidenceFocus = "true";
    add(section, "h4", null, "Verification results");
    if (!isRecord(matrix)) {
      add(section, "p", "summary-unavailable", "No verification result recorded for this work.");
      return;
    }
    const outcome = checkLabels[matrix.outcome] || `UNKNOWN (${text(matrix.outcome)})`;
    renderFacts(section, "facts", [["Result of this attempt", outcome], ["Number of verification groups", values(matrix.rows).length]]);
    if (isRecord(matrix.execution_summary)) {
      const summary = matrix.execution_summary;
      renderFacts(section, "facts", [["Newly executed", summary.executed], ["Adopted prior PASS", summary.adopted], ["Unrun / undetermined", summary.unrun]]);
    }
    const detail = stage8ReportDetails(matrix);
    if (detail) renderFacts(section, "facts", [["Actual verification scope", detail.scope], ["Excluded, unverified, and limited areas", detail.limitations]]);
    else add(section, "p", "summary-unavailable", "This return has no data connecting individual verification names, methods, and actual results. Check the recorded decision and the explanations and originals below.");
    const table = add(section, "table", "check-results-table");
    const heading = add(add(table, "thead"), "tr");
    ["Verification name", "Method and target", "Actual result", "Decision"].forEach(label => {
      const cell = add(heading, "th", null, label); cell.scope = "col";
    });
    const body = add(table, "tbody");
    values(matrix.rows).forEach((row) => {
      const check = detail?.checks.find(check => check.id === row.check_id);
      const entry = add(body, "tr");
      const name = add(entry, "td");
      add(name, "strong", null, check?.name || "Verification name unavailable");
      add(name, "small", "check-id", row.check_id);
      add(entry, "td", null, check?.method || "Cannot determine from records");
      const resultCell = add(entry, "td", null, check?.actual_result || "Cannot determine from records");
      if (check?.basis?.kind === "adopted") add(resultCell, "small", null, `Adopted prior PASS · ${text(check.basis.source?.record_id)}`);
      else if (check?.basis?.kind === "executed") add(resultCell, "small", null, "Executed in this attempt");
      add(add(entry, "td"), "span", `check-state ${whitelistedClass("check-state", row.state, checkLabels)}`, checkLabels[row.state] || "Unavailable");
    });
    if (cycle && attempt) sourceDisclosure(section, "View verification return and evidence files", cycle, attempt.orchestration_exchange?.agent_return);
    if (matrix.detailed_raw_evidence) rawText(disclosure(section, "Detailed return records"), matrix.detailed_raw_evidence);
  }

  function renderStage(stage, cycle, detailCycle) {
    const item = node("li", "stage-card");
    item.id = `cycle-stage-${stage.stage}`;
    focusableHeading(item, "h3", stageTitle(stage.stage), `cycle-stage-heading-${stage.stage}`);
    if (!stage.attempts.length) add(item, "p", "summary-unavailable", "No work record for this stage.");
    const attempts = stage.stage === 8 ? [...stage.attempts].reverse() : stage.attempts;
    for (const [position, logicalAttempt] of attempts.entries()) {
      const priorCheck = stage.stage === 8 && position > 0;
      const label = checkLabels[logicalAttempt.primary?.stage8_check_matrix?.outcome] || "Result unconfirmed";
      const entry = priorCheck ? disclosure(item, `Previous verification attempt · ${label}`,
        state.evidenceFocus?.stage === 8 && state.evidenceFocus.sequence === logicalAttempt.sequence)
        : add(item, "article", "stage-work-entry");
      if (!logicalAttempt.primary) {
        add(entry, "p", "integrity-state", "Cannot verify relationships in this work record.");
        continue;
      }
      const attempt = logicalAttempt.primary;
      const legacyCheck = stage.stage === 8 && !stage8ReportDetails(attempt.stage8_check_matrix);
      if (stage.stage === 8 && !priorCheck) {
        add(entry, "h4", null, advancesDecision(8, effectiveDecision(attempt)) ? "Final accepted verification" : "Latest verification · see decision records for acceptance");
      } else if (stage.stage !== 8 && stage.attempts.length > 1) add(entry, "h4", null, `Execution record ${position + 1}`);
      if (stage.stage === 5 || stage.stage === 7) renderChanges(entry, cycle, detailCycle, attempt, stage.stage);
      if (stage.stage === 6) renderFindings(entry, cycle, detailCycle, attempt);
      if (legacyCheck) renderPresentation(entry, attempt.derived_developer_presentation, stage.stage);
      if (stage.stage === 8) renderStage8Matrix(entry, attempt.stage8_check_matrix, cycle, attempt);
      renderAttemptEvidence(entry, cycle, attempt, stage.stage);
      if (!legacyCheck) renderPresentation(disclosure(entry, "Reporter’s summary", stage.stage < 5 || stage.stage === 8), attempt.derived_developer_presentation, stage.stage);
    }
    return item;
  }

  function compactStageDetail(stage) {
    if (!stage || stage.attempts.length === 0) return "No work records";
    const attempt = stage.attempts[stage.attempts.length - 1];
    const presentation = attempt.presentation;
    const oneLine = presentation && presentation.transformation_status === "available" && presentation.derived
      ? presentation.derived.one_line_summary_ko
      : null;
    if (!nonemptyString(oneLine) && stage.stage === 8 && isRecord(attempt.stage8_matrix_result)) {
      const outcome = checkLabels[attempt.stage8_matrix_result.outcome] || text(attempt.stage8_matrix_result.outcome);
      return `Verification result: ${outcome}`;
    }
    return nonemptyString(oneLine) ? oneLine : "No work description";
  }

  function renderCycleStageIndex(parent, cycle) {
    const nav = add(parent, "nav", "cycle-stage-index");
    nav.setAttribute("aria-label", `${cycleLabel(cycle)} Stages 1 through 8`);
    const list = add(nav, "ol", "cycle-stage-summary-strip");
    cycle.compactStages.forEach((stage) => {
      const item = add(list, "li", "cycle-stage-summary-item");
      routeAnchor(item, stageTitle(stage.stage), `#cycle/${cycle.sequence}/stage/${stage.stage}`, null, cycle.sequence);
      add(item, "span", null, compactStageDetail(stage));
    });
  }

  function renderCycleResultPage(cycle) {
    const section = node("section", "report-view");
    section.routeHeading = focusableHeading(section, "h2", cycleLabel(cycle));
    const article = add(section, "article", "cycle-card");
    add(article, "h3", null, "This work and its results");
    const latest = number => cycle.stages?.[number - 1]?.attempts.at(-1)?.primary;
    const implementation = latest(5);
    const implemented = implementation && implementation.code_changes?.outcome !== "no-change";
    const changedStage = implemented ? 5 : latest(7)?.code_changes?.outcome === "changed" ? 7 : null;
    const mainStage = changedStage || (cycle.compactStages[7]?.attempts.at(-1)?.stage8_matrix_result ? 8
      : [...cycle.compactStages].reverse().find(stage => stage.attempts.length)?.stage || 1);
    const compact = cycle.compactStages[mainStage - 1]?.attempts.at(-1);
    const presentation = compact?.presentation || latest(mainStage)?.derived_developer_presentation;
    const request = cycle.compactStages[0]?.attempts.at(-1)?.presentation || latest(1)?.derived_developer_presentation;
    const taskTitle = request?.transformation_status === "available" ? request.derived?.one_line_summary_ko : null;
    add(article, "h4", "cycle-task-summary", nonemptyString(taskTitle) ? taskTitle : cycle.title || "Work results");
    renderPresentation(article, presentation, mainStage, false);
    const codeResults = [5, 7].flatMap(number => values(cycle.stages?.[number - 1]?.attempts).map(attempt => attempt.primary?.code_changes));
    if (codeResults.length && codeResults.every(result => ["changed", "no-change"].includes(result?.outcome))) {
      const paths = new Set(codeResults.flatMap(result => values(result.files).map(file => file.path)));
      add(article, "p", "cycle-result-fact", `Files with recorded code changes: ${paths.size}`);
    }
    const matrix = latest(8)?.stage8_check_matrix || cycle.compactStages[7]?.attempts.at(-1)?.stage8_matrix_result;
    if (matrix) {
      add(article, "p", "cycle-result-fact", `Latest verification: ${checkLabels[matrix.outcome] || "Unavailable"} · ${values(matrix.rows).length} verification groups`);
      const detail = stage8ReportDetails(matrix);
      if (detail) renderFacts(article, "facts", [["Actual verification scope", detail.scope], ["Excluded, unverified, and limited areas", detail.limitations]]);
    }
    routeAnchor(article, `View ${stageTitle(mainStage)} details`, `#cycle/${cycle.sequence}/stage/${mainStage}`, "evidence-link", cycle.sequence);
    add(article, "h3", null, "Work by stage");
    renderCycleStageIndex(article, cycle);
    add(article, "p", "detail-notice", "Select a stage to view assessment and instructions, work performed, and decisions in order.");
    return section;
  }

  function validSegmentStageAttempt(value) {
    return isRecord(value) && positiveInteger(value.stage) && value.stage <= 10 && positiveInteger(value.attempt_sequence);
  }

  function segmentEntryLabel(entry) {
    if (!isRecord(entry)) return null;
    if (entry.origin === "unavailable") {
      return entry.stage_attempt === null && nonemptyString(entry.unavailable_reason)
        ? "Unavailable"
        : null;
    }
    const origin = segmentEntryOrigins[entry.origin];
    if (!origin || !validSegmentStageAttempt(entry.stage_attempt) || entry.unavailable_reason !== null) return null;
    return `Stage ${entry.stage_attempt.stage} attempt ${entry.stage_attempt.attempt_sequence} · ${origin}`;
  }

  function segmentCompletedLabel(completed) {
    if (!isRecord(completed) || !Array.isArray(completed.attempts)) return null;
    if (completed.availability === "unavailable") {
      return completed.attempts.length === 0 && nonemptyString(completed.unavailable_reason)
        ? "Unavailable"
        : null;
    }
    if (completed.availability !== "available" || completed.unavailable_reason !== null) return null;
    const attempts = [];
    let previousRecordOrder = null;
    for (const completion of completed.attempts) {
      if (!isRecord(completion) || !validSegmentStageAttempt(completion.stage_attempt) || !validReference(completion.accepted_judgment_reference)) return null;
      const recordOrder = completion.accepted_judgment_reference.record_order;
      if (!positiveInteger(recordOrder) || (previousRecordOrder !== null && previousRecordOrder >= recordOrder)) return null;
      previousRecordOrder = recordOrder;
      attempts.push(completion.stage_attempt);
    }
    if (attempts.length === 0) return "None";
    if (attempts.length === 1) return `Stage ${attempts[0].stage}`;
    const contiguous = attempts.every((attempt, index) => index === 0 || attempt.stage === attempts[index - 1].stage + 1);
    return contiguous
      ? `Stage ${attempts[0].stage}~${attempts[attempts.length - 1].stage}`
      : attempts.map((attempt) => `Stage ${attempt.stage} attempt ${attempt.attempt_sequence}`).join(", ");
  }

  function segmentBoundaryLabel(boundary) {
    if (!isRecord(boundary)) return null;
    if (boundary.kind === "unavailable") {
      return boundary.stage_attempt === null && boundary.reason === null && boundary.source_reference === null && nonemptyString(boundary.unavailable_reason)
        ? { kind: "unavailable", text: "Unavailable" }
        : null;
    }
    if (!validSegmentStageAttempt(boundary.stage_attempt) || !nonemptyString(boundary.reason) || !validReference(boundary.source_reference) || boundary.unavailable_reason !== null) return null;
    if (boundary.kind === "stage8-succeeded") {
      return boundary.stage_attempt.stage === 8
        ? { kind: boundary.kind, text: "Stage 8 succeeded · PASS" }
        : null;
    }
    const kind = segmentBoundaryKinds[boundary.kind];
    return kind
      ? { kind: boundary.kind, text: `Stage ${boundary.stage_attempt.stage} ${kind}` }
      : null;
  }

  function segmentSuccessorLabel(successor, boundary, segment) {
    if (!isRecord(successor)) return null;
    if (successor.kind === "unavailable") {
      if (successor.segment_id !== null || successor.stage_attempt !== null || !nonemptyString(successor.unavailable_reason)) return null;
      return boundary.kind === "stage8-succeeded" ? "None" : "Unavailable";
    }
    if (!segmentSuccessorKinds.has(successor.kind) || !nonemptyString(successor.segment_id) || !validSegmentStageAttempt(successor.stage_attempt) || successor.unavailable_reason !== null) return null;
    const next = state.index.segmentsById.get(successor.segment_id);
    if (!next || next.cycle !== segment.cycle) return null;
    const prefix = `Segment ${next.cycleSegmentSequence} · Stage ${successor.stage_attempt.stage}`;
    if (successor.kind === "same-stage-restart") return `${prefix} restarted with a new attempt`;
    if (successor.kind === "next-stage") return `${prefix} advanced to attempt ${successor.stage_attempt.attempt_sequence}`;
    if (successor.kind === "correction-route") return `${prefix} correction at attempt ${successor.stage_attempt.attempt_sequence}`;
    return `${prefix} continued at attempt ${successor.stage_attempt.attempt_sequence}`;
  }

  function verifiedSegmentResult(segment) {
    const physical = segment.physical;
    if (!isRecord(physical) || !isRecord(physical.input_identity) || physical.input_identity.kind !== "first-class-segment") return null;
    const result = physical.segment_result;
    if (!isRecord(result) || result.format_identifier !== "xavi.segment-result.v1") return null;
    const entry = segmentEntryLabel(result.entry);
    const completed = segmentCompletedLabel(result.completed);
    const boundary = segmentBoundaryLabel(result.boundary);
    if (entry === null || completed === null || boundary === null) return null;
    const successor = segmentSuccessorLabel(result.successor, boundary, segment);
    if (successor === null) return null;
    return result;
  }

  function occurrenceStageAttempts(occurrence) {
    const attempts = new Map();
    function observed(identity) {
      const key = `${identity.stage}:${identity.attempt_sequence}`;
      if (!attempts.has(key)) attempts.set(key, { stage: identity.stage, sequence: identity.attempt_sequence, origin: null, status: "Execution records", completed: false });
      return attempts.get(key);
    }
    for (const segment of occurrence.segments) {
      for (const stage of segment.stages || []) {
        for (const attempt of stage.attempts) observed({ stage: stage.stage, attempt_sequence: attempt.sequence });
      }
      const result = verifiedSegmentResult(segment);
      if (!result) continue;
      if (result.entry.origin !== "unavailable") {
        observed(result.entry.stage_attempt).origin = segmentEntryOrigins[result.entry.origin];
      }
      for (const completion of result.completed.attempts) {
        const attempt = observed(completion.stage_attempt);
        attempt.completed = true;
        attempt.status = "Complete";
      }
      if (result.boundary.kind !== "unavailable") {
        const attempt = observed(result.boundary.stage_attempt);
        if (!attempt.completed) attempt.status = segmentBoundaryLabel(result.boundary).text;
      }
    }
    return [...attempts.values()].filter((attempt) => attempt.stage <= 8)
      .sort((left, right) => left.stage - right.stage || left.sequence - right.sequence);
  }

  function renderOccurrenceStages(parent, occurrence) {
    const stages = [...new Set(occurrenceStageAttempts(occurrence).map((attempt) => attempt.stage))];
    if (!stages.length) {
      add(parent, "p", "summary-unavailable", "No work records by stage in this session.");
      return;
    }
    const list = add(parent, "ol", "session-stage-list");
    for (const stage of stages) {
      routeAnchor(add(list, "li"), stageTitle(stage), `#cycle/${occurrence.cycle.sequence}/stage/${stage}`, null, occurrence.cycle.sequence);
    }
  }

  function renderSessionPage(session) {
    const section = node("section", "report-view");
    section.routeHeading = focusableHeading(section, "h2", `Session ${session.sequence}`);

    renderOperationalTokens(section, session, "session");
    if (session.occurrences.length === 0) add(section, "p", "empty-state", "No job cycle linked to this session.");
    const list = add(section, "div", "session-cycle-list");
    for (const occurrence of session.occurrences) {
      const article = add(list, "article", "project-cycle-node");
      const heading = add(article, "h3");
      routeAnchor(heading, cycleLabel(occurrence.cycle), `#cycle/${occurrence.cycle.sequence}`, null, occurrence.cycle.sequence);
      renderOccurrenceStages(article, occurrence);
      renderOperationalTokens(article, occurrence, "occurrence");
    }
    return section;
  }

  function renderProjectOverviewPage(index) {
    const section = node("section", "report-view");
    section.routeHeading = focusableHeading(section, "h2", "Relationships across the project");

    const totals = add(section, "section", "project-totals");
    add(totals, "h3", null, "Totals by scope");
    renderFacts(totals, "facts", [
      ["All project sessions", index.sessions.length],
      ["All project job cycles", index.cycles.length],
    ]);
    const completed = index.cycles.some((cycle) => ["complete", "complete-with-disclosures"].includes(cycle.roadmap.report_status));
    if (!completed) add(section, "p", "empty-state", "No completed report in project history.");
    const hierarchy = add(section, "ol", "project-hierarchy");
    for (const session of index.sessions) {
      const sessionItem = add(hierarchy, "li", "project-session-node");
      const sessionHeading = add(sessionItem, "h3");
      routeAnchor(sessionHeading, `Session ${session.sequence}`, `#session/${session.sequence}`);
      const cycles = add(sessionItem, "ol");
      for (const occurrence of session.occurrences) {
        const item = add(cycles, "li");
        const article = add(item, "article", "project-cycle-node");
        const cycleHeading = add(article, "h4");
        routeAnchor(cycleHeading, cycleLabel(occurrence.cycle), `#cycle/${occurrence.cycle.sequence}`, null, occurrence.cycle.sequence);
        renderOccurrenceStages(article, occurrence);
        renderOperationalTokens(article, occurrence, "occurrence");
      }
    }
    for (const cycle of index.cycles) {
      if (cycle.occurrences.length > 0) continue;
      const item = add(hierarchy, "li", "project-session-node");
      add(item, "h3", null, "No session relationship records");
      routeAnchor(item, cycleLabel(cycle), `#cycle/${cycle.sequence}`, null, cycle.sequence);
    }
    return section;
  }

  function renderStageDetailPage(cycle, detailCycle, stageNumber) {
    const section = node("section", "report-view");
    section.routeHeading = focusableHeading(section, "h2", `${cycleLabel(cycle)} · ${stageTitle(stageNumber)}`);
    routeAnchor(section, "Return to job cycle", `#cycle/${cycle.sequence}`, "back-link", cycle.sequence);
    const detailStage = detailCycle.stages[stageNumber - 1] || { stage: stageNumber, attempts: [] };
    if (stageNumber >= 5) {
      const links = add(section, "nav", "evidence-navigation");
      links.setAttribute("aria-label", "Related work evidence");
      for (const [number, label] of [[1, "Initial request"], [5, "Implementation files"], [6, "Review findings"], [7, "Correction files"], [8, "Verification results"]]) {
        if (number !== stageNumber) routeAnchor(links, label, `#cycle/${cycle.sequence}/stage/${number}`, "evidence-link", cycle.sequence);
      }
    }
    const stages = add(section, "ol", "stage-list selected-stage-list");
    stages.append(renderStage(detailStage, cycle, detailCycle));
    return section;
  }

  function renderRouteMessage(title, message, className = "empty-state") {
    const section = node("section", "report-view");
    section.routeHeading = focusableHeading(section, "h2", title);
    add(section, "p", className, message);
    return section;
  }

  function verifyPublicationDetail(rootIndex, cycle, input) {
    const detailIndex = buildReportIndex(input);
    const fatal = detailIndex.integrityErrors.find((entry) => entry.fatal);
    if (fatal) throw new Error(`Named publication integrity error: ${fatal.message}`);
    if (detailIndex.data.project_id !== rootIndex.data.project_id) {
      throw new Error("Named publication project_id differs from the current project.");
    }
    const selection = selectTriggeringCycle(detailIndex, detailIndex.data.stage9_boundary);
    if (!selection.cycle || detailIndex.data.stage9_boundary.triggering_cycle_id !== cycle.id) {
      throw new Error("Named publication triggering_cycle_id differs from the selected cycle.");
    }
    if (selection.cycle.id !== cycle.id || selection.cycle.sequence !== cycle.sequence) {
      throw new Error("Named publication cycle ID or sequence identity differs.");
    }
    return { index: detailIndex, cycle: selection.cycle };
  }

  function loadPublicationDetail(index, cycle) {
    const publication = cycle.roadmap.stage9_publication;
    const reference = publication && publication.availability === "available" && validPublicationReference(publication.reference)
      ? publication.reference
      : null;
    if (!reference) return Promise.reject(new Error("No available named publication for this historical cycle."));
    const publicationIdValue = reference.publication_id;
    let cached = index.publicationDetailCache.get(publicationIdValue);
    if (!cached) {
      cached = { promise: null, result: null, error: null };
      cached.promise = fetch(`/publications/${encodeURIComponent(publicationIdValue)}/report.json`, {
        headers: { Accept: "application/json" },
      })
        .then((response) => {
          if (!response.ok) throw new Error(`HTTP ${response.status}`);
          return response.json();
        })
        .then((input) => {
          cached.result = verifyPublicationDetail(index, cycle, input);
          return cached.result;
        })
        .catch((cause) => {
          cached.error = cause;
          throw cause;
        });
      index.publicationDetailCache.set(publicationIdValue, cached);
    }
    if (cached.result) return Promise.resolve(cached.result);
    if (cached.error) return Promise.reject(cached.error);
    return cached.promise;
  }

  function mountRoute(section, route, focus) {
    state.routeView.replaceChildren(section);
    state.route = route;
    updateRouteCurrent(route);
    const evidence = section.querySelector('[data-evidence-focus="true"]');
    if (evidence) {
      evidence.tabIndex = -1; evidence.focus(); evidence.scrollIntoView({ block: "start" });
      state.evidenceFocus = null;
    } else if (focus) focusHeading(section.routeHeading);
  }

  function applyRoute(focus = true) {
    const route = parseRoute(window.location.hash);
    const routeToken = state.routeToken + 1;
    state.routeToken = routeToken;
    updateSidebarTokens();
    if (route.kind === "invalid") {
      mountRoute(renderRouteMessage("Invalid report route", "Unsupported report route.", "integrity-state"), route, focus);
      return;
    }
    if (route.kind === "project") {
      mountRoute(renderProjectOverviewPage(state.index), route, focus);
      return;
    }
    if (route.kind === "session") {
      const session = state.index.sessionsBySequence.get(route.sessionSequence);
      mountRoute(session
        ? renderSessionPage(session)
        : renderRouteMessage("Session route not found", `Session ${route.sessionSequence} is absent from the validated navigation index.`, "integrity-state"), route, focus);
      if (session) requestOperationalTokens([[session, "session"]]);
      return;
    }
    const cycle = state.index.cyclesBySequence.get(route.cycleSequence);
    if (!cycle) {
      mountRoute(renderRouteMessage("Job cycle route not found", `Job cycle ${route.cycleSequence} is absent from the validated navigation index.`, "integrity-state"), route, focus);
      return;
    }
    if (route.kind === "cycle") {
      mountRoute(renderCycleResultPage(cycle), route, focus);
      requestOperationalTokens([[cycle, "cycle"]]);
      return;
    }
    if (cycle === state.triggeringCycle) {
      mountRoute(renderStageDetailPage(cycle, cycle, route.stageNumber), route, focus);
      return;
    }
    const publication = cycle.roadmap.stage9_publication;
    if (!publication || publication.availability !== "available") {
      const section = renderRouteMessage(
        `${cycleLabel(cycle)} · ${stageTitle(route.stageNumber)}`,
        "No report was published at that time. Verified development and verification records appear below.",
      );
      routeAnchor(section, "Return to job cycle summary", `#cycle/${cycle.sequence}`, "back-link", cycle.sequence);
      renderCycleProgress(section, cycle, route.stageNumber);
      mountRoute(section, route, focus);
      return;
    }
    mountRoute(renderRouteMessage(
      `${cycleLabel(cycle)} · ${stageTitle(route.stageNumber)}`,
      "Loading and validating the exact named publication’s report.json.",
    ), route, focus);
    loadPublicationDetail(state.index, cycle)
      .then((detail) => {
        const expectedHash = `#cycle/${cycle.sequence}/stage/${route.stageNumber}`;
        if (state.routeToken !== routeToken || window.location.hash !== expectedHash) return;
        mountRoute(renderStageDetailPage(
          cycle,
          detail.cycle,
          route.stageNumber,
          "Report published at that time",
        ), route, true);
      })
      .catch((cause) => {
        const expectedHash = `#cycle/${cycle.sequence}/stage/${route.stageNumber}`;
        if (state.routeToken !== routeToken || window.location.hash !== expectedHash) return;
        mountRoute(renderRouteMessage(
          `${cycleLabel(cycle)} · ${stageTitle(route.stageNumber)}`,
          "Detailed records of the report from that time are unavailable.",
          "integrity-state",
        ), route, true);
      });
  }

  function renderIntegrity(index, reason) {
    root.replaceChildren();
    const section = add(root, "section", "integrity-state");
    add(section, "h1", null, "Report records unavailable");
    add(section, "p", null, "Work record relationships need verification.");
    const causes = index.integrityErrors.filter((entry) => entry.fatal).map((entry) => entry.message);
    if (causes.length === 0 && reason) causes.push(reason);
    const list = add(section, "ul");
    for (const cause of new Set(causes)) add(list, "li", null, cause);
  }

  function renderReport(input) {
    const index = buildReportIndex(input);
    if (index.integrityErrors.some((entry) => entry.fatal)) {
      renderIntegrity(index, "Required hierarchy or authority facts are invalid; a partial view was not rendered.");
      return;
    }
    const selection = selectTriggeringCycle(index, index.data.stage9_boundary);
    if (!selection.cycle) {
      renderIntegrity(index, selection.error);
      return;
    }
    root.replaceChildren();
    state = {
      index,
      triggeringCycle: selection.cycle,
      route: null,
      routeToken: 0,
      routeView: null,
      tokenViews: new Map(),
      evidenceRequests: new Map(),
    };
    if (!window.location.hash) history.replaceState(null, "", `#cycle/${selection.cycle.sequence}`);
    const grid = add(root, "div", "report-app-grid");
    grid.append(renderTopMenu(state));
    grid.append(renderSidebar(index, state));
    const content = add(grid, "div", "report-content-column");
    const header = add(content, "header", "report-header");
    add(header, "p", "report-kicker", "Ody Stage 9 project report");
    add(header, "h1", null, "Project development report");
    add(header, "p", "report-summary", "Job cycle results and overall project flow");
    state.routeView = add(content, "div", "route-view");
    window.addEventListener("hashchange", () => applyRoute(true));
    applyRoute(false);
  }

  loading.hidden = false;
  error.hidden = true;
  root.hidden = true;
  Promise.resolve()
    .then(() => fetch(dataUrl(), { headers: { Accept: "application/json" } }))
    .then((response) => {
      if (!response.ok) throw new Error(`HTTP ${response.status}`);
      return response.json();
    })
    .then((data) => {
      renderReport(data);
      loading.hidden = true;
      root.hidden = false;
      if (state && state.routeView && state.routeView.firstElementChild) {
        focusHeading(state.routeView.firstElementChild.routeHeading);
      }
    })
    .catch((cause) => {
      loading.hidden = true;
      error.textContent = "Cannot load report data. Open the report again.";
      error.hidden = false;
    });
})();
