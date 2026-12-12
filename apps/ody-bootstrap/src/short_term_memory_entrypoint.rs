//! CLI and existing Codex hook composition for workspace-local working notes.

use std::error::Error;
use std::io::Write;
use std::path::Path;

use serde_json::{Value, json};
use ody_project_system::codex_hook::{CodexHookInput, CodexHookNoticeKind, CodexHookResponse, CompactPhase, HookRoute};
use ody_project_system::project_codex_hooks::{ProjectCodexHookManager, ProjectHookState};
use ody_project_system::short_term_memory::MemoryStore;

use crate::CliOptions;

type Result<T> = std::result::Result<T, Box<dyn Error + Send + Sync>>;


fn current_scope(root: &Path, session: &str) -> Result<String> {
    let manager = ProjectCodexHookManager::new(root)?;
    let status = manager.status()?;
    if status.pending_cycle_id().is_some() {
        return Err("memory requires a settled workspace association".into());
    }
    if status.state() == ProjectHookState::Disabled && status.installation_id().is_none() {
        return Ok("maintenance".to_owned());
    }
    if status.state() != ProjectHookState::Configured {
        return Err("memory requires the current verified workspace association".into());
    }
    if let Some(cycle) = status.active_cycle_id() {
        let context = manager
            .resolve_installed_context(status.installation_id().ok_or("missing installation")?)?;
        if context.runtime_session_id() != Some(session) {
            return Err("memory is owned by the current root session".into());
        }
        return Ok(cycle.to_owned());
    }
    Ok("maintenance".to_owned())
}

pub(crate) fn run(args: &[String]) -> Result<()> {
    run_with_output(args, &mut std::io::stdout().lock())
}

fn run_with_output(args: &[String], output: &mut impl Write) -> Result<()> {
    let command = args.first().ok_or("missing memory command: save, list, read or restore")?;
    let options = CliOptions::parse(&args[1..])?;
    options.ensure_only(&[
        "repo-root",
        "session-id",
        "task",
        "input-json",
        "query",
        "id",
        "sections",
        "scope",
        "batch-id",
        "cursor",
    ])?;
    let root = std::fs::canonicalize(options.required_non_blank("repo-root")?)?;
    if !MemoryStore::enabled(&root)? {
        return Err("Ody memory is off. Run ./ody memory on to enable it.".into());
    }
    let session = options.required_non_blank("session-id")?;
    let current_scope = current_scope(&root, session)?;
    let selected_scope = options.value("scope");
    if selected_scope.is_some() && !matches!(command.as_str(), "list" | "read")
        || command == "read" && selected_scope == Some("all")
    {
        return Err("memory scope selection is read-only; all scopes are list-only".into());
    }
    let all_scopes = command == "list" && selected_scope == Some("all");
    let scope = if all_scopes { &current_scope } else { selected_scope.unwrap_or(&current_scope) };
    let store = MemoryStore::new(&root, scope)?;
    if command == "restore" {
        let batch = options.required_non_blank("batch-id")?;
        let page = store.prepare_restore(session, batch, options.required_non_blank("cursor")?)?;
        let mut value = page.output.clone();
        if let Some(cursor) = value["next_cursor"].as_str() {
            value["next_argv"] = restore_argv(&root, session, batch, cursor)?;
        }
        write_output(output, &value)?;
        return store.acknowledge_restore(&page).map_err(|error| {
            format!("memory page output succeeded; receipt/cleanup pending: {error}. Repeat this same restore command before following next_argv; Ody will recover cleanup and return the current cursor").into()
        });
    }
    let value = match command.as_str() {
        "save" => {
            let saved = store.save(
                session,
                options.required_non_blank("task")?,
                serde_json::from_str(options.required_non_blank("input-json")?)?,
            )?;
            // The caller authored the notes; acknowledge durability without echoing them.
            json!({"id": saved["id"], "scope": saved["scope"],
                "session": saved["session"], "task": saved["task"]})
        }
        "list" => {
            store.list(options.value("query").unwrap_or(""), options.value("task"), all_scopes)?
        }
        "read" => store.read(
            options.required_non_blank("id")?,
            &options
                .value("sections")
                .unwrap_or("remaining,next_action")
                .split(',')
                .collect::<Vec<_>>(),
        )?,
        _ => return Err("unsupported memory command".into()),
    };
    write_output(output, &value)
}

fn write_output(output: &mut impl Write, value: &Value) -> Result<()> {
    let mut bytes = serde_json::to_vec(value)?;
    bytes.push(b'\n');
    output.write_all(&bytes)?;
    output.flush()?;
    Ok(())
}

fn restore_argv(root: &Path, session: &str, batch: &str, cursor: &str) -> Result<Value> {
    Ok(json!([std::env::current_exe()?.to_string_lossy(), "memory", "restore",
        "--repo-root", root.to_string_lossy(), "--session-id", session,
        "--batch-id", batch, "--cursor", cursor]))
}

/// Matches only the literal CLI selected by the enclosing exact-executable hook check.
pub(crate) fn is_command(arguments: &[String]) -> bool {
    arguments.get(1).is_some_and(|arg| arg == "memory")
        && matches!(arguments.get(2).map(String::as_str), Some("save" | "list" | "read" | "restore"))
}

pub(crate) fn actor_command_matches(arguments: &[String], root: &Path, session: &str) -> bool {
    let Ok(options) = CliOptions::parse(&arguments[3..]) else { return false };
    options.value("session-id") == Some(session)
        && options
            .value("repo-root")
            .and_then(|path| std::fs::canonicalize(path).ok())
            .is_some_and(|path| path == root)
}

pub(crate) fn after_hook(
    args: &[String],
    input: &CodexHookInput,
    response: CodexHookResponse,
) -> CodexHookResponse {
    if input.user_prompt().is_some() && input.observed_runtime_agent_id().is_none() {
        return save_guidance(args, input, response);
    }
    let phase = match input.classify() {
        HookRoute::Compact(phase) => Some(phase),
        _ => None,
    };
    let resume = input.session_start().is_some_and(|start| start.source() == Some("compact"));
    if (phase.is_none() && !resume)
        || input.observed_runtime_agent_id().is_some()
        || !matches!(response.control_response(), CodexHookResponse::Continue)
    {
        return response;
    }
    let result = (|| -> Result<Option<String>> {
        let options = CliOptions::parse(args)?;
        let root = std::fs::canonicalize(options.required_non_blank("repo-root")?)?;
        let session = input.runtime_session_id();
        if resume || input.event_name() == "PostCompact" {
            if let Err(error)=crate::read_reuse::compact(&root,session,input.raw()) {
                eprintln!("Ody read-reuse reset skipped: {error}");
            }
        }
        if !MemoryStore::enabled(&root)? {
            return Ok(None);
        }
        let store = MemoryStore::new(&root, &current_scope(&root, session)?)?;
        let raw: Value = serde_json::from_slice(input.raw())?;
        let boundary =
            json!({"session": session, "turn": raw["turn_id"], "trigger": raw["trigger"]});
        match phase {
            Some(CompactPhase::Pre) => {
                if !store.pre_compact(session, &boundary)? {
                    return Err("No short-term memory is saved in the current session/scope. Saving the original text before compaction has not completed".into());
                }
            }
            Some(CompactPhase::Post) => {
                store.post_compact(session, &boundary)?;
            }
            None if resume => {
                if let Some(memory) = store.compact_resume(session)? {
                    return Ok(Some(json!({
                        "name": "ody의 단기기억 저장소", "memory": memory,
                        "restore_argv": restore_argv(&root, session,
                            memory["batch_id"].as_str().ok_or("memory batch is absent")?,
                            memory["cursor"].as_str().ok_or("memory cursor is absent")?)?,
                        "instruction": "Before continuing work, run restore_argv and follow next_argv until done. \
                            Allow at least 6000 output tokens per command; concatenate chunks of each entry as JSON text. \
                            Ody deletes each delivered entry after its final page is written and flushed. \
                            This notification alone deletes nothing. Reuse the restored notes; recheck current files \
                            and canonical authority before execution, and preserve mandatory startup instructions. \
                            During subsequent work, save newly important selected text verbatim when decisions, \
                            corrections or verification results settle; do not wait for PreCompact or save every tool call."
                    }).to_string()));
                }
            }
            None => {}
        }
        Ok(None)
    })();
    match result {
        Ok(Some(context)) => attach_context(response, context),
        Ok(None) => response,
        Err(error) => append_notice(
            response,
            &format!("Ody short-term memory failed: {error}. Do not assume saving or restoration completed."),
        ),
    }
}

// No store/index/body reads here. Existing root user boundaries supply the actual command
// identity; selecting important text remains the same root's responsibility in either mode.
fn save_guidance(args: &[String], input: &CodexHookInput, response: CodexHookResponse) -> CodexHookResponse {
    if !matches!(response.control_response(), CodexHookResponse::Continue | CodexHookResponse::AddUserPromptContext { .. }) {
        return response;
    }
    let context = (|| -> Result<Option<String>> {
        let options = CliOptions::parse(args)?;
        if !MemoryStore::enabled(Path::new(options.required_non_blank("repo-root")?))? {
            return Ok(None);
        }
        Ok(Some(json!({"name":"ody memory save guidance",
            "save_argv_prefix":[std::env::current_exe()?.to_string_lossy(), "memory", "save",
                "--repo-root", options.required_non_blank("repo-root")?, "--session-id", input.runtime_session_id()],
            "instruction":"In both maintenance and job cycle modes, select and save newly important original text when instructions, decisions, corrections or verification results settle. Do this during work, not at an unavailable pre-compaction model turn. Do not save every tool call or repeat the full history. Append --task and --input-json; notes need title, summary and string sections objective, scope, decisions, changes, verification, remaining, next_action, references. Preserve selected source text verbatim and distinguish your own notes. Check the save receipt. PreCompact freezes pending selections; after compact follow Ody's restore_argv/next_argv until done. Ody handles delivery and deletion, including protection of newer saves."}).to_string()))
    })();
    fn attach(response: CodexHookResponse, addition: String) -> CodexHookResponse {
        match response {
            CodexHookResponse::WithNotice { response, notice, kind } => CodexHookResponse::WithNotice {
                response: Box::new(attach(*response, addition)), notice, kind },
            CodexHookResponse::Continue => CodexHookResponse::AddUserPromptContext { context: addition },
            CodexHookResponse::AddUserPromptContext { context } => CodexHookResponse::AddUserPromptContext {
                // Existing document delivery receipts occupy the final line.
                context: format!("{addition}\n{context}") },
            other => other,
        }
    }
    match context {
        Ok(Some(context)) => attach(response, context),
        Ok(None) => response,
        Err(error) => append_notice(response, &format!("Ody short-term memory save guidance failed: {error}")),
    }
}

fn attach_context(response: CodexHookResponse, context: String) -> CodexHookResponse {
    match response {
        CodexHookResponse::WithNotice { response, notice, kind } => CodexHookResponse::WithNotice {
            response: Box::new(attach_context(*response, context)),
            notice,
            kind,
        },
        CodexHookResponse::Continue => CodexHookResponse::AddSessionStartContext { context },
        other => other,
    }
}

pub(crate) fn acknowledge_output(
    args: &[String],
    input: &CodexHookInput,
    response: &CodexHookResponse,
) -> Result<()> {
    let CodexHookResponse::AddSessionStartContext { context } = response.control_response() else {
        return Ok(());
    };
    let value: Value = serde_json::from_str(context)?;
    if value["name"] != "ody의 단기기억 저장소" {
        return Ok(());
    }
    let options = CliOptions::parse(args)?;
    let root = Path::new(options.required_non_blank("repo-root")?);
    MemoryStore::new(root, value["memory"]["scope"].as_str().ok_or("memory scope is absent")?)?
        .acknowledge_resume(
            input.runtime_session_id(),
            value["memory"]["batch_id"].as_str().ok_or("memory batch is absent")?,
        )
}

fn append_notice(response: CodexHookResponse, text: &str) -> CodexHookResponse {
    match response {
        CodexHookResponse::WithNotice { response, notice, .. } => CodexHookResponse::WithNotice {
            response,
            kind: CodexHookNoticeKind::Error,
            notice: Some(
                notice.map_or_else(|| text.to_owned(), |prior| format!("{prior}; {text}")),
            ),
        },
        other => other.with_notice_kind(CodexHookNoticeKind::Error, text),
    }
}
