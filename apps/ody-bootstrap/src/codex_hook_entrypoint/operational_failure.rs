//! A confirmed Ody progress failure revokes execution before optional aftercare.
use super::*;
use ody_application::services::operational_failure_service as failure;

pub(super) fn route(
    input: &CodexHookInput,
    _database: &Path,
    root: &RootContext<'_>,
    snapshot: &ody_application::services::canonical_evidence_service::CanonicalCycleSnapshot,
) -> EntryResult<Option<terminal::StopBoundaryOutcome>> {
    if snapshot.state().is_terminal()
        || matches!(snapshot.state().view(), CycleStateView::InterruptHandoffPending(_))
        || input.observed_runtime_agent_id().is_some()
    { return Ok(None); }
    let Some((review, data)) = failure::current_for_termination(snapshot.records(), snapshot.state())? else {
        return Ok(None);
    };
    let authority = ControlBoundaryService::recovery_authority_from_snapshot(snapshot.records())?;
    validate_root_authority(root, &authority)?;
    if input.runtime_session_id() != authority.runtime_session_id()
        || root_formal_turn_status_in_records(input, snapshot.records()) != RootFormalTurnStatus::Current
    { return Ok(None); }
    let manager = ProjectCodexHookManager::new(root.bootstrap_root)?;
    let target = manager.resolve_dispatch_target()?;
    let association = manager.operational_exit_association(target.installation_id())?;
    if !matches!(&association, ProjectHookAssociation::Bound(cycle) if cycle == root.cycle_id) {
        return Ok(None);
    }
    let saved = manager.end_operational_failure(target.installation_id(), &association,
        &Sha256Digest::of_payload(input.raw()).to_string(), &data.reason,
        serde_json::json!({"classification":"ody_progress_impossible",
            "review_id":review.source().record_id(), "review_sha256":review.source().envelope_hash().to_string(),
            "head":snapshot.records().last().map(|r| r.source().record_id()),
            "original_stage":data.observation.stage, "unfinished":data.unfinished,
            "execution_cancellation":"unconfirmed", "history_completion":"not_performed",
            "documents":"unfinished"}));
    let notice = match saved {
        Ok(receipt) => format!("The job cycle was terminated due to an Ody failure: {}. Remaining work: {}. Shared termination record saved; association cleanup: {}. External program cancellation is unconfirmed. Document, DB and History processing is not required as a termination prerequisite.",
            data.reason, data.unfinished, receipt.cleanup_error.as_deref().unwrap_or("complete")),
        Err(error) => format!("The current control path was stopped due to an Ody failure: {}. Shared termination recording failed: {error}. Termination enforcement in other processes and after restart, and external cancellation, are unconfirmed. Remaining work: {}.", data.reason, data.unfinished),
    };
    let response = if input.stop().is_some() { CodexHookResponse::FinalizeRootStop { reason:notice } }
        else if input.is_pre_tool_use() { CodexHookResponse::DenyPreTool { reason:notice } }
        else if input.event_name() == "PermissionRequest" { CodexHookResponse::DenyPermission { message:notice } }
        else { CodexHookResponse::Continue.with_notice_kind(CodexHookNoticeKind::Error, notice) };
    Ok(Some(terminal::StopBoundaryOutcome::new(response, None)))
}
