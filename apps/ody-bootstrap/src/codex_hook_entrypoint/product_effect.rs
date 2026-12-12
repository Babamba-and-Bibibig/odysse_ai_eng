//! Composition of provider effect recognition with the current canonical actor and stage.

use super::*;
use ody_application::services::canonical_evidence_service::CanonicalCycleSnapshot;
use ody_application::services::control_boundary_service::{
    ProductEffect, ProductEffectActor, product_effect_gate, verification_evidence_files,
    verification_runtime_directories,
};
use ody_project_system::codex_hook::product_effect::ProductEffectObservation;

/// Case recording and user communication do not execute project work or replay delegation.
/// Keep them usable by the durable current root even when a delegated record is invalid.
pub(super) fn root_case_or_dialogue(
    input: &CodexHookInput,
    bootstrap_root: &Path,
    project_root: &Path,
    cycle_id: &str,
) -> EntryResult<Option<CodexHookResponse>> {
    if !input.is_pre_tool_use() {
        return Ok(None);
    }
    let dialogue = input.tool_activity().is_some_and(|tool| {
        matches!(tool.tool_name,
            "request_user_input" | "request_user_input_async" | "clock.sleep" | "clocksleep"
                ) || tool.delegated_wait_outcome().is_some()
    });
    let case_addition = ody_project_system::codex_hook::product_effect::is_case_document_addition(input, bootstrap_root);
    if !dialogue && !case_addition {
        return Ok(None);
    }
    let database = bootstrap_root.join(".xavi/cycles").join(cycle_id).join("canonical.sqlite3");
    let snapshot = ody_evidence_db::CanonicalEvidenceStoreFactory.load_snapshot(&database, cycle_id)?;
    if input.observed_runtime_agent_id().is_some()
        && input.tool_activity().is_some_and(|tool| tool.delegated_wait_outcome().is_some())
    {
        return verification_review_wait(input, snapshot.records(), snapshot.state()).map(Some);
    }
    let authority = ControlBoundaryService::recovery_authority_from_snapshot(snapshot.records())?;
    let allowed = input.observed_runtime_agent_id().is_none()
        && authority.runtime_session_id() == input.runtime_session_id()
        && Path::new(authority.repository_root()) == project_root
        && !same_root_turn_pre_tool_after_final_close(
            input, snapshot.state().view(), snapshot.records().last().map(|record| record.source()),
        );
    Ok(Some(if allowed {
        // Ordinary dialogue is independent of delegation. A native wait must
        // consume the current recovery/return state before optional normalization.
        delegation_control::wait_input(input, cycle_id, &snapshot, bootstrap_root)
            ?.unwrap_or(CodexHookResponse::Continue)
    } else {
        CodexHookResponse::DenyPreTool { reason: "Ody case recording and user dialogue require the durable current root; no project execution authority is granted".to_owned() }
    }))
}

/// A worker waits for the root's input judgment, not for another delegated result.
/// Keep this in the early dialogue route so root-only checks cannot reject the valid worker.
pub(super) fn verification_review_wait(
    input: &CodexHookInput,
    records: &[StoredCanonicalSource],
    state: CycleState,
) -> EntryResult<CodexHookResponse> {
    use ody_application::services::selective_verification::managed::{self, input_review};
    let denied = |reason: &str| CodexHookResponse::DenyPreTool { reason: reason.into() };
    if !state.attempt().is_some_and(|a| a.stage() == CanonicalStage::Verification) {
        return Ok(denied("Ody input-review waits are allowed only for the original verification worker in the current Stage 8"));
    }
    let Some(view) = current_child(input, records, state)? else {
        return Ok(denied("Ody input-review wait: cannot verify the original session/turn/worker of the current injection"));
    };
    let Some(injection) = view.injection().filter(|i| managed::is_managed(i.stage_work_input())) else {
        return Ok(denied("Ody input-review waits require the current Stage 8 instruction to use per-check execution records"));
    };
    Ok(match input_review::worker_wait_state(injection, records)? {
        input_review::WorkerWaitState::AwaitingReview => CodexHookResponse::Continue,
        input_review::WorkerWaitState::Reviewed => denied(
            "Ody input review is already complete. Do not wait for another notice; read verification review-inputs from the original injection. Preserve existing reservations and completed results; only unreserved checks may continue within the existing execution authority"),
        input_review::WorkerWaitState::ChangeRequired => denied(
            "Ody input review ended with change-required. Instead of waiting or executing more work, read review-inputs from the original injection, preserve actual results, and return for review of corrections within the current role or a report including unmet requirements"),
        input_review::WorkerWaitState::Sealed => denied(
            "Ody check results are already sealed. Do not resume execution by waiting for input review; retrieve and return the existing results"),
        input_review::WorkerWaitState::Returned => denied(
            "The original Ody verification instruction has already returned. An input-review notice or wait does not authorize resuming execution"),
    })
}

pub(super) fn managed_execution_gate(input: &CodexHookInput, snapshot: &CanonicalCycleSnapshot, bootstrap_root: &Path) -> EntryResult<Option<CodexHookResponse>> {
    use ody_project_system::codex_hook::workspace_scope::{check_managed_read, ManagedReadDenial};
    if input.is_pre_tool_use() && input.bash_pre_tool().is_some()
        && matches!(snapshot.state().view(), CycleStateView::Active(a)
            if a.stage() == CanonicalStage::Verification)
    {
        let view = DelegatedLifecycleService::project_snapshot(snapshot.records(), snapshot.state())?;
        if view.injection().is_some_and(|i| ody_application::services::selective_verification::managed::is_managed(i.stage_work_input()))
            && let Err(denial) = check_managed_read(input, bootstrap_root)
        {
            let reason = match denial {
                ManagedReadDenial::DocumentPath(position) => format!(
                    "In this Git document read, the path after -- at position {position} cannot be confirmed as an allowed document. Check the repository location and specify an exact document path without wildcards or links."
                ),
                ManagedReadDenial::Shell(reason) => reason,
                ManagedReadDenial::Other => "The entire command cannot be confirmed as an allowed read in this Stage 8. Request reads separately with explicit paths and arguments. Run actual checks with the injected verification run command; for retransmission or an unclear termination, query the existing run with verification status.".into(),
            };
            return Ok(Some(CodexHookResponse::DenyPreTool { reason }));
        }
    }
    Ok(None)
}

pub(super) fn pre(
    input: &CodexHookInput,
    snapshot: &CanonicalCycleSnapshot,
    observation: &ProductEffectObservation,
    cycle_id: &str,
    bootstrap_root: &Path,
    project_root: &Path,
    mut scope_denial: Option<CodexHookResponse>,
) -> EntryResult<Option<CodexHookResponse>> {
    let code_stage = snapshot.state().attempt().is_some_and(|attempt|
        matches!(attempt.stage(), CanonicalStage::Implementation | CanonicalStage::Correction));
    let mut effects = match observation {
        ProductEffectObservation::Known(effects) => effects.clone(),
        _ if scope_denial.is_none() && !code_stage => return Ok(None),
        _ => std::collections::BTreeSet::new(),
    };
    let records = snapshot.records();
    let state = snapshot.state();
    let is_root = root_formal_turn_status_in_records(input, records)
        == RootFormalTurnStatus::Current
        && input.observed_runtime_agent_id().is_none();
    let delegate = if is_root { None } else { current_child(input, records, state)? };
    let actor = if is_root {
        ProductEffectActor::CurrentRoot
    } else if delegate.is_some() {
        ProductEffectActor::CurrentDelegate
    } else {
        ProductEffectActor::NonCurrent
    };
    let code_injection = delegate.as_ref().and_then(|view| view.injection())
        .filter(|injection| code_stage && injection.stage_code_change_contract_version().is_some_and(|version| version.is_stored_reference()))
        .map(|injection| injection.encode());
    let verification = matches!(state.view(), CycleStateView::Active(attempt)
        if attempt.stage() == CanonicalStage::Verification);
    let mut declared = Vec::new();
    let mut runtime = Vec::new();
    if verification && actor != ProductEffectActor::NonCurrent
    {
        let view = if let Some(delegate) = delegate {
            delegate
        } else {
            DelegatedLifecycleService::project_snapshot(records, state)?
        };
        if let Some(injection) = view.injection() {
            declared = verification_evidence_files(
                injection.stage_work_input(),
                cycle_id,
                injection.attempt().sequence().get(),
            )?;
            if actor != ProductEffectActor::NonCurrent
                && (actor != ProductEffectActor::CurrentRoot || !view.awaiting_final_return())
                && effects.len() == 1 && effects.contains(&ProductEffect::DirectWrite)
                && ody_project_system::codex_hook::product_effect::is_declared_verification_evidence_addition(
                input, bootstrap_root, &declared,
            ) {
                return Ok(None);
            }
            if scope_denial.is_some() {
                runtime = verification_runtime_directories(
                    injection.stage_work_input(),
                    bootstrap_root.to_str().ok_or("BootstrapRoot is not valid UTF-8")?,
                    cycle_id,
                    injection.attempt().sequence().get(),
                );
            }
        }
    }
    if scope_denial.is_some() && actor != ProductEffectActor::NonCurrent {
        let readable = DelegatedLifecycleService::verification_evidence_read_files(records)?;
        use ody_project_system::codex_hook::workspace_scope::{self, WorkspaceMode};
        scope_denial = workspace_scope::pre(input, bootstrap_root, project_root,
            WorkspaceMode::WorkCycle, &declared, &readable, &runtime,
            verification && actor == ProductEffectActor::CurrentDelegate);
    }
    if scope_denial.is_some() {
        return Ok(scope_denial);
    }
    let code_paths = if code_injection.is_some() {
        match ody_project_system::codex_hook::product_effect::explicit_code_write_paths(
            input, bootstrap_root, project_root,
        ) {
            Ok(paths) => paths,
            Err(reason) => return Ok(Some(code_capture_denial(&reason))),
        }
    } else { std::collections::BTreeSet::new() };
    if !code_paths.is_empty() { effects.insert(ProductEffect::DirectWrite); }
    if effects.is_empty() {
        return Ok(None);
    }
    // A current identity is necessary, but is not a grant to duplicate assigned
    // execution or edit outside the immutable assignment's output contract.
    if actor == ProductEffectActor::CurrentRoot
        && matches!(state.view(), CycleStateView::Active(attempt)
            if stage_uses_delegated_lifecycle(attempt.stage()))
    {
        let view = DelegatedLifecycleService::project_snapshot(records, state)?;
        if view.awaiting_final_return() {
            return Ok(Some(CodexHookResponse::DenyPreTool { reason:
                "The currently assigned execution has not returned yet. Do not duplicate the same product work; wait for the original worker's return.".into() }));
        }
    }
    if effects.contains(&ProductEffect::DirectWrite) && code_injection.is_none() {
        return Ok(Some(CodexHookResponse::DenyPreTool { reason:
            "This write has not been verified as within the current assignment's original-code preservation or declared check-output scope. A role name alone does not grant product-change authority.".into() }));
    }
    let Err(reason) = product_effect_gate(state, actor, &effects) else {
        if let Some(encoded) = code_injection.filter(|_| !code_paths.is_empty()) {
            let injection = records.iter().find(|record|
                record.source().kind() == CanonicalSourceKind::InjectionBundle
                    && record.source().payload() == encoded)
                .ok_or("code write injection is missing")?;
            let binding = DelegatedLifecycleService::executing_code_binding(records, injection.source().record_id())?;
            let (before, _) = ody_application::services::code_change_evidence::before_files(
                records, injection.source().record_id(), binding.source().record_id(),
            )?;
            let missing = code_paths.iter().filter(|path| !before.iter().any(|file| &file.path == *path))
                .cloned().collect::<Vec<_>>();
            if !missing.is_empty() {
                return Ok(Some(code_capture_denial(&format!(
                    "Actual edit targets without an initial original for the current worker and attempt: {}. ProjectRoot={}",
                    missing.join(", "), project_root.display(),
                ))));
            }
        }
        return Ok(None);
    };
    let stage = state.attempt().map_or(0, |attempt| attempt.stage().number());
    let explanation = match reason {
        "WrongActor" => "Only the current formal execution worker may perform this program operation",
        "StageDisallowsProductEffect" => "This program operation is not allowed at the current stage",
        _ => "The current work authorization conditions are not met",
    };
    let actor_name = match actor {
        ProductEffectActor::CurrentRoot => "Orchestra",
        ProductEffectActor::CurrentDelegate => "Current worker",
        ProductEffectActor::NonCurrent => "Requester whose current authority is unverified",
    };
    let work = effects.iter().map(|effect| match effect {
        ProductEffect::BuildOrRun => "Build/run",
        ProductEffect::Verification => "Project verification",
        ProductEffect::DirectWrite => "File modification",
    }).collect::<Vec<_>>().join(", ");
    let mut notice = format!(
        "[Ody · job cycle mode] Execution denied: {explanation}. Current stage: {stage}, requester: {actor_name}, work: {work}. Diagnostic: {reason}. Check the current allowed operations to identify the formal worker and next action."
    );
    if input.bash_pre_tool().is_some() {
        notice.push_str(&format!(" {}.", input.shell_working_directory_notice()));
    }
    Ok(Some(CodexHookResponse::DenyPreTool { reason: notice.clone() }.with_notice(notice)))
}

fn code_capture_denial(reason: &str) -> CodexHookResponse {
    let notice = format!("[Ody · code change evidence] Rejected prior to editing: {reason}. For the injected code-evidence capture, supply the actual ProjectRoot-relative path and intent(modify/create/delete), confirm the first successful before capture, then perform the same edit. Do not reconstruct an already lost original from the current file or HEAD.");
    CodexHookResponse::DenyPreTool { reason: notice.clone() }.with_notice(notice)
}

pub(super) fn current_child(
    input: &CodexHookInput,
    records: &[StoredCanonicalSource],
    state: CycleState,
) -> EntryResult<Option<DurableDelegatedLifecycleView>> {
    let Some(agent_id) = input.observed_runtime_agent_id() else { return Ok(None) };
    let Some(turn_id) = input.runtime_turn_id() else { return Ok(None) };
    let CycleStateView::Active(attempt) = state.view() else { return Ok(None) };
    if !stage_uses_delegated_lifecycle(attempt.stage()) {
        return Ok(None);
    }
    let view = DelegatedLifecycleService::project_snapshot(records, state)?;
    let Some(injection) = view.injection() else { return Ok(None) };
    if !injection.attempt().matches_state(state)
        || injection.expected_runtime_session_id() != input.runtime_session_id()
        || view.runtime_agent_id() != Some(agent_id)
    {
        return Ok(None);
    }
    let source = DelegatedLifecycleService::activity_source(
        records,
        input.runtime_session_id(),
        turn_id,
        Some(agent_id),
    )?;
    let source_is_current = source.is_some_and(|source| {
        source.role() == injection.target_role()
            && source.runtime().runtime_session_ref().value() == Some(input.runtime_session_id())
    });
    let current = match &view {
        DurableDelegatedLifecycleView::RuntimeStartedAwaitingPost(start) => {
            source_is_current
                && start.boundary().child_runtime_turn_id() == turn_id
                && start.boundary().runtime_agent_id() == agent_id
        }
        DurableDelegatedLifecycleView::DispatchPostObserved(post) => {
            source_is_current
                || post.post_boundary().matches_runtime_agent_candidate(agent_id)
                    && turn_id != injection.expected_runtime_turn_id()
        }
        DurableDelegatedLifecycleView::RuntimeBound(bound) => {
            source_is_current
                && bound.child_runtime_turn_id() == turn_id
                && bound.matches_runtime_agent_id(agent_id)
        }
        DurableDelegatedLifecycleView::FollowupPending(pending) => {
            pending.pre().is_some() && source_is_current && turn_id != pending.predecessor_turn_id()
        }
        _ => false,
    };
    Ok(current.then_some(view))
}
