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

mod rejected_operation;
pub(crate) use rejected_operation::{RejectedOperation, read_argv};

// Keep the displayed text with the registered failure-review messages.
const REJECTED_OPERATION_GUIDANCE: &str = "Review the original rejection before using this operation. Correct an identified input error. For a blocking Ody fault use query_argv as the current root. Preserve earlier effects and existing waits. Do not repeat the unchanged call.";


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
                "matches_current_root":latest_root(rows).is_some_and(|row| EvidenceRef::of(row) == observation.root),
                "matches_current_head":rows.last().is_some_and(|row| EvidenceRef::of(row) == observation.head),
                "original_root":observation.root,"original_head":observation.head}),
            Err(error) => json!({"event_id":raw.event_id,"validation_error":error.to_string()}),
        }
    });
    let pending = ControlBoundaryService::operational_failure_pending_boundary(rows, snapshot.state())?;
    Ok(json!({"query_grants_execution":false,"current_review":current_review,
        "observation_context":observation_context,"pending_boundary":pending,
        "next_operation":next_operation,
        "guidance":"Report the observed blocker and last actual result now. No observation means no recorded Ody failure; do not create one by failing another command. Use the current review, original result and supplied pending boundary. A stale review needs only changed evidence reconsidered. Normal waits and project FAIL/UNRUN remain separate. A confirmed current Ody failure terminates control immediately; preserve original results and report unfinished documents, History and external effects separately. Do not retry work, demand another Stop, or treat this read as an execution grant."}))
}

pub(crate) fn is_command(args: &[String]) -> bool {
    args.get(1).is_some_and(|s| s == "cycle") && args.get(2).is_some_and(|s| s == "failure-review")
}
pub(crate) fn validate_scope(
    args: &[String],
    root: &Path,
    root_id: Option<&str>,
    is_root: bool,
) -> Result<()> {
    if !is_root {
        return Err("failure review requires the current formal root turn".into());
    }
    let options = CliOptions::parse(args.get(3..).ok_or("missing failure-review arguments")?)
        .map_err(|_| "use separate, non-duplicate --option value pairs for failure-review")?;
    options.ensure_only(&["repo-root", "root-record-id", "input-json"])?;
    let supplied = options.required_non_blank("repo-root")?;
    if std::fs::canonicalize(supplied).ok().as_deref() != Some(root) {
        return Err("--repo-root must resolve to the current BootstrapRoot".into());
    }
    if options.value("input-json").is_some() {
        let expected = root_id.ok_or("no current root record for failure review")?;
        if options.required_non_blank("root-record-id")? != expected {
            return Err("--root-record-id differs from the current root. Read the current record_argv_prefix.".into());
        }
        options.required_non_blank("input-json")?;
    } else if options.value("root-record-id").is_some() {
        return Err("omit --root-record-id when reading. It is paired with --input-json for submission.".into());
    }
    Ok(())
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
/// Input/transition rejection is not a failed Ody dependency. Use typed adapter
/// evidence, rather than error text or a nonzero status, at protected CLI boundaries.
pub(crate) fn required_operation_failure(error:&(dyn Error + Send + Sync + 'static))->bool {
    use ody_application::services::{canonical_evidence_service::CanonicalEvidenceServiceError as E,
        delegated_lifecycle_service::DelegatedLifecycleError as D,
        control_boundary_service::ControlBoundaryError as C,close_lifecycle_service::CloseLifecycleError as L};
    fn evidence(error:&E)->bool {match error {
        E::Store(store)=>store.kind()!=ody_application::ports::canonical_evidence_store::CanonicalStoreErrorKind::StaleHead,
        E::ReplayAction(_) | E::ExactReadbackMismatch | E::ReplayOrderMismatch | E::ReplayStateMismatch | E::ReplayHeadMismatch=>true,
        _=>false,
    }}
    fn delegated(error:&D)->bool {match error {D::Evidence(e)=>evidence(e),
        D::PersistedStateMismatch | D::PersistedLifecycleInvalid(_) | D::JudgmentTransitionMismatch=>true,_=>false}}
    if let Some(e)=error.downcast_ref::<E>() {return evidence(e)}
    if let Some(e)=error.downcast_ref::<D>() {return delegated(e)}
    if let Some(C::Evidence(e))=error.downcast_ref::<C>() {return evidence(e)}
    if let Some(e)=error.downcast_ref::<L>() {return match e {L::Evidence(e)=>evidence(e),L::DelegatedLifecycle(e)=>delegated(e),_=>false}}
    error.downcast_ref::<std::io::Error>().is_some()
}

/// Called only for adapter-owned failures, never for product status, elapsed
/// time, host approval or a rejected command that did not start.
fn terminate_required_failure(root: &Path, cycle: &str, point: &FailurePoint,
    effect: &FailureEffect, event: &str, error: &str) -> Result<Option<String>> {
    if matches!(effect, FailureEffect::NotStarted)
        || matches!(point, FailurePoint::PostReleaseDelivery) { return Ok(None); }
    let manager = ProjectCodexHookManager::new(root)?;
    let target = manager.resolve_dispatch_target()?;
    let association = manager.operational_exit_association(target.installation_id())?;
    if !matches!(&association,
        ody_project_system::project_codex_hooks::ProjectHookAssociation::Bound(id) if id == cycle) {
        return Ok(None);
    }
    let receipt = manager.end_operational_failure(target.installation_id(), &association,
        &Sha256Digest::of_payload(event.as_bytes()).to_string(), error,
        json!({"classification":"ody_progress_impossible", "point":point,
            "event_ref":event, "effect":effect, "execution_cancellation":"unconfirmed",
            "history_completion":"not_performed", "documents":"unfinished"}))?;
    Ok(Some(format!("The job cycle was terminated due to an Ody failure. Shared termination record saved. Association cleanup: {}. External cancellation is unconfirmed.",
        receipt.cleanup_error.as_deref().unwrap_or("complete"))))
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
    let terminal = match terminate_required_failure(root, cycle, &point, &effect, event, error) {
        Ok(Some(notice)) => Some(notice),
        Ok(None) => None,
        Err(failure) => Some(format!(
            "Current control path stopped. Shared termination record unconfirmed: {failure}. Termination enforcement in other processes and after restart is unconfirmed."
        )),
    };
    record_diagnostic(root, database, cycle, point, operation, event, error, effect, terminal)
}

/// Execution has already begun. An indeterminate result alone does not
/// establish a fatal adapter failure or allow a corrected execution.
pub(crate) fn indeterminate_execution(
    root: &Path,
    database: &Path,
    cycle: &str,
    operation: &str,
    event: &str,
    error: &str,
) -> String {
    record_diagnostic(
        root,
        database,
        cycle,
        FailurePoint::ProtectedOperation,
        operation,
        event,
        error,
        FailureEffect::Unknown,
        None,
    )
}

fn record_diagnostic(
    root: &Path,
    database: &Path,
    cycle: &str,
    point: FailurePoint,
    operation: &str,
    event: &str,
    error: &str,
    effect: FailureEffect,
    terminal: Option<String>,
) -> String {
    let snapshot = CanonicalEvidenceStoreFactory.load_snapshot(database, cycle);
    let active_guidance = if terminal.is_none()
        && effect == FailureEffect::NotStarted
        && point == FailurePoint::ProtectedOperation
        && snapshot.as_ref().is_ok_and(|s| s.state().attempt().is_some())
    {
        // A user End may have won the race with report preparation. Its
        // independent receipt takes priority over an active canonical tip.
        match crate::project_report_entrypoint::terminal_control(root, cycle) {
            Ok(Some((_, detail))) => Some(detail),
            Err(_) => Some("Termination state is unconfirmed. Preserve the original result and do not start new execution.".into()),
            Ok(None) => {
                let mut notice = "This request did not start. Check the original error and existing execution results. Correct only input errors and do not repeat the same failed request.".to_owned();
                if let Ok(exe) = crate::project_context::current_executable() {
                    let argv = read_argv(&exe, root);
                    notice.push_str(&format!(" If an Ody fault prevents progress, the current root can read the review with argv={argv}. Reading does not terminate execution."));
                }
                Some(notice)
            }
        }
    } else if terminal.is_none() && effect == FailureEffect::Unknown {
        Some("Execution effects are unconfirmed. Preserve the original execution evidence and unfinished work, and do not rerun. Check currently permitted recovery and actual results.".into())
    } else {
        None
    };
    let guidance = match &snapshot {
        Ok(snapshot) if snapshot.state().attempt().is_some() =>
            active_guidance.as_deref().unwrap_or("Report the results obtained and unfinished work. After termination, do not start repeated queries, checks, delegation, recovery or document work."),
        Ok(_) =>
            "Do not recreate an already stored termination. Report the last actual result, unfinished History and release status now, then hand off to authorized maintenance. Do not repeat failure-review for a terminated job cycle.",
        Err(_) =>
            "The formal records cannot be read. Report the last confirmed evidence, unconfirmed effects and unfinished work now, and preserve the error-handling result at the current boundary. Do not repeat the same failed query or execution; hand off to authorized maintenance.",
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
    let recording = match recorded {
        Ok((id, _)) => format!(
            "Original error: {error}\nOperational failure observation saved: {id}. This does not mean formal termination, History or release succeeded. {guidance}"
        ),
        Err(record_error) => format!(
            "Original error: {error}\nOperational failure observation also unsaved/unconfirmed: {record_error}. Preserve the last confirmed evidence and original execution effects; do not claim successful formal termination or association release."
        ),
    };
    match terminal {
        Some(notice) => format!("{notice}\n{recording}"),
        None => recording,
    }
}
pub(crate) fn run(args: &[String]) -> Result<()> {
    println!("{}", review(args)?);
    Ok(())
}

pub(crate) fn review(args: &[String]) -> Result<serde_json::Value> {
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
    let _lock = options.value("input-json").map(|_| admissions.try_cycle_control_lock()).transpose()?;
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
        let terminal=terminate_required_failure(root,cycle,&FailurePoint::StopInspection,
            &FailureEffect::Unknown,&id,"current root confirmed Ody progress impossible")
            .map_err(|error| format!("Failure review {id} was recorded. Shared termination and cleanup are unconfirmed: {error}. Preserve the result and do not repeat the submission."))?;
        let notice = terminal.ok_or_else(|| format!(
            "Failure review {id} was recorded. The active association changed. Shared termination and cleanup are unconfirmed. Preserve the result and do not repeat the submission."))?;
        Ok(json!({"review_id":id,"cycle_result":"terminated",
            "terminal_control":notice,"next":"Report original results and unfinished work; no new execution"}))
    } else {
        if options.value("root-record-id").is_some() {
            return Err("root-record-id requires an input review".into());
        }
        let raw = reader.latest_cycle_kind(cycle, failure::OBSERVATION_KIND, None)?;
        let contract =
            ody_application::services::next_operation_service::NextOperationService::project_snapshot(
                cycle, &snapshot,
            )?;
        let contract =
            crate::codex_hook_entrypoint::constrain_next_operation(contract, root, &database)?;
        let executable = crate::project_context::current_executable()?;
        let next_operation = serde_json::from_str(&crate::next_operation_renderer::render_actionable(
            &contract,
            crate::next_operation_renderer::RenderContext {
                executable: executable.to_str().ok_or("executable path is not UTF-8")?,
                database: database.to_str().ok_or("database path is not UTF-8")?,
                repository_root: root.to_str(),
            },
        )?)?;
        let context = review_context(&snapshot, raw.as_ref(), next_operation)?;
        Ok(
            json!({"cycle_id":cycle,"root_record_id":latest_root(snapshot.records()).map(|r| r.source().record_id()),
            "observation":raw.map(|r| json!({"event_id":r.event_id,"body":r.body})),
            "context":context,
            "request_fields":["observation_id","classification=ody_progress_impossible","reason","unfinished"],
            "record_argv_prefix":[crate::project_context::current_executable()?,"cycle","failure-review","--repo-root",root,
                "--root-record-id",latest_root(snapshot.records()).ok_or("root absent")?.source().record_id()],
            "guidance":"Review the actual observation, current root, state and available correction. Normal waits, rejected input and project FAIL do not prove Ody failure. Only when progress is impossible, append --input-json and one JSON object with the listed fields to record_argv_prefix. Submission ends execution immediately. Report unfinished work and distinguish cleanup, History and external effects."}),
        )
    }
}

/// Required hook routing failure publishes terminal control before optional diagnostics.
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
