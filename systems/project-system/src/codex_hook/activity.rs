//! Tool observations remain separate from canonical dispatch classification.

use super::{CodexHookInput, CodexHookResponse, ParsedHookEvent, Value};

impl CodexHookInput {
    /// Actual optional provider agent identity; never inferred from a message or task description.
    #[must_use]
    pub fn observed_runtime_agent_id(&self) -> Option<&str> { self.observed_agent_id.as_deref() }
}

/// Identifies one Ody receipt when the hook has no provider delivery ID.
/// This is neither a Codex event ID nor evidence that a runtime turn completed.
///
/// # Errors
/// Returns an I/O error when operating-system randomness is unavailable.
pub fn new_hook_receipt_id() -> Result<String, std::io::Error> {
    let mut bytes = [0_u8; 32];
    getrandom::fill(&mut bytes).map_err(std::io::Error::other)?;
    Ok(format!("xavi-hook-receipt-{}", super::Sha256Digest::of_payload(&bytes)))
}

/// Actual delivery semantics, without granting permission to send or create an agent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolActivityKind {
    /// Initial agent creation.
    Spawn,
    /// Adds a message to an existing agent's queue.
    QueueOnly,
    /// Requests another turn on an existing agent.
    TriggerTurn,
    /// Interrupts an existing agent's execution.
    InterruptAgent,
    /// Other locally observed function tool.
    Ordinary,
}

pub(super) fn response_notice(
    response: &CodexHookResponse,
    input: &CodexHookInput,
) -> Option<String> {
    match response {
        // The encoder appends the reason after resolving and masking the denied target.
        CodexHookResponse::DenyPreTool { .. } | CodexHookResponse::Block { .. } => {
            return Some(if input.is_pre_tool_use() {
                "Denied before execution"
            } else {
                "Continuation requested because conditions are unmet"
            }.into());
        }
        CodexHookResponse::DenyPermission { .. } => return Some("Permission request denied".into()),
        CodexHookResponse::AllowPermission => return Some("Permission request allowed".into()),
        CodexHookResponse::AllowPreToolWithUpdatedInput { .. } => return None,
        CodexHookResponse::AddPostToolContext { .. } => {
            return Some("Post-execution inspection notice".into());
        }
        CodexHookResponse::FinalizeSubagentStop => return Some("Processing the assigned agent's received result".into()),
        _ => {}
    }
    match &input.event {
        ParsedHookEvent::SessionStart(_) => Some("Session started".into()),
        ParsedHookEvent::UserPromptSubmit(_) => Some(
            if matches!(response, CodexHookResponse::Continue) {
                "Ordinary input acknowledged"
            } else {
                "User input processing notice"
            }
            .into(),
        ),
        ParsedHookEvent::SubagentStart(_) => Some("Assigned-agent start notification received".into()),
        ParsedHookEvent::SubagentStop(boundary) if boundary.stop_hook_active == Some(true) => None,
        ParsedHookEvent::SubagentStop(_) => Some("Assigned-agent return notification received".into()),
        ParsedHookEvent::PreCompact(_) => Some("Conversation compaction request received".into()),
        ParsedHookEvent::PostCompact(_) => Some("Work checked after conversation compaction".into()),
        ParsedHookEvent::PermissionRequest(_) => Some("Host execution permission request received (decision and user response unconfirmed)".into()),
        ParsedHookEvent::Interrupt(_) => Some("User interruption request received".into()),
        ParsedHookEvent::Stop(boundary) if boundary.stop_hook_active => None,
        ParsedHookEvent::Stop(_) => Some("Response ending allowed".into()),
        _ => None,
    }
}

pub(super) fn short_text(text: &str) -> String {
    text.lines().next().unwrap_or_default().chars().take(160).collect()
}

impl ToolActivityKind {
    /// Stable provider-adapter classification stored alongside the actual tool name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Spawn => "spawn",
            Self::QueueOnly => "queue_only",
            Self::TriggerTurn => "trigger_turn",
            Self::InterruptAgent => "interrupt_agent",
            Self::Ordinary => "ordinary",
        }
    }
}

/// Borrowed actual request/result facts for any supported local tool, including child tools.
#[derive(Debug, Clone, Copy)]
pub struct ToolActivity<'a> {
    /// Hook event, distinguishing request from result.
    pub phase: &'static str,
    /// Producer call ID.
    pub call_id: &'a str,
    /// Original hook tool name.
    pub tool_name: &'a str,
    /// Exact parsed arguments; encrypted message fields remain opaque.
    pub input: &'a Value,
    /// Actual output, if this is a Post observation.
    pub response: Option<&'a Value>,
    /// Delivery kind, independent of canonical routing.
    pub kind: ToolActivityKind,
}

/// Observed native wait outcome, without interpreting a worker's completion.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DelegatedWaitOutcome {
    /// Request only; no result has arrived.
    Pending,
    /// Native wait explicitly timed out; execution and approval remain pending.
    TimedOut,
    /// Mailbox activity requires review of the original delivered evidence.
    Notification,
    /// The wait was interrupted by actual new input.
    UserInput,
    /// A structured tool error, not a delegated execution failure.
    ToolError,
    /// An unrecognized response; never inferred to be timeout or completion.
    Unknown,
}

impl ToolActivity<'_> {
    /// Supported passive waits do not create work merely by returning elapsed time.
    #[must_use]
    pub fn is_idle_wait(self) -> bool {
        if matches!(self.tool_name, "clock.sleep" | "clock__sleep" | "clocksleep") {
            return !self.response.is_some_and(|value| value["isError"] == true);
        }
        matches!(self.delegated_wait_outcome(), Some(DelegatedWaitOutcome::Pending
            | DelegatedWaitOutcome::TimedOut | DelegatedWaitOutcome::Unknown))
    }

    /// Classifies only the supported native wait names and structured result contract.
    #[must_use]
    pub fn delegated_wait_outcome(self) -> Option<DelegatedWaitOutcome> {
        if !matches!(self.tool_name, "wait_agent" | "collaboration.wait_agent"
            | "collaboration_wait_agent" | "collaborationwait_agent") {
            return None;
        }
        if self.phase == "PreToolUse" { return Some(DelegatedWaitOutcome::Pending); }
        let decoded;
        let response = match self.response {
            Some(Value::String(text)) => {
                let Ok(value) = serde_json::from_str::<Value>(text) else {
                    return Some(DelegatedWaitOutcome::Unknown);
                };
                decoded = value;
                &decoded
            }
            Some(response) => response,
            None => return Some(DelegatedWaitOutcome::Unknown),
        };
        if response.get("isError").and_then(Value::as_bool) == Some(true) {
            return Some(DelegatedWaitOutcome::ToolError);
        }
        // Codex may append a factual minimum-timeout clamp notice to these messages.
        let message = response.get("message").and_then(Value::as_str)
            .and_then(wait_result_message);
        Some(match (response.get("timed_out").and_then(Value::as_bool), message) {
            (Some(true), Some("Wait timed out.")) => DelegatedWaitOutcome::TimedOut,
            (Some(false), Some("Wait completed.")) => DelegatedWaitOutcome::Notification,
            (Some(false), Some("Wait interrupted by new input.")) => DelegatedWaitOutcome::UserInput,
            _ => DelegatedWaitOutcome::Unknown,
        })
    }

    /// A received result can support a later report; polling and unknown waits cannot.
    #[must_use]
    pub fn is_progress_evidence(self) -> bool {
        self.phase == "PostToolUse" && !self.is_idle_wait() && match self.delegated_wait_outcome() {
            None => true,
            Some(DelegatedWaitOutcome::Notification | DelegatedWaitOutcome::UserInput
                | DelegatedWaitOutcome::ToolError) => true,
            Some(_) => false,
        }
    }

    /// Reports explicit structured result fields, never inferring failure from prose.
    #[must_use]
    pub fn failure_notice(self) -> Option<String> {
        let response = self.response?;
        let name = self.tool_name.rsplit('.').next().unwrap_or(self.tool_name);
        let parsed;
        let response = if matches!(name, "exec_command" | "write_stdin" | "shell_command")
            && let Some(text) = response.as_str()
        {
            parsed = serde_json::from_str::<Value>(text).ok()?;
            &parsed
        } else { response };
        if matches!(name, "Bash" | "exec_command" | "write_stdin" | "shell_command")
            && let Some(code) = response.get("exit_code").and_then(Value::as_i64)
            && code != 0
        {
            return Some(format!("Command failed: returned exit code {code}"));
        }
        (response.get("isError").and_then(Value::as_bool) == Some(true))
            .then(|| format!("{} error result received", self.tool_name))
    }
}

fn wait_result_message(message: &str) -> Option<&str> {
    let Some((base, suffix)) = message.split_once("\n\n") else { return Some(message) };
    let (requested, minimum) = suffix.strip_prefix("Requested timeout of ")?
        .strip_suffix("ms.")?.split_once("ms was clamped to the minimum of ")?;
    let requested = requested.parse::<i64>().ok()?;
    let minimum = minimum.parse::<i64>().ok()?;
    (requested < minimum && minimum > 0).then_some(base)
}

impl CodexHookInput {
    /// Stable identity of a meaningful observation, excluding delivery timestamps and receipts.
    /// Permission requests without a provider call ID coalesce within the exact turn/tool/input.
    #[must_use]
    pub fn progress_evidence_identity(&self) -> Option<super::Sha256Digest> {
        let identity = match &self.event {
            ParsedHookEvent::PermissionRequest(boundary) => {
                let mut fields = vec![serde_json::json!("permission-request"),
                    serde_json::json!(boundary.session_id), serde_json::json!(boundary.turn_id),
                    serde_json::json!(boundary.tool_name), boundary.tool_input.clone()];
                let raw: Value = serde_json::from_slice(self.raw()).ok()?;
                if let Some(call) = raw.get("tool_use_id").and_then(Value::as_str).filter(|id| !id.trim().is_empty()) {
                    fields.push(serde_json::json!(["provider-call", call]));
                }
                Value::Array(fields)
            }
            _ => {
                let tool = self.tool_activity()?;
                if !tool.is_progress_evidence() { return None; }
                // A fresh call ID for the same observed result is not new information.
                // Wait notifications are opaque wake signals: their identical summary
                // can represent different mail/input, so preserve their call identity.
                let call = tool.delegated_wait_outcome().map(|_| tool.call_id);
                let result = tool.response.map(|value| {
                    let mut result = match value {
                        Value::String(text) => serde_json::from_str::<Value>(text).ok()
                            .filter(Value::is_object).unwrap_or_else(|| value.clone()),
                        _ => value.clone(),
                    };
                    // Only the known shell result envelope has these transport
                    // fields. Never strip matching text or nested command output.
                    if matches!(tool.tool_name.rsplit('.').next().unwrap_or(tool.tool_name),
                        "Bash" | "exec_command" | "shell_command" | "write_stdin") && result["output"].is_string()
                        && (result["exit_code"].as_i64().is_some() || result["session_id"].as_i64().is_some())
                        && let Some(fields) = result.as_object_mut() {
                        for key in ["chunk_id", "wall_time_seconds", "original_token_count"] {
                            fields.remove(key);
                        }
                    }
                    result
                });
                serde_json::json!(["tool-result", self.runtime_session_id(), self.runtime_turn_id(),
                    self.observed_runtime_agent_id(), tool.tool_name, call, tool.input, result])
            }
        };
        Some(super::Sha256Digest::of_payload(identity.to_string().as_bytes()))
    }

    /// Compares successive results of the same operation and actor, not the whole
    /// cycle's set of past values. A -> B -> A is a new observation of A.
    #[must_use]
    pub fn progress_evidence_scope(&self) -> Option<super::Sha256Digest> {
        let tool = self.tool_activity()?;
        if !tool.is_progress_evidence() || tool.delegated_wait_outcome().is_some() { return None; }
        let identity = serde_json::json!([self.runtime_session_id(), self.runtime_turn_id(),
            self.observed_runtime_agent_id(), tool.tool_name, tool.input]);
        Some(super::Sha256Digest::of_payload(identity.to_string().as_bytes()))
    }

    /// A repeated delivery of an earlier provider call cannot masquerade as a
    /// state transition after a newer result. Raw receipt versions remain stored.
    #[must_use]
    pub fn progress_evidence_delivery(&self) -> Option<super::Sha256Digest> {
        let tool = self.tool_activity()?;
        if !tool.is_progress_evidence() { return None; }
        let identity = serde_json::json!([self.runtime_session_id(), self.runtime_turn_id(),
            self.observed_runtime_agent_id(), tool.tool_name, tool.call_id]);
        Some(super::Sha256Digest::of_payload(identity.to_string().as_bytes()))
    }

    /// A delivered wait notification is a reason to inspect the original source,
    /// never evidence that any delegated execution completed or failed.
    #[must_use]
    pub fn has_delegated_wait_notification(&self) -> bool {
        self.tool_activity().and_then(ToolActivity::delegated_wait_outcome)
            == Some(DelegatedWaitOutcome::Notification)
    }

    /// A real mailbox or user-input event can trigger recovery. Expiry cannot.
    #[must_use]
    pub fn has_delegated_wait_event(&self) -> bool {
        matches!(self.tool_activity().and_then(ToolActivity::delegated_wait_outcome),
            Some(DelegatedWaitOutcome::Notification | DelegatedWaitOutcome::UserInput))
    }

    /// Returns the actual hook name without interpreting a lifecycle result.
    #[must_use]
    pub const fn event_name(&self) -> &'static str {
        match &self.event {
            ParsedHookEvent::SessionStart(_) => "SessionStart",
            ParsedHookEvent::UserPromptSubmit(_) => "UserPromptSubmit",
            ParsedHookEvent::PreToolUse(_) => "PreToolUse",
            ParsedHookEvent::PostToolUse(_) => "PostToolUse",
            ParsedHookEvent::PermissionRequest(_) => "PermissionRequest",
            ParsedHookEvent::SubagentStart(_) => "SubagentStart",
            ParsedHookEvent::SubagentStop(_) => "SubagentStop",
            ParsedHookEvent::PreCompact(_) => "PreCompact",
            ParsedHookEvent::PostCompact(_) => "PostCompact",
            ParsedHookEvent::Stop(_) => "Stop",
            ParsedHookEvent::Interrupt(_) => "Interrupt",
        }
    }

    /// Observes generic tools even when their canonical route is a no-op.
    #[must_use]
    pub fn tool_activity(&self) -> Option<ToolActivity<'_>> {
        let (name, call, input, response) = match &self.event {
            ParsedHookEvent::PreToolUse(boundary) => {
                (&boundary.tool_name, &boundary.tool_use_id, &boundary.tool_input, None)
            }
            ParsedHookEvent::PostToolUse(boundary) => (
                &boundary.tool_name,
                &boundary.tool_use_id,
                &boundary.tool_input,
                Some(&boundary.tool_response),
            ),
            _ => return None,
        };
        let kind = match name.as_str() {
            "Agent"
            | "spawn_agent"
            | "collaboration.spawn_agent"
            | "collaboration_spawn_agent"
            | "collaborationspawn_agent" => ToolActivityKind::Spawn,
            "send_message"
            | "collaboration.send_message"
            | "collaboration_send_message"
            | "collaborationsend_message" => ToolActivityKind::QueueOnly,
            "followup_task"
            | "collaboration.followup_task"
            | "collaboration_followup_task"
            | "collaborationfollowup_task" => ToolActivityKind::TriggerTurn,
            "interrupt_agent"
            | "collaboration.interrupt_agent"
            | "collaboration_interrupt_agent"
            | "collaborationinterrupt_agent" => ToolActivityKind::InterruptAgent,
            _ => ToolActivityKind::Ordinary,
        };
        Some(ToolActivity {
            phase: self.event_name(),
            call_id: call,
            tool_name: name,
            input,
            response,
            kind,
        })
    }
}
