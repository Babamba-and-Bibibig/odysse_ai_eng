//! Stop composition for reviewed Ody failures. No user wait is terminated without its review.
use super::*;
use crate::operational_failure_entrypoint::{diagnostic, observe};
use failure::{FailureEffect, FailurePoint};
use ody_application::services::{
    close_lifecycle_service::CloseLifecycleService, operational_failure_service as failure,
};
use ody_domain::canonical_close::{
    FailureDocumentOutcome, FailureExecutionState, FailureTerminationEvidenceV2,
};
use ody_domain::canonical_evidence::CycleStateFingerprint;

pub(super) fn route(
    input: &CodexHookInput,
    database: &Path,
    root: &RootContext<'_>,
    snapshot: &ody_application::services::canonical_evidence_service::CanonicalCycleSnapshot,
) -> EntryResult<Option<terminal::StopBoundaryOutcome>> {
    if snapshot.state().is_terminal()
        || matches!(snapshot.state().view(), CycleStateView::InterruptHandoffPending(_))
        || failure::latest(snapshot.records()).is_none()
    {
        return Ok(None);
    }
    // Preserve the existing recovery of the original worker's return before inspecting close.
    // This observes/records an existing result; it does not dispatch or retry work.
    let recovery_notice =
        if snapshot.state().attempt().is_some_and(|a| (4..=9).contains(&a.stage().number()))
            && input.observed_runtime_agent_id().is_none()
            && root_formal_turn_status_in_records(input, snapshot.records())
                == RootFormalTurnStatus::Current
        {
            match recover_returns::inspect(database, root, true) {
                Ok(recovery) if !recovery.recovery_failure_basis.is_some() => recovery.notice,
                result => {
                    let error = match result {
                        Ok(recovery) => recovery.notice,
                        Err(error) => error.to_string(),
                    };
                    diagnostic(
                        Path::new(root.bootstrap_root),
                        database,
                        root.cycle_id,
                        FailurePoint::StopInspection,
                        "original-return-inspection",
                        &Sha256Digest::of_payload(input.raw()).to_string(),
                        &error,
                        FailureEffect::Unknown,
                    )
                }
            }
        } else {
            String::new()
        };
    let result = close(input, database, root, snapshot);
    match result {
        Ok(outcome) => {
            let release = outcome.release_authority();
            Ok(Some(if recovery_notice.is_empty() {
                outcome
            } else {
                terminal::StopBoundaryOutcome::new(
                    project_documents::preserve_notice(outcome.into_response(), recovery_notice),
                    release,
                )
            }))
        }
        Err(error) => {
            let notice = diagnostic(
                Path::new(root.bootstrap_root),
                database,
                root.cycle_id,
                FailurePoint::CanonicalClose,
                "operational-failure-stop",
                &Sha256Digest::of_payload(input.raw()).to_string(),
                &error.to_string(),
                FailureEffect::Unknown,
            );
            let mut outcome = super::operational_exit::after_failed_stop(
                root, input, snapshot, "operational-failure-close", &error.to_string(),
            );
            outcome.append_notice(notice);
            Ok(Some(outcome))
        }
    }
}
fn close(
    input: &CodexHookInput,
    database: &Path,
    root: &RootContext<'_>,
    initial: &ody_application::services::canonical_evidence_service::CanonicalCycleSnapshot,
) -> EntryResult<terminal::StopBoundaryOutcome> {
    let no_close = |reason: String| {
        terminal::StopBoundaryOutcome::new(CodexHookResponse::Block { reason }, None)
    };
    let stop = input.stop().ok_or("operational failure requires actual Stop")?;
    let store = BashAdmissionStore::new(root.bootstrap_root, root.cycle_id)?;
    let guard = match store.try_cycle_control_lock() {
        Ok(guard) => guard,
        Err(ody_project_system::codex_hook::BashAdmissionError::ControlBusy) =>
            return Ok(no_close("A control operation currently running holds the lock. Waiting for the existing operation to return.".into())),
        Err(error) => return Err(error.into()),
    };
    let snapshot =
        ody_evidence_db::CanonicalEvidenceStoreFactory.load_snapshot(database, root.cycle_id)?;
    if snapshot.records().last().map(|r| r.source().envelope_hash())
        != initial.records().last().map(|r| r.source().envelope_hash())
    {
        return Ok(no_close(
            "The head changed during failure-termination review. Reviewing the latest evidence again.".into(),
        ));
    }
    let records = snapshot.records();
    let authority = ControlBoundaryService::recovery_authority_from_snapshot(records)?;
    validate_root_authority(root, &authority)?;
    if input.observed_runtime_agent_id().is_some()
        || root_formal_turn_status_in_records(input, records) != RootFormalTurnStatus::Current
        || input.runtime_session_id() != authority.runtime_session_id()
    {
        return Ok(no_close("Failure termination is bound only to the actual Stop of the current formal root.".into()));
    }
    let (review, data) = match failure::current(records, snapshot.state()) {
        Ok(Some(value)) => value,
        Ok(None) => return Ok(no_close("There is no current Ody failure review.".into())),
        Err(reason) => return Ok(no_close(reason)),
    };
    if let Some(reason) =
        ControlBoundaryService::operational_failure_pending_boundary(records, snapshot.state())?
    {
        return Ok(no_close(reason.into()));
    }
    let suffix = resolve_effect_control_suffix(records, snapshot.state())?;
    let heads = records[suffix.semantic_position()..]
        .iter()
        .map(|r| (r.order().get(), r.source().envelope_hash()))
        .collect::<Vec<_>>();
    let facts = store.unresolved_facts_at_heads_except(&heads, None)?;
    if facts.iter().any(|f| f.state != FailureExecutionState::Unknown) {
        return Ok(no_close("Actual execution or approval waits remain. The original execution results are preserved; no termination, cancellation, or reexecution is performed.".into()));
    }
    let documents = match project_documents::prepare_operational_failure(
        root,
        records,
        input,
        &data.reason,
    ) {
        Ok((Some(reason), _)) => return Ok(no_close(reason)),
        Ok((None, outcome)) => outcome,
        Err(error) => {
            // The actual closeout error is independent of the original failure and remains referenced.
            match observe(Path::new(root.bootstrap_root), &snapshot, FailurePoint::DocumentCloseout,
                "project-documents-closeout", &review.source().record_id(), &error.to_string(), FailureEffect::Unknown) {
                Ok((observation_id, observation_sha256)) => FailureDocumentOutcome::Unavailable { observation_id, observation_sha256 },
                Err(record_error) => return Ok(super::operational_exit::after_failed_stop(
                    root, input, &snapshot, "document-closeout-observation",
                    &format!("Original failure: {}. Document closeout failed: {error}. Saving the closeout-failure observation failed: {record_error}", data.reason),
                )),
            }
        }
    };
    let summary = format!(
        "Ody job cycle failed / Stage {} execution incomplete. {}\nRemaining work: {}\nDocument closeout: {:?}. The original execution and FAIL/UNRUN were preserved.",
        data.observation.stage, data.reason, data.unfinished, documents
    );
    let attempt = snapshot.state().attempt().ok_or("failure attempt absent")?;
    let evidence = FailureTerminationEvidenceV2 {
        cycle_id: root.cycle_id.into(),
        stage: attempt.stage().number(),
        attempt: attempt.sequence().get(),
        state_sha256: CycleStateFingerprint::of(snapshot.state()).digest().to_string(),
        reviewed: records.iter().map(|r| r.source().record_id().into()).collect(),
        review_id: review.source().record_id().into(),
        review_sha256: review.source().envelope_hash().to_string(),
        exact_stop: input.raw().to_vec(),
        admissions: facts,
        documents,
        reason: data.reason,
        summary: summary.clone(),
    };
    evidence.validate()?;
    let hash = Sha256Digest::of_payload(input.raw());
    let source = CanonicalSourceEnvelope::new(
        CanonicalSourceInput {
            record_id: format!("{}-codex-failure-termination-{hash}", root.cycle_id),
            cycle_id: root.cycle_id.into(),
            source_ref: format!("{}:codex-failure-termination:{hash}", root.cycle_id),
            stage: attempt.stage(),
            role: CanonicalRole::Orchestra,
            kind: CanonicalSourceKind::FinalClose,
            captured_at: captured_at(),
            runtime: RuntimeProvenance::new(
                known("runtime_session_ref", stop.session_id())?,
                known("runtime_turn_ref", stop.turn_id())?,
                known("logical_agent_id", root.logical_id)?,
                ProvenanceRef::NotApplicable,
                ProvenanceRef::NotApplicable,
            ),
            related_source_record_ids: evidence.reviewed.clone(),
        },
        evidence.encode(),
    )?;
    CloseLifecycleService::new(
        ody_evidence_db::CanonicalEvidenceStoreFactory.open_existing(database)?,
    )
    .final_close_failed(snapshot.state(), records.len() as u64, source)?;
    drop(guard);
    // Reconcile the saved anchor. A later History failure must not append another close.
    match terminal::route_stop_boundary_with_outcome(
        input,
        database,
        Some(root.cycle_id),
        Some(root),
    ) {
        Ok(outcome) => {
            let release = outcome.release_authority();
            if release.is_none() {
                // Keep the exact reconciliation diagnostic; a saved close is not a saved History.
                let response = outcome.into_response();
                let error = match &response {
                    CodexHookResponse::WithNotice { notice: Some(notice), .. } => notice.clone(),
                    _ => format!(
                        "terminal reconciliation has no release authority: {:?}",
                        response.control_response()
                    ),
                };
                let notice = diagnostic(
                    Path::new(root.bootstrap_root),
                    database,
                    root.cycle_id,
                    FailurePoint::TerminalHistory,
                    "terminal-history",
                    &hash.to_string(),
                    &error,
                    FailureEffect::Committed,
                );
                return Ok(terminal::StopBoundaryOutcome::new(
                    project_documents::preserve_notice(response, format!("{summary}\n{notice}")),
                    None,
                ));
            }
            Ok(terminal::StopBoundaryOutcome::new(
                outcome.into_response().with_notice(summary),
                release,
            ))
        }
        Err(error) => Ok(terminal::StopBoundaryOutcome::new(
            CodexHookResponse::Continue.with_notice(format!(
                "{summary}\n{}",
                diagnostic(
                    Path::new(root.bootstrap_root),
                    database,
                    root.cycle_id,
                    FailurePoint::TerminalHistory,
                    "terminal-history",
                    &hash.to_string(),
                    &error.to_string(),
                    FailureEffect::Committed
                )
            )),
            None,
        )),
    }
}
