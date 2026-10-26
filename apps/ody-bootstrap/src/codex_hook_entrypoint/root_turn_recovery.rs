//! The host's actual turn lineage reconnects existing authority; no user input is fabricated.

use super::*;
use ody_application::services::control_boundary_service::root_turn_recovery as contract;

#[cfg(test)]
mod case3_tests;
#[cfg(test)]
mod review_20261023;

pub(super) const CONNECTED: &str = "Ody attached the host recovery turn to existing formal execution authority. Approval, stage, delegate and stored results are preserved. Attachment does not mean delegate startup, verification re-execution or task completion. Review any stored returns first; if execution effects are uncertain, inspect existing evidence. Query the latest head and command before continuing remaining work.";
pub(super) const WAITING: &str = "Ody work stopped / awaiting execution-authority attachment: existing approval, stage and stored results are preserved. If the current turn's official host lineage cannot be verified, actual supplementary user input can establish attachment. A general question can also be supplementary input; do not demand the continue marker used for Stage 3 plan approval. Do not manufacture user input from automatic restart guidance or repeat the same denied command. After attachment, inspect stored returns and execution effects first.";

pub(super) fn attach(
    input: &CodexHookInput,
    context: &ResolvedProjectHookContext,
    root: &RootContext<'_>,
) -> EntryResult<bool> {
    attach_with_reader(input, context.database_path(), root, |session, previous| {
        ody_project_system::codex_app_server::read_root_turn_history(session, previous)
    })
}

fn attach_with_reader(
    input: &CodexHookInput,
    database: &Path,
    root: &RootContext<'_>,
    read: impl FnOnce(&str, &str) -> EntryResult<serde_json::Value>,
) -> EntryResult<bool> {
    let initial = ody_evidence_db::CanonicalEvidenceStoreFactory.load_snapshot(database, root.cycle_id)?;
    if contract::stage(initial.state()).is_none()
        || input.observed_runtime_agent_id().is_some()
        || !(input.is_pre_tool_use() || input.stop().is_some())
        || root_formal_turn_status_in_records(input, initial.records())
            != RootFormalTurnStatus::Casual
    {
        return Ok(false);
    }
    let authority = ControlBoundaryService::recovery_authority_from_snapshot(initial.records())?;
    validate_root_authority(root, &authority)?;
    if input.runtime_session_id() != authority.runtime_session_id() {
        return Ok(false);
    }
    if project_documents::has_pending_closeout(root, initial.records())? {
        return Ok(false);
    }
    let previous = contract::latest_root(initial.records())
        .ok_or("root recovery lacks a formal predecessor")?;
    let previous_turn = previous
        .source()
        .runtime()
        .runtime_turn_ref()
        .value()
        .ok_or("formal predecessor lacks turn")?;
    let host = read(input.runtime_session_id(), previous_turn)?;
    let store = BashAdmissionStore::new(root.bootstrap_root, root.cycle_id)?;
    let _lock = store.try_cycle_control_lock()?;
    let snapshot = ody_evidence_db::CanonicalEvidenceStoreFactory.load_snapshot(database, root.cycle_id)?;
    if root_formal_turn_status_in_records(input, snapshot.records())
        == RootFormalTurnStatus::Current
    {
        return Ok(false);
    }
    if snapshot.records().last() != initial.records().last() {
        return Err(
            "root recovery head changed during host observation; inspect the latest state".into()
        );
    }
    if project_documents::has_pending_closeout(root, snapshot.records())? {
        return Ok(false);
    }
    let head = snapshot.records().last().ok_or("root recovery lacks canonical head")?;
    let stage =
        contract::stage(snapshot.state()).ok_or("root recovery is not allowed in this state")?;
    let raw = serde_json::to_vec(&serde_json::json!({
        "schema":contract::SCHEMA,
        "previous_root_record_id":previous.source().record_id(),
        "hook_input":std::str::from_utf8(input.raw())?, "host":host,
    }))?;
    let digest = Sha256Digest::of_payload(&raw);
    let source = CanonicalSourceEnvelope::new(
        CanonicalSourceInput {
            record_id: format!("{}-codex-root-turn-recovery-{digest}", root.cycle_id),
            cycle_id: root.cycle_id.into(),
            source_ref: format!("{}:codex-root-turn-recovery:{digest}", root.cycle_id),
            stage,
            role: CanonicalRole::Orchestra,
            kind: CanonicalSourceKind::RuntimeBoundary,
            captured_at: captured_at(),
            runtime: RuntimeProvenance::new(
                known("runtime_session_ref", input.runtime_session_id())?,
                known(
                    "runtime_turn_ref",
                    input.runtime_turn_id().ok_or("root recovery lacks turn")?,
                )?,
                known("logical_agent_id", root.logical_id)?,
                ProvenanceRef::Unavailable,
                ProvenanceRef::NotApplicable,
            ),
            related_source_record_ids: vec![head.source().record_id().into()],
        },
        raw,
    )?;
    let suffix = resolve_effect_control_suffix(snapshot.records(), snapshot.state())?;
    let heads = snapshot.records()[suffix.semantic_position()..]
        .iter()
        .map(|r| (r.order().get(), r.source().envelope_hash()))
        .collect::<Vec<_>>();
    open_control(database)?.append_root_turn_recovery(root.cycle_id, &source, &authority)?;
    // Only unexecuted reservations are invalidated. In-flight/unknown effects stay intact.
    if let Err(error) =
        store.reject_pending_superseded_by_continuation(input.runtime_session_id(), &heads)
    {
        eprintln!(
            "Ody root turn is connected; old unexecuted admission cleanup failed: {error}. Current-head validation remains required."
        );
    }
    Ok(true)
}
