//! Installed, root-only failure review and best-effort observation into the existing raw DB.
use crate::CliOptions;
use ody_application::services::{
    canonical_evidence_service::{CanonicalCycleSnapshot, CanonicalEvidenceService},
    control_boundary_service::{ControlBoundaryService, root_turn_recovery::latest_root},
    operational_failure_service::{
        self as failure, EvidenceRef, FailureEffect, FailurePoint, OperationalFailureObservationV1,
    },
    raw_evidence_read_service::RawEvidenceReadService,
    raw_evidence_write_service::RawEvidenceWriteService,
};
use ody_domain::{
    canonical_evidence::{CycleStateFingerprint, Sha256Digest},
    raw_evidence::RawEvidenceInput,
};
use ody_evidence_db::{
    CanonicalEvidenceStoreFactory,
    development_trace::{
        sqlite_raw_evidence_reader::SqliteRawEvidenceReader,
        sqlite_raw_evidence_writer::SqliteRawEvidenceWriter,
    },
};
use ody_project_system::{
    codex_hook::BashAdmissionStore,
    project_codex_hooks::{ProjectCodexHookManager, ProjectHookState},
};
use serde_json::json;
use std::{error::Error, path::Path};
type Result<T> = std::result::Result<T, Box<dyn Error + Send + Sync>>;


/// Read-only explanation of the same review and pending-boundary validators used by Stop.
/// The supplied operation has already been constrained by current external admissions.
fn review_context(
    snapshot: &CanonicalCycleSnapshot,
    raw: Option<&ody_domain::raw_evidence::RawEvidenceRecord>,
    next_operation: serde_json::Value,
) -> Result<serde_json::Value> {
    let rows = snapshot.records();
    let current_review = match failure::current(rows, snapshot.state()) {
        Ok(Some((row, data))) => json!({"status":"current", "record_id":row.source().record_id(),
            "reason":data.reason,"unfinished":data.unfinished}),
        Ok(None) => json!({"status":"absent"}),
        Err(reason) => json!({"status":"stale","reason":reason}),
    };
    let observation_context = raw.map(|raw| {
        let parsed = serde_json::from_str::<OperationalFailureObservationV1>(&raw.body);
        match parsed {
            Ok(observation) => json!({"event_id":raw.event_id,
                "validation_error":observation.validate(rows).err(),
                "matches_current_state":observation.state_sha256 == CycleStateFingerprint::of(snapshot.state()).digest().to_string(),
                "original_root":observation.root,"original_head":observation.head}),
            Err(error) => json!({"event_id":raw.event_id,"validation_error":error.to_string()}),
        }
    });
    let pending = ControlBoundaryService::operational_failure_pending_boundary(rows, snapshot.state())?;
    Ok(json!({"query_grants_execution":false,"current_review":current_review,
        "observation_context":observation_context,"pending_boundary":pending,
        "next_operation":next_operation,
        "guidance":"Report the observed blocker and last actual result now. No observation means no recorded Ody failure; do not create one by failing another command. Use the current review, original result and supplied pending boundary. A stale review needs only changed evidence reconsidered. Normal waits and project FAIL/UNRUN remain separate. Once actual Ody progress is impossible, record the explicit review, preserve results, complete permitted document closeout and let the current root Stop run. Do not replace this with status/help loops, new checks or delegation. Stop rechecks current owner, head, admissions, return and documents; this query grants no closure."}))
}

pub(crate) fn is_command(args: &[String]) -> bool {
    args.get(1).is_some_and(|s| s == "cycle") && args.get(2).is_some_and(|s| s == "failure-review")
}
pub(crate) fn matches_scope(
    args: &[String],
    root: &Path,
    root_id: Option<&str>,
    is_root: bool,
) -> bool {
    let Ok(options) = CliOptions::parse(&args[3..]) else { return false };
    is_root
        && options.ensure_only(&["repo-root", "root-record-id", "input-json"]).is_ok()
        && options.value("repo-root").and_then(|p| std::fs::canonicalize(p).ok()).as_deref()
            == Some(root)
        && if options.value("input-json").is_some() {
            root_id.is_some() && options.value("root-record-id") == root_id
        } else {
            options.value("root-record-id").is_none()
        }
}
fn now() -> String {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos()
        .to_string()
}
pub(crate) fn write(
    root: &Path,
    cycle: &str,
    turn: Option<String>,
    kind: &str,
    body: String,
    summary: &str,
) -> Result<(String, String)> {
    let digest = Sha256Digest::of_payload(body.as_bytes()).to_string();
    let id = format!("{cycle}-{kind}-{digest}");
    RawEvidenceWriteService::new(SqliteRawEvidenceWriter::open(
        root.join(".xavi/development_trace.sqlite3"),
    )?)
    .record(&RawEvidenceInput {
        event_id: id.clone(),
        cycle_id: cycle.into(),
        user_turn_id: turn,
        kind: kind.into(),
        role_name: "Orchestra".into(),
        summary: summary.into(),
        body,
        metadata_json: json!({"schema":kind}).to_string(),
        received_at: now(),
    })?;
    Ok((id, digest))
}
/// Called only at an actual Ody error boundary; no failure is inferred from text or elapsed time.
pub(crate) fn observe(
    root: &Path,
    snapshot: &CanonicalCycleSnapshot,
    point: FailurePoint,
    operation: &str,
    event: &str,
    error: &str,
    effect: FailureEffect,
) -> Result<(String, String)> {
    let rows = snapshot.records();
    let owner = latest_root(rows).ok_or("failure observation has no known root")?;
    let head = rows.last().ok_or("failure observation has no last confirmed head")?;
    let attempt =
        snapshot.state().attempt().ok_or("failure observation has no unfinished attempt")?;
    let observation = OperationalFailureObservationV1 {
        schema: failure::OBSERVATION_KIND.into(),
        cycle_id: head.source().cycle_id().into(),
        root: EvidenceRef::of(owner),
        head: EvidenceRef::of(head),
        session_id: owner
            .source()
            .runtime()
            .runtime_session_ref()
            .value()
            .ok_or("unknown root session")?
            .into(),
        turn_id: owner
            .source()
            .runtime()
            .runtime_turn_ref()
            .value()
            .ok_or("unknown root turn")?
            .into(),
        state_sha256: CycleStateFingerprint::of(snapshot.state()).digest().to_string(),
        stage: attempt.stage().number(),
        attempt: attempt.sequence().get(),
        point,
        operation: operation.into(),
        event_ref: event.into(),
        error: error.into(),
        effect,
    };
    observation.validate(rows)?;
    write(
        root,
        &observation.cycle_id,
        Some(observation.turn_id.clone()),
        failure::OBSERVATION_KIND,
        serde_json::to_string(&observation)?,
        "Observed Ody operation failure",
    )
}
/// Preserve diagnostics even if canonical state is unreadable or already terminal. This grants no close authority.
pub(crate) fn diagnostic(
    root: &Path,
    database: &Path,
    cycle: &str,
    point: FailurePoint,
    operation: &str,
    event: &str,
    error: &str,
    effect: FailureEffect,
) -> String {
    let snapshot = CanonicalEvidenceStoreFactory.load_snapshot(database, cycle);
    let guidance = match &snapshot {
        Ok(snapshot) if snapshot.state().attempt().is_some() =>
            "The current root must report this actual failure, complete any outstanding review with cycle failure-review, then handle the current Stop. Repeating status/help with the same evidence, starting new checks or delegating again is not recovery.",
        Ok(_) =>
            "Do not recreate a termination that is already stored. Report the last actual result and unfinished History and release status now, then hand over to authorized maintenance. Do not repeat failure-review for a terminated job cycle.",
        Err(_) =>
            "Canonical records cannot be read. Report the last confirmed evidence, uncertain effects and unfinished work now, and preserve the error-handling result at the current boundary. Do not repeat the same failed query or execution; hand over to authorized maintenance.",
    };
    let recorded = match snapshot {
        Ok(snapshot) if snapshot.state().attempt().is_some() => {
            observe(root, &snapshot, point, operation, event, error, effect)
        }
        result => {
            let last_state = match result {
                Ok(_) => "canonical terminal; no new termination".to_owned(),
                Err(e) => format!("canonical unavailable: {e}"),
            };
            write(root, cycle, None, "ody.operational-failure-partial.v1",
                json!({"cycle_id":cycle,"point":point,"operation":operation,"event_ref":event,"error":error,"effect":effect,
                    "canonical_status":last_state,"history_release":"unconfirmed"}).to_string(), "Partial failure recording; no new canonical termination")
        }
    };
    match recorded {
        Ok((id, _)) => format!(
            "Original error: {error}\nOperational failure observation saved: {id}. This does not mean canonical termination, History recording or release succeeded. {guidance}"
        ),
        Err(record_error) => format!(
            "Original error: {error}\nOperational failure observation also unsaved/unconfirmed: {record_error}. Preserve the last confirmed evidence and original execution effects; do not claim successful canonical termination or association release."
        ),
    }
}
pub(crate) fn run(args: &[String]) -> Result<()> {
    let options = CliOptions::parse(args)?;
    options.ensure_only(&["repo-root", "root-record-id", "input-json"])?;
    let roots = crate::project_context::resolve_installed_project_roots(
        options.required_non_blank("repo-root")?,
    )?;
    let root = roots.bootstrap_root().as_path();
    let status = ProjectCodexHookManager::new(root)?.status()?;
    if status.state() != ProjectHookState::Configured || status.pending_cycle_id().is_some() {
        return Err("failure review needs a verified active association".into());
    }
    let cycle = status.active_cycle_id().ok_or("failure review has no active cycle")?;
    let admissions = BashAdmissionStore::new(root, cycle)?;
    let _lock =
        options.value("input-json").map(|_| admissions.try_cycle_control_lock()).transpose()?;
    let database = root.join(".xavi/cycles").join(cycle).join("canonical.sqlite3");
    let snapshot = CanonicalEvidenceStoreFactory.load_snapshot(&database, cycle)?;
    let authority = ControlBoundaryService::recovery_authority_from_snapshot(snapshot.records())?;
    if Path::new(authority.repository_root()) != roots.project_root().as_path() {
        return Err("failure review project changed".into());
    }
    let reader = RawEvidenceReadService::new(SqliteRawEvidenceReader::open_read_only(
        root.join(".xavi/development_trace.sqlite3"),
    )?);
    if let Some(input) = options.value("input-json") {
        let request: failure::FailureReviewRequest = serde_json::from_str(input)?;
        let raw = reader
            .show_cycle_event(cycle, &request.observation_id)?
            .ok_or("failure observation missing")?;
        let id = failure::append(
            &CanonicalEvidenceService::new(CanonicalEvidenceStoreFactory.open_existing(&database)?),
            snapshot.records(),
            snapshot.state(),
            options.required_non_blank("root-record-id")?,
            request,
            &raw,
            &now(),
        )?;
        println!(
            "{}",
            json!({"review_id":id,"cycle_result":"not_yet_terminated","next":"Stop of the current root; no new development or retry"})
        );
    } else {
        if options.value("root-record-id").is_some() {
            return Err("root-record-id requires an input review".into());
        }
        let raw = reader.latest_cycle_kind(cycle, failure::OBSERVATION_KIND, None)?;
        let contract = ody_application::services::next_operation_service::NextOperationService::project_snapshot(cycle, &snapshot)?;
        let contract = crate::codex_hook_entrypoint::constrain_next_operation(contract, root, &database)?;
        let executable = crate::project_context::current_executable()?;
        let next_operation = serde_json::from_str(&crate::next_operation_renderer::render_actionable(
            &contract, crate::next_operation_renderer::RenderContext {
                executable: executable.to_str().ok_or("executable path is not UTF-8")?,
                database: database.to_str().ok_or("database path is not UTF-8")?,
                repository_root: root.to_str(),
            })?)?;
        let context = review_context(&snapshot, raw.as_ref(), next_operation)?;
        println!(
            "{}",
            json!({"cycle_id":cycle,"root_record_id":latest_root(snapshot.records()).map(|r| r.source().record_id()),
            "observation":raw.map(|r| json!({"event_id":r.event_id,"body":r.body})),
            "context":context,
            "request_fields":["observation_id","classification=ody_progress_impossible","reason","unfinished"],
            "record_argv_prefix":[crate::project_context::current_executable()?,"cycle","failure-review","--repo-root",root,
                "--root-record-id",latest_root(snapshot.records()).ok_or("root absent")?.source().record_id()],
            "guidance":"Classify actual failed Ody functionality and impossible next action; normal waiting, rejected input and project FAIL are not Ody failure. Record the case and preserve unfinished work before actual Stop."})
        );
    }
    Ok(())
}

/// Failed hook routing is observed only after the real error, with no automatic fatal classification.
pub(crate) fn hook_diagnostic(args: &[String], event: &str, error: &str) -> String {
    let resolve = || -> Result<String> {
        let options = CliOptions::parse(args)?;
        let roots = crate::project_context::resolve_installed_project_roots(
            options.required_non_blank("repo-root")?,
        )?;
        let root = roots.bootstrap_root().as_path();
        let status = ProjectCodexHookManager::new(root)?.status()?;
        let cycle = status
            .active_cycle_id()
            .ok_or("no verified active association; no prior cycle reclassified")?;
        let database = root.join(".xavi/cycles").join(cycle).join("canonical.sqlite3");
        Ok(diagnostic(
            root,
            &database,
            cycle,
            FailurePoint::StopInspection,
            "hook-routing",
            event,
            error,
            FailureEffect::Unknown,
        ))
    };
    resolve().unwrap_or_else(|record_error| format!("Original error: {error}\nCould not confirm that the failure observation was saved: {record_error}. Existing evidence and association state are preserved."))
}
