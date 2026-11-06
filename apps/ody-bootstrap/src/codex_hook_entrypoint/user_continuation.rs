//! Exact same-session prompt receipts and their state-neutral canonical connection.

use super::*;
use serde_json::{Value, json};
use ody_application::services::{
    raw_evidence_read_service::RawEvidenceReadService,
    raw_evidence_write_service::RawEvidenceWriteService,
};
use ody_domain::raw_evidence::{RawEvidenceInput, RawEvidenceRecord};
use ody_evidence_db::development_trace::{
    sqlite_raw_evidence_reader::SqliteRawEvidenceReader,
    sqlite_raw_evidence_writer::SqliteRawEvidenceWriter,
};

fn raw_reader(root: &RootContext<'_>) -> EntryResult<RawEvidenceReadService> {
    let path = Path::new(root.bootstrap_root).join(".xavi/development_trace.sqlite3");
    Ok(RawEvidenceReadService::new(SqliteRawEvidenceReader::open_read_only(path)?))
}

fn receipt_id(cycle_id: &str, raw: &[u8]) -> String {
    format!("{cycle_id}-codex-user-continuation-receipt-{}", Sha256Digest::of_payload(raw))
}

fn continuation_id(cycle_id: &str, raw: &[u8]) -> String {
    format!("{cycle_id}-codex-user-continuation-{}", Sha256Digest::of_payload(raw))
}

fn authority_source_id(records: &[StoredCanonicalSource]) -> Option<&str> {
    records.iter().rev().find_map(|record| {
        matches!(record.action(), Some(PersistedCycleAction::Control(action))
            if action.kind() == PersistedControlKind::CycleAuthority)
        .then(|| record.source().record_id())
    })
}

fn current_root_id(records: &[StoredCanonicalSource]) -> Option<&str> {
    (0..records.len())
        .rev()
        .find(|position| stored_source_is_formal_turn(records, *position))
        .map(|position| records[position].source().record_id())
}

fn capture_precedes_only_earlier_continuations(
    records: &[StoredCanonicalSource],
    captured_root_id: &str,
    candidate_row_id: i64,
    reader: &RawEvidenceReadService,
    root: &RootContext<'_>,
    installation_id: &str,
) -> EntryResult<bool> {
    let Some(capture_position) = (0..records.len()).find(|position| {
        stored_source_is_formal_turn(records, *position)
            && records[*position].source().record_id() == captured_root_id
    }) else {
        return Ok(false);
    };
    for position in capture_position + 1..records.len() {
        if !stored_source_is_formal_turn(records, position) {
            continue;
        }
        let record = &records[position];
        if matches!(record.action(), Some(PersistedCycleAction::Control(action))
            if action.kind() == PersistedControlKind::RootTurnRecovery)
        {
            // This already validated, state-neutral bridge carries no newer user decision.
            // A prompt received during its host read must still supersede that bridge.
            continue;
        }
        if !matches!(record.action(), Some(PersistedCycleAction::Control(action))
            if action.kind() == PersistedControlKind::UserContinuation)
        {
            return Ok(false);
        }
        let prior_id = receipt_id(root.cycle_id, record.source().payload());
        let Some(prior_receipt) = reader.show_cycle_event(root.cycle_id, &prior_id)? else {
            return Err("canonical continuation lacks its original raw receipt".into());
        };
        let session = record
            .source()
            .runtime()
            .runtime_session_ref()
            .value()
            .ok_or("canonical continuation lacks its session")?;
        let (prior_input, _) = receipt_matches(&prior_receipt, root, installation_id, session)?;
        if prior_input.raw() != record.source().payload() {
            return Err("canonical continuation differs from its raw receipt".into());
        }
        if prior_receipt.row_id >= candidate_row_id {
            return Ok(false);
        }
    }
    Ok(true)
}

fn retain(
    input: &CodexHookInput,
    root: &RootContext<'_>,
    installation_id: &str,
    records: &[StoredCanonicalSource],
) -> EntryResult<RawEvidenceRecord> {
    let prompt = input.user_prompt().ok_or("continuation requires actual UserPromptSubmit")?;
    let event_id = receipt_id(root.cycle_id, input.raw());
    let path = Path::new(root.bootstrap_root).join(".xavi/development_trace.sqlite3");
    let old = if path.exists() {
        raw_reader(root)?.show_cycle_event(root.cycle_id, &event_id)?
    } else {
        None
    };
    let hash = Sha256Digest::of_payload(input.raw()).to_string();
    let metadata_json = if let Some(old) = &old {
        let metadata: Value = serde_json::from_str(&old.metadata_json_raw)?;
        if old.kind_raw != "UserContinuationReceipt"
            || old.body.as_bytes() != input.raw()
            || old.user_turn_id.as_deref() != Some(prompt.turn_id())
            || metadata["session_id"] != prompt.session_id()
            || metadata["turn_id"] != prompt.turn_id()
            || metadata["input_hash"] != hash
            || metadata["installation_id"] != installation_id
            || metadata["project_root"] != root.project_root
            || metadata["repository_root"] != root.bootstrap_root
            || metadata["root_logical_id"] != root.logical_id
        {
            return Err(
                "continuation receipt conflicts with the original input or provenance".into()
            );
        }
        old.metadata_json_raw.clone()
    } else {
        let capture_authority_source_id = authority_source_id(records)
            .ok_or("continuation receipt lacks a durable authority epoch")?;
        let captured_root_record_id =
            current_root_id(records).ok_or("continuation receipt lacks a current formal root")?;
        json!({
            "producer":"codex_hook", "source_kind":"user_continuation_receipt",
            "input_hash":hash, "session_id":prompt.session_id(), "turn_id":prompt.turn_id(),
            "installation_id":installation_id, "project_root":root.project_root,
            "repository_root":root.bootstrap_root, "root_logical_id":root.logical_id,
            "capture_authority_source_id":capture_authority_source_id,
            "captured_root_record_id":captured_root_record_id,
        })
        .to_string()
    };
    let created_at = old.as_ref().map_or_else(captured_at, |row| row.created_at.clone());
    RawEvidenceWriteService::new(SqliteRawEvidenceWriter::open(path)?).record(
        &RawEvidenceInput {
            event_id: event_id.clone(),
            cycle_id: root.cycle_id.to_owned(),
            user_turn_id: Some(prompt.turn_id().to_owned()),
            kind: "UserContinuationReceipt".to_owned(),
            role_name: "User".to_owned(),
            summary: "Original supplementary user input received in the same session".to_owned(),
            body: std::str::from_utf8(input.raw())?.to_owned(),
            metadata_json,
            received_at: created_at,
        },
    )?;
    raw_reader(root)?
        .show_cycle_event(root.cycle_id, &event_id)?
        .ok_or_else(|| "continuation receipt readback is missing".into())
}

fn receipt_matches(
    row: &RawEvidenceRecord,
    root: &RootContext<'_>,
    installation_id: &str,
    session_id: &str,
) -> EntryResult<(CodexHookInput, Value)> {
    if row.kind_raw != "UserContinuationReceipt" || row.cycle_id != root.cycle_id {
        return Err("continuation receipt kind or cycle differs".into());
    }
    let metadata: Value = serde_json::from_str(&row.metadata_json_raw)?;
    let input = CodexHookInput::parse(row.body.as_bytes())?;
    let prompt = input.user_prompt().ok_or("receipt is not UserPromptSubmit")?;
    if prompt.session_id() != session_id
        || row.user_turn_id.as_deref() != Some(prompt.turn_id())
        || row.event_id != receipt_id(root.cycle_id, input.raw())
        || metadata["input_hash"] != Sha256Digest::of_payload(input.raw()).to_string()
        || metadata["session_id"] != prompt.session_id()
        || metadata["turn_id"] != prompt.turn_id()
        || metadata["installation_id"] != installation_id
        || metadata["project_root"] != root.project_root
        || metadata["repository_root"] != root.bootstrap_root
        || metadata["root_logical_id"] != root.logical_id
    {
        return Err("continuation receipt body and metadata differ".into());
    }
    Ok((input, metadata))
}

fn source_stage(state: CycleState) -> Option<CanonicalStage> {
    match state.view() {
        CycleStateView::Waiting { resume_at, .. } => Some(resume_at),
        CycleStateView::Active(attempt)
        | CycleStateView::ReportCloseOperations(attempt)
        | CycleStateView::Blocked(attempt) => Some(attempt.stage()),
        _ => None,
    }
}

fn attach_one(
    row: &RawEvidenceRecord,
    database: &Path,
    root: &RootContext<'_>,
    installation_id: &str,
    store: &BashAdmissionStore,
) -> EntryResult<bool> {
    let session = metadata_session(row)?;
    let (input, metadata) = receipt_matches(row, root, installation_id, &session)?;
    let prompt = input.user_prompt().ok_or("continuation receipt lacks prompt")?;
    let _lock = store.try_cycle_control_lock()?;
    let snapshot = ody_evidence_db::CanonicalEvidenceStoreFactory.load_snapshot(database, root.cycle_id)?;
    let records = snapshot.records();
    let state = snapshot.state();
    let Some(stage) = source_stage(state) else { return Ok(false) };
    let authority = ControlBoundaryService::recovery_authority_from_snapshot(records)?;
    if authority.runtime_session_id() != prompt.session_id()
        || authority_source_id(records) != metadata["capture_authority_source_id"].as_str()
    {
        return Ok(false);
    }
    let Some(captured_root_id) = metadata["captured_root_record_id"].as_str() else {
        return Err("continuation receipt lacks capture root".into());
    };
    if !capture_precedes_only_earlier_continuations(
        records,
        captured_root_id,
        row.row_id,
        &raw_reader(root)?,
        root,
        installation_id,
    )? {
        return Ok(false);
    }
    let id = continuation_id(root.cycle_id, input.raw());
    if let Some(existing) = records.iter().find(|record| record.source().record_id() == id) {
        if existing.source().payload() == input.raw() {
            return Ok(true);
        }
        return Err("continuation canonical replay differs from its exact raw".into());
    }
    let head = records.last().ok_or("continuation lacks canonical predecessor")?;
    let source = CanonicalSourceEnvelope::new(
        CanonicalSourceInput {
            record_id: id,
            cycle_id: root.cycle_id.to_owned(),
            source_ref: format!(
                "{}:codex-user-continuation:{}",
                root.cycle_id,
                Sha256Digest::of_payload(input.raw())
            ),
            stage,
            role: CanonicalRole::User,
            kind: CanonicalSourceKind::UserBoundary,
            captured_at: row.created_at.clone(),
            runtime: RuntimeProvenance::new(
                known("runtime_session_ref", prompt.session_id())?,
                known("runtime_turn_ref", prompt.turn_id())?,
                known("logical_agent_id", "xavi-user")?,
                ProvenanceRef::NotApplicable,
                ProvenanceRef::NotApplicable,
            ),
            related_source_record_ids: vec![head.source().record_id().to_owned()],
        },
        input.raw().to_vec(),
    )?;
    open_control(database)?.append_user_continuation(root.cycle_id, &source, &authority)?;
    let suffix = resolve_effect_control_suffix(records, state)?;
    let heads = records[suffix.semantic_position()..]
        .iter()
        .map(|record| (record.order().get(), record.source().envelope_hash()))
        .collect::<Vec<_>>();
    store.reject_pending_superseded_by_continuation(prompt.session_id(), &heads)?;
    Ok(true)
}

/// Connects later receipts only when their capture root still leads to the current root through
/// earlier exact continuations. Explicit decisions supersede earlier unconnected prompts.
pub(super) fn attach_pending(
    database: &Path,
    root: &RootContext<'_>,
    installation_id: &str,
    session_id: &str,
) -> EntryResult<Option<CodexHookInput>> {
    if !Path::new(root.bootstrap_root).join(".xavi/development_trace.sqlite3").exists() {
        return Ok(None);
    }
    let records = ody_evidence_db::CanonicalEvidenceStoreFactory.load_snapshot(database, root.cycle_id)?.into_records();
    let reader = raw_reader(root)?;
    let latest_connected = records.iter().rev().find(|record| {
        matches!(record.action(), Some(PersistedCycleAction::Control(action))
            if action.kind() == PersistedControlKind::UserContinuation)
    });
    let after_row_id = if let Some(record) = latest_connected {
        let id = receipt_id(root.cycle_id, record.source().payload());
        reader
            .show_cycle_event(root.cycle_id, &id)?
            .ok_or("connected continuation lacks its raw receipt")?
            .row_id
    } else {
        0
    };
    let store = BashAdmissionStore::new(root.bootstrap_root, root.cycle_id)?;
    if let Some(record) = latest_connected {
        let _lock = store.try_cycle_control_lock()?;
        let current = ody_evidence_db::CanonicalEvidenceStoreFactory.load_snapshot(database, root.cycle_id)?;
        let suffix = resolve_effect_control_suffix(current.records(), current.state())?;
        if let Some(continuation) =
            current.records()[suffix.semantic_position()..].iter().rev().find(|row| {
                matches!(row.action(), Some(PersistedCycleAction::Control(action))
                if action.kind() == PersistedControlKind::UserContinuation)
            })
        {
            let heads = current.records()[suffix.semantic_position()..]
                .iter()
                .filter(|row| row.order() < continuation.order())
                .map(|row| (row.order().get(), row.source().envelope_hash()))
                .collect::<Vec<_>>();
            let session = continuation
                .source()
                .runtime()
                .runtime_session_ref()
                .value()
                .ok_or("connected continuation lacks session")?;
            if continuation.source().record_id() == record.source().record_id() {
                store.reject_pending_superseded_by_continuation(session, &heads)?;
            }
        }
    }
    let mut connected = None;
    for row in reader.user_continuation_receipts(root.cycle_id, session_id, after_row_id)? {
        if attach_one(&row, database, root, installation_id, &store)? {
            connected = Some(CodexHookInput::parse(row.body.as_bytes())?);
        }
    }
    Ok(connected)
}

/// A completed Post keeps its original result even if delayed prompt attachment is unavailable.
pub(super) fn after_post(
    response: CodexHookResponse,
    database: &Path,
    root: &RootContext<'_>,
    installation_id: &str,
    session_id: &str,
) -> CodexHookResponse {
    if let Ok(Some(input)) = attach_pending(database, root, installation_id, session_id) {
        match recover_returns::after_user_input(&input, database, root) {
            Ok(Some(context)) => return response.with_notice(context),
            Err(error) => return response.with_notice(format!("Failed to check the assigned agent's status after attaching delayed input: {error}; the original Post result and execution effects remain intact")),
            Ok(None) => {}
        }
    }
    response
}

fn metadata_session(row: &RawEvidenceRecord) -> EntryResult<String> {
    let metadata: Value = serde_json::from_str(&row.metadata_json_raw)?;
    Ok(metadata["session_id"].as_str().ok_or("receipt lacks session")?.to_owned())
}

/// Retains the exact prompt first, then connects it if the current control boundary is settled.
pub(super) fn observe(
    input: &CodexHookInput,
    context: &ResolvedProjectHookContext,
    root: &RootContext<'_>,
    authority: &RecoveryAuthority,
    installation_id: &str,
) -> EntryResult<CodexHookResponse> {
    let snapshot = ody_evidence_db::CanonicalEvidenceStoreFactory
        .load_snapshot(context.database_path(), root.cycle_id)?;
    observe_in_snapshot(input, context, root, authority, installation_id, &snapshot)
}

pub(super) fn observe_in_snapshot(
    input: &CodexHookInput,
    context: &ResolvedProjectHookContext,
    root: &RootContext<'_>,
    authority: &RecoveryAuthority,
    installation_id: &str,
    snapshot: &ody_application::services::canonical_evidence_service::CanonicalCycleSnapshot,
) -> EntryResult<CodexHookResponse> {
    if snapshot.state().is_terminal()
        || authority.runtime_session_id() != input.runtime_session_id()
        || input.user_prompt().is_none_or(|prompt| prompt.has_subagent_context())
    {
        return Ok(CodexHookResponse::Continue);
    }
    if let Some(prompt) = input.user_prompt() {
        if snapshot.records().iter().any(|record| {
            let source = record.source();
            source.role() == CanonicalRole::User
                && source.kind() == CanonicalSourceKind::UserBoundary
                && source.runtime().runtime_session_ref().value() == Some(prompt.session_id())
                && source.runtime().runtime_turn_ref().value() == Some(prompt.turn_id())
                && source.payload() == input.raw()
        }) {
            return Ok(CodexHookResponse::Continue);
        }
    }
    let _receipt = retain(input, root, installation_id, snapshot.records())?;
    let attachment =
        attach_pending(context.database_path(), root, installation_id, input.runtime_session_id());
    let connected = attachment.is_ok()
        && ody_evidence_db::CanonicalEvidenceStoreFactory
            .load_snapshot(context.database_path(), root.cycle_id)?.records().iter().any(
            |record| {
                record.source().record_id() == continuation_id(root.cycle_id, input.raw())
                    && record.source().payload() == input.raw()
            },
        );
    if connected {
        let withdrawal_guidance = if snapshot.state().attempt().is_some_and(|attempt| (4..=9).contains(&attempt.stage().number())) {
            current_hook_executable().ok().map(|executable| format!(
                "\nIf the user explicitly withdraws permission for execution, GUI use, permission requests, or editing, first use the following read argv to verify the actual input and current assignee, then submit the withdrawal scope and supporting evidence through delegation restriction's official recording argv: {}. For notification/interruption of the same assignee, use only the targets provided by the stored result, and preserve the original execution and actual return. Do not infer withdrawal from a general question.",
                json!([executable, "delegation", "restriction", "--repo-root", root.bootstrap_root])
            )).unwrap_or_default()
        } else { String::new() };
        let recovery = recover_returns::after_user_input(input, context.database_path(), root)
            .unwrap_or_else(|error| Some(format!("Failed to check the assigned agent's status after supplementary input: {error}; existing evidence and the approved scope remain intact")))
            .unwrap_or_default();
        Ok(CodexHookResponse::AddUserPromptContext {
            context: format!("Ody supplementary input has been attached to the current formal turn. The stage, existing approvals, and assigned agent remain unchanged; only the current assigned agent may execute product operations. Attaching input does not mean the assigned agent has started, checks have run, or review of the agent's results is complete. First check stored agent results and execution effects. Do not reuse commands from the pre-attachment snapshot; use the existing state query to check the latest head and argv before the next control execution.\n{recovery}{withdrawal_guidance}"),
        })
    } else {
        Ok(CodexHookResponse::AddUserPromptContext {
            context: "The original Ody supplementary input has been retained, and formal authority attachment has been deferred. If a control request is running, check its actual result first. If FinalClose succeeded, deliver the confirmed final response without adding a status query. A new turn or 'continue' cannot resume a terminated job cycle. Only if the job cycle is not terminated, use the existing status query to check the latest head and argv before the next control execution.".to_owned(),
        })
    }
}
