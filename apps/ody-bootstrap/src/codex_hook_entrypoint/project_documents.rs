//! Project-owned document closeout before terminal canonical effects. Never runs root ender.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use ody_application::services::raw_evidence_read_service::RawEvidenceReadService;
use ody_application::services::raw_evidence_write_service::RawEvidenceWriteService;
use ody_domain::raw_evidence::{RawEvidenceInput, RawEvidenceRecord};
use ody_evidence_db::development_trace::sqlite_raw_evidence_reader::SqliteRawEvidenceReader;
use ody_evidence_db::development_trace::sqlite_raw_evidence_writer::SqliteRawEvidenceWriter;
use ody_project_system::codex_hook::product_effect::PROJECT_DOCUMENT_FILES;
use serde_json::{Value, json};

use super::*;

mod context_delivery;
mod requests;
mod review_basis;
mod notice;
pub(super) use notice::{CloseoutNotice, closeout_notice, closeout_observation};

const START_ID: &str = "project-documents-start-v1";
const MAX_DOCUMENT_BYTES: u64 = 4 * 1024 * 1024;
const MAX_ENTRY_BYTES: usize = 64 * 1024;

pub(super) fn acknowledge_output(args: &[String], response: &CodexHookResponse) -> EntryResult<()> {
    context_delivery::acknowledge_output(args, response)
}

pub(super) fn after_release(
    root: &RootContext<'_>,
    database: &Path,
    input: &CodexHookInput,
    response: CodexHookResponse,
) -> EntryResult<CodexHookResponse> {
    match requests::after_release(root, database, input, response.clone()) {
        Ok(delivered) => Ok(delivered),
        Err(error) => {
            let notice = crate::operational_failure_entrypoint::diagnostic(
                Path::new(root.bootstrap_root), database, root.cycle_id,
                ody_application::services::operational_failure_service::FailurePoint::PostReleaseDelivery,
                "closeout-followup-delivery", &Sha256Digest::of_payload(input.raw()).to_string(),
                &error.to_string(), ody_application::services::operational_failure_service::FailureEffect::Committed);
            Ok(preserve_notice(response, format!("Request delivery after termination and disconnection is incomplete. The existing termination will not be rerun.\n{notice}")))
        }
    }
}

pub(super) fn preserve_notice(response: CodexHookResponse, notice: String) -> CodexHookResponse {
    let notice = match &response {
        CodexHookResponse::WithNotice { notice: Some(prior), .. } => format!("{prior}\n{notice}"),
        _ => notice,
    };
    let kind = response.notice_kind().unwrap_or(CodexHookNoticeKind::ActionRequired);
    response.with_notice_kind(kind, notice)
}

pub(super) fn recover_output(
    args: &[String],
    input: &CodexHookInput,
    response: CodexHookResponse,
) -> CodexHookResponse {
    // Optional output recovery must not replace unrelated existing control decisions.
    match requests::recover_output(args, input, response.clone()) {
        Ok(recovered) => recovered,
        Err(error) => {
            let extra = format!("Ody pending-request delivery verification failed: {error}. Do not treat delivery or execution as complete.");
            let notice = match &response {
                CodexHookResponse::WithNotice { notice: Some(prior), .. } => format!("{prior}\n{extra}"),
                _ => extra,
            };
            response.with_notice_kind(CodexHookNoticeKind::Error, notice)
        },
    }
}

pub(super) fn is_handoff_continuation(args: &[String], input: &CodexHookInput) -> EntryResult<bool> {
    requests::is_handoff_continuation(args, input)
}


fn digest(bytes: &[u8]) -> String {
    Sha256Digest::of_payload(bytes).to_string()
}

fn read_event(root: &RootContext<'_>, id: &str) -> EntryResult<Option<Value>> {
    let path = Path::new(root.bootstrap_root).join(".xavi/development_trace.sqlite3");
    if !path.exists() {
        return Ok(None);
    }
    let Some(row) = RawEvidenceReadService::new(SqliteRawEvidenceReader::open_read_only(path)?)
        .show_cycle_event(root.cycle_id, id)?
    else {
        return Ok(None);
    };
    decode_event(&row).map(Some)
}

fn decode_event(row: &RawEvidenceRecord) -> EntryResult<Value> {
    let metadata: Value = serde_json::from_str(&row.metadata_json_raw)?;
    if metadata["producer"] != "project_document_lifecycle_v1"
        || metadata["body_sha256"] != digest(row.body.as_bytes())
    {
        return Err("project document receipt integrity mismatch".into());
    }
    Ok(serde_json::from_str(&row.body)?)
}

fn record_event(root: &RootContext<'_>, id: &str, value: Value) -> EntryResult<()> {
    if let Some(stored) = read_event(root, id)? {
        if stored == value {
            return Ok(());
        }
        return Err("project document receipt replay differs from stored evidence".into());
    }
    let body = value.to_string();
    RawEvidenceWriteService::new(SqliteRawEvidenceWriter::open(
        Path::new(root.bootstrap_root).join(".xavi/development_trace.sqlite3"),
    )?)
    .record(&RawEvidenceInput {
        event_id: id.to_owned(),
        cycle_id: root.cycle_id.to_owned(),
        user_turn_id: value["turn"].as_str().map(str::to_owned),
        kind: "ProjectDocuments".to_owned(),
        role_name: "Orchestra".to_owned(),
        summary: value["phase"].as_str().unwrap_or("project documents").to_owned(),
        metadata_json: json!({"producer":"project_document_lifecycle_v1",
            "body_sha256":digest(body.as_bytes())})
        .to_string(),
        body,
        received_at: captured_at(),
    })?;
    Ok(())
}

fn start_receipt(root: &RootContext<'_>) -> EntryResult<Option<Value>> {
    let id = format!("{}-{START_ID}", root.cycle_id);
    match read_event(root, &id)? {
        Some(value) => Ok(Some(value)),
        // The old ID is global, but read_event requires the same cycle. Preserve its
        // original receipt without importing another cycle's initialization.
        None => read_event(root, START_ID),
    }
}

fn configured(root: &RootContext<'_>) -> EntryResult<bool> {
    // Losing an initialized directory must not silently turn closeout off.
    match fs::symlink_metadata(Path::new(root.project_root).join("doc")) {
        Ok(_) => Ok(true),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            Ok(start_receipt(root)?.is_some())
        }
        Err(error) => Err(error.into()),
    }
}

fn document(root: &RootContext<'_>, name: &str) -> EntryResult<String> {
    if !PROJECT_DOCUMENT_FILES.contains(&name) {
        return Err("unknown project document".into());
    }
    let project = Path::new(root.project_root);
    if fs::canonicalize(project)? != project {
        return Err("project root must be exact".into());
    }
    let directory = project.join("doc");
    if !fs::symlink_metadata(&directory)?.file_type().is_dir() {
        return Err("project/doc must be a plain directory, not a symlink".into());
    }
    let path = directory.join(name);
    let metadata = fs::symlink_metadata(&path)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt as _;
        if metadata.nlink() != 1 {
            return Err("project document must not alias another file through a hard link".into());
        }
    }
    if !metadata.file_type().is_file() || metadata.len() > MAX_DOCUMENT_BYTES {
        return Err(
            format!("project document must be a bounded plain file: {}", path.display()).into()
        );
    }
    let text = fs::read_to_string(&path)?;
    if text.trim().is_empty() {
        return Err(format!("empty project document: {name}").into());
    }
    Ok(text)
}

pub(super) fn documents(root: &RootContext<'_>) -> EntryResult<Value> {
    let mut values = serde_json::Map::new();
    for name in PROJECT_DOCUMENT_FILES {
        let text = document(root, name)?;
        values.insert(
            name.to_owned(),
            json!({"sha256":digest(text.as_bytes()),
            "bytes":text.len(), "lines":text.lines().count()}),
        );
    }
    Ok(Value::Object(values))
}

fn inventory(root: &RootContext<'_>) -> Value {
    let mut values = serde_json::Map::new();
    for name in PROJECT_DOCUMENT_FILES {
        let value = match document(root, name) {
            Ok(text) => {
                json!({"sha256":digest(text.as_bytes()), "bytes":text.len(), "lines":text.lines().count()})
            }
            Err(error) => json!({"unavailable":error.to_string()}),
        };
        values.insert(name.to_owned(), value);
    }
    Value::Object(values)
}

fn entry(root: &RootContext<'_>, name: &str) -> EntryResult<String> {
    let text = document(root, name)?;
    if text.len() > MAX_ENTRY_BYTES {
        return Err(format!("project/doc/{name} exceeds the 64 KiB hook context limit; shorten the entry document without omitting its required references").into());
    }
    Ok(text)
}

pub(super) fn start_context(root: &RootContext<'_>, input: &CodexHookInput) -> EntryResult<String> {
    if !configured(root)? {
        return Ok("Project documentation is not configured: project/doc/ is absent. Include documentation setup in the product plan. Do not claim automatic documentation startup or closeout is complete. Root starter/ender and ody_doc/ are managed manually at the user's request.".to_owned());
    }
    let starter = entry(root, "starter.md")?;
    let inventory = inventory(root);
    if start_receipt(root)?.is_none() {
        record_event(
            root,
            &format!("{}-{START_ID}", root.cycle_id),
            json!({"phase":"start",
            "session":input.runtime_session_id(), "turn":input.runtime_turn_id(),
            "documents":inventory, "starter":starter}),
        )?;
    }
    Ok(format!(
        "Automatic project documentation startup — {}/doc/starter.md\nThe actual file contents follow. Complete required reading and project-scope procedures before substantive work. Check each document's length and read required contents in chunks. Ody's root starter/ender are not part of this automatic processing.\nDocument inventory: {inventory}\n<project-starter>\n{starter}\n</project-starter>",
        root.project_root,
    ))
}

fn has_work(root: &RootContext<'_>, records: &[StoredCanonicalSource]) -> EntryResult<bool> {
    if records.iter().any(|record| {
        matches!(
            record.source().kind(),
            CanonicalSourceKind::OrchestraPlan | CanonicalSourceKind::AgentReturn
        )
    }) {
        return Ok(true);
    }
    let path = Path::new(root.bootstrap_root).join(".xavi/development_trace.sqlite3");
    if !path.exists() {
        return Ok(false);
    }
    // Before the first plan, retain actual successful project investigation as work too.
    for row in RawEvidenceReadService::new(SqliteRawEvidenceReader::open_read_only(path)?)
        .list_cycle_kind(root.cycle_id, "PostToolUse")?
    {
        let metadata: Value = serde_json::from_str(&row.metadata_json_raw)?;
        if metadata["authority_source_id"].as_str().is_none() {
            continue;
        }
        let Ok(input) = CodexHookInput::parse(row.body.as_bytes()) else { continue };
        if observed_project_tool_work(&input, root.project_root) { return Ok(true); }
    }
    Ok(false)
}

pub(super) fn observed_project_tool_work(input: &CodexHookInput, project_root: &str) -> bool {
    ody_project_system::codex_hook::workspace_scope::observed_project_access(input, Path::new(project_root))
}

fn pending_id(
    records: &[StoredCanonicalSource],
    session: &str,
    turn: &str,
    kind: &str,
) -> EntryResult<String> {
    let head = records.last().ok_or("project document closeout lacks a canonical head")?;
    Ok(format!(
        "project-documents-close-v1-{}",
        digest(
            json!([head.source().envelope_hash().to_string(), session, turn, kind])
                .to_string()
                .as_bytes()
        )
    ))
}

fn intent_id(kind: &str, session: &str, turn: &str) -> String {
    format!(
        "project-documents-intent-v1-{kind}-{}",
        digest(json!([session, turn]).to_string().as_bytes())
    )
}

fn read_pending(
    root: &RootContext<'_>,
    records: &[StoredCanonicalSource],
    session: &str,
    turn: &str,
) -> EntryResult<Option<Value>> {
    let active = latest_pending(root, records)?;
    if let Some(active) = &active
        && active["session"] == session
        && active["turn"] == turn
        && records.last().is_some_and(|last| active["head"] == last.source().envelope_hash().to_string())
        && read_event(root, &format!("{}-superseded", active["id"].as_str().ok_or("missing closeout id")?))?.is_none()
    {
        return Ok(Some(active.clone()));
    }
    if let Some(active) = &active
        && (active["session"] != session || active["turn"] != turn)
        && let Some(position) = records
            .iter()
            .position(|record| active["head"] == record.source().envelope_hash().to_string())
        && formal_owner(records) == formal_owner(&records[..=position])
    {
        return Ok(None); // A pending user-end turn cannot be stolen by the older formal owner.
    }
    for kind in ["user", "failed", "normal"] {
        let id = pending_id(records, session, turn, kind)?;
        if let Some(pending) = read_event(root, &id)? {
            if superseded_by_reentry(&pending, records) { continue; }
            if read_event(root, &format!("{id}-superseded"))?.is_some() {
                return Ok(None);
            }
            return Ok(Some(pending));
        }
    }
    // Late returns can append a new head while documents are being updated. Preserve the
    // already authorized closeout and its original baseline, but require a fresh review.
    for kind in ["user", "failed", "normal"] {
        let id = pending_id(records, session, turn, kind)?;
        let intent = read_event(root, &intent_id(kind, session, turn))?;
        let Some(previous_id) = active.as_ref().filter(|value| value["session"] == session
                && value["turn"] == turn && value["kind"] == kind)
            .and_then(|value| value["id"].as_str())
            .or_else(|| intent.as_ref().and_then(|value| value["pending_id"].as_str()))
        else { continue };
        if read_event(root, &format!("{previous_id}-superseded"))?.is_some() {
            return Ok(None);
        }
        let Some(mut previous) = read_event(root, previous_id)? else {
            return Err("original project closeout receipt disappeared".into());
        };
        if superseded_by_reentry(&previous, records) { continue; }
        let Some(position) = records
            .iter()
            .position(|record| previous["head"] == record.source().envelope_hash().to_string())
        else {
            return Err("project closeout does not belong to the current canonical prefix".into());
        };
        if formal_owner(records) != formal_owner(&records[..=position]) {
            continue;
        }
        previous["id"] = json!(id);
        previous["head"] = json!(records.last().unwrap().source().envelope_hash().to_string());
        bind_failure_review(records, &mut previous);
        // A new head requires a new review, not an artificial second document edit.
        previous["supersedes"] = json!(previous_id);
        record_event(root, &id, previous.clone())?;
        return Ok(Some(previous));
    }
    // Only an already admitted canonical owner can inherit a pending closeout here.
    // Stop/Pre payloads alone never supply handoff authority.
    if formal_owner(records) == Some((session, turn))
        && let Some(previous) = active
        && (previous["kind"] != "user" || previous["session"] == session)
    {
        let owner = records
            .iter()
            .enumerate()
            .rev()
            .find(|(position, _)| stored_source_is_root_control_turn(records, *position))
            .ok_or("closeout continuation lacks canonical owner")?
            .1;
        if owner.source().role() != CanonicalRole::User
            || owner.source().kind() != CanonicalSourceKind::UserBoundary
        {
            // A late closeout can retain a head from before automatic root recovery.
            // That runtime bridge is not a user prompt and cannot transfer the closeout.
            return Ok(None);
        }
        let prompt = CodexHookInput::parse(owner.source().payload())?;
        if prompt.user_prompt().is_some() {
            return transfer_pending(root, records, previous, &prompt).map(Some);
        }
    }
    Ok(None)
}

fn latest_pending(
    root: &RootContext<'_>,
    records: &[StoredCanonicalSource],
) -> EntryResult<Option<Value>> {
    Ok(latest_pending_including_reentered(root, records)?
        .filter(|pending| !superseded_by_reentry(pending, records)))
}

fn superseded_by_reentry(pending: &Value, records: &[StoredCanonicalSource]) -> bool {
    if pending["kind"] != "normal" { return false; }
    records.iter().position(|row| pending["head"] == row.source().envelope_hash().to_string())
        .is_some_and(|position| records[position + 1..].iter().any(|row|
            ody_application::services::stage_transition::is_record(row)))
}

fn inherit_reentry_baseline(value: &mut Value, previous: &Value, records: &[StoredCanonicalSource]) {
    if superseded_by_reentry(previous, records) {
        value["documents"] = previous["documents"].clone();
        value["supersedes"] = previous["id"].clone();
        value["reentry_transition"] = json!(records.iter().rev()
            .find(|row| ody_application::services::stage_transition::is_record(row))
            .map(|row| row.source().record_id()));
    }
}

fn latest_pending_including_reentered(
    root: &RootContext<'_>,
    records: &[StoredCanonicalSource],
) -> EntryResult<Option<Value>> {
    // The stored intent survives lost files, including documents created after startup.
    let trace = Path::new(root.bootstrap_root).join(".xavi/development_trace.sqlite3");
    if !trace.exists() {
        return Ok(None);
    }
    let reader = RawEvidenceReadService::new(SqliteRawEvidenceReader::open_read_only(trace)?);
    let mut before = None;
    while let Some(row) = reader.latest_cycle_summary(
        root.cycle_id, "ProjectDocuments", "closeout_pending", before,
    )? {
        before = Some(row.row_id);
        let candidate = decode_event(&row)?;
        if candidate["phase"] == "closeout_pending"
            && records
                .iter()
                .any(|record| candidate["head"] == record.source().envelope_hash().to_string())
        {
            return Ok(Some(candidate));
        }
    }
    Ok(None)
}

/// Checks the cycle's closeout intent independently of the requesting turn.
/// An automatic root recovery must not inherit or bypass document-closeout ownership.
pub(super) fn has_pending_closeout(
    root: &RootContext<'_>,
    records: &[StoredCanonicalSource],
) -> EntryResult<bool> {
    Ok(latest_pending(root, records)?.is_some())
}

fn transfer_pending(
    root: &RootContext<'_>,
    records: &[StoredCanonicalSource],
    mut previous: Value,
    input: &CodexHookInput,
) -> EntryResult<Value> {
    let prompt = input.user_prompt().ok_or("document continuation requires a real root prompt")?;
    let kind = previous["kind"].as_str().ok_or("missing closeout kind")?.to_owned();
    let id = format!(
        "{}-input-{}",
        pending_id(records, prompt.session_id(), prompt.turn_id(), &kind)?,
        digest(input.raw())
    );
    previous["supersedes"] = previous["id"].clone();
    previous["id"] = json!(id);
    previous["session"] = json!(prompt.session_id());
    previous["turn"] = json!(prompt.turn_id());
    previous["head"] =
        json!(records.last().ok_or("closeout lacks head")?.source().envelope_hash().to_string());
    bind_failure_review(records, &mut previous);
    // Keep the original closeout baseline across real supplemental inputs.
    previous["continuation_prompt"] = json!(std::str::from_utf8(input.raw())?);
    record_event(root, &id, previous.clone())?;
    let superseded = previous["supersedes"].as_str().ok_or("missing previous closeout")?;
    record_event(
        root,
        &format!("{superseded}-superseded"),
        json!({
            "phase":"closeout_superseded", "replacement_id":id,
            "session":prompt.session_id(), "turn":prompt.turn_id(),
        }),
    )?;
    if matches!(kind.as_str(), "user" | "failed") {
        let intent = intent_id(&kind, prompt.session_id(), prompt.turn_id());
        if read_event(root, &intent)?.is_none() {
            record_event(
                root,
                &intent,
                json!({
                    "phase":"closeout_intent", "kind":kind, "session":prompt.session_id(),
                    "turn":prompt.turn_id(), "pending_id":id,
                }),
            )?;
        }
    }
    Ok(previous)
}


pub(super) fn continue_on_prompt_in_snapshot(
    root: &RootContext<'_>,
    context: &ResolvedProjectHookContext,
    input: &CodexHookInput,
    installation_id: &str,
    before: &ody_application::services::canonical_evidence_service::CanonicalCycleSnapshot,
) -> EntryResult<Option<CodexHookResponse>> {
    let Some(prompt) = input.user_prompt() else { return Ok(None) };
    if input.observed_runtime_agent_id().is_some() || prompt.has_subagent_context() {
        return Ok(None);
    }
    if before.state().is_terminal() {
        return Ok(None);
    }
    let Some(previous) = latest_pending(root, before.records())? else { return Ok(None) };
    if previous["session"] != prompt.session_id() {
        // A document receipt does not replace the existing cross-session recovery
        // and user-termination provenance contracts.
        return if previous["kind"] == "user" {
            Ok(Some(CodexHookResponse::AddUserPromptContext {
                context: format!(
                    "Project documentation closeout is in progress under a user termination request from the previous session. The original request and unfinished documents are preserved. Current input alone does not turn the previous user's original termination text into another session's termination authority. Admit {FORMAL_CYCLE_END_MARKER} in the current session to continue documentation closeout and termination. Do not run Ody's root ender or start new product work."
                ),
            }))
        } else {
            Ok(None)
        }; // The existing formal recovery path owns cross-session admission.
    }
    if requests::contains_prompt(root, &previous, input.raw())? {
        return Ok(Some(CodexHookResponse::AddUserPromptContext {
            context: closeout_context(root, &previous)?,
        }));
    }
    if previous["kind"] != "user" {
        let authority = ControlBoundaryService::recovery_authority_from_snapshot(before.records())?;
        validate_root_authority(root, &authority)?;
        user_continuation::observe(input, context, root, &authority, installation_id)?;
    }
    let current = ody_evidence_db::CanonicalEvidenceStoreFactory
        .load_snapshot(context.database_path(), root.cycle_id)?;
    if current.state() != before.state()
        || (previous["kind"] != "user"
            && root_formal_turn_status_in_records(input, current.records())
                != RootFormalTurnStatus::Current)
    {
        return Err("project closeout continuation requires a settled real root prompt without a stage change".into());
    }
    let previous = transfer_pending(root, current.records(), previous, input)?;
    Ok(Some(CodexHookResponse::AddUserPromptContext {
        context: closeout_context(root, &previous)?,
    }))
}

fn formal_owner(records: &[StoredCanonicalSource]) -> Option<(&str, &str)> {
    records.iter().enumerate().rev().find_map(|(position, record)| {
        if !stored_source_is_root_control_turn(records, position) {
            return None;
        }
        Some((
            record.source().runtime().runtime_session_ref().value()?,
            record.source().runtime().runtime_turn_ref().value()?,
        ))
    })
}

pub(super) fn pending(
    root: &RootContext<'_>,
    records: &[StoredCanonicalSource],
    input: &CodexHookInput,
) -> EntryResult<Option<Value>> {
    if records.is_empty()
        || input.observed_runtime_agent_id().is_some()
        || records
            .last()
            .is_some_and(|record| record.source().kind() == CanonicalSourceKind::FinalClose)
    {
        return Ok(None);
    }
    let Some(turn) = input.runtime_turn_id() else { return Ok(None) };
    match read_pending(root, records, input.runtime_session_id(), turn) {
        // An optional trace failure in a project without documents cannot replace the
        // established tool/root decision. Terminal gates still fail closed on unreadable
        // initialized receipts, and no document write authority is granted here.
        Err(_)
            if fs::symlink_metadata(Path::new(root.project_root).join("doc"))
                .is_err_and(|error| error.kind() == std::io::ErrorKind::NotFound) =>
        {
            Ok(None)
        }
        result => result,
    }
}

fn completion_id(id: &str, files: &Value) -> String {
    format!("{id}-complete-{}", digest(files.to_string().as_bytes()))
}

pub(super) fn completed(root: &RootContext<'_>, pending: &Value) -> EntryResult<bool> {
    let Ok(files) = documents(root) else { return Ok(false) };
    review_basis::complete(root, pending, &files, review_basis::for_documents(root, pending, &files)?.as_ref())
}

fn closeout_command(root: &RootContext<'_>, pending: &Value, operation: &str) -> EntryResult<String> {
    let executable = current_hook_executable()?;
    encode_single_shell_command(&[
        path_text(&executable, "installed executable")?.to_owned(),
        "project-docs".to_owned(),
        operation.to_owned(),
        "--repo-root".to_owned(),
        root.bootstrap_root.to_owned(),
        "--cycle-id".to_owned(),
        root.cycle_id.to_owned(),
        "--session-id".to_owned(),
        pending["session"].as_str().ok_or("missing closeout session")?.to_owned(),
        "--turn-id".to_owned(),
        pending["turn"].as_str().ok_or("missing closeout turn")?.to_owned(),
    ])
}

fn closeout_context(root: &RootContext<'_>, pending: &Value) -> EntryResult<String> {
    closeout_context_with_body(root, pending, false)
}

/// Stop reasons and PreTool denials are visible in the host UI. The full model
/// instructions remain available through the authenticated status command.
fn closeout_visible_context(root: &RootContext<'_>, pending: &Value) -> EntryResult<String> {
    let files = inventory(root);
    let basis = review_basis::for_documents(root, pending, &files)?;
    if review_basis::complete(root, pending, &files, basis.as_ref())? {
        return Ok(if pending["kind"] == "normal" {
            "The job cycle has not ended. Document and input review is complete. Execute the current formal FinalClose operation. There is no need to reread or edit all documents."
        } else { "The job cycle has not ended. Document and input review is complete. Await termination confirmation at the actual Stop." }.into());
    }
    let state = if basis.as_ref().is_some_and(|b| b["documents"] == files) {
        "Document review complete · New user input needs a decision"
    } else if entry(root, "ender.md").is_err() {
        "project/doc/ender.md cannot be read; recovery required"
    } else {
        "Project closeout document review required"
    };
    let kind = match pending["kind"].as_str() {
        Some("user") => "User termination request",
        Some("failed") => "Operational error termination",
        _ => "Normal closeout",
    };
    Ok(format!(
        "The job cycle has not ended. {kind}: {state}.\nUse the following command to check the remaining review and current evidence. Do not start new product work.\n{}",
        closeout_command(root, pending, "status")?,
    ))
}

fn closeout_context_for_input(root: &RootContext<'_>, pending: &Value, input: &CodexHookInput) -> EntryResult<String> {
    if input.stop().is_some() || input.bash_pre_tool().is_some() {
        closeout_visible_context(root, pending)
    } else {
        closeout_context(root, pending)
    }
}

pub(super) fn closeout_context_with_body(
    root: &RootContext<'_>,
    pending: &Value,
    force_body: bool,
) -> EntryResult<String> {
    let command = closeout_command(root, pending, "finish")?;
    let status = closeout_command(root, pending, "status")?;
    let files = inventory(root);
    let basis = review_basis::for_documents(root, pending, &files)?;
    if pending["kind"] == "normal" && let Some(basis) = &basis
        && basis["documents"] == files {
        let ready = review_basis::complete(root, pending, &files, Some(basis))?;
        let next = if ready {
            "Document and input review is complete. Execute the current formal FinalClose operation.".to_owned()
        } else {
            format!("Answer the new input directly and decide only the remaining requests. There is no need to review all documents or rewrite 02.\n{command} --input-json '{{\"requests\":[{{\"source_id\":\"provided new input ID\",\"disposition\":\"closeout or after_closeout\",\"reason\":\"answer or incorporation location, or remaining work\"}}]}}'")
        };
        let ender = entry(root, "ender.md")?;
        let delivery = context_delivery::ender_delivery(root, pending, &ender)?;
        let delivered = read_event(root, &format!("{}-delivered", delivery["id"].as_str().ok_or("missing delivery id")?))?.is_some();
        let body = if force_body || !delivered {
            format!("\nPreserve the document review evidence. Instruction body needed in the current receiving context:\n<project-ender>\n{ender}\n</project-ender>{}", context_delivery::marker(&delivery))
        } else { String::new() };
        return Ok(format!("The job cycle has not ended. Review evidence for the same documents: {}.\n{next}\n{}{body}",
            basis["receipt"], requests::review_context(root, pending, true)?));
    }
    let review_state = if completed(root, pending)? {
        "Closeout documents complete · awaiting delivery of termination guidance and confirmation of actual termination"
    } else {
        "Per-document review and verification of actual updates required"
    };
    let ender = match entry(root, "ender.md") {
        Ok(ender) => ender,
        Err(error) => {
            return Ok(format!(
                "Job cycle has not ended. Project document closeout is incomplete: project/doc/ender.md cannot actually be read: {error}. The original termination reason ({}) has been preserved, and FinalClose has not been executed. Restore that project document and reread its current contents with the following standalone command:\n{status}\nDo not substitute the root ender.md. Current document state: {}. Completion command: {command} --input-json '<per-document review JSON>'.",
                pending["reason"],
                inventory(root),
            ));
        }
    };
    let read_id = format!(
        "{}-ender-{}",
        pending["id"].as_str().ok_or("missing closeout id")?,
        digest(ender.as_bytes())
    );
    record_event(
        root,
        &read_id,
        json!({"phase":"project_ender_context",
        "session":pending["session"], "turn":pending["turn"], "ender":ender}),
    )?;
    let delivery = context_delivery::ender_delivery(root, pending, &ender)?;
    if !force_body && read_event(root, &format!("{}-delivered", delivery["id"].as_str().ok_or("missing context id")?))?.is_some() {
        let request_context = requests::review_context(root, pending, false)?;
        return Ok(format!(
            "The job cycle has not ended. The current ender body has already been output to the same recipient. Reuse the existing body, but reread it through status if you do not remember it or need it after compaction. FinalClose has not yet been confirmed.\nBody reference: {}\nTermination reason: {}\nCurrent review state: {review_state}\n{request_context}\nReread the body:\n{status} --reread true\nComplete document review or redeliver an existing completion:\n{command} --input-json '<required per-document review JSON and new requests decisions>'",
            delivery["id"], pending["reason"],
        ));
    }
    let request_context = requests::review_context(root, pending, true)?;
    let document_scope = if let Some(basis) = &basis {
        let changed: Vec<_> = PROJECT_DOCUMENT_FILES.iter().filter(|name| basis["documents"][**name] != files[**name]).collect();
        format!("Review only the files changed since the previous review: {}. Preserve existing document reviews and request decisions. Do not edit 02 again merely as a formality. Put decisions for changed paths in documents and only new inputs in requests.", json!(changed))
    } else {
        "This is the initial closeout. Review all nine files individually and update 02_recent_changes.md with the actual final results. Compare documents decisions against the baseline hashes from the initial closeout.".to_owned()
    };
    Ok(format!(
        "Job cycle not ended. FinalClose has not yet been finalized.\nCurrent review status: {review_state}\nTermination cause: {}\nActual contents of {}/doc/ender.md:\n<project-ender>\n{ender}\n</project-ender>\nCurrent document inventory: {}\nRecord only this job cycle's actual product changes, check results, FAIL/UNRUN, and remaining work according to each document's role. {document_scope} This closeout authority does not include product source edits, additional checks, delegation, or retries. Do not run the Ody root ender.md or automatically close out ody_doc/.\nModify documents only through apply_patch for the nine paths above. If you edited or restored ender.md itself, reread its current contents with the following standalone command before confirming:\n{status}\nThen confirm by appending --input-json '<JSON>' to the following standalone command:\n{command}\nJSON format: {{\"summary\":\"Summary of actual product work\",\"documents\":[{{\"path\":\"Filename\",\"disposition\":\"updated or unchanged\",\"reason\":\"Actual explanation for the change or NO CHANGE\"}}]}}. Determine changes by comparing against the hashes at the start of closeout, and do not omit any paths changed since the previous review. After confirmation, run the original normal termination command as a new input, or continue the actual Stop for error/user termination.",
        pending["reason"].as_str().unwrap_or("job cycle completion"),
        root.project_root,
        inventory(root),
    ) + &format!("\n{request_context}") + &context_delivery::marker(&delivery))
}

fn bind_failure_review(records: &[StoredCanonicalSource], pending: &mut Value) {
    if pending["kind"] == "failed"
        && let Some(review) = ody_application::services::operational_failure_service::latest(records) {
        pending["failure_review"] = json!({"id":review.source().record_id(),
            "sha256":review.source().envelope_hash().to_string()});
    }
}

/// Operational failure closes distinguish a missing closeout capability from ordinary review work.
pub(super) fn prepare_operational_failure(root: &RootContext<'_>, records: &[StoredCanonicalSource],
    input: &CodexHookInput, reason: &str) -> EntryResult<(Option<String>, ody_domain::canonical_close::FailureDocumentOutcome)> {
    use ody_domain::canonical_close::FailureDocumentOutcome;
    let previous = latest_pending_including_reentered(root, records)?;
    if (previous.is_none() && !configured(root)?) || !has_work(root, records)? {
        return Ok((None, FailureDocumentOutcome::NotRequired));
    }
    // An actual read error is evidence of a broken closeout dependency, not a normal user wait.
    documents(root)?;
    Ok((prepare(root, records, input, "failed", reason)?, FailureDocumentOutcome::Completed))
}

/// Called only after the original termination boundary has proved its authority.
pub(super) fn prepare(
    root: &RootContext<'_>,
    records: &[StoredCanonicalSource],
    input: &CodexHookInput,
    kind: &str,
    reason: &str,
) -> EntryResult<Option<String>> {
    let previous = latest_pending_including_reentered(root, records)?;
    if (previous.is_none() && !configured(root)?) || !has_work(root, records)? {
        return Ok(None);
    }
    let turn = input.runtime_turn_id().ok_or("project closeout requires an actual root turn")?;
    let id = pending_id(records, input.runtime_session_id(), turn, kind)?;
    if kind == "user"
        && let Some(previous) = &previous
    {
        let already_received = requests::contains_prompt(root, previous, input.raw())?;
        let same_owner = previous["session"] == input.runtime_session_id()
            && previous["turn"] == turn;
        if already_received && !same_owner {
            // Replaying an old End must not recover the old turn's document authority.
            return Ok(Some(closeout_context_for_input(root, previous, input)?));
        }
        if !already_received || previous["kind"] != "user" {
            let prompt = input.user_prompt().ok_or("closeout transfer requires an actual user end")?;
            if input.observed_runtime_agent_id().is_some()
                || prompt.has_subagent_context()
                || !is_user_termination_prompt(prompt.prompt())
            {
                return Err("closeout transfer requires the actual root termination marker".into());
            }
            let mut continued = previous.clone();
            if previous["kind"] != "user" || previous["session"] != prompt.session_id() {
                // A different session supplies its own real authorization. The predecessor
                // remains in the chain so its inputs and original document baseline survive.
                continued["kind"] = json!("user");
                continued["reason"] = json!(reason);
                continued["trigger"] = json!(std::str::from_utf8(input.raw())?);
            }
            let continued = transfer_pending(root, records, continued, input)?;
            return Ok(Some(closeout_context_for_input(root, &continued, input)?));
        }
    }
    if let Some(previous) = &previous
        && (previous["session"] != input.runtime_session_id() || previous["turn"] != turn)
        && previous["kind"] == "user"
        && kind != "user"
    {
        return Ok(Some(closeout_context_for_input(root, previous, input)?));
    }
    let stored = read_pending(root, records, input.runtime_session_id(), turn)?;
    let stored = match stored {
        Some(stored) if stored["kind"] != kind => {
            if stored["kind"] == "user" || (stored["kind"] == "failed" && kind == "normal") {
                // A normal attempt cannot erase an already authorized termination.
                return Ok(Some(closeout_context_for_input(root, &stored, input)?));
            }
            None // A new error or actual user end supersedes normal preparation.
        }
        other => other,
    };
    let pending = if let Some(stored) = stored {
        stored
    } else {
        let mut value = json!({"id":id, "phase":"closeout_pending", "kind":kind,
            "reason":reason, "session":input.runtime_session_id(), "turn":turn,
            "head":records.last().unwrap().source().envelope_hash().to_string(),
            "documents":inventory(root),
            "trigger":std::str::from_utf8(input.raw())?});
        bind_failure_review(records, &mut value);
        if let Some(previous) = &previous {
            inherit_reentry_baseline(&mut value, previous, records);
        }
        record_event(root, &id, value.clone())?;
        if let Some(previous_id) = previous.as_ref().and_then(|value| value["id"].as_str())
            && previous_id != id
            && read_event(root, &format!("{previous_id}-superseded"))?.is_none()
        {
            record_event(
                root,
                &format!("{previous_id}-superseded"),
                json!({
                    "phase":"closeout_superseded", "replacement_id":id,
                    "session":input.runtime_session_id(), "turn":turn,
                }),
            )?;
        }
        if matches!(kind, "user" | "failed") {
            let intent_id = intent_id(kind, input.runtime_session_id(), turn);
            if read_event(root, &intent_id)?.is_none() {
                record_event(
                    root,
                    &intent_id,
                    json!({"phase":"closeout_intent", "kind":kind,
                    "session":input.runtime_session_id(), "turn":turn, "pending_id":id}),
                )?;
            }
        }
        value
    };
    // Reviewed user closeout still belongs to the real Stop. A replayed End must not
    // fall through to direct termination or replace the retained authorization.
    if completed(root, &pending)? && kind != "user" {
        return Ok(None);
    }
    Ok(Some(closeout_context_for_input(root, &pending, input)?))
}

pub(super) fn finish(root: &RootContext<'_>, pending: &Value, mut review: Value) -> EntryResult<Value> {
    let files = documents(root)?;
    let id = pending["id"].as_str().ok_or("missing closeout id")?;
    let basis = review_basis::for_documents(root, pending, &files)?;
    let same_documents = basis.as_ref().is_some_and(|b| b["documents"] == files);
    let same_ender = basis.as_ref().is_some_and(|b| b["documents"]["ender.md"] == files["ender.md"]);
    let ender_read =
        format!("{id}-ender-{}", files["ender.md"]["sha256"].as_str().ok_or("missing ender hash")?);
    if !same_ender && read_event(root, &ender_read)?.is_none() {
        return Err(format!(
            "read the current project ender through project-docs status before confirming closeout:\n{}",
            closeout_command(root, pending, "status")?,
        ).into());
    }
    let completion_id = completion_id(id, &files);
    if read_event(root, &completion_id)?.is_some() {
        return Ok(json!({"status":"already_complete", "receipt":completion_id}));
    }
    if same_documents && review.get("summary").is_none() {
        review["summary"] = basis.as_ref().unwrap()["review"]["summary"].clone();
    }
    if review["summary"].as_str().is_none_or(|value| value.trim().is_empty()) {
        return Err("project document closeout needs the actual product summary".into());
    }
    review_basis::merge_requests(root, pending, &mut review, basis.as_ref())?;
    if same_documents && review.get("documents").is_none() {
        review["documents"] = json!([]);
    }
    let entries = review["documents"].as_array().ok_or("review each changed project document")?;
    let mut seen = BTreeSet::new();
    for entry in entries {
        let name = entry["path"].as_str().ok_or("missing reviewed document path")?;
        if !PROJECT_DOCUMENT_FILES.contains(&name) || !seen.insert(name) {
            return Err("document review has an unknown or duplicate path".into());
        }
        let changed = files[name] != pending["documents"][name];
        let expected = if changed { "updated" } else { "unchanged" };
        if entry["disposition"] != expected
            || entry["reason"].as_str().is_none_or(|value| value.trim().is_empty())
        {
            return Err(format!(
                "document review does not match actual bytes or lacks reason: {name}"
            )
            .into());
        }
    }
    if PROJECT_DOCUMENT_FILES.iter().any(|name| !seen.contains(name)
        && basis.as_ref().is_none_or(|b| b["documents"][*name] != files[*name])) {
        return Err("review every unreviewed or changed project document".into());
    }
    if basis.is_none() && files["02_recent_changes.md"] == pending["documents"]["02_recent_changes.md"] {
        return Err(
            "project/doc/02_recent_changes.md must record the actual final work before closeout"
                .into(),
        );
    }
    let delivery_id = if same_ender {
        basis.as_ref().unwrap()["ender_delivery_id"].clone()
    } else {
        context_delivery::ender_delivery(root, pending, &entry(root, "ender.md")?)?["id"].clone()
    };
    record_event(
        root,
        &completion_id,
        json!({"phase":"closeout_complete",
        "pending_id":id, "session":pending["session"], "turn":pending["turn"],
        "documents":files, "review":review, "ender_delivery_id":delivery_id,
        "previous_review":basis.as_ref().map(|b| &b["receipt"])}),
    )?;
    Ok(json!({"status":"complete", "receipt":completion_id}))
}

pub(super) fn delivery_result(
    root: &RootContext<'_>,
    database: &Path,
    pending: &Value,
    result: Value,
) -> EntryResult<Value> {
    let receipt = result["receipt"].as_str().ok_or("document delivery lacks its completion receipt")?.to_owned();
    prepare_delivery_result(root, database, pending, result).map_err(|error| {
        let cycle_status = match ody_evidence_db::CanonicalEvidenceStoreFactory.load_snapshot(database, root.cycle_id) {
            Ok(snapshot) if !snapshot.state().is_terminal() => "The job cycle has not ended.",
            Ok(_) => "A terminal state has been observed. Termination history and disconnection require separate verification.",
            Err(_) => "Job cycle termination status is unverified: the current canonical lookup also failed.",
        };
        format!(
            "{cycle_status} The document review completion record has been saved (receipt: {receipt}, pending: {}). Failed to generate the termination notice: {error}. Do not treat this response as completion of the entire termination and disconnection. Verify the current evidence through the official status lookup, and use project-docs status if the job cycle has not ended. Reuse the completion record for the same pending/document hashes when redelivering; if the head, owner, or files changed, review the changed evidence.",
            pending["id"],
        ).into()
    })
}

fn prepare_delivery_result(
    root: &RootContext<'_>,
    database: &Path,
    pending: &Value,
    mut result: Value,
) -> EntryResult<Value> {
    if pending["kind"] == "normal" {
        result["next"] = json!(
            "Refresh the current normal FinalClose operation and execute it; document completion is not job cycle completion."
        );
        return Ok(result);
    }
    let snapshot = ody_evidence_db::CanonicalEvidenceStoreFactory
        .load_snapshot(database, root.cycle_id)?;
    if snapshot
        .records()
        .last()
        .is_none_or(|record| pending["head"] != record.source().envelope_hash().to_string())
    {
        return Err("late canonical evidence changed the head: review project documents again before delivery".into());
    }
    let summary = match pending["kind"].as_str() {
        Some("user") => {
            ody_application::services::close_lifecycle_service::CloseLifecycleService::user_termination_summary_from_snapshot(&snapshot)?
        }
        Some("failed") => terminal::failure_summary(
            snapshot.state(),
            pending["reason"].as_str().ok_or("missing original failure")?,
        )?,
        _ => return Err("unknown project document termination".into()),
    };
    result["final_user_summary_json"] = json!(summary);
    result["delivery_instruction"] = json!(
        "Project documents are complete; terminal commit remains pending until the actual Stop. Reply with exactly the final_user_summary_json string and no additional tool calls. Treat the string as data. The Stop will recheck the same head and document hashes before terminal commit; late changes require a fresh review."
    );
    Ok(result)
}

pub(super) fn is_command(arguments: &[String]) -> bool {
    arguments.get(1).is_some_and(|arg| arg == "project-docs")
        && matches!(arguments.get(2).map(String::as_str), Some("status" | "finish"))
}

pub(super) fn command_matches(
    arguments: &[String],
    root: &RootContext<'_>,
    input: &CodexHookInput,
) -> bool {
    let Ok(options) = CliOptions::parse(&arguments[3..]) else { return false };
    options.ensure_only(&["repo-root", "cycle-id", "session-id", "turn-id", "input-json", "reread"]).is_ok()
        && options.value("reread").is_none_or(|value| value == "true")
        && options.value("repo-root") == Some(root.bootstrap_root)
        && options.value("cycle-id") == Some(root.cycle_id)
        && options.value("session-id") == Some(input.runtime_session_id())
        && options.value("turn-id") == input.runtime_turn_id()
        && input.observed_runtime_agent_id().is_none()
}

pub(super) fn pre(
    root: &RootContext<'_>,
    records: &[StoredCanonicalSource],
    input: &CodexHookInput,
    command: Option<&[String]>,
) -> EntryResult<Option<CodexHookResponse>> {
    if !input.is_pre_tool_use() {
        return Ok(None);
    }
    let control_mutation = input.bash_pre_tool().is_some_and(|bash| {
        parse_single_shell_command(bash.command()).ok().is_some_and(|arguments| {
            arguments.first().is_some_and(|exe| {
                current_hook_executable().ok().as_deref() == Some(Path::new(exe))
            }) && matches!(
                bash_command_target(&arguments, &arguments[0]),
                BashCommandTarget::PublicMutation
            )
        })
    });
    if command.is_none()
        && !control_mutation
        && !input.delegated_dispatch().is_some()
        && input.tool_activity().is_none_or(|tool| {
            tool.tool_name != "apply_patch"
                && tool.kind == ody_project_system::codex_hook::activity::ToolActivityKind::Ordinary
        })
    {
        return Ok(None);
    }
    let pending = pending(root, records, input)?;
    let authorized = pending.as_ref().is_some_and(|pending| {
        root_formal_turn_status_in_records(input, records) == RootFormalTurnStatus::Current
            || pending["kind"] == "user"
    }) && input.observed_runtime_agent_id().is_none();
    if let Some(command) = command {
        return Ok(Some(if authorized && command_matches(command, root, input) {
            CodexHookResponse::Continue
        } else {
            CodexHookResponse::DenyPreTool {
            reason:"project-docs requires the exact closeout root/head; no child or maintenance authority".into(),
        }
        }));
    }
    if !authorized {
        if input.observed_runtime_agent_id().is_none()
            && root_formal_turn_status_in_records(input, records) == RootFormalTurnStatus::Current
            && has_pending_closeout(root, records)?
        {
            return Ok(Some(CodexHookResponse::DenyPreTool {
                reason: "Project document closeout belongs to another turn. Current formal execution-authority attachment alone cannot transfer closeout ownership or permit ordinary work to continue. Continue document closeout through actual supplementary user input.".into(),
            }));
        }
        return Ok(None);
    }
    let pending = pending.unwrap();
    if input.tool_activity().is_some_and(|tool| tool.tool_name == "apply_patch") {
        return Ok(Some(
            if ody_project_system::codex_hook::product_effect::is_project_document_patch(
                input,
                Path::new(root.project_root),
            ) {
                CodexHookResponse::Continue
            } else {
                CodexHookResponse::DenyPreTool {
            reason:"Project documentation closeout permits only addition/update patches to the nine documents in project/doc. Deletion, moving and mixed paths are not permitted.".into(),
        }
            },
        ));
    }
    if input.delegated_dispatch().is_some()
        || input.tool_activity().is_some_and(|tool| {
            tool.kind != ody_project_system::codex_hook::activity::ToolActivityKind::Ordinary
        })
    {
        return Ok(Some(CodexHookResponse::DenyPreTool {
            reason:
                "Do not delegate new work or rerun an existing delegate during project documentation closeout."
                    .into(),
        }));
    }
    if pending["kind"] != "normal"
        && input.bash_pre_tool().is_some_and(|bash| {
            parse_single_shell_command(bash.command()).ok().is_some_and(|arguments| {
                arguments.first().is_some_and(|exe| {
                    current_hook_executable().ok().as_deref() == Some(Path::new(exe))
                }) && matches!(
                    bash_command_target(&arguments, &arguments[0]),
                    BashCommandTarget::PublicMutation
                )
            })
        })
    {
        return Ok(Some(CodexHookResponse::DenyPreTool {
            reason:"The termination request is preserved. Continue termination at the actual Stop after project documentation closeout; do not start execution of another job cycle.".into(),
        }));
    }
    Ok(None)
}

pub(super) fn resume_stop(
    context: &ResolvedProjectHookContext,
    root: &RootContext<'_>,
    input: &CodexHookInput,
) -> EntryResult<Option<terminal::StopBoundaryOutcome>> {
    if input.stop().is_none() {
        return Ok(None);
    }

    let snapshot = ody_evidence_db::CanonicalEvidenceStoreFactory
        .load_snapshot(context.database_path(), root.cycle_id)?;
    // An explicit user closeout has its own exact End/owner/document proof below.
    // A prior failure review belongs to the older formal root and cannot replace it.
    // Read-only selection grants no authority; unreadable trace keeps the established
    // failure route (including its unavailable-document handling) before pending fails closed.
    let user_closeout = matches!(latest_pending(root, snapshot.records()),
        Ok(Some(value)) if value["kind"] == "user");
    if !user_closeout {
        if let Some(outcome) = super::operational_failure::route(input, context.database_path(), root, &snapshot)? {
            return Ok(Some(outcome));
        }
    }
    let Some(pending) = pending(root, snapshot.records(), input)? else { return Ok(None) };
    // A saved legacy failure closeout is evidence of unfinished aftercare,
    // not a requirement to finish documents before revoking execution.
    if pending["kind"] == "failed" {
        return terminal::close_failed_cycle(input, context.database_path(), root,
            pending["reason"].as_str().ok_or("missing original failure")?).map(Some);
    }
    if !completed(root, &pending)? {
        return Ok(Some(terminal::StopBoundaryOutcome::new(
            CodexHookResponse::Block { reason: closeout_visible_context(root, &pending)? },
            None,
        )));
    }
    match pending["kind"].as_str() {
        Some("failed") => terminal::close_failed_cycle(
            input,
            context.database_path(),
            root,
            pending["reason"].as_str().ok_or("missing original failure")?,
        )
        .map(Some),
        Some("user") => {
            let original = CodexHookInput::parse(
                pending["trigger"].as_str().ok_or("missing exact user end")?.as_bytes(),
            )?;
            if !original
                .user_prompt()
                .is_some_and(|prompt| is_user_termination_prompt(prompt.prompt()))
                || original.runtime_session_id() != input.runtime_session_id()
                || (original.runtime_turn_id() != input.runtime_turn_id()
                    && pending["continuation_prompt"].as_str().is_none_or(|raw| {
                        CodexHookInput::parse(raw.as_bytes()).ok().is_none_or(|continuation| {
                            continuation.user_prompt().is_none()
                                || continuation.observed_runtime_agent_id().is_some()
                                || continuation.runtime_session_id() != input.runtime_session_id()
                                || continuation.runtime_turn_id() != input.runtime_turn_id()
                        })
                    }))
            {
                return Err("pending termination differs from the exact user authorization".into());
            }
            termination::commit_user_termination_after_documents(
                context,
                root,
                &original,
                &snapshot,
                &pending,
            )?;
            terminal::route_stop_boundary_with_outcome(
                input,
                context.database_path(),
                Some(root.cycle_id),
                Some(root),
            )
            .map(Some)
        }
        Some("normal") => Ok(None),
        _ => Err("unknown project document closeout kind".into()),
    }
}

pub(crate) fn run(args: &[String]) -> EntryResult<()> {
    let command = args.first().ok_or("expected project-docs status or finish")?;
    let options = CliOptions::parse(&args[1..])?;
    options.ensure_only(&["repo-root", "cycle-id", "session-id", "turn-id", "input-json", "reread"])?;
    let roots = resolve_project_roots(options.required_non_blank("repo-root")?)?;
    let bootstrap = roots.bootstrap_root().as_path();
    let manager = ProjectCodexHookManager::new(bootstrap)?;
    let context = manager.resolve_current_installed_context()?;
    let session = options.required_non_blank("session-id")?;
    let turn = options.required_non_blank("turn-id")?;
    if current_codex_thread_id()? != session
        || options.value("cycle-id") != Some(context.cycle_id())
    {
        return Err("project documents require the actual bound root session/cycle".into());
    }
    let root = RootContext { observations: Default::default(),
        bootstrap_root: path_text(bootstrap, "bootstrap")?,
        project_root: path_text(roots.project_root().as_path(), "project")?,
        cycle_id: context.cycle_id(),
        logical_id: context.root_logical_agent_id(),
    };
    let records = context.snapshot().records();
    if records
        .last()
        .is_some_and(|record| record.source().kind() == CanonicalSourceKind::FinalClose)
    {
        return Err("project document closeout must precede FinalClose".into());
    }
    let pending = read_pending(&root, records, session, turn)?
        .ok_or("no project document closeout for this exact head/root turn")?;
    if context.runtime_session_id() != Some(session) && pending["kind"] != "user" {
        return Err("project document closeout belongs to the bound root session".into());
    }
    match command.as_str() {
        "status" => {
            let force_body = match options.value("reread") {
                None => false,
                Some("true") => true,
                _ => return Err("reread must be true when explicitly requesting the full ender".into()),
            };
            let context = closeout_context_with_body(&root, &pending, force_body)?;
            let mut output = std::io::stdout().lock();
            writeln!(output, "{context}")?;
            output.flush()?;
            context_delivery::acknowledge_context(&root, &context)?;
        }
        "finish" => {
            let result = finish(
                &root,
                &pending,
                serde_json::from_str(options.required_non_blank("input-json")?)?,
            )?;
            println!("{}", delivery_result(&root, context.database_path(), &pending, result)?);
        }
        _ => return Err("expected project-docs status or finish".into()),
    }
    Ok(())
}

/// Defense in depth at the actual canonical write, after exact replay was handled.
pub(crate) fn require_normal_closeout(
    bootstrap: &Path,
    project: &Path,
    cycle: &str,
    records: &[StoredCanonicalSource],
    session: &str,
    turn: &str,
) -> EntryResult<()> {
    let root = RootContext { observations: Default::default(),
        bootstrap_root: path_text(bootstrap, "bootstrap")?,
        project_root: path_text(project, "project")?,
        cycle_id: cycle,
        logical_id: "orchestra",
    };
    if (latest_pending(&root, records)?.is_none() && !configured(&root)?)
        || !has_work(&root, records)? {
        return Ok(());
    }
    let pending = read_pending(&root, records, session, turn)?
        .ok_or("project document closeout must run before FinalClose admission")?;
    if pending["kind"] != "normal" || !completed(&root, &pending)? {
        return Err("project document closeout is incomplete or changed after confirmation".into());
    }
    Ok(())
}
