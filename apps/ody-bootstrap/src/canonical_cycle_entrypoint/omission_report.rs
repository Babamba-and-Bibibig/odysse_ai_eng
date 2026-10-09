use super::*;
use serde_json::{Value, json};
use ody_application::ports::raw_evidence_reader::RawEvidenceReader;
use ody_application::services::delegated_lifecycle_service::review_context::{
    self, OmissionActor,
};
use ody_application::services::raw_evidence_write_service::RawEvidenceWriteService;
use ody_domain::raw_evidence::RawEvidenceAppend;
use ody_evidence_db::development_trace::{
    sqlite_raw_evidence_reader::SqliteRawEvidenceReader,
    sqlite_raw_evidence_writer::SqliteRawEvidenceWriter,
};
use ody_project_system::codex_hook::BashAdmission;

fn actor(admission: &BashAdmission) -> OmissionActor {
    OmissionActor {
        session_id: admission.runtime_session_id().to_owned(),
        turn_id: admission.runtime_turn_id().to_owned(),
        tool_use_id: admission.tool_use_id().to_owned(),
    }
}

pub(crate) fn record(
    admission: &BashAdmission,
    input: Vec<u8>,
) -> CliResult<ProtectedMutationOutcome> {
    if admission.operation() != "RecordDelegationOmission" {
        return Err("omission report requires its actual protected admission".into());
    }
    let snapshot = open_read_only_evidence(
        admission.canonical_database_path().to_str().ok_or("canonical path is not UTF-8")?,
    )?
    .read_cycle_snapshot(admission.cycle_id())?;
    let head = snapshot.records().last().ok_or("omission report lacks a canonical head")?;
    if head.order().get() != admission.snapshot_head_order()
        || head.source().envelope_hash().to_string() != admission.snapshot_head_hash()
    {
        return Err("omission report admission has a stale canonical snapshot".into());
    }
    let event = review_context::prepare_omission(
        snapshot.records(),
        snapshot.state(),
        &actor(admission),
        &input,
        &captured_at(),
    )?;
    let path = admission.canonical_bootstrap_root().join(".xavi/development_trace.sqlite3");
    let appended =
        RawEvidenceWriteService::new(SqliteRawEvidenceWriter::open(path)?).record(&event)?;
    let (row, disposition, outcome) = match appended {
        RawEvidenceAppend::Appended(row) => {
            (row, "Appended", ProtectedMutationOutcome::FreshExecution)
        }
        RawEvidenceAppend::Replayed(row) => {
            (row, "Replayed", ProtectedMutationOutcome::ExactStoredReplay)
        }
    };
    println!(
        "{}",
        json!({"cycle_id":event.cycle_id,"event_id":event.event_id,"row_id":row,"disposition":disposition})
    );
    Ok(outcome)
}

pub(crate) fn replay_has_anchor(admission: &BashAdmission) -> CliResult<bool> {
    let evidence = open_read_only_evidence(
        admission.canonical_database_path().to_str().ok_or("canonical path is not UTF-8")?,
    )?;
    let records = evidence.read_cycle(admission.cycle_id())?;
    let reader = SqliteRawEvidenceReader::open_read_only(
        admission.canonical_bootstrap_root().join(".xavi/development_trace.sqlite3"),
    )?;
    let Some(row) = reader.show_cycle_event(
        admission.cycle_id(),
        &review_context::event_id(admission.cycle_id(), &actor(admission)),
    )?
    else {
        return Ok(false);
    };
    let verified = review_context::validate_omission(&records, &row)?;
    Ok(verified["provenance"]["head_order"].as_u64() == Some(admission.snapshot_head_order())
        && verified["provenance"]["head_hash"].as_str() == Some(admission.snapshot_head_hash())
        && row.content_hash.as_deref() == Some(admission.stdin().sha256()))
}

pub(super) fn context(args: &[String]) -> CliResult<()> {
    let args =
        args.iter().filter(|arg| arg.as_str() != "--delegated-review").cloned().collect::<Vec<_>>();
    let options = CliOptions::parse(&args)?;
    options.ensure_only(&["db", "cycle-id", "repo-root", "instruction-content", "known-return-sha256"])?;
    let reference_instructions = match options.value("instruction-content") {
        None | Some("inline") => false,
        Some("references") => true,
        Some(_) => return Err("instruction-content must be inline or references".into()),
    };
    let database = options.required_non_blank("db")?;
    let cycle = options.required_non_blank("cycle-id")?;
    let roots =
        crate::project_context::resolve_project_roots(options.required_non_blank("repo-root")?)?;
    require_exact_cycle_database(roots.bootstrap_root().as_path(), cycle, Path::new(database))?;
    let mut context = inspect(database, cycle, roots.bootstrap_root().as_path())?;
    if let Some(hash) = options.value("known-return-sha256") {
        reference_known_return(&mut context, hash)?;
    }
    if reference_instructions {
        reference_instruction_prompts(&mut context, roots.bootstrap_root().as_path())?;
        context["full_context_argv"] = json!([
            "cycle",
            "context",
            "--db",
            database,
            "--cycle-id",
            cycle,
            "--repo-root",
            roots.bootstrap_root().as_path(),
            "--delegated-review"
        ]);
        context["instruction_content"] = json!("references");
        context["review_instruction"] = json!(
            "Compare this result with the exact instructions already reviewed before dispatch. \
             If that content is unavailable, read full_context_argv before judgment. \
             Prompt references are not a substitute for content review."
        );
    }
    println!("{context}");
    Ok(())
}

/// Reuse only byte-identical content the caller already holds. A new or mismatched return
/// stays inline, with its original source identity and the complete review context.
pub(crate) fn reference_known_return(context: &mut Value, known_hash: &str) -> CliResult<()> {
    if known_hash.len() != 64 || !known_hash.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("known-return-sha256 must be a 64-hex digest".into());
    }
    let result = &mut context["latest_final_return"];
    let reference = result["exact_payload"].as_str().and_then(|payload| {
        let hash = Sha256Digest::of_payload(payload.as_bytes()).to_string();
        hash.eq_ignore_ascii_case(known_hash).then(|| json!({"sha256":hash,"byte_length":payload.len()}))
    });
    context["known_return_match"] = json!(reference.is_some());
    if let Some(reference) = reference {
        let result = context["latest_final_return"].as_object_mut().ok_or("return is not an object")?;
        result.remove("exact_payload");
        result.insert("reused_payload".to_owned(), reference);
    }
    Ok(())
}

pub(crate) fn reference_instruction_prompts(
    context: &mut Value,
    bootstrap_root: &Path,
) -> CliResult<()> {
    let instructions = context["instructions"]
        .as_array_mut()
        .ok_or("delegated instruction projection is absent")?;
    for instruction in instructions.iter_mut().filter(|item| item["kind"] == "InitialInstruction") {
        let prompt = instruction
            .as_object_mut()
            .and_then(|item| item.remove("exact_prompt"))
            .ok_or("initial instruction lacks its exact prompt")?;
        let prompt = prompt.as_str().ok_or("initial instruction prompt is not text")?;
        instruction["prompt_file"] = crate::delegated_prompt_file::reference(
            bootstrap_root,
            Sha256Digest::of_payload(prompt.as_bytes()),
            prompt.len(),
        );
        instruction["prompt_file"]["read_instruction"] = json!(
            "Reuse the initial instruction content already reviewed before dispatch. \
             If it is unavailable, restore it with full_context_argv before judgment."
        );
    }
    Ok(())
}

pub(crate) fn inspect(database: &str, cycle: &str, bootstrap_root: &Path) -> CliResult<Value> {
    let snapshot = open_read_only_evidence(database)?.read_cycle_snapshot(cycle)?;
    let records = snapshot.records();
    let mut context = review_context::inspect(records, snapshot.state())?;
    let selected = context["instructions"]
        .as_array()
        .ok_or("delegated instruction projection is absent")?
        .iter()
        .filter(|value| value["kind"] == "InitialInstruction")
        .filter_map(|v| v["record_id"].as_str())
        .collect::<Vec<_>>();
    let read = (|| -> CliResult<Value> {
        let rows = SqliteRawEvidenceReader::open_read_only(
            bootstrap_root.join(".xavi/development_trace.sqlite3"),
        )?
        .list_cycle(cycle)?;
        let mut entries = Vec::new();
        let mut errors = Vec::new();
        for row in rows.iter().filter(|row| row.kind_raw == review_context::OMISSION_KIND) {
            let selection =
                serde_json::from_str::<Value>(&row.metadata_json_raw).ok().and_then(|meta| {
                    meta["assignment"]["instruction"]["injection_record_id"]
                        .as_str()
                        .map(str::to_owned)
                });
            if selection.as_deref().is_some_and(|id| !selected.contains(&id)) {
                continue;
            }
            match review_context::validate_omission(records, row) {
                Ok(entry) => entries.push(entry),
                Err(error) => errors.push(
                    json!({"event_id":row.event_id,"row_id":row.row_id,"reason":error.to_string()}),
                ),
            }
        }
        Ok(
            json!({"status":if errors.is_empty(){"Available"}else{"Incomplete"},"entries":entries,"errors":errors}),
        )
    })();
    context["omission_reports"] =
        read.unwrap_or_else(|error| json!({"status":"Unavailable","reason":error.to_string()}));
    Ok(context)
}
