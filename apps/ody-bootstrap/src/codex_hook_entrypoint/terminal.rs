use std::path::Path;

use ody_application::ports::project_history_store::ProjectHistoryReader;
use ody_application::services::canonical_evidence_service::CanonicalEvidenceService;
use ody_application::services::close_lifecycle_service::CloseLifecycleService;
use ody_application::services::next_operation_service::{
    NextOperationExecutionConstraint, NextOperationService,
};
use ody_domain::canonical_control::{RecoveryIntegrity, StopDecision};
use ody_domain::canonical_cycle::JudgmentKind;
use ody_domain::canonical_evidence::{CanonicalSourceKind, PersistedCycleAction};
use ody_domain::project_history::LifecycleEventKindV1;
use ody_evidence_db::{CanonicalEvidenceStoreFactory, ProjectHistoryStoreFactory};
use ody_project_system::codex_hook::{
    ActiveStopContext, CodexHookInput, CodexHookResponse, route_stop_with_outcome,
};

use crate::project_history_entrypoint::{
    TerminalBindingCompositionInput, TerminalCompositionDisposition,
    TerminalPreparationCompositionInput, persist_terminal_bound, persist_terminal_prepared,
    read_user_termination_delivery_authority, require_exact_terminal_prepared,
};

use super::{
    EntryResult, RootContext, captured_at, constrain_next_operation, open_control_read_only,
    validate_root_authority,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum StopReleaseAuthority {
    FinalClose,
}

pub(super) struct StopBoundaryOutcome {
    response: CodexHookResponse,
    release_authority: Option<StopReleaseAuthority>,
}

impl StopBoundaryOutcome {
    const fn new(
        response: CodexHookResponse,
        release_authority: Option<StopReleaseAuthority>,
    ) -> Self {
        Self { response, release_authority }
    }

    pub(super) const fn release_authority(&self) -> Option<StopReleaseAuthority> {
        self.release_authority
    }

    pub(super) fn into_response(self) -> CodexHookResponse {
        self.response
    }

    fn terminal_unresolved(reason: impl Into<String>) -> Self {
        Self::new(CodexHookResponse::Continue.with_notice(reason), None)
    }
}

pub(super) fn route_stop_boundary(
    input: &CodexHookInput,
    database: &Path,
    cycle_id: Option<&str>,
    root: Option<&RootContext<'_>>,
) -> EntryResult<CodexHookResponse> {
    Ok(route_stop_boundary_with_outcome(input, database, cycle_id, root)?.into_response())
}

pub(super) fn route_stop_after_recovery(
    input: &CodexHookInput,
    database: &Path,
    root: &RootContext<'_>,
    recovery: super::recover_returns::RecoveryInspection,
) -> EntryResult<StopBoundaryOutcome> {
    let mut outcome = route_stop_boundary_with_outcome(input, database, Some(root.cycle_id), Some(root))?;
    let mut notice = recovery.notice;
    if recovery.failed
        && matches!(outcome.response.control_response(), CodexHookResponse::Block { .. })
        && reviewed_recovery_has_no_execution(input, database, root).unwrap_or(false)
    {
        outcome = StopBoundaryOutcome::new(CodexHookResponse::Continue, None);
        notice = format!(
            "Recovery of the original execution evidence also failed after Ody's formal recovery review, and no execution is currently permitted. Report the blocked stage, error, preserved work and remaining work, then wait for the user's choice. Stop retries without new evidence and repeated explanations. Advise the user to end the job cycle unfinished with job_cycle end), repair the error in maintenance, and continue the remaining work in a new job cycle. Ending this response neither ends the job cycle, switches modes nor authorizes re-execution.\n{notice}"
        );
    }
    if !notice.is_empty() {
        outcome.response = outcome.response.with_notice(notice);
    }
    Ok(outcome)
}

fn reviewed_recovery_has_no_execution(
    input: &CodexHookInput,
    database: &Path,
    root: &RootContext<'_>,
) -> EntryResult<bool> {
    use ody_application::services::delegated_lifecycle_service::{DelegatedLifecycleService, DurableDelegatedLifecycleView};
    use ody_application::services::next_operation_service::NextOperationDisposition;
    use ody_application::services::runtime_recovery_service;
    use ody_domain::canonical_recovery::runtime::RuntimeRecoveryEvent;
    let control = open_control_read_only(database)?;
    let authority = control.recovery_authority(root.cycle_id)?;
    validate_root_authority(root, &authority)?;
    if input.observed_runtime_agent_id().is_some()
        || input.runtime_session_id() != authority.runtime_session_id()
        || !matches!(control.recover(root.cycle_id, &authority)?.decide_stop(), Ok(StopDecision::WorkRemaining { .. }))
    { return Ok(false); }
    let contract = NextOperationService::new(CanonicalEvidenceStoreFactory.open_read_only(database)?)
        .inspect(root.cycle_id)?;
    if contract.operation().is_some()
        || !matches!(contract.disposition(), NextOperationDisposition::AwaitExternalBoundary | NextOperationDisposition::Blocked)
    { return Ok(false); }
    let snapshot = CanonicalEvidenceService::new(CanonicalEvidenceStoreFactory.open_read_only(database)?)
        .read_cycle_snapshot(root.cycle_id)?;
    let records = snapshot.records();
    if records.last().is_none_or(|row| row.order().get() != contract.snapshot_head_order()
        || row.source().envelope_hash() != contract.snapshot_head_hash())
    { return Ok(false); }
    let view = DelegatedLifecycleService::project_snapshot(records, snapshot.state())?;
    let (injection_id, pre_id) = match &view {
        DurableDelegatedLifecycleView::RuntimeBound(bound) =>
            (bound.reservation().injection_record_id(), bound.pending_dispatch().pre_record_id()),
        DurableDelegatedLifecycleView::FollowupPending(pending) => match pending.pre() {
            Some(pre) => (pending.bound().reservation().injection_record_id(), pre.record_id()),
            None => return Ok(false),
        },
        _ => return Ok(false),
    };
    let owner = runtime_recovery_service::current_owner(records)?;
    let Some(pre_position) = records.iter().position(|row| row.source().record_id() == pre_id)
    else { return Ok(false); };
    Ok(records[pre_position + 1..].iter().any(|row| {
        runtime_recovery_service::decode(row).ok().flatten().is_some_and(|data| {
            matches!(data.event, RuntimeRecoveryEvent::RootReview(review)
                if review.injection_id.as_deref() == Some(injection_id)
                    && review.authority_id == owner.source().record_id())
        })
    }))
}

pub(super) fn route_stop_boundary_with_outcome(
    input: &CodexHookInput,
    database: &Path,
    cycle_id: Option<&str>,
    root: Option<&RootContext<'_>>,
) -> EntryResult<StopBoundaryOutcome> {
    let stop = input.stop().ok_or("Stop route requires its exact provider boundary")?;
    let control = open_control_read_only(database)?;
    let (context, authority) = match cycle_id {
        Some(cycle_id) => {
            let authority = match control.recovery_authority(cycle_id) {
                Ok(authority) => authority,
                Err(error) => {
                    return Ok(StopBoundaryOutcome::new(
                        CodexHookResponse::Block {
                            reason: format!(
                                "Ody Stop recovery authority is unavailable: {error:?}"
                            ),
                        },
                        None,
                    ));
                }
            };
            let active = ActiveStopContext::new(cycle_id, authority.clone())?;
            (Some(active), Some(authority))
        }
        None => (None, None),
    };
    let routed = route_stop_with_outcome(input, context.as_ref(), &control)?;
    let (selected_decision, selected_response) = (routed.decision(), routed.into_response());
    let prepare_terminal = match selected_decision {
        Some(StopDecision::WorkRemaining { .. }) => {
            if let (Some(cycle_id), Some(root)) = (cycle_id, root) {
                let constraint = (|| -> EntryResult<_> {
                    let store =
                        ody_evidence_db::CanonicalEvidenceStoreFactory.open_read_only(database)?;
                    let contract = NextOperationService::new(store).inspect(cycle_id)?;
                    Ok(constrain_next_operation(
                        contract,
                        Path::new(root.bootstrap_root),
                        database,
                    )?
                    .execution_constraint())
                })();
                match constraint {
                    Ok(Some(NextOperationExecutionConstraint::UnresolvedSubmitJudgment)) => {
                        return Ok(StopBoundaryOutcome::new(
                            CodexHookResponse::Continue.with_notice(
                                "The decision’s execution effect is unresolved. Finish the current response and inspect execution evidence. This neither ends the job cycle nor authorizes re-execution",
                            ),
                            None,
                        ));
                    }
                    Err(error) => {
                        return Ok(StopBoundaryOutcome::new(
                            CodexHookResponse::Continue.with_notice(format!(
                                "Ody Stop execution constraint inspection failed: {error}; cycle state was not changed"
                            )),
                            None,
                        ));
                    }
                    _ => {}
                }
            }
            return Ok(StopBoundaryOutcome::new(selected_response, None));
        }
        Some(StopDecision::WaitingForUser) => {
            return Ok(StopBoundaryOutcome::new(selected_response, None));
        }
        Some(StopDecision::InterruptedHandoffComplete) => {
            return Ok(StopBoundaryOutcome::new(selected_response, None));
        }
        Some(StopDecision::FinalClose) => true,
        None => {
            let ambiguous_current_root = match (cycle_id, root, authority.as_ref()) {
                (Some(cycle_id), Some(root), Some(authority)) => {
                    root.cycle_id == cycle_id
                        && validate_root_authority(root, authority).is_ok()
                        && input.runtime_session_id() == authority.runtime_session_id()
                        && input.observed_runtime_agent_id().is_none()
                        && matches!(
                            control.recover(cycle_id, authority),
                            Ok(recovered)
                                if recovered.recovery_integrity() == RecoveryIntegrity::Ambiguous
                        )
                }
                _ => false,
            };
            // Ending this response grants neither execution nor cycle release authority.
            // The explicit user-termination fallback still belongs only to the initial Stop.
            let exact_user_termination_fallback = !stop.stop_hook_active()
                && ambiguous_current_root
                && matches!((cycle_id, root), (Some(cycle_id), Some(root))
                if matches!(
                    exact_user_termination_terminal_prepared(database, cycle_id, root),
                    Ok(true)
                ));
            if !exact_user_termination_fallback {
                let response = if ambiguous_current_root {
                    CodexHookResponse::Continue.with_notice(
                        "Ody AmbiguousRecovery: automatic progress is unavailable; waiting for user recovery or termination input. Report failure evidence and remaining work. The cycle remains bound and unfinished; re-execution is not authorized.",
                    )
                } else {
                    selected_response
                };
                return Ok(StopBoundaryOutcome::new(response, None));
            }
            false
        }
    };
    if prepare_terminal {
        let preparation = match prepare_terminal_history(database, cycle_id, root) {
            Ok(disposition) => disposition,
            Err(error) => {
                return Ok(StopBoundaryOutcome::terminal_unresolved(format!(
                    "Ody terminal preparation failed: {error}; cycle release was not confirmed"
                )));
            }
        };
        if preparation == TerminalCompositionDisposition::NotTerminal {
            return Ok(StopBoundaryOutcome::terminal_unresolved(
                "Ody final Stop lacks an exact project-history terminal preparation",
            ));
        }
        if let (Some(cycle_id), Some(root)) = (cycle_id, root)
            && let Err(error) = exact_user_termination_terminal_prepared(database, cycle_id, root)
        {
            return Ok(StopBoundaryOutcome::terminal_unresolved(format!(
                "Ody user-termination terminal provenance failed: {error}"
            )));
        }
    }
    let Some(cycle_id) = cycle_id else {
        return Ok(StopBoundaryOutcome::terminal_unresolved(
            "Ody final Stop lacks a bound logical cycle",
        ));
    };
    let Some(root) = root else {
        return Ok(StopBoundaryOutcome::terminal_unresolved(
            "Ody final Stop lacks project-history composition authority",
        ));
    };
    match bind_terminal_history(input, database, cycle_id, root) {
        Ok(
            TerminalCompositionDisposition::Appended
            | TerminalCompositionDisposition::AlreadyPresent,
        ) => {
            let response =
                if prepare_terminal { selected_response } else { CodexHookResponse::Continue };
            Ok(StopBoundaryOutcome::new(response, Some(StopReleaseAuthority::FinalClose)))
        }
        Ok(TerminalCompositionDisposition::NotTerminal) => {
            Ok(StopBoundaryOutcome::terminal_unresolved(
                "Ody final Stop lacks an exact project-history terminal binding",
            ))
        }
        Err(error) => Ok(StopBoundaryOutcome::terminal_unresolved(format!(
            "Ody terminal binding failed: {error}"
        ))),
    }
}

pub(super) fn bind_terminal_history(
    input: &CodexHookInput,
    database: &Path,
    cycle_id: &str,
    root: &RootContext<'_>,
) -> EntryResult<TerminalCompositionDisposition> {
    let stop = input.stop().ok_or("terminal binding requires its exact Stop boundary")?;
    let stop_captured_at = captured_at();
    persist_terminal_bound(&TerminalBindingCompositionInput {
        bootstrap_root: root.bootstrap_root,
        project_root: root.project_root,
        canonical_database: database,
        root_logical_agent_id: root.logical_id,
        logical_cycle_id: cycle_id,
        captured_at: &stop_captured_at,
        runtime_session_id: stop.session_id(),
        runtime_turn_id: stop.turn_id(),
        stop_hook_active: stop.stop_hook_active(),
    })
}

pub(super) fn exact_user_termination_terminal_prepared(
    database: &Path,
    cycle_id: &str,
    root: &RootContext<'_>,
) -> EntryResult<bool> {
    let canonical = CanonicalEvidenceService::new(
        CanonicalEvidenceStoreFactory::new().open_read_only(database)?,
    );
    let records = canonical.read_cycle(cycle_id)?;
    let final_close = records.last().ok_or("user termination check lacks FinalClose")?;
    if !matches!(
        final_close.action(),
        Some(PersistedCycleAction::Judgment(action))
            if action.kind() == JudgmentKind::UserTerminated
    ) {
        return Ok(false);
    }
    if final_close.source().kind() != CanonicalSourceKind::FinalClose {
        return Err("user termination check requires the exact typed FinalClose".into());
    }

    CloseLifecycleService::new(CanonicalEvidenceStoreFactory::new().open_read_only(database)?)
        .validate_exact_user_termination_final_close(cycle_id)?;
    let preparation = TerminalPreparationCompositionInput {
        bootstrap_root: root.bootstrap_root,
        project_root: root.project_root,
        canonical_database: database,
        root_logical_agent_id: root.logical_id,
        logical_cycle_id: cycle_id,
    };
    require_exact_terminal_prepared(&preparation)?;

    let history_path = Path::new(root.bootstrap_root).join(".xavi/bootstrap_history.sqlite3");
    let history = ProjectHistoryStoreFactory::new().open_read_only(&history_path)?;
    let project_ids = history.read_project_ids()?;
    let [project_id] = project_ids.as_slice() else {
        return Err("user termination check requires exactly one stored project".into());
    };
    let lifecycle = history.read_lifecycle(project_id)?;
    let mut prepared_events = lifecycle.events().iter().filter(|event| {
        event.kind() == LifecycleEventKindV1::LogicalCycleTerminalPrepared
            && event.logical_cycle_id() == Some(cycle_id)
    });
    let prepared_event =
        prepared_events.next().ok_or("user termination check lacks its exact kind 7 event")?;
    if prepared_events.next().is_some()
        || !terminal_preparation_provenance_matches(
            final_close.source().captured_at(),
            final_close.source().runtime().runtime_session_ref().value(),
            final_close.source().runtime().runtime_turn_ref().value(),
            prepared_event.captured_at(),
            prepared_event.runtime_session_id(),
            prepared_event.runtime_turn_id(),
        )
    {
        return Err("user termination kind 7 provenance differs from canonical FinalClose".into());
    }
    Ok(true)
}

pub(super) fn terminal_preparation_provenance_matches(
    final_close_captured_at: &str,
    final_close_runtime_session: Option<&str>,
    final_close_runtime_turn: Option<&str>,
    prepared_captured_at: &str,
    prepared_runtime_session: &str,
    prepared_runtime_turn: &str,
) -> bool {
    matches!(
        (final_close_runtime_session, final_close_runtime_turn),
        (Some(session), Some(turn))
            if final_close_captured_at == prepared_captured_at
                && session == prepared_runtime_session
                && turn == prepared_runtime_turn
    )
}

pub(super) fn prepare_terminal_history(
    database: &Path,
    cycle_id: Option<&str>,
    root: Option<&RootContext<'_>>,
) -> EntryResult<TerminalCompositionDisposition> {
    let (Some(cycle_id), Some(root)) = (cycle_id, root) else {
        return Ok(TerminalCompositionDisposition::NotTerminal);
    };
    let records = CanonicalEvidenceService::new(
        CanonicalEvidenceStoreFactory::new().open_read_only(database)?,
    ).read_cycle(cycle_id)?;
    if let Some(disposition) = super::termination::reconcile_stored_user_termination_history(database, root, &records)? {
        return Ok(disposition);
    }
    let input = TerminalPreparationCompositionInput {
        bootstrap_root: root.bootstrap_root,
        project_root: root.project_root,
        canonical_database: database,
        root_logical_agent_id: root.logical_id,
        logical_cycle_id: cycle_id,
    };
    if read_user_termination_delivery_authority(&input)?.is_some() {
        return Ok(TerminalCompositionDisposition::AlreadyPresent);
    }
    persist_terminal_prepared(&input)
}
