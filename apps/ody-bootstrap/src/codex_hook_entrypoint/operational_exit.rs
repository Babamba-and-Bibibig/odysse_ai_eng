//! Last-resort operational exit after a proved Ody failure, never after a product FAIL.
use super::*;
use ody_application::services::canonical_evidence_service::CanonicalCycleSnapshot;
use ody_evidence_db::CanonicalEvidenceStoreFactory;

/// Checks original effects before a new admission. Failure keeps maintenance available and
/// never creates a pending replacement cycle just to rediscover the broken predecessor.
pub(super) fn review_before_new_cycle(
    manager: &ProjectCodexHookManager,
    installation: &str,
    bootstrap: &Path,
) -> EntryResult<()> {
    let exits = manager.operational_exits(installation)?;
    let mut reviewed = std::collections::BTreeSet::new();
    for exit in exits {
        if let Some(pending) = &exit.pending_cycle_id {
            review_unadmitted_preparation(bootstrap, pending)?;
        }
        let Some(cycle) = exit.active_cycle_id.as_deref() else { continue };
        if exit.evidence["classification"] == "ody_initial_admission_failed" {
            review_unadmitted_preparation(bootstrap, cycle)?;
            continue;
        }
        review_terminal_effects(bootstrap, cycle)?;
        reviewed.insert(cycle.to_owned());
    }
    for request in manager.user_stop_requests(installation)? {
        if let Some(cycle) = &request.active_cycle_id
            && reviewed.insert(cycle.clone())
        {
            if review_unadmitted_preparation(bootstrap, cycle).is_err() {
                review_terminal_effects(bootstrap, cycle)?;
            }
        }
        if let Some(cycle) = &request.pending_cycle_id
            && reviewed.insert(cycle.clone())
        {
            // A reservation may have been promoted after End passed its final
            // gate. Existing canonical work needs real terminal proof then.
            if review_unadmitted_preparation(bootstrap, cycle).is_err() {
                review_terminal_effects(bootstrap, cycle)?;
            }
        }
    }
    Ok(())
}

fn review_terminal_effects(bootstrap: &Path, cycle: &str) -> EntryResult<()> {
    use ody_application::ports::project_history_store::ProjectHistoryReader;
    use ody_domain::project_history::LifecycleEventKindV1;
    let control = BashAdmissionStore::new(bootstrap, cycle)?;
    let _lock = control.try_cycle_control_lock()?;
    let history = ody_evidence_db::ProjectHistoryStoreFactory::new()
            .open_read_only(bootstrap.join(".xavi/bootstrap_history.sqlite3"))?;
        let projects = history.read_project_ids()?;
        let [project] = projects.as_slice() else {
            return Err("operational exit review requires exact project History".into());
        };
        let lifecycle = history.read_lifecycle(project)?;
        let database = bootstrap.join(".xavi/cycles").join(cycle).join("canonical.sqlite3");
        let snapshot =
            ody_evidence_db::CanonicalEvidenceStoreFactory.load_snapshot(database, cycle)?;
        if !snapshot.state().is_terminal()
            || !lifecycle.events().iter().any(|event| {
                event.kind() == LifecycleEventKindV1::LogicalCycleTerminalBound
                    && event.logical_cycle_id() == Some(cycle)
            })
        {
            return Err(format!("Formal closeout is incomplete for job cycle {cycle}, which received a termination request or ended with an error. General conversation and Ody maintenance are available; review the existing termination evidence before new project execution.").into());
        }
        let heads = snapshot
            .records()
            .iter()
            .map(|r| (r.order().get(), r.source().envelope_hash()))
            .collect::<Vec<_>>();
        if !BashAdmissionStore::new(bootstrap, cycle)?
            .unresolved_facts_at_heads_except(&heads, None)?
            .is_empty()
        {
            return Err(format!("The original execution effects remain unconfirmed for job cycle {cycle}, which received a termination request or ended with an error. They may conflict with new project execution; check the existing execution results first.").into());
        }
    Ok(())
}

/// No admission ever happened: an absent or exactly empty preparation needs no invented
/// terminal History. Unknown files, unreadable DBs or any admission evidence still block Start.
fn review_unadmitted_preparation(bootstrap: &Path, cycle: &str) -> EntryResult<()> {
    let directory = bootstrap.join(".xavi/cycles").join(cycle);
    for path in [bootstrap.join(".xavi"), bootstrap.join(".xavi/cycles"), directory.clone()] {
        match std::fs::symlink_metadata(&path) {
            Ok(meta) if meta.is_dir() && !meta.file_type().is_symlink() => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            _ => return Err("preparation review requires plain cycle directories".into()),
        }
    }
    let store = BashAdmissionStore::new(bootstrap, cycle)?;
    let _control = store.try_cycle_control_lock()?;
    match std::fs::read_dir(store.admissions_directory()) {
        Ok(mut entries) => {
            if entries.next().is_some() { return Err("preparation contains protected execution evidence; review is required".into()); }
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(error.into()),
    }
    let database = directory.join("canonical.sqlite3");
    let database_exists = match std::fs::symlink_metadata(&database) {
        Ok(meta) if meta.is_file() && !meta.file_type().is_symlink() => true,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => false,
        _ => return Err("preparation canonical database is not a plain file".into()),
    };
    for entry in std::fs::read_dir(&directory)? {
        let entry = entry?;
        let name = entry.file_name();
        let known = matches!(name.to_str(), Some("control.lock" | "bash-admissions" | "canonical.sqlite3.lock-diagnostics"))
            || (database_exists && matches!(name.to_str(), Some("canonical.sqlite3" | "canonical.sqlite3-wal" | "canonical.sqlite3-shm")));
        if !known { return Err(format!("preparation contains unreviewed entry {:?}; no new execution was admitted", name).into()); }
    }
    if database_exists {
        let store = ody_evidence_db::canonical_evidence::sqlite_canonical_evidence_store::SqliteCanonicalEvidenceStore::open_read_only(&database)?;
        if !store.read_cycle_ids()?.is_empty() {
            return Err("preparation already contains canonical work; no new execution was admitted".into());
        }
    }
    Ok(())
}

/// Root conversation boundaries retire abandoned preparation reservations. Actual ownership,
/// not time elapsed or a failure counter, determines whether preparation is still running.
pub(super) fn pending_conversation_boundary(
    args: &[String], input: &CodexHookInput, reason: &str,
) -> Option<CodexHookResponse> {
    if input.observed_runtime_agent_id().is_some()
        || (input.user_prompt().is_none() && input.session_start().is_none()) { return None; }
    let confirmed_pending = std::cell::Cell::new(false);
    let inspect = || -> EntryResult<_> {
        let options = CliOptions::parse(args)?;
        options.ensure_only(&["repo-root", "installation-id"])?;
        let bootstrap = resolve_hook_management_root(options.required_non_blank("repo-root")?)?;
        let manager = ProjectCodexHookManager::new(bootstrap.as_path())?;
        let installation = options.required_non_blank("installation-id")?;
        if manager.cached_command_is_exactly_disabled(installation)? { return Ok(None); }
        let association = manager.resolve_installed_association(installation)?;
        let pending = match &association {
            ProjectHookAssociation::Pending(cycle) => cycle,
            ProjectHookAssociation::TerminalPending { pending_cycle_id, .. } => pending_cycle_id,
            _ => return Ok(None),
        };
        confirmed_pending.set(true);
        manager.end_idle_preparation(installation, &association,
            &Sha256Digest::of_payload(input.raw()).to_string(), reason, || {
                let database = bootstrap.as_path().join(".xavi/cycles").join(pending).join("canonical.sqlite3");
                let canonical = match CanonicalEvidenceStoreFactory.load_snapshot(&database, pending) {
                    Ok(snapshot) => serde_json::json!({"status":"readable", "records":snapshot.records().len(),
                        "state":format!("{:?}", snapshot.state().view()),
                        "head":snapshot.records().last().map(|row| serde_json::json!({"record_id":row.source().record_id(), "sha256":row.source().envelope_hash().to_string()}))}),
                    Err(error) => serde_json::json!({"status":"unavailable", "error":error.to_string()}),
                };
                let mut evidence = serde_json::json!({"classification":"ody_preparation_abandoned",
                    "failed_boundary":"root-conversation-preparation", "pending_cycle":pending,
                    "hook_input":serde_json::from_slice::<serde_json::Value>(input.raw()).unwrap_or(serde_json::Value::Null),
                    "canonical":canonical, "mutation_owner":"exclusive kernel lease acquired",
                    "canonical_completion":"not_claimed", "history_completion":"unconfirmed",
                    "execution_cancellation":"not_performed", "unfinished":"Original request and any partial preparation remain preserved; no product work is marked complete."});
                let body = serde_json::json!({"schema":"ody.operational-exit-observation.v1", "installation_id":installation,
                    "cycle_id":pending, "reason":reason, "evidence":evidence});
                evidence["database_recording"] = match crate::operational_failure_entrypoint::write(
                    bootstrap.as_path(), pending, input.runtime_turn_id().map(str::to_owned),
                    "ody.operational-exit-observation.v1", body.to_string(), "Ody preparation exit observation") {
                        Ok((id, sha256)) => serde_json::json!({"status":"stored", "event_id":id, "body_sha256":sha256}),
                        Err(error) => serde_json::json!({"status":"unavailable", "error":error.to_string()}),
                    };
                evidence
            }).map_err(Into::into)
    };
    match inspect() {
        Ok(None) if confirmed_pending.get() => Some(CodexHookResponse::Continue.with_notice(
            "Ody has not completed reservation closeout because the startup preparation lock is still owned. The running preparation and ownership of the existing lock are preserved. Independently verify termination-request acceptance, formal termination, and execution cancellation.")),
        Ok(None) => None,
        Err(_) if !confirmed_pending.get() => None,
        result => Some(render_exit(result, reason).into_response()),
    }
}

fn unresolved(reason: String) -> terminal::StopBoundaryOutcome {
    // Ending the response cannot claim that a failed save, History binding or release succeeded.
    terminal::StopBoundaryOutcome::new(CodexHookResponse::Continue.with_notice(reason), None)
}

/// Only the original actual terminal Stop may settle remaining History after an exit.
/// This never rebinds a cycle or appends another canonical close.
pub(super) fn reconcile_terminal_stop(
    manager: &ProjectCodexHookManager,
    installation: &str,
    bootstrap: &Path,
    input: &CodexHookInput,
) -> EntryResult<CodexHookResponse> {
    if input.stop().is_none() || input.observed_runtime_agent_id().is_some() {
        return Ok(CodexHookResponse::Continue);
    }
    let project = bootstrap.join("project");
    let mut selected = None;
    for exit in manager.operational_exits(installation)? {
        let database =
            bootstrap.join(".xavi/cycles").join(exit.cycle_id()).join("canonical.sqlite3");
        let Ok(snapshot) = CanonicalEvidenceStoreFactory.load_snapshot(&database, exit.cycle_id())
        else {
            continue;
        };
        if !snapshot.state().is_terminal() {
            continue;
        }
        let authority =
            ControlBoundaryService::recovery_authority_from_snapshot(snapshot.records())?;
        let root = RootContext { observations: Default::default(),
            bootstrap_root: path_text(bootstrap, "BootstrapRoot")?,
            project_root: path_text(&project, "ProjectRoot")?,
            cycle_id: exit.cycle_id(),
            logical_id: authority.root_logical_agent_id(),
        };
        validate_root_authority(&root, &authority)?;
        let current = root_formal_turn_status_in_records(input, snapshot.records())
            == RootFormalTurnStatus::Current
            && input.runtime_session_id() == authority.runtime_session_id();
        if !current && !explicit_end_matches_stop(&root, input, &snapshot)? {
            continue;
        }
        if selected.is_some() {
            return Err("archived terminal Stop matches more than one original cycle".into());
        }
        selected = Some((
            exit.cycle_id().to_owned(),
            authority.root_logical_agent_id().to_owned(),
            database,
        ));
    }
    let Some((cycle, logical, database)) = selected else {
        return Ok(CodexHookResponse::Continue);
    };
    let root = RootContext { observations: Default::default(),
        bootstrap_root: path_text(bootstrap, "BootstrapRoot")?,
        project_root: path_text(&project, "ProjectRoot")?,
        cycle_id: &cycle,
        logical_id: &logical,
    };
    terminal::reconcile_archived_terminal_history(input, &database, &root)?;
    Ok(CodexHookResponse::Continue)
}

fn explicit_end_matches_stop(
    root: &RootContext<'_>,
    input: &CodexHookInput,
    snapshot: &CanonicalCycleSnapshot,
) -> EntryResult<bool> {
    if !matches!(snapshot.state().view(), CycleStateView::FinalClose) {
        return Ok(false);
    }
    let Some(last) = snapshot.records().last() else {
        return Ok(false);
    };
    if super::termination::completed_cycle_end_matches_stop(
        Path::new(root.bootstrap_root),
        root.cycle_id,
        last.source(),
        input,
    )? {
        return Ok(true);
    }
    let database = Path::new(root.bootstrap_root)
        .join(".xavi/cycles")
        .join(root.cycle_id)
        .join("canonical.sqlite3");
    let close = ody_application::services::close_lifecycle_service::CloseLifecycleService::new(
        ody_evidence_db::CanonicalEvidenceStoreFactory.open_read_only(database)?,
    );
    let Ok(evidence) = close.validate_exact_user_termination_final_close(root.cycle_id) else {
        return Ok(false);
    };
    let end = CodexHookInput::read_stored(evidence.exact_user_request())?;
    Ok(end.runtime_session_id() == input.runtime_session_id()
        && end.runtime_turn_id() == input.runtime_turn_id())
}

/// Covers failures before terminal dispatch, including document intent/receipt reads.
/// Exact current-root validation remains in after_failed_stop; an older Stop gets no release.
pub(super) fn failed_stop_routing(
    args: &[String],
    input: &CodexHookInput,
    error: &str,
) -> Option<CodexHookResponse> {
    if input.stop().is_none() || input.observed_runtime_agent_id().is_some() {
        return None;
    }
    let inspect = || -> EntryResult<_> {
        let options = CliOptions::parse(args)?;
        options.ensure_only(&["repo-root", "installation-id"])?;
        let bootstrap = resolve_hook_management_root(options.required_non_blank("repo-root")?)?;
        let manager = ProjectCodexHookManager::new(bootstrap.as_path())?;
        let installation = options.required_non_blank("installation-id")?;
        if manager.cached_command_is_exactly_disabled(installation)? {
            return Ok(None);
        }
        let context = manager.resolve_installed_context(installation)?;
        let snapshot = context.shared_snapshot();
        let project = bootstrap.as_path().join("project");
        let root = RootContext { observations: Default::default(),
            bootstrap_root: path_text(bootstrap.as_path(), "BootstrapRoot")?,
            project_root: path_text(&project, "ProjectRoot")?,
            cycle_id: context.cycle_id(),
            logical_id: context.root_logical_agent_id(),
        };
        Ok(Some(
            after_failed_stop(&root, input, &snapshot, "stop-hook-routing", error).into_response(),
        ))
    };
    inspect().ok().flatten()
}

/// The ordinary failure close/terminal reconciliation already failed at this actual root Stop.
/// Preserve its first error and original records; a failing cleanup must not demand more turns.
pub(super) fn after_failed_stop(
    root: &RootContext<'_>,
    input: &CodexHookInput,
    original: &CanonicalCycleSnapshot,
    boundary: &str,
    error: &str,
) -> terminal::StopBoundaryOutcome {
    let attempt = || -> EntryResult<_> {
        if input.stop().is_none() || input.observed_runtime_agent_id().is_some() {
            return Err("operational exit requires the actual root Stop".into());
        }
        let database = Path::new(root.bootstrap_root)
            .join(".xavi/cycles")
            .join(root.cycle_id)
            .join("canonical.sqlite3");
        // A successful intervening handoff revokes an older Stop. If the DB itself is broken,
        // retain the previously validated snapshot; never pretend a new read succeeded.
        let fresh =
            ody_evidence_db::CanonicalEvidenceStoreFactory.load_snapshot(&database, root.cycle_id);
        let (snapshot, reread_error) = match &fresh {
            Ok(snapshot) => (snapshot, None),
            Err(error) => (original, Some(error.to_string())),
        };
        let current_root = root_formal_turn_status_in_records(input, snapshot.records())
            == RootFormalTurnStatus::Current;
        let explicit_end = !current_root && explicit_end_matches_stop(root, input, snapshot)?;
        if !explicit_end && !current_root {
            return Err("a stale or unconfirmed root Stop cannot end another owner's cycle".into());
        }
        let authority =
            ControlBoundaryService::recovery_authority_from_snapshot(snapshot.records())?;
        validate_root_authority(root, &authority)?;
        if !explicit_end && input.runtime_session_id() != authority.runtime_session_id() {
            return Err("operational exit session differs from current root authority".into());
        }
        let manager = ProjectCodexHookManager::new(root.bootstrap_root)?;
        let status = manager.status()?;
        let installation =
            status.installation_id().ok_or("operational exit lacks installation identity")?;
        let association = manager.operational_exit_association(installation)?;
        if association == ProjectHookAssociation::Unbound {
            return Ok(None);
        }
        if !matches!(&association, ProjectHookAssociation::Bound(cycle) if cycle == root.cycle_id) {
            return Err("operational exit association changed; no other cycle was released".into());
        }
        let source_ref =
            |row: &ody_application::ports::canonical_evidence_store::StoredCanonicalSource| serde_json::json!({"record_id":row.source().record_id(), "sha256":row.source().envelope_hash().to_string()});
        let review =
            ody_application::services::operational_failure_service::latest(snapshot.records());
        let mut evidence = serde_json::json!({
            "classification":"ody_progress_impossible", "failed_boundary":boundary,
            "hook_input":serde_json::from_slice::<serde_json::Value>(input.raw())?,
            "head":snapshot.records().last().map(source_ref),
            "root":ody_application::services::control_boundary_service::root_turn_recovery::latest_root(snapshot.records()).map(source_ref),
            "state":format!("{:?}", snapshot.state().view()),
            "failure_review":review.map(source_ref),
            "failure_review_payload":review.map(|row| String::from_utf8_lossy(row.source().payload()).into_owned()),
            "canonical_reread_error":reread_error,
            "execution_cancellation":"not_performed", "history_completion":"unconfirmed",
            "unfinished":"Preserve the original task, stage, returns and FAIL/UNRUN; no remaining work was marked complete."
        });
        let observation = serde_json::json!({"schema":"ody.operational-exit-observation.v1",
            "installation_id":installation,"cycle_id":root.cycle_id,"reason":error,"evidence":evidence});
        evidence["database_recording"] = match crate::operational_failure_entrypoint::write(
            Path::new(root.bootstrap_root),
            root.cycle_id,
            input.runtime_turn_id().map(str::to_owned),
            "ody.operational-exit-observation.v1",
            observation.to_string(),
            "Ody operational exit observation",
        ) {
            Ok((id, sha256)) => {
                serde_json::json!({"status":"stored","event_id":id,"body_sha256":sha256})
            }
            Err(error) => serde_json::json!({"status":"unavailable","error":error.to_string()}),
        };
        manager
            .end_operational_failure(
                installation,
                &association,
                &Sha256Digest::of_payload(input.raw()).to_string(),
                error,
                evidence,
            )
            .map(Some)
            .map_err(Into::into)
    };
    render_exit(attempt(), error)
}

fn render_exit(
    result: EntryResult<Option<ody_project_system::project_codex_hooks::OperationalExitReceipt>>,
    error: &str,
) -> terminal::StopBoundaryOutcome {
    match result {
        Ok(Some(receipt)) => {
            let db = &receipt.record.evidence["database_recording"];
            let notice = format!(
                "The Ody job cycle was forcibly terminated due to an error. This job cycle will not automatically resume in the next session. The original task, failure, judgment, and unfinished-work records are preserved; this was not treated as normal completion. Error: {error}\nJob cycle: {} · Error-termination record: {} · DB event storage: {} · Association receipt cleanup: {}. This does not mean running programs were cancelled. General conversation and approved Ody maintenance can continue.",
                receipt.record.cycle_id(),
                receipt.record.sha256().unwrap_or_else(|_| "Unverifiable".into()),
                db,
                receipt.cleanup_error.as_deref().unwrap_or("Complete"),
            );
            unresolved(notice)
        }
        Ok(None) => unresolved(format!(
            "Error after Ody termination: {error}. The current association was already released, so termination was not performed again."
        )),
        Err(exit_error) => unresolved(format!(
            "Ody progression/termination error: {error}\nSaving the error termination and releasing the association could not be confirmed: {exit_error}. Repeating the same termination is not required. Preserve the existing evidence and unfinished work, and report the storage failure. Do not mark termination or association release as successful."
        )),
    }
}

/// A new actual root conversation boundary can retire an unreadable installed association.
/// It never supplies canonical execution authority or fabricates the old root's Stop.
pub(super) fn unreadable_conversation_boundary(
    args: &[String],
    input: &CodexHookInput,
    original_error: &str,
) -> Option<CodexHookResponse> {
    if let Some(response) = pending_conversation_boundary(args, input, original_error) {
        return Some(response);
    }
    if input.observed_runtime_agent_id().is_some()
        || (input.user_prompt().is_none() && input.session_start().is_none())
    {
        return None;
    }
    let confirmed_context_failure = std::cell::Cell::new(false);
    let inspect = || -> EntryResult<_> {
        let options = CliOptions::parse(args)?;
        options.ensure_only(&["repo-root", "installation-id"])?;
        let bootstrap = resolve_hook_management_root(options.required_non_blank("repo-root")?)?;
        let manager = ProjectCodexHookManager::new(bootstrap.as_path())?;
        let installation = options.required_non_blank("installation-id")?;
        if manager.cached_command_is_exactly_disabled(installation)? {
            return Ok(None);
        }
        let association = manager.resolve_installed_association(installation)?;
        let ProjectHookAssociation::Bound(cycle) = &association else {
            return Ok(None);
        };
        // A compact mismatch, user wait, stale input or other routing error with a readable
        // context is not this failure. Recheck independently before publishing the barrier.
        let mut control_guard = None;
        let (classification, context_error) = match manager.resolve_installed_context(installation)
        {
            Err(error) => ("ody_context_unavailable", error.to_string()),
            Ok(context) if context.is_prepared()
                && input.user_prompt().is_some_and(|prompt| user_prompt_intent(prompt.prompt()) == UserPromptIntent::Start) =>
            {
                control_guard = Some(BashAdmissionStore::new(bootstrap.as_path(), cycle)?.try_cycle_control_lock()?);
                ("ody_initial_admission_failed", original_error.to_owned())
            }
            Ok(_)
                if input
                    .user_prompt()
                    .is_some_and(|prompt| is_user_termination_prompt(prompt.prompt())) =>
            {
                // Some lower entrypoints stringify errors. Recheck actual ownership instead of
                // interpreting a live control lock as a failed termination from its error text.
                control_guard = Some(BashAdmissionStore::new(bootstrap.as_path(), cycle)?.try_cycle_control_lock()?);
                ("ody_termination_failed", original_error.to_owned())
            }
            Ok(_) => return Ok(None),
        };
        let _control_guard = control_guard;
        confirmed_context_failure.set(true);
        let mut evidence = serde_json::json!({
            "classification":classification, "failed_boundary":"root-conversation-context",
            "hook_input":serde_json::from_slice::<serde_json::Value>(input.raw())?,
            "context_error":context_error.to_string(), "root_authority":"unavailable; no execution granted",
            "canonical_completion":"unconfirmed", "history_completion":"unconfirmed",
            "execution_cancellation":"not_performed", "unfinished":"Original work and effects remain unconfirmed; preserve all existing databases."
        });
        let body = serde_json::json!({"schema":"ody.operational-exit-observation.v1",
            "installation_id":installation,"cycle_id":cycle,"reason":original_error,"evidence":evidence});
        evidence["database_recording"] = match crate::operational_failure_entrypoint::write(
            bootstrap.as_path(),
            cycle,
            input.runtime_turn_id().map(str::to_owned),
            "ody.operational-exit-observation.v1",
            body.to_string(),
            "Ody operational exit observation",
        ) {
            Ok((id, sha256)) => {
                serde_json::json!({"status":"stored","event_id":id,"body_sha256":sha256})
            }
            Err(error) => serde_json::json!({"status":"unavailable","error":error.to_string()}),
        };
        manager
            .end_operational_failure(
                installation,
                &association,
                &Sha256Digest::of_payload(input.raw()).to_string(),
                original_error,
                evidence,
            )
            .map(Some)
            .map_err(Into::into)
    };
    match inspect() {
        Ok(None) => None,
        Err(_) if !confirmed_context_failure.get() => None,
        result => Some(render_exit(result, original_error).into_response()),
    }
}
