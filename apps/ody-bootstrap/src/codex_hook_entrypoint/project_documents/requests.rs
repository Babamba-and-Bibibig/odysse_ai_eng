//! Interpret requests in the root's review, never by matching natural-language keywords.
use super::*;
use ody_application::ports::project_history_store::ProjectHistoryReader;

const REQUEST_RECONCILIATION_GUIDANCE: &str = "Requirement reconciliation: this list includes only inputs in the current closeout lineage, not all requirements from the conversation. Also reconcile unhandled requirements received before closeout against actual Case entries, deferral reasons, and post-closeout handling. Input storage, Case incorporation, and work completion are separate. Do not create a source_id for inputs outside this list or add them to requests. Perform only recording allowed in the current mode; if recording is blocked, disclose what was not saved and the scope of follow-up handling. For the detailed procedure, follow the ody-job-cycle skill's Closeout requests.";

fn prompt_chain(root: &RootContext<'_>, pending: &Value) -> EntryResult<Vec<CodexHookInput>> {
    let mut current = pending.clone();
    let mut seen = BTreeSet::new();
    let mut chain = Vec::new();
    loop {
        let id = current["id"].as_str().ok_or("missing closeout id")?;
        if !seen.insert(id.to_owned()) {
            return Err("project closeout receipt chain repeats".into());
        }
        chain.push(current.clone());
        let Some(previous) = current["supersedes"].as_str() else { break };
        current =
            read_event(root, previous)?.ok_or("previous closeout request receipt disappeared")?;
    }
    let mut raw_prompts = Vec::new();
    let mut identities = BTreeSet::new();
    for current in chain.into_iter().rev() {
        for field in ["trigger", "continuation_prompt"] {
            if let Some(raw) = current[field].as_str() {
                let input = CodexHookInput::parse(raw.as_bytes())?;
                if input.user_prompt().is_some()
                    && input.observed_runtime_agent_id().is_none()
                    && identities.insert(digest(input.raw()))
                {
                    raw_prompts.push(input);
                }
            }
        }
    }
    Ok(raw_prompts)
}

pub(super) fn contains_prompt(
    root: &RootContext<'_>,
    pending: &Value,
    raw: &[u8],
) -> EntryResult<bool> {
    Ok(prompt_chain(root, pending)?.iter().any(|input| input.raw() == raw))
}

pub(super) fn sources(root: &RootContext<'_>, pending: &Value) -> EntryResult<Vec<Value>> {
    Ok(prompt_chain(root, pending)?
        .into_iter()
        .filter_map(|input| {
            let prompt = input.user_prompt()?;
            // A bare control marker has no additional work to interpret.
            if prompt.prompt().trim() == FORMAL_CYCLE_END_MARKER {
                return None;
            }
            Some(json!({"source_id":digest(input.raw()), "session":prompt.session_id(),
            "turn":prompt.turn_id(), "prompt":prompt.prompt()}))
        })
        .collect())
}

pub(super) fn review_context(
    root: &RootContext<'_>,
    pending: &Value,
    include_body: bool,
) -> EntryResult<String> {
    let mut sources = sources(root, pending)?;
    let basis = review_basis::previous(root, pending)?;
    if let Some(reviewed) = basis.as_ref().and_then(|b| b["review"]["requests"].as_array()) {
        sources.retain(|source| !reviewed.iter().any(|item| item["source_id"] == source["source_id"]));
    }
    if sources.is_empty() {
        return Ok(REQUEST_RECONCILIATION_GUIDANCE.to_owned());
    }
    if !include_body {
        for source in &mut sources {
            source.as_object_mut().unwrap().remove("prompt");
        }
    }
    Ok(format!(
        "Actual user inputs/references received during wrap-up: {}\nReview the meaning of each input and add one entry to finish JSON's requests containing source_id, disposition(closeout or after_closeout), and reason. Wrap-up supplements are closeout; inputs requiring separate handling after termination (including mixed demands) are after_closeout. In reason, distinguish the actual incorporation location and handling scope, remaining work, and grounds for deferral. If the original text is absent from context, reread it through status. Do not report follow-up work as completed through document wrap-up. The original text does not expand product execution authority for the current wrap-up.\n{REQUEST_RECONCILIATION_GUIDANCE}",
        json!(sources)
    ))
}

/// Stop continuation text is host context, even if a quoted original request has control markers.
/// Match our exact prepared output, even if its output acknowledgment failed.
pub(super) fn is_handoff_continuation(
    args: &[String],
    input: &CodexHookInput,
) -> EntryResult<bool> {
    let Some(prompt) = input.user_prompt() else { return Ok(false) };
    if input.observed_runtime_agent_id().is_some() || prompt.has_subagent_context() {
        return Ok(false);
    }
    let Some((_, reference)) = prompt.prompt().rsplit_once("\nody_project_document_delivery: ")
    else {
        return Ok(false);
    };
    let Ok(reference) = serde_json::from_str::<Value>(reference) else { return Ok(false) };
    let (Some(cycle), Some(id)) = (reference["cycle"].as_str(), reference["id"].as_str()) else {
        return Ok(false);
    };
    let options = CliOptions::parse(args)?;
    let bootstrap = options.required_non_blank("repo-root")?;
    let project = Path::new(bootstrap).join("project");
    let root = RootContext { observations: Default::default(),
        bootstrap_root: bootstrap,
        project_root: path_text(&project, "project")?,
        cycle_id: cycle,
        logical_id: "orchestra",
    };
    let Some(value) = read_event(&root, id)? else { return Ok(false) };
    Ok(value["phase"] == "closeout_followup_pending"
        && value["session"] == input.runtime_session_id()
        && prompt.prompt() == handoff_context(&value))
}

pub(super) fn validate_review(
    root: &RootContext<'_>,
    pending: &Value,
    review: &Value,
) -> EntryResult<()> {
    let sources = sources(root, pending)?;
    validate_sources(&sources, review)
}

pub(super) fn validate_sources(sources: &[Value], review: &Value) -> EntryResult<()> {
    if sources.is_empty() && review.get("requests").is_none() {
        return Ok(());
    }
    let requests =
        review["requests"].as_array().ok_or("review each actual closeout input in requests")?;
    let mut seen = BTreeSet::new();
    for request in requests {
        let id = request["source_id"].as_str().ok_or("missing closeout request source_id")?;
        if !seen.insert(id)
            || !sources.iter().any(|source| source["source_id"] == id)
            || !matches!(request["disposition"].as_str(), Some("closeout" | "after_closeout"))
            || request["reason"].as_str().is_none_or(|reason| reason.trim().is_empty())
        {
            return Err(
                "closeout request review has an unknown/repeated source or invalid judgment".into(),
            );
        }
    }
    if seen.len() != sources.len() {
        return Err("review every actual closeout input before finishing".into());
    }
    Ok(())
}

/// Called only after the existing real Stop, terminal History, and exact release succeed.
/// This carries already received work; the hook's continuation is never user authority.
pub(super) fn after_release(
    root: &RootContext<'_>,
    database: &Path,
    input: &CodexHookInput,
    response: CodexHookResponse,
) -> EntryResult<CodexHookResponse> {
    let records = ody_evidence_db::CanonicalEvidenceStoreFactory.load_snapshot(database, root.cycle_id)?.into_records();
    let Some(pending) = latest_pending(root, &records)? else { return Ok(response) };
    if input.stop().is_none()
        || input.observed_runtime_agent_id().is_some()
        || pending["session"] != input.runtime_session_id()
        || pending["turn"].as_str() != input.runtime_turn_id()
        || !records
            .last()
            .is_some_and(|last| last.source().kind() == CanonicalSourceKind::FinalClose)
    {
        return Ok(response);
    }
    let files = documents(root)?;
    let Some(completion) = review_basis::previous(root, &pending)? else { return Ok(response) };
    if completion["documents"] != files { return Ok(response) }
    let completion_id = completion["receipt"].as_str().ok_or("missing completion reference")?;
    let Some(review) = completion["review"]["requests"].as_array() else { return Ok(response) };
    validate_review(root, &pending, &completion["review"])?;
    let selected = sources(root, &pending)?
        .into_iter()
        .filter(|source| {
            review.iter().any(|entry| {
                entry["source_id"] == source["source_id"]
                    && entry["disposition"] == "after_closeout"
            })
        })
        .collect::<Vec<_>>();
    if selected.is_empty() {
        return Ok(response);
    }
    let terminal = records.last().unwrap().source();
    let id = format!(
        "project-closeout-followup-v1-{}",
        digest(
            json!([
                completion_id,
                terminal.envelope_hash().to_string(),
                input.runtime_session_id(),
                input.runtime_turn_id()
            ])
            .to_string()
            .as_bytes()
        )
    );
    if read_event(root, &format!("{id}-delivered"))?.is_some() {
        return Ok(response);
    }
    let value = json!({"id":id, "phase":"closeout_followup_pending", "cycle":root.cycle_id,
        "session":input.runtime_session_id(), "turn":input.runtime_turn_id(), "root_logical_id":root.logical_id,
        "completion_id":completion_id,
        "terminal_head":terminal.envelope_hash().to_string(), "requests":selected});
    record_event(root, &id, value.clone())?;
    Ok(CodexHookResponse::Block { reason: handoff_context(&value) }
        .with_notice("Job cycle termination and disconnection complete. Handing off unhandled requests received during closeout."))
}

fn handoff_context(value: &Value) -> String {
    format!(
        "Final result delivery, the actual Stop, History binding, and disconnection for the previous job cycle are complete. Below are still-unhandled user requests actually received during closeout and judged to require separate handling. Do not reopen the original result or the terminated job cycle. Continue Ody work already authorized in the current general maintenance mode, and direct new product changes to the route requiring formal admission of a new job cycle. Do not invent new approval or user input from this hook guidance; apply the original request's meaning and scope and the latest corrections. Delivery is not work completion.\nOriginal user input: {}{}",
        value["requests"],
        context_delivery::marker(value)
    )
}

/// Recover an output failure using the existing exact terminal History, never a new cycle.
pub(super) fn recover_output(
    args: &[String],
    input: &CodexHookInput,
    response: CodexHookResponse,
) -> EntryResult<CodexHookResponse> {
    if input.observed_runtime_agent_id().is_some()
        || input.user_prompt().is_some_and(|prompt| prompt.has_subagent_context())
        || (input.stop().is_none() && input.user_prompt().is_none())
        || !matches!(response.control_response(), CodexHookResponse::Continue)
    {
        return Ok(response);
    }
    let options = CliOptions::parse(args)?;
    let bootstrap = options.required_non_blank("repo-root")?;
    let manager = ProjectCodexHookManager::new(Path::new(bootstrap))?;
    if manager.cached_command_is_exactly_disabled(options.required_non_blank("installation-id")?)? {
        return Ok(response);
    }
    if manager.resolve_installed_association(options.required_non_blank("installation-id")?)?
        != ProjectHookAssociation::Unbound
    {
        return Ok(response);
    }
    let history_path = Path::new(bootstrap).join(".xavi/bootstrap_history.sqlite3");
    if !history_path.exists() {
        return Ok(response);
    }
    let reader =
        ody_evidence_db::ProjectHistoryStoreFactory::new().open_read_only(&history_path)?;
    let ids = reader.read_project_ids()?;
    let [project_id] = ids.as_slice() else { return Ok(response) };
    let lifecycle = reader.read_lifecycle(project_id)?;
    let Some(bound) = lifecycle.current_terminal_bound() else { return Ok(response) };
    if bound.runtime_session_id() != input.runtime_session_id()
        || (input.stop().is_some() && Some(bound.runtime_turn_id()) != input.runtime_turn_id())
    {
        return Ok(response);
    }
    let project = Path::new(bootstrap).join("project");
    let root = RootContext { observations: Default::default(),
        bootstrap_root: bootstrap,
        project_root: path_text(&project, "project")?,
        cycle_id: bound.logical_cycle_id(),
        logical_id: "orchestra",
    };
    let database =
        Path::new(bootstrap).join(".xavi/cycles").join(root.cycle_id).join("canonical.sqlite3");
    let trace = Path::new(bootstrap).join(".xavi/development_trace.sqlite3");
    if !trace.exists() {
        return Ok(response);
    }
    let rows = RawEvidenceReadService::new(SqliteRawEvidenceReader::open_read_only(trace)?)
        .list_cycle(root.cycle_id)?;
    for row in rows.into_iter().rev().filter(|row| row.kind_raw == "ProjectDocuments") {
        let value = read_event(&root, &row.event_id)?.ok_or("follow-up receipt disappeared")?;
        if value["phase"] != "closeout_followup_pending" {
            continue;
        }
        if value["session"] != input.runtime_session_id()
            || value["turn"] != bound.runtime_turn_id()
            || value["terminal_head"] != bound.terminal_anchor().envelope_hash().to_string()
            || read_event(&root, &format!("{}-delivered", row.event_id))?.is_some()
        {
            return Ok(response);
        }
        require_terminal_bound_for_next_cycle(
            bootstrap,
            &database,
            root.project_root,
            root.cycle_id,
            value["root_logical_id"]
                .as_str()
                .ok_or("follow-up lacks its original root identity")?,
            input.runtime_session_id(),
        )?;
        let context = handoff_context(&value);
        return Ok(if input.user_prompt().is_some() {
            CodexHookResponse::AddUserPromptContext { context }
        } else {
            CodexHookResponse::Block { reason: context }
        });
    }
    Ok(response)
}
