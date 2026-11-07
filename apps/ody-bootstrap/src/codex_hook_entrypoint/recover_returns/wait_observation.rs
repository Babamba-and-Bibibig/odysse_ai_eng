//! Event-driven observations constrain another wait, never grant execution authority.
use super::*;
use ody_application::services::canonical_evidence_service::CanonicalCycleSnapshot;

const KIND: &str = "DelegatedWaitObservation";
const KIND_V2:&str="DelegatedWaitObservationV2";
const EVENT_KIND: &str = "DelegatedWaitEventInspected";

#[derive(Clone,Copy,Debug,serde::Serialize,serde::Deserialize)]
pub(super) enum WaitStatus {ObservedRunning,ObservedApprovalWait,InterruptedProof,Unknown,InvalidObservation}

fn event_key(root: &RootContext<'_>, input: &CodexHookInput) -> EntryResult<String> {
    Ok(format!(
        "{}-wait-inspected-{}",
        root.cycle_id,
        Sha256Digest::of_payload(&input.storage_bytes()?)
    ))
}

pub(super) fn event_seen(root: &RootContext<'_>, input: &CodexHookInput) -> EntryResult<bool> {
    let path = Path::new(root.bootstrap_root).join(".xavi/development_trace.sqlite3");
    if !path.try_exists()? {
        return Ok(false);
    }
    let reader = RawEvidenceReadService::new(SqliteRawEvidenceReader::open_read_only(path)?);
    let Some(row) = reader.show_cycle_event(root.cycle_id, &event_key(root, input)?)? else {
        return Ok(false);
    };
    let body: serde_json::Value = serde_json::from_str(&row.body)?;
    if row.kind_raw != EVENT_KIND
        || row.content_hash.as_deref()
            != Some(Sha256Digest::of_payload(row.body.as_bytes()).to_string().as_str())
        || body["trigger_hash"] != Sha256Digest::of_payload(&input.storage_bytes()?).to_string()
    {
        return Err("wait event inspection receipt differs from its original input".into());
    }
    Ok(true)
}

pub(super) fn mark_event(
    root: &RootContext<'_>,
    input: &CodexHookInput,
    scope: &str,
) -> EntryResult<()> {
    RawEvidenceWriteService::new(SqliteRawEvidenceWriter::open(
        Path::new(root.bootstrap_root).join(".xavi/development_trace.sqlite3"),
    )?)
    .record(&RawEvidenceInput {
        event_id: event_key(root, input)?,
        cycle_id: root.cycle_id.to_owned(),
        user_turn_id: input.runtime_turn_id().map(str::to_owned),
        kind: EVENT_KIND.into(),
        role_name: "Orchestra".into(),
        summary: "Status retrieval for the actual input completed; repeated receipt of the same input only queries the current guidance".into(),
        body: json!({"trigger_hash":Sha256Digest::of_payload(&input.storage_bytes()?).to_string(),
            "execution_scope":scope})
        .to_string(),
        metadata_json: json!({"producer":"codex_hook"}).to_string(),
        received_at: captured_at(),
    })?;
    Ok(())
}

pub(super) fn execution_scope(snapshot: &CanonicalCycleSnapshot) -> EntryResult<Option<String>> {
    if DelegatedAttempt::from_active(snapshot.state()).is_err() {
        return Ok(None);
    }
    let view = DelegatedLifecycleService::project_snapshot(snapshot.records(), snapshot.state())?;
    Ok(scope_for_view(&view))
}

pub(super) fn scope_for_view(view:&DurableDelegatedLifecycleView)->Option<String> {
    if !view.awaiting_final_return() {
        return None;
    }
    let injection = view.injection()?;
    let (binding, followup) = match &view {
        DurableDelegatedLifecycleView::RuntimeBound(bound) => {
            (Some(bound.binding_record_id()), None)
        }
        DurableDelegatedLifecycleView::FollowupPending(pending) => {
            (Some(pending.bound().binding_record_id()), pending.pre().map(|pre| pre.record_id()))
        }
        _ => (None, None),
    };
    Some(
        Sha256Digest::of_payload(
            json!([injection.dispatch_id(), binding, followup,]).to_string().as_bytes(),
        )
        .to_string(),
    )
}

pub(super) fn record(
    database: &Path,
    root: &RootContext<'_>,
    scope: &str,
    status: WaitStatus,
    observation:Option<&ObservationReceipt>,
    notice: &str,
) -> EntryResult<()> {
    let snapshot = open_evidence_read_only(database)?.read_cycle_snapshot(root.cycle_id)?;
    let head = snapshot.records().last().ok_or("wait observation lacks canonical head")?;
    let reference=observation.and_then(|o|match &o.recording{ObservationRecording::Stored{request_ref,final_ref}=>Some(json!({"request":request_ref,"final":final_ref})),_=>None});
    let body = json!({"schema":2,"execution_scope":scope, "status":status, "observation_ref":reference,"notice":notice,
        "head_id":head.source().record_id(), "head_hash":head.source().envelope_hash().to_string()})
    .to_string();
    RawEvidenceWriteService::new(SqliteRawEvidenceWriter::open(
        Path::new(root.bootstrap_root).join(".xavi/development_trace.sqlite3"),
    )?)
    .record(&RawEvidenceInput {
        event_id: ody_project_system::codex_hook::activity::new_hook_receipt_id()?,
        cycle_id: root.cycle_id.to_owned(),
        user_turn_id: None,
        kind: KIND_V2.into(),
        role_name: "Orchestra".into(),
        summary: "Worker-state verification for an actual event; not authority to execute, complete, or retry".into(),
        body,
        metadata_json: json!({"producer":"codex_hook", "wait_execution_scope":scope}).to_string(),
        received_at: captured_at(),
    })?;
    Ok(())
}

pub(in crate::codex_hook_entrypoint) fn wait_denial(
    snapshot: &CanonicalCycleSnapshot,
    bootstrap_root: &Path,
    cycle_id: &str,
) -> EntryResult<Option<String>> {
    let Some(scope) = execution_scope(snapshot)? else { return Ok(None) };
    let path = bootstrap_root.join(".xavi/development_trace.sqlite3");
    if !path.try_exists()? {
        return Ok(None);
    }
    let reader = RawEvidenceReadService::new(SqliteRawEvidenceReader::open_read_only(path)?);
    let legacy=reader.latest_cycle_kind_matching(cycle_id,KIND,"wait_execution_scope",&scope)?;
    let current=reader.latest_cycle_kind_matching(cycle_id,KIND_V2,"wait_execution_scope",&scope)?;
    let Some(row) = [legacy,current].into_iter().flatten().max_by_key(|row|row.row_id)
    else {
        return Ok(None);
    };
    if row.content_hash.as_deref()
        != Some(Sha256Digest::of_payload(row.body.as_bytes()).to_string().as_str())
    {
        return Err("wait observation body hash mismatch".into());
    }
    let body: serde_json::Value = serde_json::from_str(&row.body)?;
    let metadata: serde_json::Value = serde_json::from_str(&row.metadata_json_raw)?;
    if metadata["producer"] != "codex_hook" {
        return Err("wait observation has another producer".into());
    }
    if body["execution_scope"] != scope {
        return Err("wait observation scope mismatch".into());
    }
    if row.kind_raw==KIND {
        // Keep v1 bytes/hash. false is LegacyUnclassified, never synthesized
        // Running/Failed/Interrupted, and cannot prohibit the existing wait.
        body["ready"].as_bool().ok_or("legacy wait observation lacks its result")?;
        return Ok(None);
    }
    if body["schema"]!=2 {return Err("wait observation schema differs".into());}
    let status:WaitStatus=serde_json::from_value(body["status"].clone())?;
    // A raw status label is supplementary evidence. Only the original validated
    // canonical interruption for this still-unfinished assignment can deny wait.
    let original = runtime_recovery_service::interruption::current(snapshot.records(), snapshot.state());
    let original_head = snapshot.records().iter().any(|record|
        body["head_id"] == record.source().record_id()
        && body["head_hash"] == record.source().envelope_hash().to_string());
    Ok((matches!(status,WaitStatus::InterruptedProof) && original.is_some() && original_head).then(||
        "Ody additional delegated wait deferred: there is interruption evidence for the original worker turn. First verify the formal return/recovery decision and current execution authority".into()))
}
