//! Installed, actor-scoped capture/seal and selective code-evidence reading.

use crate::CliOptions;
use ody_application::services::canonical_evidence_service::CanonicalEvidenceService;
use ody_application::services::code_change_evidence::{self, FileMeaning};
use ody_application::services::delegated_lifecycle_service::{
    DelegatedLifecycleService, DurableDelegatedLifecycleView,
};
use ody_domain::canonical_evidence::CanonicalSourceKind;
use ody_domain::canonical_evidence::Sha256Digest;
use ody_evidence_db::CanonicalEvidenceStoreFactory;
use ody_project_system::project_codex_hooks::{ProjectCodexHookManager, ProjectHookState};
use serde_json::json;
use std::error::Error;
use std::path::Path;

type Result<T> = std::result::Result<T, Box<dyn Error + Send + Sync>>;

pub(crate) const FILE_EVIDENCE_GUIDANCE: &str = "Capture exact regular files only; parent/cache directories and bundle roots are not targets. Create means an absent future file, not a future directory; never infer kind from an extension. Seal reads every retained capture path; changed-file reasons do not exclude paths. On failure preserve first-before evidence and return truthful facts with the exact correlation first line, the failed path, retained sources/logs and the missing sealed comparison. A capture record is not a completed diff. Do not prewrite seal success in a file being sealed or rewrite it just to announce success after the receipt. A later correction seal does not restore the original implementation diff.";

pub(crate) fn is_command(arguments: &[String]) -> bool {
    arguments.get(1).is_some_and(|group| group == "code-evidence")
        && matches!(
            arguments.get(2).map(String::as_str),
            Some("context" | "capture" | "seal" | "read")
        )
}

pub(crate) fn is_mutation(arguments: &[String]) -> bool {
    matches!(arguments.get(2).map(String::as_str), Some("capture" | "seal"))
}

pub(crate) fn matches_scope(
    arguments: &[String],
    root: &Path,
    injection_id: Option<&str>,
    cycle_id: &str,
) -> bool {
    let Ok(options) = CliOptions::parse(&arguments[3..]) else { return false };
    options.value("cycle-id").is_none_or(|value| value == cycle_id)
        && options.value("repo-root").and_then(|path| std::fs::canonicalize(path).ok()).as_deref()
            == Some(root)
        && (!is_mutation(arguments)
            || options.value("injection-record-id") == injection_id && injection_id.is_some())
}

pub(crate) fn run(args: &[String]) -> Result<()> {
    let command = args.first().ok_or("expected context, capture, seal or read")?;
    let options = CliOptions::parse(&args[1..])?;
    options.ensure_only(&[
        "repo-root",
        "injection-record-id",
        "input-json",
        "record-id",
        "path",
        "cycle-id",
    ])?;
    let root =
        crate::project_context::resolve_bootstrap_root(options.required_non_blank("repo-root")?)?;
    let root = root.as_path();
    let manager = ProjectCodexHookManager::new(root)?;
    let status = manager.status()?;
    if status.state() != ProjectHookState::Configured || status.pending_cycle_id().is_some() {
        return Err("code evidence requires the verified installed association".into());
    }
    let selected = if command == "read" { options.value("cycle-id") } else { None };
    if command != "read" && options.value("cycle-id").is_some() {
        return Err("cycle selection is read-only".into());
    }
    if status.active_cycle_id().is_some()
        && selected.is_some()
        && selected != status.active_cycle_id()
    {
        return Err("active job cycle code evidence reads stay within the current cycle".into());
    }
    let cycle = selected
        .or(status.active_cycle_id())
        .ok_or("code evidence mutation requires an active job cycle")?;
    if !cycle.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_')) {
        return Err("invalid cycle identity".into());
    }
    let database = root.join(".xavi/cycles").join(cycle).join("canonical.sqlite3");
    // An inspection must never create a database. Mutations open for write only after authority validation.
    let snapshot = CanonicalEvidenceStoreFactory::new().load_snapshot(&database, cycle)?;
    let records = snapshot.records();
    if command == "read" {
        let record = records
            .iter()
            .find(|record| record.source().record_id() == options.value("record-id").unwrap_or(""))
            .ok_or("code evidence record is unavailable")?;
        println!("{}", code_change_evidence::inspect(record, options.value("path"))?);
        return Ok(());
    }
    let view = DelegatedLifecycleService::project_snapshot(records, snapshot.state())?;
    let injection = view.injection().ok_or("code evidence requires a current injection")?;
    if !injection.stage_code_change_contract_version().is_some_and(|version| version.is_stored_reference()) {
        return Err("this stored instruction does not declare the reference code contract".into());
    }
    let injection_record = records
        .iter()
        .find(|record| {
            record.source().kind() == CanonicalSourceKind::InjectionBundle
                && record.source().payload() == injection.encode()
        })
        .ok_or("injection source is missing")?;
    if command == "context" {
        let exe = crate::project_context::current_executable()?;
        let prefix = vec![exe.to_string_lossy().into_owned(), "code-evidence".into()];
        println!(
            "{}",
            json!({"cycle_id":cycle,"injection_record_id":injection_record.source().record_id(),
            "project_root":root.join("project"),
            "capture_argv":[prefix[0],prefix[1],"capture","--repo-root",root,"--injection-record-id",injection_record.source().record_id(),"--input-json","<JSON array of {path:ProjectRoot-relative,intent:modify|create|delete}>"],
            "seal_argv":[prefix[0],prefix[1],"seal","--repo-root",root,"--injection-record-id",injection_record.source().record_id(),"--input-json","<JSON array of {path,reason,language}>"],
            "instruction":format!("Capture before the first edit. Seal after edits. Keep first-before snapshots across followups. After successful seal copy only the exact short seal return into the final answer. Root/review: use code-evidence read --record-id, selecting --path for actual hunks. {FILE_EVIDENCE_GUIDANCE}")})
        );
        return Ok(());
    }
    if options.value("injection-record-id") != Some(injection_record.source().record_id())
        || !(matches!(&view, DurableDelegatedLifecycleView::RuntimeBound(_))
            || matches!(&view, DurableDelegatedLifecycleView::FollowupPending(pending)
                if pending.pre().is_some() && !pending.post_failed()))
    {
        return Err("code capture/seal requires the exact currently executing delegate".into());
    }
    let binding = DelegatedLifecycleService::executing_code_binding(
        records, injection_record.source().record_id(),
    )?;
    let (before, before_sources) = code_change_evidence::before_files(
        records,
        injection_record.source().record_id(),
        binding.source().record_id(),
    )?;
    let project_root = root.join("project");
    let (files, meanings): (_, Option<Vec<FileMeaning>>) = match command.as_str() {
        "capture" => {
            let requests: Vec<ody_project_system::code_snapshot::CaptureRequest> =
                serde_json::from_str(options.required_non_blank("input-json")?)?;
            (ody_project_system::code_snapshot::capture_before(&project_root, &requests, &before)?, None)
        }
        "seal" => {
            let (files, meanings) = prepare_seal(&project_root, &before, &before_sources,
                options.required_non_blank("input-json")?, &injection.delegated_return_correlation_line())?;
            (files, Some(meanings))
        }
        _ => return Err("unsupported code evidence command".into()),
    };
    let paths = files.iter().map(|file| file.path.clone()).collect::<Vec<_>>();
    let summary = if command == "capture" {
        Some(capture_summary(&project_root, &files, &before)?)
    } else { None };
    if command == "capture" && paths.iter().all(|path| before.iter().any(|file| &file.path == path))
    {
        println!("{}", json!({"first_before_preserved":paths,"cycle_id":cycle,"project_root":project_root,"first_before":summary}));
        return Ok(());
    }
    let writer = CanonicalEvidenceService::new(
        CanonicalEvidenceStoreFactory::new().open_existing(&database)?,
    );
    let captured =
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_nanos().to_string();
    let short = code_change_evidence::append(
        &writer,
        records,
        snapshot.state(),
        injection_record,
        binding,
        files,
        meanings,
        &captured,
    )?;
    if command == "seal" {
        print!("{short}");
    } else {
        let captured = paths.iter().filter(|path| !before.iter().any(|file| &file.path == *path)).collect::<Vec<_>>();
        println!("{}", json!({"captured_first_before":captured,"cycle_id":cycle,"project_root":project_root,"first_before":summary}));
    }
    Ok(())
}

fn prepare_seal(
    root: &Path,
    before: &[code_change_evidence::SnapshotFile],
    before_sources: &[String],
    input: &str,
    correlation_line: &str,
) -> Result<(Vec<code_change_evidence::SnapshotFile>, Vec<FileMeaning>)> {
    let meanings = serde_json::from_str(input)?;
    let paths = before.iter().map(|file| file.path.clone()).collect::<Vec<_>>();
    let files = ody_project_system::code_snapshot::capture(root, &paths).map_err(|error| {
        // This failure precedes opening the writer. It says nothing about earlier seals.
        json!({"operation":"code-evidence seal","phase":"read-after-before-append",
            "seal_record_created_by_this_call":false,"error":error.to_string(),
            "preserved_capture_record_ids":before_sources,"captured_paths":paths,
            "failure_return_first_line":correlation_line,
            "guidance":"Read the preserved capture references with code-evidence read. The reason list cannot remove captured paths. Preserve first-before evidence and return the failure and missing sealed comparison for root review; do not fabricate a seal reference or replace before with current files/Git HEAD."}).to_string()
    })?;
    Ok((files, meanings))
}

fn capture_summary(
    root: &Path,
    files: &[code_change_evidence::SnapshotFile],
    before: &[code_change_evidence::SnapshotFile],
) -> Result<serde_json::Value> {
    files.iter().map(|file| {
        let bytes = file.bytes()?;
        Ok(json!({"path":file.path,"resolved_path":root.join(&file.path),
            "exists":bytes.is_some(),"sha256":bytes.as_deref().map(|bytes| Sha256Digest::of_payload(bytes).to_string()),
            "preserved":before.iter().any(|old| old.path == file.path)}))
    }).collect::<Result<Vec<_>>>().map(serde_json::Value::Array)
}
