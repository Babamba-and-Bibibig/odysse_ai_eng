//! Read-only closeout projection shared by human notices and reporting context.
use super::*;

#[derive(Debug, Clone)]
pub(in crate::codex_hook_entrypoint) struct CloseoutNotice {
    pub label: String,
    pub kind: String,
    pub bootstrap: PathBuf,
    pub project: PathBuf,
    owner: CloseoutOwner,
    pub complete: bool,
}

#[derive(Debug, Clone)]
struct CloseoutOwner {
    id: String,
    kind: String,
    session: String,
    turn: String,
    superseded: bool,
    current_head: bool,
    head_change: Option<String>,
}

impl CloseoutOwner {
    fn owns(&self, input: &CodexHookInput) -> bool {
        !self.superseded
            && self.current_head
            && input.observed_runtime_agent_id().is_none()
            && input.runtime_session_id() == self.session
            && input.runtime_turn_id() == Some(self.turn.as_str())
    }
}

impl CloseoutNotice {
    pub(in crate::codex_hook_entrypoint) fn owns(&self, input: &CodexHookInput) -> bool {
        self.owner.owns(input)
    }

    pub(in crate::codex_hook_entrypoint) fn observation_id(
        &self,
        input: &CodexHookInput,
    ) -> Option<&str> {
        self.owns(input).then_some(self.owner.id.as_str())
    }

    pub(in crate::codex_hook_entrypoint) fn acceptance(&self) -> String {
        let next = if self.complete {
            "Project document closeout is complete; awaiting termination confirmation at the actual Stop."
        } else {
            "Project documents are being updated; termination will occur at the actual Stop after document closeout is complete."
        };
        format!("The termination request has been accepted. Product work has been stopped. {next}\n{}", self.label)
    }
}

fn closeout_owner(
    root: &RootContext<'_>,
    records: &[StoredCanonicalSource],
    state: CycleState,
) -> EntryResult<Option<CloseoutOwner>> {
    if state.is_terminal() || records.is_empty() {
        return Ok(None);
    }
    // Do not call read_pending: display must never transfer ownership or append a head.
    let Some(pending) = latest_pending(root, records)? else { return Ok(None) };
    let field = |name: &str| -> EntryResult<&str> {
        pending[name]
            .as_str()
            .filter(|value| !value.is_empty())
            .ok_or_else(|| format!("closeout notice lacks {name}").into())
    };
    let id = field("id")?;
    let kind = field("kind")?;
    if !matches!(kind, "user" | "failed" | "normal") {
        return Err("unknown project closeout kind".into());
    }
    let superseded = read_event(root, &format!("{id}-superseded"))?.is_some();
    let current_head = records
        .last()
        .is_some_and(|last| pending["head"] == last.source().envelope_hash().to_string());
    let head_change = records.last().filter(|_| !current_head).map(|last| format!(
        "Review baseline head {} → current record {} / head {}",
        pending["head"], last.source().record_id(), last.source().envelope_hash(),
    ));
    Ok(Some(CloseoutOwner {
        id: id.to_owned(),
        kind: kind.to_owned(),
        session: field("session")?.to_owned(),
        turn: field("turn")?.to_owned(),
        superseded,
        current_head,
        head_change,
    }))
}

/// Reporting scope only: never attach a canonical root or mutate a pending receipt.
pub(in crate::codex_hook_entrypoint) fn closeout_observation(
    root: &RootContext<'_>,
    records: &[StoredCanonicalSource],
    state: CycleState,
    input: &CodexHookInput,
) -> EntryResult<Option<String>> {
    Ok(closeout_owner(root, records, state)?
        .filter(|owner| owner.owns(input))
        .map(|owner| owner.id))
}

pub(in crate::codex_hook_entrypoint) fn closeout_notice(
    root: &RootContext<'_>,
    records: &[StoredCanonicalSource],
    state: CycleState,
) -> EntryResult<Option<CloseoutNotice>> {
    let Some(owner) = closeout_owner(root, records, state)? else { return Ok(None) };
    let id = owner.id.as_str();
    let kind = owner.kind.as_str();
    let superseded = owner.superseded;
    let current_head = owner.current_head;
    let files = inventory(root);
    let mut unavailable = PROJECT_DOCUMENT_FILES
        .iter()
        .filter_map(|name| {
            files[*name]["unavailable"]
                .as_str()
                .map(|reason| format!("project/doc/{name}: {reason}"))
        })
        .collect::<Vec<_>>();
    if files["ender.md"]["bytes"].as_u64().is_some_and(|bytes| bytes > MAX_ENTRY_BYTES as u64) {
        unavailable
            .push("project/doc/ender.md: the current body exceeds the 64 KiB hook delivery limit".into());
    }
    let pending = read_event(root, id)?.ok_or("missing closeout notice pending")?;
    let basis = review_basis::previous(root, &pending)?;
    let complete = !superseded
        && current_head
        && unavailable.is_empty()
        && review_basis::complete(root, &pending, &files, basis.as_ref())?;
    let detail = if superseded {
        "Closeout document handoff requires confirmation".to_owned()
    } else if !unavailable.is_empty() {
        format!("Closeout documents incomplete · {}", unavailable.join("; "))
    } else if !current_head {
        format!("Current input and termination authority need confirmation · {}", owner.head_change.as_deref().unwrap_or("Current canonical head needs confirmation"))
    } else if complete && kind == "normal" {
        "Closeout documents complete · awaiting formal FinalClose execution".to_owned()
    } else if complete {
        "Closeout documents complete · awaiting termination confirmation at the actual Stop".to_owned()
    } else if basis.as_ref().is_some_and(|b| b["documents"] == files) {
        "Document review complete · New user input needs a decision".to_owned()
    } else {
        "Document closeout in progress · current files require review and completion confirmation".to_owned()
    };
    let label = format!("Job cycle not ended / product work stopped / {detail}");
    Ok(Some(CloseoutNotice {
        label,
        kind: kind.to_owned(),
        bootstrap: root.bootstrap_root.into(),
        project: root.project_root.into(),
        owner,
        complete,
    }))
}
