//! Root interpretation of new user inputs, separate from the immutable verification plan.
//! This records a judgment, never infers meaning from prompt text or grants a new attempt.

use super::*;
use crate::services::{
    canonical_evidence_service::CanonicalEvidenceService,
    control_boundary_service::root_turn_recovery::latest_root,
};
use ody_domain::canonical_cycle::CycleState;
use ody_domain::canonical_evidence::{
    CanonicalSourceEnvelope, CanonicalSourceInput, CycleStateFingerprint, PersistedControlKind,
};

const SCHEMA: &str = "ody.verification-input-review.v1";

#[cfg(test)]
thread_local! { static OWNER_ENCODINGS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) }; }

#[cfg(test)]
pub(super) fn take_owner_encodings() -> usize {
    OWNER_ENCODINGS.with(|c| c.replace(0))
}

/// Exact fact notification; it never contains a replacement command or work instruction.
pub fn notice_message(record_id: &str) -> String {
    format!(
        "Ody input review recorded: {record_id}. Read the current verification review-inputs state for your original assignment. Continue only its still-unreserved checks when reviewed unchanged; on change-required preserve observations and return for plan revision. This notice does not change the instruction, attempt, execution rights, or completed results."
    )
}

/// A matching stored judgment is required even for this narrow informational message.
pub fn notice_record<'a>(
    records: &'a [StoredCanonicalSource],
    message: &str,
) -> Option<&'a StoredCanonicalSource> {
    records.iter().rev().find(|r| is_record(r) && notice_message(r.source().record_id()) == message)
}

/// The message is tied to the original instruction, including on delayed Post observations.
pub fn notice_injection(record: &StoredCanonicalSource) -> Result<String> {
    Ok(decode(record)?.injection.record_id)
}

fn return_of(record: &StoredCanonicalSource, injection_record_id: &str) -> bool {
    followup::is_return(record)
        && record.source().related_source_record_ids().first().map(String::as_str)
            == Some(injection_record_id)
}

/// An original return closes this fact-notice route even while a formal followup is running.
/// A delayed Post still records delivery; it never starts another execution.
pub fn original_returned(injection_record_id: &str, records: &[StoredCanonicalSource]) -> bool {
    records.iter().any(|r| return_of(r, injection_record_id))
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
enum Decision {
    ContinueUnchanged,
    ChangeRequired,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Request {
    through: String,
    decision: Decision,
    reason: String,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Review {
    schema: String,
    injection: SourceRef,
    root: SourceRef,
    inputs: Vec<SourceRef>,
    decision: Decision,
    reason: String,
}

/// A separate typed control preserves every historical execution receipt and wire tag.
pub fn is_record(record: &StoredCanonicalSource) -> bool {
    matches!(record.action(), Some(PersistedCycleAction::Control(a))
        if a.kind() == PersistedControlKind::VerificationInputReview)
}

fn decode(record: &StoredCanonicalSource) -> Result<Review> {
    require(is_record(record), "not an input impact review")?;
    let data: Review =
        serde_json::from_slice(record.source().payload()).map_err(|e| e.to_string())?;
    require(data.schema == SCHEMA, "unknown input impact review schema")?;
    Ok(data)
}

fn inputs<'a>(
    injection: &CompleteDelegatedInjection,
    context: &ValidationContext<'a>,
) -> Result<Vec<&'a StoredCanonicalSource>> {
    let work = context.plan(injection)?.ok_or("managed plan absent")?;
    let cutoff = work.binding.as_ref().ok_or("plan cutoff absent")?.cutoff.order;
    Ok(context.records()
        .iter()
        .filter(|r| {
            r.order().get() > cutoff && r.source().kind() == CanonicalSourceKind::UserBoundary
        })
        .collect())
}

fn owner<'a>(
    injection: &CompleteDelegatedInjection,
    context: &ValidationContext<'a>,
) -> Result<&'a StoredCanonicalSource> {
    if let Some(owner) = context.cached_instruction_owner(injection) {
        return Ok(owner);
    }
    #[cfg(test)]
    OWNER_ENCODINGS.with(|c| c.set(c.get() + 1));
    let encoded = injection.encode();
    let owner = context.records()
        .iter()
        .rev()
        .find(|r| {
            r.source().kind() == CanonicalSourceKind::InjectionBundle
                && r.source().payload() == encoded
        })
        .ok_or("instruction absent")?;
    // Cache only the actual stored instruction after the exact-byte ownership match.
    context.instruction(owner).map_err(|error| error.to_string())?;
    Ok(owner)
}

/// One immutable-prefix analysis shared by all facts in a view or start decision.
/// Exact SourceRefs remain authoritative; no hash-only or cross-snapshot cache is added.
struct Assessment<'a> {
    owner: &'a StoredCanonicalSource,
    inputs: Vec<&'a StoredCanonicalSource>,
    pending: Vec<&'a StoredCanonicalSource>,
    changed: bool,
    returned: bool,
    last_review_record_id: Option<&'a str>,
}

impl<'a> Assessment<'a> {
    fn read(
        injection: &CompleteDelegatedInjection,
        records: &'a [StoredCanonicalSource],
    ) -> Result<Self> {
        let context = ValidationContext::new(records);
        let owner = owner(injection, &context)?;
        let owner_ref = SourceRef::of(owner);
        let inputs = inputs(injection, &context)?;
        let mut reviewed = Vec::new();
        let mut changed = false;
        let mut returned = false;
        let mut last_review_record_id = None;
        for record in records {
            if is_record(record) {
                let data = decode(record)?;
                if data.injection == owner_ref {
                    reviewed.extend(data.inputs);
                    changed |= data.decision == Decision::ChangeRequired;
                    last_review_record_id = Some(record.source().record_id());
                }
            }
            returned |= return_of(record, owner.source().record_id());
        }
        let pending =
            inputs.iter().copied().filter(|row| !reviewed.contains(&SourceRef::of(row))).collect();
        Ok(Self { owner, inputs, pending, changed, returned, last_review_record_id })
    }

    fn require_reviewed(&self) -> Result<()> {
        require(
            self.pending.is_empty(),
            "awaiting-input-review: current root must record the new input's impact before continuing this assignment",
        )
    }

    fn require_unchanged(&self) -> Result<()> {
        require(!self.returned, "assignment already returned; a review does not restart it")?;
        require(
            !self.changed,
            "user input changes the verification task; preserve results and use the formal return/revision path",
        )?;
        self.require_reviewed()
    }
}

fn pending<'a>(
    injection: &CompleteDelegatedInjection,
    records: &'a [StoredCanonicalSource],
) -> Result<Vec<&'a StoredCanonicalSource>> {
    Ok(Assessment::read(injection, records)?.pending)
}

/// Returns only the new exact input bodies that still require the root's interpretation.
pub fn view(
    injection: &CompleteDelegatedInjection,
    records: &[StoredCanonicalSource],
) -> Result<Value> {
    let assessment = Assessment::read(injection, records)?;
    let owner = assessment.owner;
    let pending = &assessment.pending;
    let changed = assessment.changed;
    let closed = assessment.returned;
    Ok(json!({"state":if !pending.is_empty() {"awaiting-input-review"}
        else if changed {"change-required"} else {"reviewed"},
        "change_required":changed,
        "assignment_returned":closed,
        "last_review_record_id":assessment.last_review_record_id,
        "injection_record_id":owner.source().record_id(),
        "pending":pending.iter().map(|r| json!({"source":SourceRef::of(r),
            "original_input":String::from_utf8_lossy(r.source().payload())})).collect::<Vec<_>>(),
        "instruction":"The current root reads these inputs and uses verification review-inputs with input-json {through: last input record_id, decision: continue-unchanged or change-required, reason: explicit impact judgment}. Awaiting review is not a product failure, final return, new attempt, or permission to rerun completed checks. Await the root's stored-review notice without polling. Only when reviewed unchanged and assignment_returned is false may the original unreserved check continue. On change-required preserve observations and return for plan revision. After an actual return, review serves judgment only and cannot restart the assignment."}))
}

/// No new execution may consume an unreviewed, changed, or already returned instruction.
pub fn require_unchanged(
    injection: &CompleteDelegatedInjection,
    records: &[StoredCanonicalSource],
) -> Result<()> {
    Assessment::read(injection, records)?.require_unchanged()
}

/// A changed task still preserves the actual old-task results for formal revision.
pub fn changed(
    injection: &CompleteDelegatedInjection,
    records: &[StoredCanonicalSource],
) -> Result<bool> {
    Ok(Assessment::read(injection, records)?.changed)
}

/// Sealing observations does not authorize another product execution.
pub fn require_reviewed(
    injection: &CompleteDelegatedInjection,
    records: &[StoredCanonicalSource],
) -> Result<()> {
    Assessment::read(injection, records)?.require_reviewed()
}

/// Extend the live projection only; the saved instruction and original review remain immutable.
pub(super) fn apply(
    injection: &CompleteDelegatedInjection,
    records: &[StoredCanonicalSource],
    work: &mut Work,
) -> Result<()> {
    let assessment = Assessment::read(injection, records)?;
    assessment.require_unchanged()?;
    let reviewed = assessment.inputs;
    for check in &mut work.checks {
        if let Action::Adopt { source } = &check.action {
            for row in &reviewed {
                if row.order().get() > source.order
                    && !check.reviewed_changes.iter().any(|id| id == row.source().record_id())
                {
                    check.reviewed_changes.push(row.source().record_id().into());
                }
            }
        }
    }
    Ok(())
}

/// Validate identity and interpretation coverage against its original canonical prefix.
pub fn validate_record(
    record: &StoredCanonicalSource,
    prior: &[StoredCanonicalSource],
) -> Result<()> {
    let data = decode(record)?;
    let owner = source(prior, &data.injection)?;
    let injection =
        CompleteDelegatedInjection::decode(owner.source().payload()).map_err(|e| e.to_string())?;
    require(
        is_managed(injection.stage_work_input())
            && owner.source().kind() == CanonicalSourceKind::InjectionBundle,
        "input review requires a managed instruction",
    )?;
    let root = latest_root(prior).ok_or("current root absent")?;
    let head = prior.last().ok_or("review prefix absent")?;
    let s = record.source();
    require(
        data.root == SourceRef::of(root)
            && s.runtime() == root.source().runtime()
            && s.role() == CanonicalRole::Orchestra
            && s.kind() == CanonicalSourceKind::RuntimeBoundary
            && s.stage() == CanonicalStage::Verification
            && s.cycle_id() == injection.cycle_id()
            && record.before_state() == injection.state_fingerprint()
            && record.after_state() == record.before_state()
            && head.after_state() == record.before_state()
            && prior
                .iter()
                .rev()
                .find(|r| r.source().kind() == CanonicalSourceKind::InjectionBundle)
                .is_some_and(|r| r.source().record_id() == owner.source().record_id()),
        "input review is not from the current root for the current assignment",
    )?;
    require(
        nonblank(&data.reason) && !data.inputs.is_empty(),
        "input review needs exact inputs and a reason",
    )?;
    let through = source(prior, data.inputs.last().unwrap())?.order();
    let expected: Vec<_> = pending(&injection, prior)?
        .into_iter()
        .filter(|r| r.order() <= through)
        .map(SourceRef::of)
        .collect();
    require(
        data.inputs == expected,
        "input review skipped, duplicated or changed an unreviewed input",
    )?;
    let id = format!("verification-input-review-{}", s.payload_hash());
    let mut related = vec![data.injection.record_id, data.root.record_id];
    for input in data.inputs {
        if !related.contains(&input.record_id) {
            related.push(input.record_id);
        }
    }
    require(
        s.record_id() == id
            && s.source_ref() == format!("root-input-review:{id}")
            && s.related_source_record_ids() == related,
        "input review identity or lineage differs",
    )
}

/// Writes a root judgment through the ordinary append/validation/CAS path.
pub fn append(
    service: &CanonicalEvidenceService,
    records: &[StoredCanonicalSource],
    state: CycleState,
    injection: &CompleteDelegatedInjection,
    request: &str,
    captured_at: &str,
) -> Result<String> {
    let request: Request = serde_json::from_str(request).map_err(|e| e.to_string())?;
    let assessment = Assessment::read(injection, records)?;
    let root = latest_root(records).ok_or("current root absent")?;
    let owner = assessment.owner;
    require(
        CycleStateFingerprint::of(state) == injection.state_fingerprint()
            && records.last().is_some_and(|r| r.after_state() == injection.state_fingerprint())
            && records
                .iter()
                .rev()
                .find(|r| r.source().kind() == CanonicalSourceKind::InjectionBundle)
                .is_some_and(|r| r.source().record_id() == owner.source().record_id()),
        "input review is not for the current assignment",
    )?;
    let pending = assessment.pending;
    let through = if let Some(row) =
        pending.iter().find(|r| r.source().record_id() == request.through)
    {
        row.order()
    } else {
        // A lost response may replay the exact stored judgment, never rewrite it or
        // claim that later inputs have also been reviewed.
        for record in records.iter().rev().filter(|r| is_record(r)) {
            let data = decode(record)?;
            if data.injection == SourceRef::of(owner)
                && data.root == SourceRef::of(root)
                && data.inputs.last().is_some_and(|r| r.record_id == request.through)
                && data.decision == request.decision
                && data.reason == request.reason
            {
                return Ok(record.source().record_id().into());
            }
        }
        return Err(
            "review through must name a pending input or an exact same-root review replay".into()
        );
    };
    let data = Review {
        schema: SCHEMA.into(),
        injection: SourceRef::of(owner),
        root: SourceRef::of(root),
        inputs: pending.into_iter().filter(|r| r.order() <= through).map(SourceRef::of).collect(),
        decision: request.decision,
        reason: request.reason,
    };
    let payload = serde_json::to_vec(&data).map_err(|e| e.to_string())?;
    let id = format!(
        "verification-input-review-{}",
        ody_domain::canonical_evidence::Sha256Digest::of_payload(&payload)
    );
    let mut related = vec![data.injection.record_id.clone(), data.root.record_id.clone()];
    for input in &data.inputs {
        if !related.contains(&input.record_id) {
            related.push(input.record_id.clone());
        }
    }
    let source = CanonicalSourceEnvelope::new(
        CanonicalSourceInput {
            record_id: id.clone(),
            cycle_id: injection.cycle_id().into(),
            source_ref: format!("root-input-review:{id}"),
            stage: CanonicalStage::Verification,
            role: CanonicalRole::Orchestra,
            kind: CanonicalSourceKind::RuntimeBoundary,
            captured_at: captured_at.into(),
            runtime: root.source().runtime().clone(),
            related_source_record_ids: related,
        },
        payload,
    )
    .map_err(|e| e.to_string())?;
    let projection = crate::services::code_change_evidence::projection(source.payload());
    let order = records.last().ok_or("empty review prefix")?.order().get();
    let candidate = StoredCanonicalSource::new(
        std::num::NonZeroU64::new(order + 1).ok_or("order overflow")?,
        source.clone(),
        CycleStateFingerprint::of(state),
        CycleStateFingerprint::of(state),
        Some(
            PersistedCycleAction::control(
                state,
                PersistedControlKind::VerificationInputReview,
                projection.clone(),
            )
            .map_err(|e| e.to_string())?,
        ),
    );
    validate_record(&candidate, records)?;
    service
        .append_control_action(
            state,
            order,
            source,
            PersistedControlKind::VerificationInputReview,
            projection,
        )
        .map_err(|e| e.to_string())?;
    Ok(id)
}
