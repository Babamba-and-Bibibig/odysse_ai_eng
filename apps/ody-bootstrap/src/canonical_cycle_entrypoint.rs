//! Explicit-path CLI composition for advancing and inspecting one canonical cycle.

use std::error::Error;
use std::io::{self, Write};
use std::path::{Component, Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use ody_application::ports::canonical_evidence_store::{
    CanonicalCommitReceipt, CommitDisposition, StoredCanonicalSource,
};
use ody_application::ports::canonical_evidence_store::CanonicalEvidenceStore;
use ody_application::services::canonical_evidence_service::{
    CanonicalCycleSnapshot, CanonicalEvidenceService, CanonicalPrefixReadService,
};
use ody_application::services::close_lifecycle_service::{
    CloseLifecycleService, FinalCloseAppend,
};
use ody_application::services::control_boundary_service::{
    ControlBoundaryService, resolve_settled_control_suffix,
};
use ody_application::services::delegated_lifecycle_service::{
    DelegatedLifecycleService, DurableDelegatedLifecycleView, validate_delegated_identities_are_fresh,
};
use ody_application::services::next_operation_service::NextOperationService;
use ody_application::services::selective_verification;
use ody_application::services::stage_report_evidence_decoder::{
    ResolvedStage7CorrectionSourceV1, decode_stage_review_finding_set_v1,
    stage7_work_input_for_new_reservation,
};
use ody_domain::canonical_close::{
    CloseCheck, CloseCheckOutcome, FinalReportEvidence, FinalReportEvidenceInput,
    FinalReportOutcome, FinalReportPresentationRef, ReportArtifactEvidence, ReportCloseEvidence,
    ReportCloseEvidenceInput, Stage9CommittedReceiptV1, Stage9PermanentRejectionV1,
    Stage9PublicationBinding, Stage9PublicationOutcomeEvidenceV1, Stage9PublicationOutcomeV1,
    Stage10ReportAccessObservationV1,
};
use ody_domain::canonical_control::{PlanAuthorityLink, RecoveryAuthority, UserIngressKind};
use ody_domain::canonical_cycle::{
    CanonicalStage, CycleState, CycleStateView, JudgmentKind, NextDecision, WaitReason,
};
use ody_domain::canonical_delegation::{
    CompleteDelegatedInjection, DelegatedApprovalAuthority,
    DelegatedAttempt, DelegatedPlanAuthority, ReportInjectionContract,
    STORED_STAGE_CODE_CHANGE_SET_OUTPUT_CONTRACT, STAGE_REVIEW_FINDING_SET_OUTPUT_CONTRACT,
    STAGE8_CHECK_MATRIX_OUTPUT_CONTRACT, STAGE9_DEVELOPER_PRESENTATION_OUTPUT_CONTRACT,
    STAGE9_DEVELOPER_PRESENTATION_OUTPUT_CONTRACT_V2,
    STAGE9_DEVELOPER_PRESENTATION_OUTPUT_CONTRACT_V3,
    STAGE9_DEVELOPER_PRESENTATION_OUTPUT_CONTRACT_V4, Stage9ReporterContractVersion,
};
use ody_domain::canonical_evidence::{
    CanonicalRole, CanonicalSourceEnvelope, CanonicalSourceInput, CanonicalSourceKind, CycleStateFingerprint,
    PersistedCycleAction, ProvenanceRef, RuntimeProvenance, Sha256Digest,
};
use ody_domain::canonical_presentation::{PresentationAttemptOutcome, ReportPresentationEvidence};
use ody_domain::project_history::{CanonicalAnchorV1, Stage9ArtifactSetV1};
use ody_domain::project_report::ReportEvidenceReference;

use crate::codex_hook_entrypoint::stored_source_is_formal_turn;
use crate::next_operation_renderer::{RenderContext, render as render_next_operation};
use crate::operational_failure_entrypoint::RejectedOperation;
use crate::{CliOptions, is_codex_agent_name, json_string};

type CliResult<T> = Result<T, Box<dyn Error + Send + Sync>>;

mod delegation_recovery;
mod followup;
mod initial_review;
pub(crate) mod omission_report;
mod runtime_recovery;
mod stage_transition;
mod partial_report;
mod stage3_early_termination;
use delegation_recovery::delegation_recovery;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ProtectedMutationOutcome {
    FreshExecution,
    ExactStoredReplay,
}

impl ProtectedMutationOutcome {
    fn from_receipt(receipt: CanonicalCommitReceipt) -> Self {
        match receipt.disposition() {
            CommitDisposition::Appended => Self::FreshExecution,
            CommitDisposition::AlreadyPresent => Self::ExactStoredReplay,
        }
    }
}

/// Runs one read-only canonical-cycle inspection command.
pub(crate) fn run(args: &[String]) -> CliResult<()> {
    let Some(command) = args.first() else {
        return Err("missing cycle command".into());
    };
    match command.as_str() {
        "early-terminate" if !args.iter().any(|arg| arg == "--input-json") => stage3_early_termination::prepare(&args[1..]),
        "partial-report" if !args.iter().any(|arg| arg == "--input-json") => partial_report::prepare(&args[1..]),
        "transition" if !args.iter().any(|arg| arg == "--input-json") => stage_transition::prepare(&args[1..]),
        "status" => status(&args[1..]),
        "context" => {
            if args.iter().any(|arg| arg == "--delegated-review") {
                omission_report::context(&args[1..])
            } else {
                cached_inspect(&args[1..], "context")
            }
        }
        "failure-review" => crate::operational_failure_entrypoint::run(&args[1..]),
        "verify" => inspect(&args[1..], print_verification),
        "summary" => cached_inspect(&args[1..], "summary"),
        "prompt" => prompt(&args[1..]),
        "create"
        | "plan"
        | "judge"
        | "clarify"
        | "approve"
        | "correct"
        | "dispatch"
        | "followup-review"
        | "dispatch-review"
        | "omission-report"
        | "delegation-recovery"
        | "recovery"
        | "partial-report"
        | "early-terminate"
        | "transition"
        | "report-close"
        | "stage9-close"
        | "report-presentation"
        | "final-close" => {
            Err(format!("cycle mutation command {command:?} requires protected hook admission")
                .into())
        }
        _ => Err(format!("unsupported cycle command: {command:?}").into()),
    }
}

/// Reject known invalid submissions before consuming their protected execution authority.
pub(crate) fn validate_protected_input(args: &[String], input: &[u8]) -> CliResult<()> {
    prepare_protected_input(args, input, None).map(|_| ())
}

pub(crate) fn prepare_protected_input(
    args: &[String],
    input: &[u8],
    prepare_report: Option<&mut bool>,
) -> CliResult<Option<PreparedDispatch>> {
    if args.first().is_some_and(|command| command == "early-terminate") {
        stage3_early_termination::preflight(&args[1..], input)?;
    }
    if args.first().is_some_and(|command| command == "partial-report") {
        partial_report::preflight(&args[1..], input)?;
    }
    if args.first().is_some_and(|command| command == "transition") {
        stage_transition::preflight(&args[1..], input)?;
    } else if args.first().is_some_and(|command| command == "plan") {
        prepare_plan_append(&args[1..], input.to_vec())?;
    } else if args.first().is_some_and(|command| command == "approve" || command == "correct") {
        if !input.is_empty() {
            return Err("job cycle approval/correction requires empty stdin".into());
        }
        let decision = if args[0] == "approve" { PlanDecision::Approval } else { PlanDecision::Correction };
        prepare_plan_decision(&args[1..], decision)?;
    } else if args.first().is_some_and(|command| command == "dispatch-review") {
        // Share the execution decoder without consulting state or starting an effect.
        ody_application::services::delegated_lifecycle_service::initial_review::InitialReviewInput::decode(input)?;
    } else if args.first().is_some_and(|command| command == "recovery") {
        runtime_recovery::preflight(&args[1..], input)?;
    } else if args.first().is_some_and(|command| command == "dispatch") {
        let options = CliOptions::parse(&args[1..])?;
        let (dispatch_id, logical_agent_id) = dispatch_identity(&options)?;
        let records = open_read_only_evidence(options.required_non_blank("db")?)?
            .read_cycle(options.required_non_blank("cycle-id")?)?;
        let (state, order, _) = mutation_state(&records, options.required_non_blank("record-id")?)?;
        if records.get(order).is_none() {
            options.required_non_blank("purpose")?;
            validate_delegated_identities_are_fresh(
                DelegatedAttempt::from_active(state)?,
                dispatch_id,
                logical_agent_id,
                &records[..order],
            )?;
            if let Some(started) = prepare_report
                && state.attempt().is_some_and(|a| a.stage() == CanonicalStage::ReportClose)
            {
                *started = true;
                return Ok(Some(prepare_dispatch(&options, &records, || Ok(input.to_vec()))?));
            }
            if state.attempt().is_some_and(|a| a.stage() == CanonicalStage::Verification) {
                let text = std::str::from_utf8(input)?;
                let authority = ControlBoundaryService::recovery_authority_from_snapshot(&records[..order])?;
                let project = Path::new(authority.repository_root());
                crate::verification_entrypoint::diagnostics::dispatch_preparation(
                    project, options.required_non_blank("db")?, &records[..order], || {
                        let captured = ody_project_system::verification_inputs::prepare_request_for_attempt(
                            text, project, options.required_non_blank("cycle-id")?,
                            DelegatedAttempt::from_active(state)?.sequence().get(),
                        )?;
                        Ok(selective_verification::preflight(&captured, &records[..order])?)
                    })?;
            }
        }
    }
    Ok(None)
}

pub(crate) fn run_protected(
    args: &[String],
    exact_input: Vec<u8>,
) -> CliResult<ProtectedMutationOutcome> {
    let command = args.first().ok_or("missing protected cycle mutation command")?;
    let operation_args = &args[1..];
    stage_transition::reconcile_before_operation(operation_args)?;
    match command.as_str() {
        "transition" => stage_transition::submit(operation_args, exact_input),
        "partial-report" => partial_report::submit(operation_args, exact_input),
        "early-terminate" => stage3_early_termination::submit(operation_args, exact_input),
        "plan" => append_plan_with_input(operation_args, exact_input),
        "judge" => append_judgment_with_input(operation_args, exact_input),
        "clarify" => {
            require_empty_input(exact_input).and_then(|()| resume_clarification(operation_args))
        }
        "dispatch" => reserve_dispatch_with(operation_args, || Ok(exact_input)),
        "followup-review" => followup::review(operation_args, exact_input),
        "dispatch-review" => initial_review::review(operation_args, exact_input),
        "delegation-recovery" => delegation_recovery(operation_args, exact_input),
        "recovery" => runtime_recovery::submit(operation_args, exact_input),
        "final-close" => final_close_with_input(operation_args, exact_input),
        "approve" => {
            require_empty_input(exact_input).and_then(|()| append_approval(operation_args))
        }
        "correct" => {
            require_empty_input(exact_input).and_then(|()| append_correction(operation_args))
        }
        "report-close" => {
            require_empty_input(exact_input).and_then(|()| record_report_close(operation_args))
        }
        "stage9-close" => {
            require_empty_input(exact_input).and_then(|()| judge_stage9_close(operation_args))
        }
        "report-presentation" => require_empty_input(exact_input)
            .and_then(|()| record_report_presentation(operation_args)),
        "create" => Err("cycle creation requires a separate protected admission path".into()),
        _ => Err(format!("unsupported protected cycle mutation: {command:?}").into()),
    }
}

pub(crate) fn prepare_recovery_observation(args:&[String],input:&[u8],origin:&str,session:&str)->CliResult<Option<crate::codex_hook_entrypoint::PreparedRecoveryObservation>> {
    if args.first().is_none_or(|command|command!="recovery"){return Ok(None);}
    runtime_recovery::prepare_observation(&args[1..],input,origin,session)
}

pub(crate) fn run_prepared_recovery(args:&[String],input:Vec<u8>,prepared:&crate::codex_hook_entrypoint::PreparedRecoveryObservation)->CliResult<runtime_recovery::DeferredRecoveryOutput> {
    if args.first().is_none_or(|command|command!="recovery"){return Err("prepared recovery cannot run another command".into());}
    stage_transition::reconcile_before_operation(&args[1..])?;
    runtime_recovery::submit_prepared(&args[1..],input,prepared)
}

fn require_empty_input(input: Vec<u8>) -> CliResult<()> {
    if input.is_empty() {
        Ok(())
    } else {
        Err("protected non-payload cycle mutation received stdin bytes".into())
    }
}

fn status(args: &[String]) -> CliResult<()> {
    status_to(args, &mut io::stdout().lock())
}

pub(crate) fn status_to(args: &[String], writer: &mut impl Write) -> CliResult<()> {
    let options = CliOptions::parse(args)?;
    options.ensure_only(&["db", "cycle-id", "repo-root", "format", "known-work-input-sha256", "read-session", "read-boundary"])?;
    let actionable = match options.value("format") {
        None | Some("full") => false,
        Some("actionable") => true,
        Some(_) => return Err("cycle status format must be actionable or full".into()),
    };
    let known_work_input = options.value("known-work-input-sha256");
    if let Some(hash) = known_work_input {
        if !actionable || hash.len() != 64 || !hash.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return Err("known-work-input-sha256 requires actionable format and a 64-hex digest".into());
        }
    }
    let database = options.required_non_blank("db")?;
    let cycle_id = options.required_non_blank("cycle-id")?;
    let project_roots = if options.value("repo-root").is_some() {
        let roots = crate::project_context::resolve_project_roots(
            options.required_non_blank("repo-root")?,
        )?;
        require_exact_cycle_database(
            roots.bootstrap_root().as_path(),
            cycle_id,
            Path::new(database),
        )?;
        Some(roots)
    } else {
        None
    };
    let inferred_root = if project_roots.is_none() {
        inferred_status_bootstrap_root(Path::new(database), cycle_id)?
    } else {
        None
    };
    let repository_root = project_roots
        .as_ref()
        .map(|roots| roots.bootstrap_root().as_path())
        .or(inferred_root.as_deref())
        .map(|root| root.to_str().ok_or("repository root must be valid UTF-8"))
        .transpose()?;
    if let Some(root) = repository_root {
        if let Some((user_requested, detail)) = crate::project_report_entrypoint::terminal_control(Path::new(root), cycle_id)? {
            let output = serde_json::json!({"cycle_id":cycle_id,
                "terminal_control":true,"status":if user_requested { "interrupted" } else { "failed" },
                "detail":detail,"next_operation":{"kind":"terminated","new_execution_allowed":false},
                "canonical_completion":"not_implied","external_cancellation":"unconfirmed"});
            writeln!(writer, "{output}")?;
            return Ok(());
        }
    }
    let executable = canonical_executable()?;
    let context = RenderContext { executable: &executable, database, repository_root };
    // A pre-effect rejection changes the trace without advancing the canonical
    // head. Use the same indexed read for the cache version and the advice.
    let rejection = repository_root.and_then(|root| RejectedOperation::latest(Path::new(root), cycle_id));
    let reuse = (|| -> CliResult<Option<crate::read_reuse::Delivery>> {
        let (Some(root),Some(session),Some(boundary))=(repository_root,options.value("read-session"),options.value("read-boundary")) else {return Ok(None)};
        let head=ody_evidence_db::CanonicalEvidenceStoreFactory.open_read_only(database)?.read_head(cycle_id)?.ok_or("status has no head")?;
        let mut version=format!("{:?}:{}",head,crate::read_reuse::external_version(Path::new(root),cycle_id)?);
        if let Some(rejected) = &rejection {
            version.push_str(&format!(":failure-review-v1:{}:{executable}", rejected.id));
        }
        Ok(Some(crate::read_reuse::Delivery::prepare(Path::new(root),session,boundary,
            serde_json::json!({"kind":"cycle-status","cycle":cycle_id,"actionable":actionable,"known_work_input":known_work_input,"spawn_settings_version":1}),version)?))
    })().unwrap_or_else(|error|{eprintln!("Skipping Ody read reuse: {error}");None});
    if let Some(cache)=&reuse {
        match cache.replay(writer) {Ok(true)=>return Ok(()),Ok(false)=>{},Err(error)=>eprintln!("Skipping Ody read reuse: {error}")}
    }
    let snapshot = ody_evidence_db::CanonicalEvidenceStoreFactory.load_snapshot(database, cycle_id)?;
    if let Some(known_hash) = known_work_input {
        let mut output = Vec::new();
        let reusable = write_snapshot_status(&snapshot, cycle_id, context, actionable, reuse.as_ref(), rejection.as_ref(), &mut output)?;
        let mut value: serde_json::Value = serde_json::from_slice(&output)?;
        let prepared = &mut value["next_operation"]["prepared_instruction"];
        if prepared.is_object() {
            let reference = prepared["fields"]["stage_work_input"].as_str().and_then(|text| {
                let hash = Sha256Digest::of_payload(text.as_bytes()).to_string();
                hash.eq_ignore_ascii_case(known_hash).then(|| serde_json::json!({
                    "sha256": hash, "byte_length": text.len(),
                }))
            });
            prepared["known_work_input_match"] = reference.is_some().into();
            if let Some(reference) = reference {
                prepared["fields"].as_object_mut().ok_or("prepared fields are absent")?.remove("stage_work_input");
                prepared["reused_fields"] = serde_json::json!({"stage_work_input": reference});
            }
        }
        let output=format!("{value}\n");
        crate::read_reuse::deliver(reuse.as_ref().filter(|_| reusable), output.as_bytes(), writer)?;
        Ok(())
    } else {
        let mut output=Vec::new();
        let reusable = write_snapshot_status(&snapshot, cycle_id, context, actionable, reuse.as_ref(), rejection.as_ref(), &mut output)?;
        crate::read_reuse::deliver(reuse.as_ref().filter(|_| reusable), &output, writer)?;
        Ok(())
    }
}

fn inferred_status_bootstrap_root(database: &Path, cycle_id: &str) -> CliResult<Option<PathBuf>> {
    let canonical = std::fs::canonicalize(database)?;
    let Some(cycle_directory) = canonical.parent() else { return Ok(None) };
    let Some(cycles_directory) = cycle_directory.parent() else { return Ok(None) };
    let Some(ody_directory) = cycles_directory.parent() else { return Ok(None) };
    if canonical.file_name().and_then(|name| name.to_str()) != Some("canonical.sqlite3")
        || cycle_directory.file_name().and_then(|name| name.to_str()) != Some(cycle_id)
        || cycles_directory.file_name().and_then(|name| name.to_str()) != Some("cycles")
        || ody_directory.file_name().and_then(|name| name.to_str()) != Some(".xavi")
    {
        return Ok(None);
    }
    let root = ody_directory.parent().ok_or("canonical database has no Bootstrap root")?;
    require_exact_cycle_database(root, cycle_id, database)?;
    Ok(Some(root.to_path_buf()))
}

fn prompt(args: &[String]) -> CliResult<()> {
    let options = CliOptions::parse(args)?;
    options.ensure_only(&[
        "db",
        "cycle-id",
        "snapshot-head-order",
        "snapshot-head-hash",
        "dispatch-id",
        "injection-record-id",
        "prompt-sha256",
        "prompt-byte-length",
        "repo-root",
        "format",
    ])?;
    let include_fields = match options.value("format") {
        None | Some("reference") => false,
        Some("fields") => true,
        Some(_) => return Err("cycle prompt format must be reference or fields".into()),
    };
    let database = options.required_non_blank("db")?;
    let cycle_id = options.required_non_blank("cycle-id")?;
    let bootstrap_root = prompt_bootstrap_root(&options, database, cycle_id)?;
    let expected = PromptExpectation {
        snapshot_head_order: parse_u64(&options, "snapshot-head-order")?,
        snapshot_head_hash: options.required_non_blank("snapshot-head-hash")?.to_owned(),
        dispatch_id: options.required_non_blank("dispatch-id")?.to_owned(),
        injection_record_id: options.required_non_blank("injection-record-id")?.to_owned(),
        prompt_sha256: options.required_non_blank("prompt-sha256")?.to_owned(),
        prompt_byte_length: parse_usize(&options, "prompt-byte-length")?,
    };
    let snapshot = ody_evidence_db::CanonicalEvidenceStoreFactory.load_snapshot(database, cycle_id)?;
    write_snapshot_prompt(
        &snapshot,
        cycle_id,
        &expected,
        bootstrap_root.as_deref(),
        include_fields,
        &mut io::stdout().lock(),
    )
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct PromptExpectation {
    snapshot_head_order: u64,
    snapshot_head_hash: String,
    dispatch_id: String,
    injection_record_id: String,
    prompt_sha256: String,
    prompt_byte_length: usize,
}


fn write_snapshot_status(
    snapshot: &CanonicalCycleSnapshot,
    cycle_id: &str,
    context: RenderContext<'_>,
    actionable: bool,
    delivery: Option<&crate::read_reuse::Delivery>,
    rejection: Option<&RejectedOperation>,
    writer: &mut impl Write,
) -> CliResult<bool> {
    let contract = NextOperationService::project_snapshot(cycle_id, snapshot)?;
    let contract = if let Some(bootstrap_root) = context.repository_root {
        crate::codex_hook_entrypoint::constrain_next_operation_from_snapshot(
            contract,
            Path::new(bootstrap_root),
            snapshot, None,
        )?
    } else {
        contract
    };
    let review = rejection
        .filter(|rejected| rejected.is_current(snapshot, &contract))
        .zip(context.repository_root)
        .map(|(rejected, root)| rejected.guidance(Path::new(context.executable), Path::new(root)));
    let next_operation = if actionable {
        let mut value = crate::next_operation_renderer::actionable_value(&contract, context)?;
        if let Some(key) = delivery.and_then(|delivery| delivery.guidance_key(&value)) {
            value["guidance_sha256"] = key.into();
        }
        if let Some(preparation) = contract.preparation() {
            value["prepared_instruction"]["fields"] = prompt_fields(preparation.exact_prompt())?;
            value["prepared_instruction"]["review_instruction"] = serde_json::json!(
                "Review these canonical fields before dispatch-review. They come from this \
                 snapshot; a separate prompt lookup is unnecessary when this content is available. \
                 The delegated worker must still read its complete prompt file."
            );
            if let Some(reference) = value["prepared_instruction"]["material"]["prompt_file"].as_object_mut() {
                reference["read_instruction"] = serde_json::json!(
                    "For root review, use prepared_instruction.fields from this response. \
                     Keep this exact file reference for the delegated worker."
                );
            }
        }
        if let Some(review) = review {
            value["failure_review"] = review;
        }
        value.to_string()
    } else {
        let rendered = render_next_operation(&contract, context);
        if let Some(review) = review {
            let mut value: serde_json::Value = serde_json::from_str(&rendered)?;
            value["failure_review"] = review;
            value.to_string()
        } else {
            rendered
        }
    };
    writeln!(
        writer,
        "{{\"cycle_id\":{},\"row_count\":{},\"state\":{},\"next_operation\":{}}}",
        json_string(contract.cycle_id()),
        contract.snapshot_head_order(),
        json_string(&format!("{:?}", contract.current_state())),
        next_operation,
    )?;
    // A user can edit the model selection without changing the canonical cycle head.
    Ok(contract.launch().is_none())
}


fn write_snapshot_prompt(
    snapshot: &CanonicalCycleSnapshot,
    cycle_id: &str,
    expected: &PromptExpectation,
    bootstrap_root: Option<&Path>,
    include_fields: bool,
    writer: &mut impl Write,
) -> CliResult<()> {
    let contract = NextOperationService::project_snapshot(cycle_id, snapshot)?;
    let Some(launch) = contract.launch().or_else(|| contract.preparation()) else {
        return Err("stale next-operation contract".into());
    };
    if contract.snapshot_head_order() != expected.snapshot_head_order
        || contract.snapshot_head_hash().to_string() != expected.snapshot_head_hash
        || launch.dispatch_id() != expected.dispatch_id
        || launch.injection_record_id() != expected.injection_record_id
        || launch.prompt_hash().to_string() != expected.prompt_sha256
        || launch.prompt_byte_length() != expected.prompt_byte_length
    {
        return Err("stale next-operation contract".into());
    }
    if let Some(bootstrap_root) = bootstrap_root {
        crate::delegated_prompt_file::materialize(
            bootstrap_root,
            launch.exact_prompt(),
            launch.prompt_hash(),
        )?;
    }
    if bootstrap_root.is_some() || include_fields {
        let mut output = serde_json::json!({
            "dispatch_id": launch.dispatch_id(),
            "injection_record_id": launch.injection_record_id(),
            "logical_agent_id": launch.logical_agent_id(),
            "purpose": launch.purpose(),
        });
        if contract.launch().is_some() && let Some(stage) = contract.current_stage() {
            let (key, selection) = crate::next_operation_renderer::spawn_selection(
                bootstrap_root, stage.number());
            output[key] = selection;
        }
        if include_fields {
            output["prompt_sha256"] = launch.prompt_hash().to_string().into();
            output["prompt_byte_length"] = launch.prompt_byte_length().into();
            output["fields"] = prompt_fields(launch.exact_prompt())?;
        } else if let Some(root) = bootstrap_root {
            output["prompt_file"] = crate::delegated_prompt_file::reference(
                root,
                launch.prompt_hash(),
                launch.prompt_byte_length(),
            );
        }
        writeln!(writer, "{}", output,)?;
    } else {
        writer.write_all(launch.exact_prompt())?;
    }
    Ok(())
}

fn prompt_fields(exact_prompt: &[u8]) -> CliResult<serde_json::Value> {
    Ok(ody_domain::canonical_delegation::read_delegated_prompt_fields(exact_prompt)?
        .into_iter()
        .map(|(key, value)| (key.to_owned(), serde_json::Value::from(value)))
        .collect::<serde_json::Map<_, _>>()
        .into())
}

fn prompt_bootstrap_root(
    options: &CliOptions,
    database: &str,
    cycle_id: &str,
) -> CliResult<Option<std::path::PathBuf>> {
    let Some(root) = options.value("repo-root") else { return Ok(None) };
    let root = std::fs::canonicalize(root)?;
    root.to_str().ok_or("BootstrapRoot is not valid UTF-8")?;
    require_exact_cycle_database(&root, cycle_id, Path::new(database))?;
    Ok(Some(root))
}

fn canonical_executable() -> CliResult<String> {
    let executable = std::fs::canonicalize(std::env::current_exe()?)?;
    executable
        .into_os_string()
        .into_string()
        .map_err(|_| "current executable must be valid UTF-8".into())
}

fn parse_u64(options: &CliOptions, key: &str) -> CliResult<u64> {
    options
        .required_non_blank(key)?
        .parse()
        .map_err(|_| format!("--{key} must be an unsigned integer").into())
}

fn parse_usize(options: &CliOptions, key: &str) -> CliResult<usize> {
    options
        .required_non_blank(key)?
        .parse()
        .map_err(|_| format!("--{key} must be an unsigned integer").into())
}

fn cached_inspect(args: &[String], kind: &str) -> CliResult<()> {
    let options = CliOptions::parse(args)?;
    options.ensure_only(&["db", "cycle-id", "read-session", "read-boundary"])?;
    let database = options.required_non_blank("db")?;
    let cycle = options.required_non_blank("cycle-id")?;
    let root = inferred_status_bootstrap_root(Path::new(database), cycle)?;
    if let Some(root) = &root {
        if let Some((user, detail)) = crate::project_report_entrypoint::terminal_control(root, cycle)? {
            writeln!(io::stdout().lock(), "{}", serde_json::json!({"cycle_id":cycle,
                "terminal_control":true,"status":if user {"interrupted"} else {"failed"},
                "detail":detail,"new_execution_allowed":false}))?;
            return Ok(());
        }
    }
    let reuse = (|| -> CliResult<Option<crate::read_reuse::Delivery>> {
        let (Some(root), Some(session), Some(boundary)) = (&root, options.value("read-session"), options.value("read-boundary")) else { return Ok(None) };
        let head = ody_evidence_db::CanonicalEvidenceStoreFactory.open_read_only(database)?.read_head(cycle)?.ok_or("inspection head absent")?;
        Ok(Some(crate::read_reuse::Delivery::prepare(root, session, boundary,
            serde_json::json!({"kind":kind,"cycle":cycle}), format!("{:?}:{}",head,crate::read_reuse::external_version(root,cycle)?))?))
    })().unwrap_or_else(|error| {eprintln!("Ody read reuse skipped: {error}");None});
    if let Some(cache) = &reuse { match cache.replay(&mut io::stdout().lock()) {
        Ok(true) => return Ok(()), Ok(false) => {}, Err(error) => eprintln!("Ody read reuse skipped: {error}")
    }}
    let output = if kind == "summary" { crate::cycle_summary::read(Path::new(database),cycle)?.to_json() }
        else { context_json(database,cycle)? };
    let output = format!("{output}\n");
    crate::read_reuse::deliver(reuse.as_ref(), output.as_bytes(), &mut io::stdout().lock())?;
    Ok(())
}

fn inspect(args: &[String], operation: fn(&str, &str) -> CliResult<()>) -> CliResult<()> {
    let options = CliOptions::parse(args)?;
    options.ensure_only(&["db", "cycle-id"])?;
    operation(options.required_non_blank("db")?, options.required_non_blank("cycle-id")?)
}

fn resume_clarification(args: &[String]) -> CliResult<ProtectedMutationOutcome> {
    let options = CliOptions::parse(args)?;
    options.ensure_only(&["db", "cycle-id", "record-id", "candidate-sha256"])?;
    let database = options.required_non_blank("db")?;
    let cycle_id = options.required_non_blank("cycle-id")?;
    let source = crate::codex_hook_entrypoint::clarification::selected_source(
        Path::new(database),
        cycle_id,
        options.required_non_blank("record-id")?,
        options.required_non_blank("candidate-sha256")?,
    )?;
    let result = open_control(database)?.resume_clarification(cycle_id, source)?;
    let receipt = result.receipt();
    print_receipt(cycle_id, receipt);
    Ok(ProtectedMutationOutcome::from_receipt(receipt))
}

fn append_plan_with_input(
    args: &[String],
    raw_plan: Vec<u8>,
) -> CliResult<ProtectedMutationOutcome> {
    let (database, cycle_id, source) = prepare_plan_append(args, raw_plan)?;
    let receipt = open_control(&database)?.append_plan(&cycle_id, &source)?;
    print_receipt(&cycle_id, receipt);
    Ok(ProtectedMutationOutcome::from_receipt(receipt))
}

/// Uses the same read-only preparation before execution and immediately before the append.
fn prepare_plan_append(
    args: &[String],
    raw_plan: Vec<u8>,
) -> CliResult<(String, String, CanonicalSourceEnvelope)> {
    let options = CliOptions::parse(args)?;
    options.ensure_only(&[
        "db",
        "cycle-id",
        "record-id",
        "revision",
        "plan-sha256",
        "plan-byte-length",
    ])?;
    let database = options.required_non_blank("db")?;
    let cycle_id = options.required_non_blank("cycle-id")?;
    let record_id = options.required_non_blank("record-id")?;
    let revision = options.required_non_blank("revision")?;
    let expected_plan_sha256 = options.required_non_blank("plan-sha256")?;
    let expected_plan_byte_length = parse_usize(&options, "plan-byte-length")?;
    let plan = validate_exact_plan_input(
        raw_plan,
        expected_plan_sha256,
        expected_plan_byte_length,
        revision,
    )?;

    let evidence = open_read_only_evidence(database)?;
    let records = evidence.read_cycle(cycle_id)?;
    let (state, order, captured_at) = mutation_state(&records, record_id)?;
    if !matches!(
        state.attempt(),
        Some(attempt) if attempt.stage() == CanonicalStage::OrchestraPlan
    ) {
        return Err("job cycle plan requires active Stage 2".into());
    }
    let existing = records.get(order).filter(|record| record.source().record_id() == record_id);
    let payload = plan.encode();
    let source = if let Some(existing) = existing {
        nondelegated_replay_source(
            existing,
            record_id,
            cycle_id,
            CanonicalStage::OrchestraPlan,
            CanonicalRole::Orchestra,
            CanonicalSourceKind::OrchestraPlan,
            payload,
        )?
    } else {
        let previous = nondelegated_mutation_subject(&records, order)?;
        let authority = ControlBoundaryService::recovery_authority_from_snapshot(&records)?;
        let turn_id = durable_root_turn(&records[..order], &authority)?;
        source(
            record_id,
            cycle_id,
            CanonicalStage::OrchestraPlan,
            CanonicalRole::Orchestra,
            CanonicalSourceKind::OrchestraPlan,
            captured_at,
            root_provenance(&authority, turn_id)?,
            vec![previous.source().record_id().to_owned()],
            payload,
        )?
    };
    ControlBoundaryService::validate_plan_from_snapshot(cycle_id, &source, &records)?;
    Ok((database.to_owned(), cycle_id.to_owned(), source))
}

#[allow(clippy::too_many_lines)]
fn append_judgment_with_input(
    args: &[String],
    mut payload: Vec<u8>,
) -> CliResult<ProtectedMutationOutcome> {
    let options = CliOptions::parse(args)?;
    options.ensure_only(&["db", "cycle-id", "record-id", "kind", "rationale", "source-record-id"])?;
    let database = options.required_non_blank("db")?;
    let cycle_id = options.required_non_blank("cycle-id")?;
    let record_id = options.required_non_blank("record-id")?;
    let rationale = options.required_non_blank("rationale")?;
    let stored_source_id = optional_value(&options, "source-record-id")?;
    if stored_source_id.is_some() && !payload.is_empty() {
        return Err("stored-source judgment requires exact empty stdin".into());
    }
    if stored_source_id.is_none() && payload.is_empty() {
        return Err("cycle judgment stdin must contain exact source bytes".into());
    }

    let evidence = open_evidence(database)?;
    let records = evidence.read_cycle(cycle_id)?;
    let (state, order, captured_at) = mutation_state(&records, record_id)?;
    let active_stage = state.attempt().ok_or("cycle judgment requires an active stage")?.stage();
    let (kind, next) = judgment(options.required_non_blank("kind")?, active_stage)?;
    let delegated_judgment =
        matches!(state.view(), CycleStateView::Active(_)) && is_delegated_stage(active_stage);
    if let Some(source_id) = stored_source_id.filter(|_| !delegated_judgment) {
        let plan = nondelegated_mutation_subject(&records, order)?;
        let current_state = CycleStateFingerprint::of(state);
        if active_stage != CanonicalStage::OrchestraPlan
            || plan.source().record_id() != source_id
            || plan.source().stage() != CanonicalStage::OrchestraPlan
            || plan.source().role() != CanonicalRole::Orchestra
            || plan.source().kind() != CanonicalSourceKind::OrchestraPlan
            || plan.action().is_some()
            || plan.before_state() != current_state
            || plan.after_state() != current_state
        {
            return Err("judgment source differs from the current Stage 2 plan".into());
        }
        payload = DelegatedPlanAuthority::decode(plan.source().payload())?
            .orchestra_plan().as_bytes().to_vec();
    }
    let delegated_result_context = if delegated_judgment {
        match DelegatedLifecycleService::project_snapshot(&records[..order], state)? {
            DurableDelegatedLifecycleView::ResultReceivedUnjudged(result) => {
                if let Some(source_id) = stored_source_id {
                    if source_id != result.return_record_id() {
                        return Err("judgment source differs from the current unjudged return".into());
                    }
                    payload = result.exact_payload().to_vec();
                }
                if result.stage9_reporter_contract_version()
                    .is_some_and(Stage9ReporterContractVersion::uses_compact_entries)
                    && kind == JudgmentKind::AcceptedForCloseOperations
                    && next == NextDecision::ContinueReportClose
                {
                    let bootstrap_root = Path::new(database)
                        .ancestors()
                        .nth(4)
                        .ok_or("Stage 9 acceptance requires a Bootstrap-owned cycle database")?;
                    require_exact_cycle_database(bootstrap_root, cycle_id, Path::new(database))?;
                    ody_report_runtime::project_cycle_catalog_reader::ProjectCycleCatalogReader::open(bootstrap_root)?.with_terminal_control_reader(crate::project_report_entrypoint::terminal_control)
                        .with_evidence_payload_filter(ody_project_system::codex_return_source::filtered_evidence_payload)
                        .validate_stage9_reporter_result(&result)?;
                }
                Some((
                    result.return_record_id().to_owned(),
                    result
                        .bound()
                        .reservation()
                        .injection()
                        .expected_runtime_session_id()
                        .to_owned(),
                    result.bound().reservation().injection().expected_runtime_turn_id().to_owned(),
                    result.bound().reservation().injection_record_id().to_owned(),
                ))
            }
            _ if stored_source_id.is_some() => {
                return Err("stored-source judgment requires a current unjudged delegated return".into());
            }
            _ => None,
        }
    } else {
        None
    };
    let existing = records.get(order).filter(|record| record.source().record_id() == record_id);
    let previous = if !delegated_judgment && existing.is_some() {
        None
    } else if delegated_judgment {
        Some(judgment_subject_record(
            &records,
            order,
            delegated_result_context.as_ref().map(|(record_id, _, _, _)| record_id.as_str()),
        )?)
    } else {
        Some(nondelegated_mutation_subject(&records, order)?)
    };
    if previous.is_some_and(|previous| {
        matches!(
            previous.action(),
            Some(PersistedCycleAction::WaitResume(resume))
                if resume.reason() == WaitReason::UserApproval
        )
    }) {
        let previous = previous.expect("checked as present");
        let exact_plan_decision = match kind {
            JudgmentKind::Approved => previous.source().kind() == CanonicalSourceKind::UserApproval,
            JudgmentKind::CorrectionRequiresStage2 => {
                previous.source().kind() == CanonicalSourceKind::UserBoundary
            }
            _ => true,
        };
        if !exact_plan_decision {
            return Err("cycle judgment does not match the exact plan decision source".into());
        }
    }
    let (authority, turn_id) = if !delegated_judgment && existing.is_some() {
        (None, None)
    } else {
        let authority = open_control(database)?.recovery_authority(cycle_id)?;
        let turn_id = durable_root_turn(&records[..order], &authority)?.to_owned();
        (Some(authority), Some(turn_id))
    };
    let mut related_source_record_ids = existing.filter(|_| !delegated_judgment).map_or_else(
        || {
            vec![
                previous
                    .expect("new or delegated judgment has a semantic subject")
                    .source()
                    .record_id()
                    .to_owned(),
            ]
        },
        |existing| existing.source().related_source_record_ids().to_vec(),
    );
    if let Some((_, expected_session, expected_turn, injection_record_id)) =
        delegated_result_context.as_ref()
    {
        let authority = authority.as_ref().ok_or("delegated judgment lacks runtime authority")?;
        let turn_id = turn_id.as_deref().ok_or("delegated judgment lacks a root turn")?;
        if expected_session != authority.runtime_session_id() || expected_turn != turn_id {
            let injection_position = records[..order]
                .iter()
                .position(|record| record.source().record_id() == injection_record_id)
                .ok_or("new-formal-root result adoption cannot find its exact injection")?;
            let adoption = (injection_position + 1..order)
                .rev()
                .find(|position| {
                    let record = &records[*position];
                    record.source().stage() == active_stage
                        && stored_source_is_formal_turn(&records, *position)
                        && record.source().runtime().runtime_session_ref().value()
                            == Some(authority.runtime_session_id())
                        && record.source().runtime().runtime_turn_ref().value() == Some(turn_id)
                })
                .map(|position| &records[position])
                .ok_or(
                    "new-formal-root result judgment requires an exact formal adoption boundary",
                )?;
            related_source_record_ids.push(adoption.source().record_id().to_owned());
        }
    }
    let source = if let Some(existing) = existing.filter(|_| !delegated_judgment) {
        nondelegated_replay_source(
            existing,
            record_id,
            cycle_id,
            active_stage,
            CanonicalRole::Orchestra,
            CanonicalSourceKind::OrchestraJudgment,
            payload,
        )?
    } else {
        let runtime = if !delegated_judgment {
            root_provenance(
                authority.as_ref().ok_or("cycle judgment lacks runtime authority")?,
                turn_id.as_deref().ok_or("cycle judgment lacks a root turn")?,
            )?
        } else {
            root_provenance(
                authority.as_ref().ok_or("delegated judgment lacks runtime authority")?,
                turn_id.as_deref().ok_or("delegated judgment lacks a root turn")?,
            )?
        };
        source(
            record_id,
            cycle_id,
            active_stage,
            CanonicalRole::Orchestra,
            CanonicalSourceKind::OrchestraJudgment,
            captured_at,
            runtime,
            related_source_record_ids,
            payload,
        )?
    };
    let appended = if delegated_judgment {
        open_delegated(database)?.judge_result(
            state,
            order as u64,
            source,
            kind,
            rationale,
            next,
        )?
    } else {
        open_control(database)?
            .append_nondelegated_judgment(cycle_id, source, kind, rationale, next)?
    };
    let receipt = appended.receipt();
    print_receipt(cycle_id, receipt);
    Ok(ProtectedMutationOutcome::from_receipt(receipt))
}

pub(crate) fn judgment_subject_record<'a>(
    records: &'a [StoredCanonicalSource],
    order: usize,
    delegated_result_record_id: Option<&str>,
) -> CliResult<&'a StoredCanonicalSource> {
    if let Some(result_record_id) = delegated_result_record_id {
        return records[..order]
            .iter()
            .find(|record| record.source().record_id() == result_record_id)
            .ok_or_else(|| {
                "cycle judgment cannot find the exact unjudged delegated return".into()
            });
    }
    records
        .get(order.wrapping_sub(1))
        .ok_or_else(|| "cycle judgment requires one source to judge".into())
}

fn nondelegated_mutation_subject<'a>(
    records: &'a [StoredCanonicalSource],
    order: usize,
) -> CliResult<&'a StoredCanonicalSource> {
    Ok(resolve_settled_control_suffix(&records[..order])?.semantic_subject())
}

#[allow(clippy::too_many_arguments)]
fn nondelegated_replay_source(
    existing: &StoredCanonicalSource,
    record_id: &str,
    cycle_id: &str,
    stage: CanonicalStage,
    role: CanonicalRole,
    kind: CanonicalSourceKind,
    payload: Vec<u8>,
) -> CliResult<CanonicalSourceEnvelope> {
    Ok(CanonicalSourceEnvelope::new(
        CanonicalSourceInput {
            record_id: record_id.to_owned(),
            cycle_id: cycle_id.to_owned(),
            source_ref: existing.source().source_ref().to_owned(),
            stage,
            role,
            kind,
            captured_at: existing.source().captured_at().to_owned(),
            runtime: existing.source().runtime().clone(),
            related_source_record_ids: existing.source().related_source_record_ids().to_vec(),
        },
        payload,
    )?)
}

#[derive(Clone, Copy)]
enum PlanDecision {
    Approval,
    Correction,
}

fn append_approval(args: &[String]) -> CliResult<ProtectedMutationOutcome> {
    append_plan_decision(args, PlanDecision::Approval)
}

fn append_correction(args: &[String]) -> CliResult<ProtectedMutationOutcome> {
    append_plan_decision(args, PlanDecision::Correction)
}

fn append_plan_decision(
    args: &[String],
    decision: PlanDecision,
) -> CliResult<ProtectedMutationOutcome> {
    let (database, cycle_id, source, link) = prepare_plan_decision(args, decision)?;
    let control = open_control(&database)?;
    let appended = match decision {
        PlanDecision::Approval => control.resume_approval(&cycle_id, source, &link)?,
        PlanDecision::Correction => control.resume_correction(&cycle_id, source, &link)?,
    };
    let receipt = appended.receipt();
    print_receipt(&cycle_id, receipt);
    Ok(ProtectedMutationOutcome::from_receipt(receipt))
}

/// Same read-only preparation at preflight and immediately before the service append.
fn prepare_plan_decision(
    args: &[String],
    decision: PlanDecision,
) -> CliResult<(String, String, CanonicalSourceEnvelope, PlanAuthorityLink)> {
    let options = CliOptions::parse(args)?;
    options.ensure_only(&["db", "cycle-id", "record-id", "revision", "approved-scope"])?;
    let database = options.required_non_blank("db")?;
    let cycle_id = options.required_non_blank("cycle-id")?;
    let record_id = options.required_non_blank("record-id")?;
    let revision = options.required_non_blank("revision")?;
    let approved_scope = options.required_non_blank("approved-scope")?;
    let kind = match decision {
        PlanDecision::Approval => CanonicalSourceKind::UserApproval,
        PlanDecision::Correction => CanonicalSourceKind::UserBoundary,
    };
    let records = open_read_only_evidence(database)?.read_cycle(cycle_id)?;
    let (_, order, _) = mutation_state(&records, record_id)?;
    let prefix = &records[..order];
    let source = if let Some(existing) = records.get(order) {
        nondelegated_replay_source(existing, record_id, cycle_id,
            CanonicalStage::UserApproval, CanonicalRole::User, kind,
            existing.source().payload().to_vec())?
    } else {
        let pending = resolve_settled_control_suffix(prefix)?.semantic_subject();
        if pending.action().is_some()
            || pending.source().stage() != CanonicalStage::UserApproval
            || pending.source().role() != CanonicalRole::User
            || pending.source().kind() != CanonicalSourceKind::UserBoundary
        {
            return Err("job cycle approval requires an actual pending user prompt".into());
        }
        let [wait_id, plan_id] = pending.source().related_source_record_ids() else {
            return Err("pending user prompt must identify its wait judgment and plan".into());
        };
        source(record_id, cycle_id, CanonicalStage::UserApproval, CanonicalRole::User, kind,
            pending.source().captured_at().to_owned(), pending.source().runtime().clone(),
            vec![wait_id.clone(), plan_id.clone(), pending.source().record_id().to_owned()],
            pending.source().payload().to_vec())?
    };
    let plan_id = source.related_source_record_ids().get(1)
        .ok_or("job cycle approval requires its durable orchestra plan")?;
    let link = PlanAuthorityLink::new(plan_id, revision, approved_scope)?;
    let ingress = match decision {
        PlanDecision::Approval => UserIngressKind::Approval,
        PlanDecision::Correction => UserIngressKind::Correction,
    };
    ControlBoundaryService::validate_plan_decision_from_snapshot(cycle_id, &source, ingress, &link, &records)?;
    Ok((database.to_owned(), cycle_id.to_owned(), source, link))
}


#[allow(clippy::too_many_lines)]
fn reserve_dispatch_with(
    args: &[String],
    read_work_input: impl FnOnce() -> CliResult<Vec<u8>>,
) -> CliResult<ProtectedMutationOutcome> {
    let options = CliOptions::parse(args)?;
    let records = open_read_only_evidence(options.required_non_blank("db")?)?
        .read_cycle(options.required_non_blank("cycle-id")?)?;
    prepare_dispatch(&options, &records, read_work_input)?.commit()
}

pub(crate) struct PreparedDispatch {
    database: String,
    root: Option<std::path::PathBuf>,
    state: CycleState,
    order: u64,
    source: CanonicalSourceEnvelope,
    injection: CompleteDelegatedInjection,
    reporter: Option<(crate::project_report_entrypoint::ReporterDispatchInput, CanonicalAnchorV1)>,
}

impl PreparedDispatch {
    pub(crate) fn validate_before_effect(&self) -> CliResult<()> {
        let (report, expected) = self.reporter.as_ref().ok_or("missing prepared report")?;
        if expected.cycle_order() != self.order
            || expected.after_state_hash() != ody_domain::canonical_evidence::CycleStateFingerprint::of(self.state).digest()
        {
            return Err("prepared report differs from its canonical anchor".into());
        }
        validate_report_head(Path::new(&self.database), self.source.cycle_id(), expected)?;
        report.check_history(self.root.as_deref().ok_or("report root missing")?, false)?;
        Ok(())
    }

    pub(crate) fn commit(self) -> CliResult<ProtectedMutationOutcome> {
        let result = self.reserve()?;
        result.emit(&mut io::stdout().lock())?;
        Ok(result.outcome())
    }

    pub(crate) fn reserve(self) -> CliResult<CommittedDispatch> {
        if let Some((report, _)) = &self.reporter {
            if report.needs_reconciliation() {
                stage_transition::reconcile_before_operation(&[
                    "--db".into(),
                    self.database.clone(),
                    "--cycle-id".into(),
                    self.source.cycle_id().into(),
                ])?;
                report.check_history(self.root.as_deref().ok_or("missing report root")?, true)?;
            }
            report.file.publish()?;
        }
        let appended = open_delegated(&self.database)?.reserve_dispatch(
            self.state,
            self.order,
            self.source,
            self.injection,
        )?;
        Ok(CommittedDispatch { appended, root: self.root })
    }
}

fn validate_report_head(database: &Path, cycle: &str, expected: &CanonicalAnchorV1) -> CliResult<()> {
    let (records, digests) =
        ody_evidence_db::CanonicalEvidenceStoreFactory.load_report_cycle(database, cycle)?;
    let head = records.last().ok_or("report dispatch head missing")?;
    if head.order().get() != expected.cycle_order()
        || head.source().record_id() != expected.record_id()
        || head.after_state().digest() != expected.after_state_hash()
        || head.source().envelope_hash() != expected.envelope_hash()
    {
        return Err("report dispatch head changed after preparation".into());
    }
    if digests.last() != Some(&expected.prefix_digest()) {
        return Err("report dispatch canonical prefix changed".into());
    }
    Ok(())
}

/// The canonical receipt exists even if the caller disconnects before receiving its prompt.
pub(crate) struct CommittedDispatch {
    appended: ody_application::services::delegated_lifecycle_service::DispatchReservationAppend,
    root: Option<std::path::PathBuf>,
}

impl CommittedDispatch {
    pub(crate) fn outcome(&self) -> ProtectedMutationOutcome {
        ProtectedMutationOutcome::from_receipt(self.appended.receipt())
    }

    pub(crate) fn emit(&self, writer: &mut impl Write) -> CliResult<()> {
        let injection = self.appended.reservation().injection();
        write_dispatch_reservation(injection.cycle_id(), injection, &self.appended.receipt(), self.root.as_deref(), writer)?;
        writer.flush()?;
        Ok(())
    }
}

fn report_contract_version(
    basis: &StoredCanonicalSource,
    prefix: &[StoredCanonicalSource],
) -> Stage9ReporterContractVersion {
    if ody_application::services::partial_report::is_record(basis) {
        Stage9ReporterContractVersion::V11
    } else if matches!(basis.action(), Some(PersistedCycleAction::Judgment(action))
            if action.kind() == JudgmentKind::AcceptedIncompleteForReport)
    {
        Stage9ReporterContractVersion::V10
    } else if prefix.iter().any(ody_application::services::stage_transition::is_record) {
        Stage9ReporterContractVersion::V9
    } else {
        Stage9ReporterContractVersion::V8
    }
}

fn dispatch_identity(options: &CliOptions) -> CliResult<(&str, &str)> {
    options.ensure_only(&[
        "db",
        "cycle-id",
        "record-id",
        "dispatch-id",
        "logical-agent-id",
        "purpose",
        "repo-root",
    ])?;
    let dispatch_id = options.required_non_blank("dispatch-id")?;
    let logical_agent_id = options.required_non_blank("logical-agent-id")?;
    if !is_codex_agent_name(logical_agent_id) {
        return Err(
            "--logical-agent-id must use only lowercase letters, digits, and underscores".into()
        );
    }
    Ok((dispatch_id, logical_agent_id))
}

fn prepare_dispatch(
    options: &CliOptions,
    records: &[StoredCanonicalSource],
    read_work_input: impl FnOnce() -> CliResult<Vec<u8>>,
) -> CliResult<PreparedDispatch> {
    let (dispatch_id, logical_agent_id) = dispatch_identity(options)?;
    let database = options.required_non_blank("db")?;
    let cycle_id = options.required_non_blank("cycle-id")?;
    let bootstrap_root = prompt_bootstrap_root(options, database, cycle_id)?;
    let record_id = options.required_non_blank("record-id")?;
    let (state, order, captured_at) = mutation_state(records, record_id)?;
    let prefix = &records[..order];
    let attempt = DelegatedAttempt::from_active(state)?;
    if let Some(stored) = records.get(order) {
        let injection = stored_dispatch_injection(stored.source())?;
        if options.value("purpose").is_some_and(|purpose| purpose != injection.purpose()) {
            return Err("--purpose differs from the stored dispatch purpose".into());
        }
        return Ok(PreparedDispatch {
            database: database.into(),
            root: bootstrap_root,
            state,
            order: order as u64,
            source: stored.source().clone(),
            injection,
            reporter: None,
        });
    }
    let purpose = options.required_non_blank("purpose")?;
    let authority = ControlBoundaryService::recovery_authority_from_snapshot(prefix)?;
    let turn_id = durable_root_turn(prefix, &authority)?;
    let partial_basis = if attempt.stage() == CanonicalStage::ReportClose {
        let basis = ody_application::services::stage_transition::report_verification_basis(prefix)?;
        if ody_application::services::partial_report::is_record(basis) {
            Some((basis, ody_application::services::partial_report::decode(basis.source())?))
        } else { None }
    } else { None };
    let injection_authority = if let Some((basis, data)) = &partial_basis {
        ody_domain::canonical_delegation::DelegatedInjectionAuthority::ReportOnly {
            report_entry_record_id: basis.source().record_id().into(), intake_record_id: data.intake.record_id.clone(),
            approved: ody_application::services::partial_report::approved_authority(data, prefix)?,
        }
    } else {
        let plan_record = prefix.iter().rev().find(|r| r.source().kind() == CanonicalSourceKind::OrchestraPlan)
            .ok_or("job cycle dispatch requires a durable orchestra plan")?;
        let plan = DelegatedPlanAuthority::decode(plan_record.source().payload())?;
        let approval_record = prefix.iter().rev().find(|r| r.source().kind() == CanonicalSourceKind::UserApproval)
            .ok_or("job cycle dispatch requires durable user approval")?;
        let approval = approval_authority(approval_record)?;
        ody_domain::canonical_delegation::DelegatedInjectionAuthority::Approved(
            ody_domain::canonical_delegation::ApprovedDelegationAuthority {
                approved_scope: approval.approved_scope().into(), approval_evidence_record_id: approval_record.source().record_id().into(),
                orchestra_plan: plan.orchestra_plan().into(), orchestra_plan_revision: plan.orchestra_plan_revision().into(),
                orchestra_plan_record_id: plan_record.source().record_id().into(),
            })
    };
    let previous = prefix
        .iter()
        .rev()
        .find(|record| matches!(record.action(), Some(PersistedCycleAction::Judgment(_))))
        .ok_or("job cycle dispatch requires a previous judgment")?;
    let Some(PersistedCycleAction::Judgment(previous_action)) = previous.action() else {
        return Err("job cycle dispatch requires a durable previous judgment".into());
    };
    let reporter_basis = (attempt.stage() == CanonicalStage::ReportClose)
        .then(|| ody_application::services::stage_transition::report_verification_basis(prefix))
        .transpose()?;
    let reporter_contract_version =
        reporter_basis.map(|basis| report_contract_version(basis, prefix));
    let mut reporter = None;
    let caller_stage_work_input = if attempt.stage() == CanonicalStage::ReportClose {
        let project_roots = crate::project_context::resolve_project_roots(
            options.required_non_blank("repo-root")?,
        )?;
        let bootstrap_root = project_roots.bootstrap_root().as_path();
        let project_root = project_roots.project_root().as_path();
        require_exact_cycle_database(bootstrap_root, cycle_id, Path::new(database))?;
        let project_text = project_root.to_str().ok_or("report project root is not valid UTF-8")?;
        if authority.repository_root() != project_text {
            return Err("report repository root differs from durable job cycle authority".into());
        }
        let stage8_cutoff_record = reporter_basis.ok_or("Stage 9 reporter dispatch lacks its selected reporting basis")?;
        let stage8_cutoff = stored_anchor(database, cycle_id, stage8_cutoff_record)?;
        let selected_version = reporter_contract_version
            .ok_or("Stage 9 reporter dispatch lacks its selected contract version")?;
        let report = crate::project_report_entrypoint::plan_reporter_dispatch(
            bootstrap_root,
            project_root,
            cycle_id,
            attempt.sequence(),
            &stage8_cutoff,
            selected_version,
        )?;
        let handoff = &report.file.handoff;
        let expected_format = stage9_reporter_declaration(selected_version).0;
        if handoff.reporter_contract_version() != selected_version
            || handoff.format_identifier() != expected_format
        {
            return Err(
                "Stage 9 reporter handoff differs from the selected contract version".into()
            );
        }
        let stage_work_input = handoff.stage_work_input().to_owned();
        let head = prefix.last().ok_or("missing report dispatch head")?;
        let anchor = if head.order() == stage8_cutoff_record.order() {
            stage8_cutoff
        } else {
            stored_anchor(database, cycle_id, head)?
        };
        reporter = Some((report, anchor));
        stage_work_input
    } else {
        let stage_work_input = String::from_utf8(read_work_input()?)
            .map_err(|_| "job cycle dispatch stdin must be exact UTF-8 work input")?;
        if stage_work_input.trim().is_empty() {
            return Err("job cycle dispatch stdin must not be blank".into());
        }
        stage_work_input
    };
    let stage_work_input = if attempt.stage() == CanonicalStage::Correction {
        if let Some(original) =
            ody_application::services::delegation_recovery_service::recovery_injection_for_retry(
                prefix, previous,
            )?
        {
            ody_application::services::delegation_recovery_service::preserved_stage7_work_input(
                &original,
            )?
            .to_owned()
        } else {
            let correction_source =
                resolved_stage7_correction_source(prefix, previous, previous_action.next())?;
            stage7_work_input_for_new_reservation(&caller_stage_work_input, &correction_source)?
        }
    } else if attempt.stage() == CanonicalStage::Verification {
        let project = Path::new(authority.repository_root());
        crate::verification_entrypoint::diagnostics::dispatch_preparation(project, database, prefix, || {
            let captured = ody_project_system::verification_inputs::prepare_request_for_attempt(
                &caller_stage_work_input, project, cycle_id, attempt.sequence().get(),
            )?;
            Ok(selective_verification::prepare(&captured, prefix, attempt,
                authority.runtime_session_id(), &turn_id)?)
        })?
    } else {
        caller_stage_work_input.clone()
    };
    let verification_files = if attempt.stage() == CanonicalStage::Verification {
        ody_application::services::control_boundary_service::verification_evidence_files(
            &stage_work_input,
            cycle_id,
            attempt.sequence().get(),
        )?
    } else { Vec::new() };
    let report_contract = if attempt.stage() == CanonicalStage::ReportClose {
        ReportInjectionContract::required(
            "accepted-stage8-canonical-prefix",
            "no-code-change",
            "explicit-unavailable",
            "structured-data-only",
            "not-applicable",
        )
    } else {
        ReportInjectionContract::NotApplicable
    };
    let work_information = if attempt.stage() == CanonicalStage::ReportClose {
        reporter
            .as_ref()
            .map(|(report, _)| &report.file.handoff)
            .ok_or("Stage 9 reporter dispatch lacks its frozen handoff")?
            .format_identifier()
            .to_owned()
    } else if attempt.stage() == CanonicalStage::Correction {
        caller_stage_work_input
    } else {
        stage_work_input.clone()
    };
    let (expected_output, cautions, key_information, success_criteria, stop_criteria) =
        delegated_execution_contract(attempt.stage(), reporter_contract_version)?;
    let independent_checks = attempt.stage() == CanonicalStage::Verification
        && serde_json::from_str::<serde_json::Value>(&stage_work_input).ok()
        .is_some_and(|v| v["managed"]["definition"]["version"] == 3);
    let stop_criteria = if independent_checks {
        "Preserve each actual FAIL; continue independent selected checks only after confirmed termination with unchanged whole/check inputs. Declared requires_success, preparation unavailability, exclusions or undetermined prerequisites block only dependent checks. Stop new execution for unresolved effects, changed common inputs, actual withdrawal or reviewed changed input. Never repeat a reservation or seal while independent selected checks remain runnable."
    } else { stop_criteria };
    let expected_output = if attempt.stage() == CanonicalStage::Verification
        && selective_verification::is_declared(&stage_work_input) {
        selective_verification::output_contract(&stage_work_input)?.ok_or("declared verification output absent")?
    } else if attempt.stage() == CanonicalStage::Correction
        && stage_work_input.starts_with("XAVI_STAGE7_WORK_INPUT_V2\n") {
        ody_domain::canonical_delegation::STORED_STAGE_CODE_CHANGE_SET_OUTPUT_CONTRACT_V4
    } else { expected_output };
    let stored_output;
    let expected_output = if attempt.stage() == CanonicalStage::Verification
        && selective_verification::managed::is_managed(&stage_work_input) {
        stored_output = format!("{expected_output}\n{}", ody_domain::canonical_delegation::STORED_STAGE8_RESULT_DIRECTIVE);
        stored_output.as_str()
    } else { expected_output };
    let shared_starter = bootstrap_root.as_deref()
        .or_else(|| Path::new(authority.repository_root()).parent())
        .ok_or("delegate ProjectRoot has no BootstrapRoot")?.join("starter.md");
    let cautions = format!(
        "{cautions}; read {}#shared-agent-guidance and the complete role_starter_path/current task, \
         not the root-only starter/00-05 startup. Those documents own command waiting, output \
         handling and requested-document scope. Product shell commands must start with cd to \
         ProjectRoot: the host Bash hook may omit workdir. Read Ody documents by absolute path; \
         invoke supplied official Ody argv standalone. Keep Ody DB, instructions/returns, reports \
         and verification records in BootstrapRoot using their authorized operations.",
        shared_starter.display(),
    );
    let cautions = if ody_application::services::stage_transition::is_record(previous) {
        let transition = ody_application::services::stage_transition::decode(previous.source())?;
        format!("{cautions}; {}", ody_application::services::stage_transition::instruction_context(&transition)?)
    } else { cautions };
    let cautions = if matches!(attempt.stage(), CanonicalStage::Implementation | CanonicalStage::Correction) {
        let root = bootstrap_root.as_deref().or_else(|| Path::new(authority.repository_root()).parent())
            .ok_or("code evidence ProjectRoot has no BootstrapRoot parent")?;
        let executable = crate::project_context::current_executable()?;
        let capture = serde_json::json!([executable, "code-evidence", "capture", "--repo-root", root,
            "--injection-record-id", record_id, "--input-json", "<JSON array of {path:ProjectRoot-relative,intent:modify|create|delete}>"]);
        let seal = serde_json::json!([executable, "code-evidence", "seal", "--repo-root", root,
            "--injection-record-id", record_id, "--input-json", "<JSON array of {path,reason,language} for all changed captured files>"]);
        format!("{cautions}; before editing use capture_argv={capture}; after editing use seal_argv={seal}; \
            use these exact Ody commands directly, without cd/redirect/environment wrappers; \
            the scope hook verifies this official operation separately from project commands; \
            after successful seal return exactly its short reference, with no trailing newline or prose; \
            paths are relative to BootstrapRoot/project (do not add another project/ prefix); \
            modify/delete require an existing file and create requires absence on first capture; \
            check the returned resolved_path, exists and first-before sha256 before editing; \
            preserve the first before across followups and do not rewrite missing evidence; {}",
            crate::code_evidence_entrypoint::FILE_EVIDENCE_GUIDANCE)
    } else { cautions };
    let cautions = if matches!(attempt.stage(), CanonicalStage::Review | CanonicalStage::Correction) {
        let root = bootstrap_root.as_deref().or_else(|| Path::new(authority.repository_root()).parent())
            .ok_or("review ProjectRoot has no BootstrapRoot parent")?;
        let executable = crate::project_context::current_executable()?;
        let read = serde_json::json!([executable, "code-evidence", "read", "--repo-root", root,
            "--record-id", "<evidence_record_id from the supplied implementation/correction return>"]);
        format!("{cautions}; code_evidence_read_argv={read}; use this supplied absolute executable \
            directly without cd/environment/redirect wrappers or command-name discovery; replace \
            only the evidence record binding from the stored implementation return and append \
            --path <exact changed path> when inspecting actual hunks")
    } else { cautions };
    let cautions = if attempt.stage() == CanonicalStage::Correction {
        let work = ody_application::services::stage_report_evidence_decoder::decode_stage7_work_input(&stage_work_input)?;
        let id = work.correction_source().return_record_id();
        let record = prefix.iter().find(|record| record.source().record_id() == id)
            .ok_or("resolved correction return is missing from the verified prefix")?;
        let evidence = serde_json::json!({"source":{"record_id":id,
            "source_ref":record.source().source_ref(),"sha256":record.source().payload_hash().to_string()},
            "text":std::str::from_utf8(record.source().payload())?});
        format!("{cautions}; correction_evidence={evidence}; read these exact findings or failed checks and their source before correcting; the current typed correction_source remains the authority")
    } else { cautions };
    let cautions = if attempt.stage() == CanonicalStage::Verification {
        use ody_application::services::control_boundary_service::{
            VERIFICATION_EVIDENCE_PATH_CONTRACT, VERIFICATION_RUNTIME_PATH_CONTRACT,
            verification_runtime_directories,
        };
        let work = serde_json::from_str::<serde_json::Value>(&stage_work_input).ok();
        let runtime_bootstrap = bootstrap_root.as_deref()
            .or_else(|| Path::new(authority.repository_root()).parent())
            .ok_or("verification ProjectRoot has no BootstrapRoot parent")?;
        let temporary = runtime_bootstrap
            .join(".xavi/validation").join(cycle_id)
            .join(format!("stage8-attempt{}/tmp", attempt.sequence()));
        let mut environment = serde_json::json!({
            "working_directory": authority.repository_root(),
            "TMPDIR": temporary,
        });
        if let Some(supplied) = work.as_ref().and_then(|work| work.get("runtime_paths"))
            .and_then(serde_json::Value::as_object) {
            environment.as_object_mut().unwrap().extend(supplied.clone());
        }
        let runtime_directories = serde_json::to_string(&verification_runtime_directories(
            &stage_work_input,
            runtime_bootstrap.to_str().ok_or("BootstrapRoot is not valid UTF-8")?,
            cycle_id,
            attempt.sequence().get(),
        ))?;
        let evidence_prefix = format!(".xavi/validation/{cycle_id}/stage8-attempt{}/", attempt.sequence());
        let evidence_names = serde_json::to_string(&verification_files.iter()
            .map(|path| path.strip_prefix(&evidence_prefix).unwrap_or(path)).collect::<Vec<_>>())?;
        let managed = selective_verification::managed::is_managed(&stage_work_input);
        let evidence_contract = if managed {
            "Managed verification evidence declarations authorize reading exact files; only the official runner writes its execution outputs. They do not authorize delegate mkdir, redirect, Add File, or product preparation outside the runner."
        } else { VERIFICATION_EVIDENCE_PATH_CONTRACT };
        let preparation_contract = if managed {
            "The runner creates its declared runtime directories and captures outputs. Read the work input's prerequisite artifacts, responsible role/stage, completion evidence and host requirements before running. Product preparation must already be completed by an authorized Implementation/Correction role, or be an explicitly reviewed part of the complete registered check. Never register preparation alone as a quality PASS. If prerequisites are missing, preserve UNRUN and the concrete missing condition for root review and reporting; Stage 8 must not perform earlier-stage product work; do not manufacture a failed check to obtain correction authority."
        } else {
            "Create the declared TMPDIR before the first command and preserve the caller's explicit runtime_paths environment. The current verification worker may prepare the exact current attempt's declared tmp/runtime directories and parents of declared evidence files. Only create new files in verification_evidence_files; preserve raw bytes with direct capture and never overwrite existing evidence."
        };
        format!(
            "{cautions}; {key_information}; concrete execution_environment: {environment}; \
             environment display alone grants no path access; {evidence_contract} \
             effective verification_evidence_files relative to the current evidence directory: {evidence_names}; \
             an empty list means no Ody evidence files are declared, even if prose names output files; \
             {VERIFICATION_RUNTIME_PATH_CONTRACT} \
             effective Ody runtime directories relative to BootstrapRoot: {runtime_directories}; \
             {preparation_contract} Product outputs use the approved work input's paths; \
             current verification evidence directory relative to BootstrapRoot: \
             .xavi/validation/{cycle_id}/stage8-attempt{}/; JSON data arguments are data, not filesystem paths; before \
             the first required command, match explicit user exclusions to the current work input and actual command branches; \
             never request or perform excluded effects. Distinguish OS consent, host sandbox permission and \
             known TCP listener/network dependencies. For included checks, obtain required host permission \
             before first start only if existing authorization does not cover the exact current invocation; \
             earlier injection success and Ody stage approval do not grant host permission",
            attempt.sequence(),
        )
    } else {
        cautions
    };
    let cautions = if attempt.stage() == CanonicalStage::Verification
        && selective_verification::managed::is_managed(&stage_work_input) {
        let executable = crate::project_context::current_executable()?;
        let root = bootstrap_root.as_deref().or_else(|| Path::new(authority.repository_root()).parent())
            .ok_or("verification has no BootstrapRoot")?;
        let run = serde_json::json!([executable,"verification","run","--repo-root",root,
            "--injection-record-id",record_id,"--check-id","<selected check ID>"]);
        let result = serde_json::json!([executable,"verification","result","--repo-root",root,
            "--injection-record-id",record_id,"--scope","<observed coverage>","--limitations","<actual limitations>"]);
        let status = serde_json::json!([executable,"verification","status","--repo-root",root,"--run-id","<returned run_id>"]);
        let read_evidence = serde_json::json!([executable,"verification","read-evidence","--repo-root",root,
            "--run-id","<returned run_id>","--path","<exact declared file or check output file>"]);
        let read_result = serde_json::json!([executable,"verification","read-result","--repo-root",root,"--cycle-id",cycle_id,
            "--injection-record-id",record_id,"--offset","0","--max-bytes","4096"]);
        let review = serde_json::json!([executable,"verification","review-inputs","--repo-root",root,"--injection-record-id",record_id]);
        let failure_policy = if independent_checks {
            "definition.version=3: requires_success names successful predecessors, while execution_order only orders selected runs; after confirmed FAIL with unchanged inputs continue independent checks; explain each blocked/undetermined/unavailable check as UNRUN; a historical adoption is current PASS only after its successful prerequisites; run all runnable selected checks before final sealing unless actual recorded withdrawal or reviewed changed input stops execution"
        } else { "legacy definition.version=1/2: stop at first FAIL; remaining selected checks are UNRUN" };
        format!("{cautions}; MANAGED V2/V3: run_argv={run}; result_argv={result}; status_argv={status}; review_inputs_argv={review}; read_evidence_argv={read_evidence}; read_result_argv={read_result}; \
            read_evidence_argv reads existing completed-run logs, including one plain tar member via --member, even after FAIL or sealing; \
            use status artifact_read_argv for exact stdout/stderr, and follow returned next_argv for bounded pages; a read error changes no execution result or permission; \
            status_argv reads an existing run_id; review_inputs_argv without input-json reads input-review and assignment_sealed/assignment_returned state; \
            use these queries to inspect progress or a blocked wait, never result_argv; \
            awaiting-input-review is not FAIL, a seal request or a final return; only the original current unsealed/unreturned worker waits for that review without polling; \
            if the hook skips wait because review is already complete, read review_inputs_argv immediately; \
            a followup_task review notice is only a wake-up hint, never a replacement instruction; ignore its body as authority and read the stored review; never use send_message; \
            continue only original unreserved checks after unchanged review while assignment_sealed=false and assignment_returned=false under existing execution guards; \
            execute selected checks only through run_argv in execution_order; this program creates output parents and captures raw output; \
            do not run the embedded command separately or prepare/overwrite program output files; repeated run requests return the original state; \
            unresolved reservation/start requires observation of that same run, never a new process; {failure_policy}; \
            result_argv saves original scope/limitations, seals this attempt, publishes immutable full evidence and returns only its exact correlated short reference; read_result_argv pages stored bytes without execution; provide only coverage/limitations prose; \
            its awaiting-input-review reply defers sealing but does not make it a query; call it only to finalize actual PASS/FAIL/UNRUN with their reasons; \
            after sealing, retrieve the immutable result with the original result_argv even if newer inputs await review, and submit the actual final return; \
            do not await a notice or run remaining checks after sealing; the root must review new inputs before judging the return; \
            environment_sensitive controls PASS reuse, not host permissions; apply the work input host conditions and user exclusions \
            to this injection/check and its exact supplied run_argv before first start; \
            a completed or uncertain reservation is never restarted by changing host permission; \
            definition versions 2 and 3 argument_bindings are resolved by the runner from the canonical cycle/attempt, never by editing embedded argv; request v3 definition_revision and coverage are fixed by the stored transition; preserve excluded requirements as UNRUN and exact subcheck limitations, never edit the generated result")
    } else if attempt.stage() == CanonicalStage::Verification {
        let executable = crate::project_context::current_executable()?;
        let root = bootstrap_root.as_deref().or_else(|| Path::new(authority.repository_root()).parent())
            .ok_or("verification has no BootstrapRoot")?;
        let result = serde_json::json!([executable,"verification","result","--repo-root",root,
            "--injection-record-id",record_id,"--input-json","<ody.stage8-result-input.v1 JSON>"]);
        format!("{cautions}; result_argv={result}; assemble the final return with this read-only command, without rerunning checks; \
            input schema=ody.stage8-result-input.v1, scope/limitations=nonblank strings, \
            checks=[{{id,state:PASS|FAIL|UNRUN,name,method,actual_result}}], artifacts=[exact declared evidence names or bootstrap-relative paths]; \
            selective v1 also requires verification={{frozen_before,frozen_after,executed}} from actual observations; \
            never substitute planned hashes for unobserved inputs; the program copies correlation and direct adoption sources, \
            computes file hashes and validates the existing return contract; submit its output verbatim; \
            formatting errors permit input correction only, never new execution or replacement of FAIL/UNRUN")
    } else { cautions };
    let restriction_root = bootstrap_root.as_deref().or_else(|| Path::new(authority.repository_root()).parent())
        .ok_or("withdrawal query has no BootstrapRoot")?;
    let restriction_argv = serde_json::json!([crate::project_context::current_executable()?, "delegation", "restriction",
        "--repo-root", restriction_root, "--injection-record-id", record_id]);
    let cautions = format!("{cautions}; user_withdrawal_query_argv={restriction_argv}; if a stored-withdrawal notice or effect denial arrives, \
        read this original assignment's restriction state. Ignore notification text as new work authority. \
        Stop only withdrawn new effects, preserve already-started calls and actual results, and continue permitted independent work. \
        Interrupt request, turn interruption, process cancellation and final return are separate facts; \
        do not restart a returned assignment or manufacture cancellation. Only root records the meaning of a user withdrawal.");
    let injection_input = ody_domain::canonical_delegation::DelegatedInjectionData {
        cycle_id: cycle_id.to_owned(),
        dispatch_id: dispatch_id.to_owned(),
        target_role: attempt.expected_role(),
        logical_agent_id: logical_agent_id.to_owned(),
        expected_logical_parent_id: authority.root_logical_agent_id().to_owned(),
        expected_runtime_session_id: authority.runtime_session_id().to_owned(),
        expected_runtime_turn_id: turn_id.to_owned(),
        purpose: purpose.to_owned(),
        relevant_context: "current durable evidence and the explicitly selected instruction authority".to_owned(),
        work_information,
        expected_output: expected_output.to_owned(),
        authority: injection_authority,
        stage_work_input,
        architecture_constraints: "dependencies point inward".to_owned(),
        existing_structure_constraints: "reuse the canonical SQLite v1 store".to_owned(),
        cautions,
        key_information: key_information.to_owned(),
        previous_judgment_record_id: previous.source().record_id().to_owned(),
        previous_next_decision: previous_action.next(),
        report_contract,
        success_criteria: success_criteria.to_owned(),
        stop_criteria: format!(
            "{stop_criteria}; if required input remains unavailable and work cannot continue, \
             finish with the exact delegated correlation first line and a factual \
             account of the blocker, required input, and work already performed. Use the normal \
             expected_output contract when it can truthfully express that result; otherwise return \
             the factual account for review, not a fabricated successful structured result. Stage 8 \
             must preserve actual FAIL and unexecuted UNRUN entries; followup cannot convert a \
             failed or unrun check to PASS in the same attempt. The root reviews the actual final \
             return before registering any followup execution"
        ),
    };
    let injection =
        CompleteDelegatedInjection::new_with_authority(state, injection_input)?;
    if let Some(selected_version) = reporter_contract_version {
        let handoff = reporter
            .as_ref()
            .map(|(report, _)| &report.file.handoff)
            .ok_or("Stage 9 reporter injection lacks its frozen handoff")?;
        if injection.stage9_reporter_contract_version() != Some(selected_version)
            || injection.work_information() != handoff.format_identifier()
            || injection.stage_work_input() != handoff.stage_work_input()
        {
            return Err("Stage 9 reporter injection differs from its frozen version binding".into());
        }
    }
    let mut related =
        injection.required_source_record_ids().into_iter().map(str::to_owned).collect::<Vec<_>>();
    if let DurableDelegatedLifecycleView::DispatchReserved(previous) =
        DelegatedLifecycleService::project_snapshot(prefix, state)?
    {
        let review = ody_application::services::delegated_lifecycle_service::initial_review::revision_review(prefix, previous.injection_record_id())?
            .ok_or("revised dispatch requires the current preparation's Revise review")?;
        related.extend([previous.injection_record_id().to_owned(), review.record_id().to_owned()]);
    }
    let source = source(
        record_id,
        cycle_id,
        attempt.stage(),
        CanonicalRole::Orchestra,
        CanonicalSourceKind::InjectionBundle,
        captured_at,
        root_provenance(&authority, turn_id)?,
        related,
        injection.encode(),
    )?;
    Ok(PreparedDispatch {
        database: database.into(),
        root: bootstrap_root,
        state,
        order: order as u64,
        source,
        injection,
        reporter,
    })
}

fn stored_dispatch_injection(
    stored: &CanonicalSourceEnvelope,
) -> CliResult<CompleteDelegatedInjection> {
    if stored.kind() != CanonicalSourceKind::InjectionBundle {
        return Err("job cycle dispatch replay selected a non-injection source".into());
    }
    Ok(CompleteDelegatedInjection::decode(stored.payload())?)
}

fn resolved_stage7_correction_source(
    records: &[StoredCanonicalSource],
    previous_judgment: &StoredCanonicalSource,
    previous_next_decision: NextDecision,
) -> CliResult<ResolvedStage7CorrectionSourceV1> {
    if ody_application::services::stage_transition::is_record(previous_judgment) {
        use ody_application::services::stage_transition;
        let data = stage_transition::decode(previous_judgment.source())?;
        if data.request.target != 7 { return Err("transition did not select correction".into()); }
        if !data.request.findings.is_empty() {
            return Ok(ResolvedStage7CorrectionSourceV1::from_transition(
                stage_transition::SourceRef::of(previous_judgment),
                data.request.findings.iter().map(|f| f.id.clone()).collect(),
            )?);
        }
        let selected = data.request.retained_artifacts.iter().filter_map(|artifact|
            records.iter().find(|row| row.source().record_id() == artifact.record_id))
            .find(|row| row.source().stage() == CanonicalStage::Review)
            .ok_or("transition has no retained review or late findings")?;
        return resolved_stage7_correction_source(records, selected, NextDecision::Enter(CanonicalStage::Correction));
    }
    let Some(PersistedCycleAction::Judgment(previous_action)) = previous_judgment.action() else {
        return Err("Stage 7 reservation authority is not a persisted judgment".into());
    };
    let expected_source_stage = match (previous_judgment.source().stage(), previous_next_decision) {
        (CanonicalStage::Review, NextDecision::Enter(CanonicalStage::Correction)) => {
            CanonicalStage::Review
        }
        (CanonicalStage::Verification, NextDecision::Enter(CanonicalStage::Correction)) => {
            CanonicalStage::Verification
        }
        (CanonicalStage::Correction, NextDecision::RetryCurrent) => CanonicalStage::Correction,
        _ => return Err("Stage 7 reservation lacks one exact correction-source judgment".into()),
    };
    if previous_action.expected_stage() != expected_source_stage
        || previous_action.next() != previous_next_decision
    {
        return Err("Stage 7 correction-source judgment stage or next decision changed".into());
    }
    let judgment_position = records
        .iter()
        .position(|record| record.source().record_id() == previous_judgment.source().record_id())
        .ok_or("Stage 7 correction-source judgment is not in the canonical prefix")?;
    let return_record_id = previous_judgment
        .source()
        .related_source_record_ids()
        .first()
        .ok_or("Stage 7 correction-source judgment lacks its delegated return")?;
    let return_position = records
        .iter()
        .position(|record| record.source().record_id() == return_record_id)
        .ok_or("Stage 7 correction-source return is not in the canonical prefix")?;
    if return_position >= judgment_position
        || previous_judgment
            .source()
            .related_source_record_ids()
            .iter()
            .filter(|record_id| *record_id == return_record_id)
            .count()
            != 1
    {
        return Err("Stage 7 correction-source return is forward or duplicated".into());
    }
    let return_record = &records[return_position];
    if !ody_application::services::delegated_lifecycle_service::followup::is_return(return_record)
        || return_record.source().stage() != expected_source_stage
    {
        return Err("Stage 7 correction-source judgment selected a non-return source".into());
    }
    let [injection_record_id, _binding_record_id] =
        return_record.source().related_source_record_ids()
    else {
        return Err("Stage 7 correction-source return lacks exact injection/binding lineage".into());
    };
    let matching_injections = records[..return_position]
        .iter()
        .filter(|record| record.source().record_id() == injection_record_id)
        .collect::<Vec<_>>();
    let [injection_record] = matching_injections.as_slice() else {
        return Err(
            "Stage 7 correction-source return has missing or duplicate injection lineage".into()
        );
    };
    if injection_record.source().kind() != CanonicalSourceKind::InjectionBundle
        || injection_record.source().stage() != expected_source_stage
    {
        return Err("Stage 7 correction-source return names a non-injection source".into());
    }
    let injection = CompleteDelegatedInjection::decode(injection_record.source().payload())?;
    if injection.attempt().stage() != expected_source_stage
        || injection.attempt().sequence() != previous_action.expected_attempt_sequence()
    {
        return Err("Stage 7 correction-source injection has a different stage".into());
    }
    let same_attempt_records = records[..return_position]
        .iter()
        .filter(|record| record.before_state() == injection.state_fingerprint())
        .collect::<Vec<_>>();
    let selected =
        ody_application::services::delegated_lifecycle_service::initial_review::select_injection(
            &same_attempt_records,
        )?;
    if selected.map(|r| r.source().record_id()) != Some(injection_record_id.as_str()) {
        return Err(
            "Stage 7 correction-source return does not consume its selected instruction".into()
        );
    }
    if expected_source_stage == CanonicalStage::Correction {
        if !injection.declares_stage7_work_input_v1() && !injection.stage_work_input().starts_with("XAVI_STAGE7_WORK_INPUT_V2\n") {
            return Err("Stage 7 retry lacks its original strict work-input authority".into());
        }
        return Ok(ody_application::services::stage_report_evidence_decoder::decode_stage7_work_input(injection.stage_work_input())?
            .correction_source()
            .clone());
    }
    let source_reference = report_evidence_reference(return_record)?;
    if expected_source_stage == CanonicalStage::Review {
        if !injection.declares_stage_review_finding_set_contract() {
            return Err("Stage 7 review source lacks the strict finding contract".into());
        }
        let review = decode_stage_review_finding_set_v1(
            Some(return_record.source().payload()),
            &injection.delegated_return_correlation_line(),
            source_reference,
        )?;
        return Ok(ResolvedStage7CorrectionSourceV1::from_stage6_review(
            injection.attempt().sequence(),
            &review,
        ));
    }
    selective_verification::validate_return_with_records(&injection,
        return_record.source().payload(), &records[..return_position])?;
    Ok(ResolvedStage7CorrectionSourceV1::from_stage8_verification(
        injection.attempt().sequence(),
        &source_reference,
    ))
}

fn report_evidence_reference(record: &StoredCanonicalSource) -> CliResult<ReportEvidenceReference> {
    Ok(ReportEvidenceReference::new(
        record.order(),
        record.source().record_id(),
        record.source().source_ref(),
        record.source().payload_hash(),
    )?)
}

fn write_dispatch_reservation(
    cycle_id: &str,
    injection: &CompleteDelegatedInjection,
    receipt: &CanonicalCommitReceipt,
    bootstrap_root: Option<&Path>,
    writer: &mut impl Write,
) -> CliResult<()> {
    let mut output = serde_json::json!({
        "cycle_id": cycle_id,
        "order": receipt.order().get(),
        "disposition": format!("{:?}", receipt.disposition()),
        "envelope_hash": receipt.envelope_hash().to_string(),
        "logical_agent_id": injection.logical_agent_id(),
        "purpose": injection.purpose(),
    });
    let (key, selection) = crate::next_operation_renderer::spawn_selection(
        bootstrap_root, injection.attempt().stage().number());
    output[key] = selection;
    if let Some(bootstrap_root) = bootstrap_root {
        crate::delegated_prompt_file::materialize(
            bootstrap_root,
            injection.exact_prompt(),
            injection.prompt_hash(),
        )?;
        output["prompt_file"] = crate::delegated_prompt_file::reference(
            bootstrap_root,
            injection.prompt_hash(),
            injection.exact_prompt().len(),
        );
    } else {
        output["exact_prompt"] = std::str::from_utf8(injection.exact_prompt())?.into();
    }
    writeln!(writer, "{output}")?;
    Ok(())
}

const REPORT_CONTENT_GUIDANCE: &str = "Write for a first-time reader. In the final attempt's summary connect \
    purpose, actual change, observed effect, failure point and cause or uncertainty, user action (or none), \
    and the next fix and check. For partial work give the last step reached and why checks were omitted. \
    Use only each entry's sources; mark missing evidence. Define terms by their role. In headings, prose \
    and tables name the check and explain each PASS, FAIL or UNRUN; IDs alone cannot explain outcomes. \
    Preserve material conditions and distinguish inference from observation, code written from behavior \
    verified, and report completion from product completion. Support no-change claims with the comparison. \
    Keep exact versioned fields, correlation line, source identities and original evidence.";

fn delegated_execution_contract(
    stage: CanonicalStage,
    reporter_contract_version: Option<Stage9ReporterContractVersion>,
) -> CliResult<(&'static str, &'static str, &'static str, &'static str, &'static str)> {
    if stage == CanonicalStage::ReportClose {
        let selected_version = reporter_contract_version
            .ok_or("Stage 9 execution contract lacks its selected reporter version")?;
        return Ok((
            stage9_reporter_declaration(selected_version).1,
            REPORT_CONTENT_GUIDANCE,
            "raw-return-and-orchestra-judgment-remain-separate",
            "All supplied entries decode and explain the evidenced outcome.",
            "missing-or-mismatched-source-evidence",
        ));
    }
    if reporter_contract_version.is_some() {
        return Err("a non-Stage 9 dispatch cannot select a reporter contract version".into());
    }
    if stage == CanonicalStage::Verification {
        return Ok((
            STAGE8_CHECK_MATRIX_OUTPUT_CONTRACT,
            "Do not manufacture runtime or result evidence. Preserve all verification evidence \
             through Stage 9 readback; never update, delete, move or overwrite it. Managed v2 \
             permits only runner-produced outputs; legacy output files must be explicitly declared.",
            "Apply the complete Test starter's execution, evidence and input-review rules. \
             Inspect exit_code and the explicit result contract; diagnostic stderr alone is not FAIL. \
             Preserve raw bytes through the runner or declared direct capture; never reconstruct \
             them from model-visible output. Compare identities/hashes in tool code. Preserve \
             required live review: EOF is missing input, never a passed checkpoint. Managed \
             runner stdin is closed and live program input is unsupported. Declare definition3 \
             command.input_mode; interactive requirements are preparation-unavailable, not PASS. \
             Read query_grants_execution as query authority only; current_execution explains \
             current start/seal conditions. Its deprecated execution_authorized alias does not \
             revoke existing authority. Positive conditions are rechecked before execution. \
             An outer PTY and root review-inputs cannot supply program stdin. Only an authorized \
             native/free-form path may use live input; do not downgrade a managed definition. Only when \
             the approved work includes browser verification, first read \
             skills/ody_skills/references/browser-verification.md under BootstrapRoot. \
             No elapsed-time expiry grants or removes execution authority.",
            "Return each required check's PASS, FAIL or UNRUN, reason and evidence. On setup failure \
             distinguish checks reached from comparisons missed. Root reviews the return.",
            "After the first unexpected required-check failure or required-evidence mismatch, \
             stop remaining checks and preserve FAIL/UNRUN. Evaluate planned negative checks \
             against their contract. Do not edit product/test/fixture code or rerun a failed check \
             in the same attempt. Auxiliary errors alone do not terminate a running process or \
             bypass required live review; follow the Test starter's correction procedure.",
        ));
    }
    if matches!(stage, CanonicalStage::Implementation | CanonicalStage::Correction) {
        return Ok((
            STORED_STAGE_CODE_CHANGE_SET_OUTPUT_CONTRACT,
            "Report only this attempt's changes; never infer them from the worktree. For new tests, \
             check setup inputs against the API and trace the comparison within scope.",
            "Ody code-evidence context supplies exact capture/seal argv; return only the program-issued reference",
            "capture before editing, seal after editing, and return the exact stored-evidence reference",
            "stop when a first-before snapshot is missing; never omit large text diffs to fit the model return",
        ));
    }
    if stage == CanonicalStage::Review {
        return Ok((
            STAGE_REVIEW_FINDING_SET_OUTPUT_CONTRACT,
            "do not modify product files or infer findings outside this exact review attempt; for a XAVI_STAGE_CODE_CHANGE_REFERENCE_V1 implementation return, use installed Ody code-evidence read --repo-root <BootstrapRoot> --record-id <evidence_record_id> and select --path for actual hunks; review the stored changes and direct callers, not only the compact reference",
            "canonical source identity is attached by the caller and must not be emitted",
            "For changed tests, trace setup inputs through the API to the comparison. Return the exact \
             finding set or identify missing evidence under the Review starter.",
            "stop on missing exact review evidence",
        ));
    }
    Ok((
        "one exact raw delegated result",
        "do not manufacture runtime or result evidence",
        "raw return remains unjudged until orchestra review",
        "the exact typed result is durable",
        "stop on missing exact evidence",
    ))
}

const fn stage9_reporter_declaration(
    version: Stage9ReporterContractVersion,
) -> (&'static str, &'static str) {
    match version {
        Stage9ReporterContractVersion::V1 => {
            ("xavi.stage9-reporter-evidence.v1", STAGE9_DEVELOPER_PRESENTATION_OUTPUT_CONTRACT)
        }
        Stage9ReporterContractVersion::V2 => {
            ("xavi.stage9-reporter-evidence.v2", STAGE9_DEVELOPER_PRESENTATION_OUTPUT_CONTRACT_V2)
        }
        Stage9ReporterContractVersion::V3 => {
            ("xavi.stage9-reporter-evidence.v3", STAGE9_DEVELOPER_PRESENTATION_OUTPUT_CONTRACT_V3)
        }
        Stage9ReporterContractVersion::V4 => {
            ("xavi.stage9-reporter-evidence.v4", STAGE9_DEVELOPER_PRESENTATION_OUTPUT_CONTRACT_V4)
        }
        Stage9ReporterContractVersion::V5 => {
            ("xavi.stage9-reporter-evidence.v5", ody_domain::canonical_delegation::STAGE9_DEVELOPER_PRESENTATION_OUTPUT_CONTRACT_V5)
        }
        Stage9ReporterContractVersion::V7 => {
            ("xavi.stage9-reporter-evidence.v7", ody_domain::canonical_delegation::STAGE9_DEVELOPER_PRESENTATION_OUTPUT_CONTRACT_V7)
        }
        Stage9ReporterContractVersion::V6 => {
            ("xavi.stage9-reporter-evidence.v6", ody_domain::canonical_delegation::STAGE9_DEVELOPER_PRESENTATION_OUTPUT_CONTRACT_V6)
        }
        Stage9ReporterContractVersion::V8 => (
            "xavi.stage9-reporter-evidence.v8",
            ody_domain::canonical_delegation::STAGE9_DEVELOPER_PRESENTATION_OUTPUT_CONTRACT_V8,
        ),
        Stage9ReporterContractVersion::V9 => (
            "xavi.stage9-reporter-evidence.v9",
            ody_domain::canonical_delegation::STAGE9_DEVELOPER_PRESENTATION_OUTPUT_CONTRACT_V9,
        ),
        Stage9ReporterContractVersion::V10 => (
            "xavi.stage9-reporter-evidence.v10",
            ody_domain::canonical_delegation::STAGE9_DEVELOPER_PRESENTATION_OUTPUT_CONTRACT_V10,
        ),
        Stage9ReporterContractVersion::V11 => (
            "xavi.stage9-reporter-evidence.v11",
            ody_domain::canonical_delegation::STAGE9_DEVELOPER_PRESENTATION_OUTPUT_CONTRACT_V11,
        ),
    }
}

#[allow(clippy::too_many_lines)]
fn record_report_close(args: &[String]) -> CliResult<ProtectedMutationOutcome> {
    let options = CliOptions::parse(args)?;
    options.ensure_only(&["db", "cycle-id", "record-id", "repo-root"])?;
    let database = options.required_non_blank("db")?;
    let cycle_id = options.required_non_blank("cycle-id")?;
    let record_id = options.required_non_blank("record-id")?;
    let project_roots =
        crate::project_context::resolve_project_roots(options.required_non_blank("repo-root")?)?;
    let bootstrap_root = project_roots.bootstrap_root().as_path();
    let project_root = project_roots.project_root().as_path();
    require_exact_cycle_database(bootstrap_root, cycle_id, Path::new(database))?;
    let evidence = open_evidence(database)?;
    let records = evidence.read_cycle(cycle_id)?;
    let (state, order, captured_at) = mutation_state(&records, record_id)?;
    let prefix = &records[..order];
    let reporter_injection = prefix
        .iter()
        .rev()
        .find(|record| {
            record.source().stage() == CanonicalStage::ReportClose
                && record.source().kind() == CanonicalSourceKind::InjectionBundle
        })
        .ok_or("report close requires the Stage 9 reporter injection")?;
    let reporter_judgment = prefix
        .iter()
        .rev()
        .find(|record| {
            record.source().stage() == CanonicalStage::ReportClose
                && matches!(record.action(), Some(PersistedCycleAction::Judgment(_)))
        })
        .ok_or("report close requires the accepted Stage 9 reporter judgment")?;
    let reporter_return_id = reporter_judgment
        .source()
        .related_source_record_ids()
        .first()
        .ok_or("report close judgment lacks its accepted reporter return")?;
    let reporter_return = prefix
        .iter()
        .find(|record| {
            record.source().record_id() == reporter_return_id
                && record.source().stage() == CanonicalStage::ReportClose
                && ody_application::services::delegated_lifecycle_service::followup::is_return(
                    record,
                )
        })
        .ok_or("report close requires the exact accepted Stage 9 reporter return")?;

    let close = open_close(database)?;
    let reporter_result = close.validate_stage9_reporter_acceptance(
        cycle_id,
        state,
        order as u64,
        reporter_injection.source().record_id(),
        reporter_return.source().record_id(),
        reporter_judgment.source().record_id(),
    )?;

    let authority = open_control(database)?.recovery_authority(cycle_id)?;
    let project_text = project_root.to_str().ok_or("report project root is not valid UTF-8")?;
    if authority.repository_root() != project_text {
        return Err("report repository root differs from durable cycle authority".into());
    }
    let report_prefix = CanonicalPrefixReadService::new(
        ody_evidence_db::CanonicalEvidenceStoreFactory.open_read_only(database)?,
    )
    .read_prefix(
        cycle_id,
        reporter_judgment.order(),
        reporter_judgment.source().record_id(),
    )?;
    let report_anchor = CanonicalAnchorV1::new(
        reporter_judgment.source().record_id(),
        reporter_judgment.order().get(),
        reporter_judgment.source().envelope_hash(),
        reporter_judgment.after_state().digest(),
        1,
        report_prefix.digest(),
    )?;
    let (source, report) = if let Some(stored) = records.get(order) {
        if stored.source().record_id() != record_id
            || stored.source().kind() != CanonicalSourceKind::ReportClose
        {
            return Err("report-close recovery selected a different canonical source".into());
        }
        let source = stored.source().clone();
        let report = ReportCloseEvidence::decode(source.payload())?;
        let binding = report
            .publication()
            .ok_or("stored report-close lacks its content-addressed publication binding")?;
        let published =
            crate::project_report_entrypoint::open_existing_stage9(bootstrap_root, &report)?;
        let inputs = crate::project_report_entrypoint::recover_stage9_inputs(
            bootstrap_root,
            project_root,
            cycle_id,
            report_anchor.clone(),
            &reporter_result,
            binding,
        )?;
        let artifact_set = Stage9ArtifactSetV1::new(
            published.index_sha256(),
            published.manifest_sha256(),
            published.styles_sha256(),
            published.script_sha256(),
            published.asset_version(),
        );
        if published.publication_id() != Some(binding.publication_id())
            || artifact_set.aggregate_digest() != binding.artifact_set_hash()
            || inputs.is_empty()
        {
            return Err("stored report-close local preparation differs from exact readback".into());
        }
        (source, report)
    } else {
        let delivery = crate::project_report_entrypoint::prepare_stage9(
            bootstrap_root,
            project_root,
            cycle_id,
            report_anchor.clone(),
            &reporter_result,
        )?;
        let artifacts = delivery
            .artifacts()
            .into_iter()
            .map(|(kind, location, hash)| {
                let location =
                    location.to_str().ok_or("report artifact path is not valid UTF-8")?;
                Ok(ReportArtifactEvidence::new(kind, location, hash, Some(hash), Some(hash))?)
            })
            .collect::<CliResult<Vec<_>>>()?;
        let audited =
            prefix.iter().map(|record| record.source().record_id().to_owned()).collect::<Vec<_>>();
        let binding = Stage9PublicationBinding::new(
            delivery.publication_id()?,
            delivery.input_snapshot_hash(),
            delivery.artifact_set().aggregate_digest(),
            delivery.artifact_set().asset_version(),
        )?;
        let (code_change, evidence_audit, publish, readiness) = (
            passed("accepted Stage 9 reporter evidence is durable")?,
            passed("all canonical rows through the reporter judgment were read")?,
            passed("content-addressed pending report passed exact file readback")?,
            passed("one immutable structured report-data artifact passed exact readback")?,
        );
        let report = ReportCloseEvidence::new(
            state,
            ReportCloseEvidenceInput {
                cycle_id: cycle_id.to_owned(),
                reporter_injection_record_id: reporter_injection.source().record_id().to_owned(),
                reporter_injection_hash: reporter_injection.source().payload_hash(),
                reporter_return_record_id: reporter_return.source().record_id().to_owned(),
                reporter_judgment_record_id: reporter_judgment.source().record_id().to_owned(),
                audited_source_record_ids: audited.clone(),
                publication: Some(binding),
                artifacts,
                code_change,
                evidence_audit,
                publish,
                readiness,
                server: None,
                server_lifecycle: None,
                browser: None,
                missing_evidence: Vec::new(),
                rationale: "content-addressed Stage 9 artifacts and readback are complete"
                    .to_owned(),
            },
        )?;
        let turn_id = durable_root_turn(prefix, &authority)?;
        let source = source(
            record_id,
            cycle_id,
            CanonicalStage::ReportClose,
            CanonicalRole::Orchestra,
            CanonicalSourceKind::ReportClose,
            captured_at,
            root_provenance(&authority, turn_id)?,
            audited,
            report.encode(),
        )?;
        (source, report)
    };
    let appended = close.record_report_close(state, order as u64, source.clone())?;
    if report.outcome() != ody_domain::canonical_close::ReportCloseOutcome::Prepared {
        return Err("report-close must remain a local prepared result".into());
    }
    let receipt = appended.receipt();
    print_receipt(cycle_id, receipt);
    Ok(ProtectedMutationOutcome::from_receipt(receipt))
}

#[allow(clippy::too_many_lines)]
fn judge_stage9_close(args: &[String]) -> CliResult<ProtectedMutationOutcome> {
    let options = CliOptions::parse(args)?;
    options.ensure_only(&["db", "cycle-id", "record-id", "repo-root"])?;
    let database = options.required_non_blank("db")?;
    let cycle_id = options.required_non_blank("cycle-id")?;
    let record_id = options.required_non_blank("record-id")?;
    let project_roots =
        crate::project_context::resolve_project_roots(options.required_non_blank("repo-root")?)?;
    let bootstrap_root = project_roots.bootstrap_root().as_path();
    let project_root = project_roots.project_root().as_path();
    require_exact_cycle_database(bootstrap_root, cycle_id, Path::new(database))?;
    let evidence = open_evidence(database)?;
    let records = evidence.read_cycle(cycle_id)?;
    let (state, order, captured_at) = mutation_state(&records, record_id)?;
    if let Some(stored) = records.get(order) {
        if stored.source().record_id() != record_id
            || stored.source().kind() != CanonicalSourceKind::OrchestraJudgment
            || stored.source().stage() != CanonicalStage::ReportClose
        {
            return Err("Stage 9 outcome recovery selected a different canonical source".into());
        }
        let stored_outcome = Stage9PublicationOutcomeEvidenceV1::decode(stored.source().payload())?;
        match stored_outcome.outcome() {
            Stage9PublicationOutcomeV1::PermanentlyRejected(_) => {
                let appended = open_close(database)?.judge_stage9_close(
                    state,
                    order as u64,
                    stored.source().clone(),
                )?;
                let receipt = appended.receipt();
                print_receipt(cycle_id, receipt);
                return Ok(ProtectedMutationOutcome::from_receipt(receipt));
            }
            Stage9PublicationOutcomeV1::Committed(receipt) => {
                if let Some((current, current_pointer_sha256)) =
                    crate::project_report_entrypoint::load_current_stage9_if_present(
                        bootstrap_root,
                        project_root,
                        cycle_id,
                    )?
                {
                    let current_artifact_set = Stage9ArtifactSetV1::new(
                        current.index_sha256(),
                        current.manifest_sha256(),
                        current.styles_sha256(),
                        current.script_sha256(),
                        current.asset_version(),
                    );
                    if current.publication_id() != Some(receipt.current_publication_id())
                        || current_pointer_sha256 != receipt.current_pointer_sha256()
                        || &current_artifact_set != receipt.current_artifact_set()
                    {
                        return Err(
                            "stored Stage 9 outcome differs from exact current readback".into()
                        );
                    }
                    let appended = open_close(database)?.judge_stage9_close(
                        state,
                        order as u64,
                        stored.source().clone(),
                    )?;
                    let receipt = appended.receipt();
                    print_receipt(cycle_id, receipt);
                    return Ok(ProtectedMutationOutcome::from_receipt(receipt));
                }
            }
        }
    }
    let report = records[..order]
        .iter()
        .skip(ody_application::services::stage_transition::report_epoch_start(&records[..order]))
        .filter(|record| record.source().kind() == CanonicalSourceKind::ReportClose)
        .collect::<Vec<_>>();
    let [report] = report.as_slice() else {
        return Err("Stage 9 close judgment requires one exact report-close aggregate".into());
    };
    let report_evidence = ReportCloseEvidence::decode(report.source().payload())?;
    let binding = report_evidence
        .publication()
        .ok_or("Stage 9 close judgment requires a prepared publication binding")?;
    let report_prefix_order =
        report.order().get().checked_sub(1).ok_or("Stage 9 report-close order must be non-zero")?;
    let close = open_close(database)?;
    let reporter_result = close.validate_stage9_reporter_acceptance(
        cycle_id,
        state,
        report_prefix_order,
        report_evidence.reporter_injection_record_id(),
        report_evidence.reporter_return_record_id(),
        report_evidence.reporter_judgment_record_id(),
    )?;
    let report_close_anchor = stored_anchor(database, cycle_id, report)?;
    let report_cutoff = records[..order]
        .iter()
        .find(|record| record.source().record_id() == report_evidence.reporter_judgment_record_id())
        .ok_or("Stage 9 close judgment lacks its report input cutoff")?;
    let report_cutoff_anchor = stored_anchor(database, cycle_id, report_cutoff)?;
    let published =
        crate::project_report_entrypoint::open_existing_stage9(bootstrap_root, &report_evidence)?;
    let inputs = crate::project_report_entrypoint::recover_stage9_inputs(
        bootstrap_root,
        project_root,
        cycle_id,
        report_cutoff_anchor,
        &reporter_result,
        binding,
    )?;
    let artifact_set = Stage9ArtifactSetV1::new(
        published.index_sha256(),
        published.manifest_sha256(),
        published.styles_sha256(),
        published.script_sha256(),
        published.asset_version(),
    );
    let runtime_session_id = report
        .source()
        .runtime()
        .runtime_session_ref()
        .value()
        .ok_or("Stage 9 report-close lacks runtime session identity")?;
    let runtime_turn_id = report
        .source()
        .runtime()
        .runtime_turn_ref()
        .value()
        .ok_or("Stage 9 report-close lacks runtime turn identity")?;
    let bootstrap_text =
        bootstrap_root.to_str().ok_or("Stage 9 BootstrapRoot is not valid UTF-8")?;
    let project_text = project_root.to_str().ok_or("Stage 9 ProjectRoot is not valid UTF-8")?;
    let report_receipt = CanonicalCommitReceipt::new(
        CommitDisposition::AlreadyPresent,
        report.order(),
        report.source().envelope_hash(),
        report.after_state(),
    );
    let publication_outcome = match crate::project_history_entrypoint::persist_stage9_publication(
        crate::project_history_entrypoint::Stage9PublicationCompositionInput {
            bootstrap_root: bootstrap_text,
            project_root: project_text,
            canonical_database: Path::new(database),
            logical_cycle_id: cycle_id,
            captured_at: report.source().captured_at(),
            runtime_session_id,
            runtime_turn_id,
            report_close_source: report.source(),
            report_close_receipt: report_receipt,
            artifact_set: artifact_set.clone(),
            inputs: inputs.clone(),
        },
    )? {
        crate::project_history_entrypoint::Stage9PublicationCompositionOutcome::Committed {
            project_id,
            event,
            snapshot,
            trusted_publication_ids,
        } => {
            if snapshot.publication_id() != binding.publication_id()
                || snapshot.input_snapshot_hash() != binding.input_snapshot_hash()
                || snapshot.artifact_set() != &artifact_set
                || snapshot.inputs() != inputs
            {
                return Err("Project History Stage 9 receipt differs from prepared input".into());
            }
            crate::project_report_entrypoint::promote_stage9(
                bootstrap_root,
                &published,
                &trusted_publication_ids,
            )?;
            let (current, current_pointer_sha256) =
                crate::project_report_entrypoint::load_current_stage9(
                    bootstrap_root,
                    project_root,
                    cycle_id,
                )?;
            crate::project_report_entrypoint::publish_stage9_selection(
                bootstrap_root, &current, current_pointer_sha256,
            )?;
            let current_artifact_set = Stage9ArtifactSetV1::new(
                current.index_sha256(),
                current.manifest_sha256(),
                current.styles_sha256(),
                current.script_sha256(),
                current.asset_version(),
            );
            let current_id = current
                .publication_id()
                .ok_or("trusted current Stage 9 publication lacks an identity")?;
            Stage9PublicationOutcomeV1::Committed(Stage9CommittedReceiptV1::new(
                project_id,
                event.event_id(),
                event.project_order(),
                event.hash(),
                event.after_state_hash(),
                current_id,
                current_pointer_sha256,
                current_artifact_set,
            )?)
        }
        crate::project_history_entrypoint::Stage9PublicationCompositionOutcome::PermanentlyRejected {
            project_id,
            history_order,
            history_event_hash,
            history_state_hash,
            segment_id,
            supplied_cutoff,
            durable_cutoff,
        } => Stage9PublicationOutcomeV1::PermanentlyRejected(Stage9PermanentRejectionV1::new(
            project_id,
            history_order,
            history_event_hash,
            history_state_hash,
            segment_id,
            *supplied_cutoff,
            *durable_cutoff,
        )?),
    };
    let outcome = Stage9PublicationOutcomeEvidenceV1::new(
        state,
        cycle_id,
        report_close_anchor,
        binding.clone(),
        publication_outcome,
        "Project History and current publication outcome passed exact classification",
    )?;
    let authority = open_control(database)?.recovery_authority(cycle_id)?;
    let source_runtime =
        root_provenance(&authority, durable_root_turn(&records[..order], &authority)?)?;
    let source = source(
        record_id,
        cycle_id,
        CanonicalStage::ReportClose,
        CanonicalRole::Orchestra,
        CanonicalSourceKind::OrchestraJudgment,
        captured_at,
        source_runtime,
        vec![report.source().record_id().to_owned()],
        outcome.encode(),
    )?;
    let appended = close.judge_stage9_close(state, order as u64, source)?;
    let receipt = appended.receipt();
    print_receipt(cycle_id, receipt);
    Ok(ProtectedMutationOutcome::from_receipt(receipt))
}

fn record_report_presentation(args: &[String]) -> CliResult<ProtectedMutationOutcome> {
    let options = CliOptions::parse(args)?;
    options.ensure_only(&["db", "cycle-id", "record-id", "repo-root"])?;
    let database = options.required_non_blank("db")?;
    let cycle_id = options.required_non_blank("cycle-id")?;
    let record_id = options.required_non_blank("record-id")?;
    let project_roots =
        crate::project_context::resolve_project_roots(options.required_non_blank("repo-root")?)?;
    let bootstrap_root = project_roots.bootstrap_root().as_path();
    require_exact_cycle_database(bootstrap_root, cycle_id, Path::new(database))?;
    let evidence = open_evidence(database)?;
    let records = evidence.read_cycle(cycle_id)?;
    let presentations = records
        .iter()
        .filter(|record| record.source().kind() == CanonicalSourceKind::ReportPresentation)
        .collect::<Vec<_>>();
    let [stored] = presentations.as_slice() else {
        return Err(if presentations.is_empty() {
            "report presentation is legacy exact-replay only; no durable XRP1 record exists".into()
        } else {
            "report presentation exact replay rejects duplicate XRP1 records".into()
        });
    };
    if stored.source().record_id() != record_id {
        return Err("presentation recovery selected a different canonical source".into());
    }
    let (state, order, _) = mutation_state(&records, record_id)?;
    let appended =
        open_close(database)?.record_presentation(state, order as u64, stored.source().clone())?;
    if appended.receipt().disposition() != CommitDisposition::AlreadyPresent {
        return Err("presentation recovery did not return the stored append".into());
    }
    print_presentation_receipt(cycle_id, appended.receipt(), appended.evidence());
    Ok(ProtectedMutationOutcome::ExactStoredReplay)
}

struct FinalCloseLineage<'a> {
    report_record: &'a StoredCanonicalSource,
    stage9_judgment: &'a StoredCanonicalSource,
    presentation_record: Option<&'a StoredCanonicalSource>,
    report: ReportCloseEvidence,
}

fn final_close_lineage(prefix: &[StoredCanonicalSource]) -> CliResult<FinalCloseLineage<'_>> {
    let report_record = prefix
        .iter()
        .rev()
        .find(|record| record.source().kind() == CanonicalSourceKind::ReportClose)
        .ok_or("final close requires the Stage 9 report aggregate")?;
    let report = ReportCloseEvidence::decode(report_record.source().payload())?;
    let stage9_judgment = prefix
        .iter()
        .rev()
        .find(|record| {
            matches!(
                record.action(),
                Some(PersistedCycleAction::Judgment(action))
                    if action.kind() == JudgmentKind::Stage9Complete
            )
        })
        .ok_or("final close requires the Stage 9 completion judgment")?;
    let presentation_records = prefix
        .iter()
        .skip(ody_application::services::stage_transition::report_epoch_start(prefix))
        .filter(|record| record.source().kind() == CanonicalSourceKind::ReportPresentation)
        .collect::<Vec<_>>();
    let presentation_record = match presentation_records.as_slice() {
        [] => None,
        [record] => {
            let presentation = ReportPresentationEvidence::decode(record.source().payload())?;
            if presentation.stage9_close_record_id() != report_record.source().record_id()
                || presentation.stage9_judgment_record_id() != stage9_judgment.source().record_id()
            {
                return Err(
                    "final close presentation lineage differs from Stage 9 completion".into()
                );
            }
            Some(*record)
        }
        _ => return Err("final close rejects duplicate report presentation records".into()),
    };
    Ok(FinalCloseLineage { report_record, stage9_judgment, presentation_record, report })
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct FinalCloseCompletion {
    receipt: CanonicalCommitReceipt,
    observation: Option<Stage10ReportAccessObservationV1>,
    frozen_user_response: String,
}

impl FinalCloseCompletion {
    fn from_append(appended: &FinalCloseAppend) -> Self {
        Self {
            receipt: appended.receipt(),
            observation: appended.evidence().report_access().cloned(),
            frozen_user_response: appended.frozen_user_response().to_owned(),
        }
    }

    const fn receipt(&self) -> CanonicalCommitReceipt {
        self.receipt
    }

    fn observation(&self) -> Option<&Stage10ReportAccessObservationV1> {
        self.observation.as_ref()
    }

    fn frozen_user_response(&self) -> &str {
        &self.frozen_user_response
    }
}

fn append_current_final_close<T>(
    state: CycleState,
    input: FinalReportEvidenceInput,
    base_source: CanonicalSourceEnvelope,
    prepare: impl FnOnce(CanonicalSourceEnvelope) -> CliResult<T>,
    acquire: impl FnOnce(&T) -> CliResult<Stage10ReportAccessObservationV1>,
    append: impl FnOnce(T, CanonicalSourceEnvelope) -> CliResult<FinalCloseCompletion>,
) -> CliResult<FinalCloseCompletion> {
    let source_input = base_source.input().clone();
    let prepared = prepare(base_source)?;
    let observation = acquire(&prepared)?;
    let frozen_user_response = observation.compose_v1(&input.user_summary_input)?;
    let final_evidence = FinalReportEvidence::new_current(
        state,
        input,
        observation.clone(),
        frozen_user_response.clone(),
    )?;
    let current_source = CanonicalSourceEnvelope::new(source_input, final_evidence.encode())?;
    let completion = append(prepared, current_source)?;
    if completion.observation() != Some(&observation)
        || completion.frozen_user_response() != frozen_user_response.as_str()
    {
        return Err("durable FinalClose completion differs from the composed response".into());
    }
    Ok(completion)
}

fn exact_summary_body(raw: Vec<u8>) -> CliResult<String> {
    let summary_body =
        String::from_utf8(raw).map_err(|_| "final close stdin must be exact UTF-8 summary body")?;
    if summary_body.trim().is_empty() {
        return Err("final close summary body must not be blank".into());
    }
    Ok(summary_body)
}

fn validate_final_close_replay_fields(
    options: &CliOptions,
    summary_body: &str,
    stored: &FinalReportEvidence,
) -> CliResult<()> {
    if stored.report_access().is_none() {
        if let Some(outcome) = optional_value(options, "outcome")? {
            if stored.outcome() != final_outcome(outcome)? {
                return Err("final-close replay outcome differs from the durable outcome".into());
            }
        }
        if stored.user_summary_input() != summary_body {
            return Err("final-close replay summary body differs from the durable input".into());
        }
        return Ok(());
    }

    let rationale = options.required_non_blank("rationale")?;
    if stored.user_summary_input() != summary_body {
        return Err("final-close replay summary body differs from the durable input".into());
    }
    if stored.rationale() != rationale {
        return Err("final-close replay rationale differs from the durable input".into());
    }
    if let Some(outcome) = optional_value(options, "outcome")? {
        if outcome != final_outcome_token(stored.outcome()) {
            return Err("final-close replay outcome differs from the durable outcome".into());
        }
    }
    if let Some(missing_evidence) = optional_value(options, "missing-evidence")? {
        if stored.missing_evidence().len() != 1
            || stored.missing_evidence()[0].as_str() != missing_evidence
        {
            return Err("final-close replay missing evidence differs from the durable input".into());
        }
    }
    if let Some(residual_risk) = optional_value(options, "residual-risk")? {
        if stored.residual_risks().len() != 1
            || stored.residual_risks()[0].as_str() != residual_risk
        {
            return Err("final-close replay residual risk differs from the durable input".into());
        }
    }
    Ok(())
}

fn render_final_close_report_access(
    observation: Option<&Stage10ReportAccessObservationV1>,
) -> String {
    match observation {
        Some(Stage10ReportAccessObservationV1::Ready {
            scope,
            project_report_url,
            publication_id,
            current_pointer_sha256,
        }) => format!(
            "{{\"kind\":\"Ready\",\"scope\":{},\"project_report_url\":{},\
             \"publication_id\":{},\"current_pointer_sha256\":{}}}",
            json_string(&format!("{scope:?}")),
            json_string(project_report_url),
            json_string(publication_id),
            json_string(&current_pointer_sha256.to_string()),
        ),
        Some(Stage10ReportAccessObservationV1::Unavailable {
            stable_code,
            exact_detail,
            expected_publication_id,
        }) => format!(
            "{{\"kind\":\"Unavailable\",\"stable_code\":{},\"exact_detail\":{},\
             \"expected_publication_id\":{}}}",
            json_string(&format!("{stable_code:?}")),
            json_string(exact_detail),
            json_string(expected_publication_id),
        ),
        None => "null".to_owned(),
    }
}

fn write_final_close_completion(
    completion: FinalCloseCompletion,
    writer: &mut impl Write,
) -> CliResult<ProtectedMutationOutcome> {
    let receipt = completion.receipt();
    let rendered = format!(
        "{{\"schema\":\"xavi.final_close_completion.v1\",\"version\":1,\
         \"receipt\":{{\"disposition\":{},\"order\":{},\"envelope_hash\":{},\
         \"state_fingerprint\":{}}},\"report_access\":{},\"frozen_user_response\":{}}}",
        json_string(&format!("{:?}", receipt.disposition())),
        receipt.order(),
        json_string(&receipt.envelope_hash().to_string()),
        json_string(&receipt.state().digest().to_string()),
        render_final_close_report_access(completion.observation()),
        json_string(completion.frozen_user_response()),
    );
    writer.write_all(rendered.as_bytes())?;
    Ok(ProtectedMutationOutcome::from_receipt(receipt))
}

fn final_close_with_input(
    args: &[String],
    raw_summary_body: Vec<u8>,
) -> CliResult<ProtectedMutationOutcome> {
    let options = CliOptions::parse(args)?;
    options.ensure_only(&[
        "db",
        "cycle-id",
        "record-id",
        "repo-root",
        "outcome",
        "rationale",
        "missing-evidence",
        "residual-risk",
    ])?;
    let database = options.required_non_blank("db")?;
    let cycle_id = options.required_non_blank("cycle-id")?;
    let record_id = options.required_non_blank("record-id")?;
    let bootstrap_root_argument = options.required_non_blank("repo-root")?;
    let project_roots = crate::project_context::resolve_project_roots(bootstrap_root_argument)?;
    let bootstrap_root = project_roots.bootstrap_root().as_path();
    let project_root = project_roots.project_root().as_path();
    require_exact_cycle_database(bootstrap_root, cycle_id, Path::new(database))?;
    let summary_body = exact_summary_body(raw_summary_body)?;
    let evidence = open_evidence(database)?;
    let records = evidence.read_cycle(cycle_id)?;
    let authority = open_control(database)?.recovery_authority(cycle_id)?;
    let project_text =
        project_root.to_str().ok_or("final close project root is not valid UTF-8")?;
    if authority.repository_root() != project_text {
        return Err("final close repository root differs from durable cycle authority".into());
    }
    let (state, order, captured_at) = mutation_state(&records, record_id)?;
    if let Some(stored) = records.get(order) {
        if stored.source().record_id() != record_id
            || stored.source().kind() != CanonicalSourceKind::FinalClose
        {
            return Err("final-close recovery selected a different canonical source".into());
        }
        let stored_evidence = FinalReportEvidence::decode(stored.source().payload())?;
        validate_final_close_replay_fields(&options, summary_body.as_str(), &stored_evidence)?;
        let appended =
            open_close(database)?.final_close(state, order as u64, stored.source().clone())?;
        let completion = FinalCloseCompletion::from_append(&appended);
        if completion.receipt().disposition() != CommitDisposition::AlreadyPresent {
            return Err("final-close recovery did not return the stored append".into());
        }
        return write_final_close_completion(completion, &mut io::stdout().lock());
    }
    let rationale = options.required_non_blank("rationale")?;
    let (outcome, missing_evidence, residual_risks) = normal_final_close_fields(&options)?;
    let prefix = &records[..order];
    let lineage = final_close_lineage(prefix)?;
    let reviewed =
        prefix.iter().map(|record| record.source().record_id().to_owned()).collect::<Vec<_>>();
    let final_input = FinalReportEvidenceInput {
        cycle_id: cycle_id.to_owned(),
        stage9_close_record_id: lineage.report_record.source().record_id().to_owned(),
        stage9_judgment_record_id: lineage.stage9_judgment.source().record_id().to_owned(),
        presentation: lineage
            .presentation_record
            .map(|record| {
                FinalReportPresentationRef::new(
                    record.source().record_id(),
                    record.source().payload_hash(),
                )
            })
            .transpose()?,
        reviewed_source_record_ids: reviewed.clone(),
        artifact_manifest_hash: lineage.report.artifact_manifest_hash(),
        outcome,
        report_location: lineage
            .report
            .report_location()
            .ok_or("complete report lacks its index artifact")?
            .to_owned(),
        rationale: rationale.to_owned(),
        user_summary_input: summary_body,
        missing_evidence,
        residual_risks,
    };
    let base_evidence = FinalReportEvidence::new(state, final_input.clone())?;
    let turn_id = durable_root_turn(prefix, &authority)?;
    crate::codex_hook_entrypoint::project_documents::require_normal_closeout(
        bootstrap_root, project_root, cycle_id, prefix, authority.runtime_session_id(), turn_id,
    )?;
    let base_source = source(
        record_id,
        cycle_id,
        CanonicalStage::FinalReport,
        CanonicalRole::Orchestra,
        CanonicalSourceKind::FinalClose,
        captured_at,
        root_provenance(&authority, turn_id)?,
        reviewed,
        base_evidence.encode(),
    )?;
    let close = open_close(database)?;
    let completion = append_current_final_close(
        state,
        final_input,
        base_source,
        |source| Ok(close.prepare_final_close(state, order as u64, source)?),
        |prepared| {
            Ok(crate::project_report_entrypoint::acquire_stage10_report_access(
                bootstrap_root,
                project_root,
                bootstrap_root_argument,
                cycle_id,
                prepared.current_publication_id(),
                prepared.current_pointer_sha256(),
            )?)
        },
        |prepared, source| {
            let appended = close.append_prepared_final_close(prepared, source)?;
            Ok(FinalCloseCompletion::from_append(&appended))
        },
    )?;
    write_final_close_completion(completion, &mut io::stdout().lock())
}

fn context_json(database_path: &str, cycle_id: &str) -> CliResult<String> {
    let snapshot = ody_evidence_db::CanonicalEvidenceStoreFactory.load_snapshot(database_path, cycle_id)?;
    let authority = ControlBoundaryService::recovery_authority_from_snapshot(snapshot.records())?;
    let root_turn = durable_root_turn(snapshot.records(), &authority)?;
    Ok(serde_json::json!({"cycle_id":cycle_id,"repository_root":authority.repository_root(),
        "runtime_session_id":authority.runtime_session_id(),"root_turn_id":root_turn,
        "root_logical_agent_id":authority.root_logical_agent_id()}).to_string())
}

fn print_verification(database_path: &str, cycle_id: &str) -> CliResult<()> {
    let evidence = open_read_only_evidence(database_path)?;
    let row_count = evidence.read_cycle(cycle_id)?.len();
    drop(evidence);

    let close = CloseLifecycleService::new(
        ody_evidence_db::CanonicalEvidenceStoreFactory.open_read_only(database_path)?,
    );
    let verified = close.validate_exact_final_close(cycle_id)?;
    println!(
        "{{\"cycle_id\":{},\"row_count\":{},\"outcome\":{},\"report_location\":{},\"user_summary_input\":{}}}",
        json_string(cycle_id),
        row_count,
        json_string(&format!("{:?}", verified.outcome())),
        json_string(verified.report_location()),
        json_string(verified.user_summary_input())
    );
    Ok(())
}

fn open_read_only_evidence(database: &str) -> CliResult<CanonicalEvidenceService> {
    Ok(CanonicalEvidenceService::new(
        ody_evidence_db::CanonicalEvidenceStoreFactory.open_read_only(database)?,
    ))
}

fn open_evidence(database: &str) -> CliResult<CanonicalEvidenceService> {
    Ok(CanonicalEvidenceService::new(
        ody_evidence_db::CanonicalEvidenceStoreFactory.open_existing(database)?,
    ))
}

fn open_control(database: &str) -> CliResult<ControlBoundaryService> {
    Ok(ControlBoundaryService::new(open_evidence(database)?))
}

fn open_delegated(database: &str) -> CliResult<DelegatedLifecycleService> {
    Ok(DelegatedLifecycleService::new(
        ody_evidence_db::CanonicalEvidenceStoreFactory.open_existing(database)?,
    ))
}

fn open_close(database: &str) -> CliResult<CloseLifecycleService> {
    Ok(CloseLifecycleService::new(
        ody_evidence_db::CanonicalEvidenceStoreFactory.open_existing(database)?,
    ))
}

fn passed(detail: &str) -> CliResult<CloseCheck> {
    Ok(CloseCheck::new(CloseCheckOutcome::Passed, detail)?)
}

fn optional_value<'a>(options: &'a CliOptions, key: &str) -> CliResult<Option<&'a str>> {
    let Some(value) = options.value(key) else {
        return Ok(None);
    };
    if value.trim().is_empty() {
        Err(format!("--{key} must not be blank").into())
    } else {
        Ok(Some(value))
    }
}

fn approval_authority(record: &StoredCanonicalSource) -> CliResult<DelegatedApprovalAuthority> {
    let Some(PersistedCycleAction::WaitResume(action)) = record.action() else {
        return Err("approval record lacks its typed wait-resume authority".into());
    };
    let payload =
        action.authority_payload().ok_or("approval record lacks approved-scope authority")?;
    Ok(DelegatedApprovalAuthority::decode(payload)?)
}

fn stored_anchor(
    database: &str,
    cycle_id: &str,
    record: &StoredCanonicalSource,
) -> CliResult<CanonicalAnchorV1> {
    let receipt = CanonicalCommitReceipt::new(
        CommitDisposition::AlreadyPresent,
        record.order(),
        record.source().envelope_hash(),
        record.after_state(),
    );
    crate::project_history_entrypoint::canonical_anchor(
        Path::new(database),
        cycle_id,
        record.source(),
        receipt,
    )
}

fn mutation_state(
    records: &[StoredCanonicalSource],
    record_id: &str,
) -> CliResult<(CycleState, usize, String)> {
    let position = records
        .iter()
        .position(|record| record.source().record_id() == record_id)
        .unwrap_or(records.len());
    let state = replay_prefix(&records[..position])?;
    let captured_at = records
        .get(position)
        .map_or_else(captured_at, |record| record.source().captured_at().to_owned());
    Ok((state, position, captured_at))
}

fn replay_prefix(records: &[StoredCanonicalSource]) -> CliResult<CycleState> {
    let mut state = CycleState::start();
    for record in records {
        state = record.validate_replay(state)?;
    }
    Ok(state)
}

#[allow(clippy::too_many_arguments)]
fn source(
    record_id: &str,
    cycle_id: &str,
    stage: CanonicalStage,
    role: CanonicalRole,
    kind: CanonicalSourceKind,
    captured_at: String,
    runtime: RuntimeProvenance,
    related_source_record_ids: Vec<String>,
    payload: Vec<u8>,
) -> CliResult<CanonicalSourceEnvelope> {
    let hash = Sha256Digest::of_payload(&payload);
    Ok(CanonicalSourceEnvelope::new(
        CanonicalSourceInput {
            record_id: record_id.to_owned(),
            cycle_id: cycle_id.to_owned(),
            source_ref: format!("xavi-bootstrap:{record_id}:{hash}"),
            stage,
            role,
            kind,
            captured_at,
            runtime,
            related_source_record_ids,
        },
        payload,
    )?)
}

fn root_provenance(
    authority: &ody_domain::canonical_control::RecoveryAuthority,
    turn_id: &str,
) -> CliResult<RuntimeProvenance> {
    Ok(RuntimeProvenance::new(
        known("runtime_session_ref", authority.runtime_session_id())?,
        known("runtime_turn_ref", turn_id)?,
        known("logical_agent_id", authority.root_logical_agent_id())?,
        ProvenanceRef::Unavailable,
        ProvenanceRef::NotApplicable,
    ))
}

pub(crate) fn durable_root_turn<'a>(
    records: &'a [StoredCanonicalSource],
    authority: &RecoveryAuthority,
) -> CliResult<&'a str> {
    records
        .iter()
        .enumerate()
        .rev()
        .find_map(|(position, record)| {
            let runtime = record.source().runtime();
            let exact_session =
                runtime.runtime_session_ref().value() == Some(authority.runtime_session_id());
            (exact_session && stored_source_is_formal_turn(records, position))
                .then(|| runtime.runtime_turn_ref().value())
                .flatten()
        })
        .or_else(|| {
            records.iter().rev().find_map(|record| {
                let runtime = record.source().runtime();
                (runtime.runtime_session_ref().value() == Some(authority.runtime_session_id())
                    && runtime.logical_agent_id().value()
                        == Some(authority.root_logical_agent_id()))
                .then(|| runtime.runtime_turn_ref().value())
                .flatten()
            })
        })
        .ok_or_else(|| "job cycle mutation requires one durable actual root turn".into())
}

fn known(field: &'static str, value: &str) -> CliResult<ProvenanceRef> {
    Ok(ProvenanceRef::known(field, value)?)
}

fn judgment(value: &str, active_stage: CanonicalStage) -> CliResult<(JudgmentKind, NextDecision)> {
    match value {
        "request-accepted" => {
            Ok((JudgmentKind::RequestAccepted, NextDecision::Enter(CanonicalStage::OrchestraPlan)))
        }
        "plan-ready" => Ok((
            JudgmentKind::PlanReadyForApproval,
            NextDecision::Wait {
                reason: WaitReason::UserApproval,
                resume_at: CanonicalStage::UserApproval,
            },
        )),
        "clarification-required" => Ok((
            JudgmentKind::ClarificationRequired,
            NextDecision::Wait { reason: WaitReason::UserClarification, resume_at: active_stage },
        )),
        "approved" => Ok((
            JudgmentKind::Approved,
            NextDecision::Enter(CanonicalStage::ImplementationPlanning),
        )),
        "accepted-for-codegen" => Ok((
            JudgmentKind::AcceptedForCodegen,
            NextDecision::Enter(CanonicalStage::Implementation),
        )),
        "accepted-for-review" => {
            Ok((JudgmentKind::AcceptedForReview, NextDecision::Enter(CanonicalStage::Review)))
        }
        "accepted-fix-list" => {
            Ok((JudgmentKind::AcceptedFixList, NextDecision::Enter(CanonicalStage::Correction)))
        }
        "accepted-for-test" => {
            Ok((JudgmentKind::AcceptedForTest, NextDecision::Enter(CanonicalStage::Verification)))
        }
        "accepted-incomplete-for-report" => Ok((JudgmentKind::AcceptedIncompleteForReport,
            NextDecision::Enter(CanonicalStage::ReportClose))),
        "accepted-for-report" => {
            Ok((JudgmentKind::AcceptedForReport, NextDecision::Enter(CanonicalStage::ReportClose)))
        }
        "verification-correction-required" => Ok((
            JudgmentKind::VerificationCorrectionRequired,
            NextDecision::Enter(CanonicalStage::Correction),
        )),
        "verification-plan-revision-required" => Ok((
            JudgmentKind::VerificationPlanRevisionRequired,
            NextDecision::Enter(CanonicalStage::OrchestraPlan),
        )),
        "accepted-for-close-operations" => {
            Ok((JudgmentKind::AcceptedForCloseOperations, NextDecision::ContinueReportClose))
        }
        "plan-revision-required" => {
            Ok((JudgmentKind::PlanRevisionRequired, NextDecision::RetryCurrent))
        }
        "correction-requires-stage2" => Ok((
            JudgmentKind::CorrectionRequiresStage2,
            NextDecision::Enter(CanonicalStage::OrchestraPlan),
        )),
        "retry-planning" => Ok((JudgmentKind::RetryPlanning, NextDecision::RetryCurrent)),
        "retry-codegen" => Ok((JudgmentKind::RetryCodegen, NextDecision::RetryCurrent)),
        "retry-review" => Ok((JudgmentKind::RetryReview, NextDecision::RetryCurrent)),
        "retry-correction" => Ok((JudgmentKind::RetryCorrection, NextDecision::RetryCurrent)),
        "retry-test" => Ok((JudgmentKind::RetryTest, NextDecision::RetryCurrent)),
        "retry-report" => Ok((JudgmentKind::RetryReport, NextDecision::RetryCurrent)),
        "rejected" => Ok((JudgmentKind::Rejected, NextDecision::RemainBlocked)),
        "failed" => Ok((JudgmentKind::Failed, NextDecision::RemainBlocked)),
        "blocked" => Ok((JudgmentKind::Blocked, NextDecision::RemainBlocked)),
        "incomplete" => Ok((JudgmentKind::Incomplete, NextDecision::RemainBlocked)),
        _ => Err(format!("unsupported job cycle judgment kind: {value:?}").into()),
    }
}

fn final_outcome(value: &str) -> CliResult<FinalReportOutcome> {
    match value {
        "complete" => Ok(FinalReportOutcome::Complete),
        "failed" => Ok(FinalReportOutcome::Failed),
        "blocked" => Ok(FinalReportOutcome::Blocked),
        "incomplete" => Ok(FinalReportOutcome::Incomplete),
        _ => Err(format!("unsupported final report outcome: {value:?}").into()),
    }
}

const fn final_outcome_token(outcome: FinalReportOutcome) -> &'static str {
    match outcome {
        FinalReportOutcome::Complete => "complete",
        FinalReportOutcome::Failed => "failed",
        FinalReportOutcome::Blocked => "blocked",
        FinalReportOutcome::Incomplete => "incomplete",
    }
}

fn normal_final_close_fields(
    options: &CliOptions,
) -> CliResult<(FinalReportOutcome, Vec<String>, Vec<String>)> {
    if options.value("outcome").is_some() {
        return Err("--outcome is accepted only for exact replay of a durable FinalClose".into());
    }
    if options.value("missing-evidence").is_some() {
        return Err(
            "--missing-evidence is accepted only for exact replay of a durable FinalClose".into()
        );
    }
    let residual_risks =
        optional_value(options, "residual-risk")?.into_iter().map(str::to_owned).collect();
    Ok((FinalReportOutcome::Complete, Vec::new(), residual_risks))
}

fn is_delegated_stage(stage: CanonicalStage) -> bool {
    matches!(
        stage,
        CanonicalStage::ImplementationPlanning
            | CanonicalStage::Implementation
            | CanonicalStage::Review
            | CanonicalStage::Correction
            | CanonicalStage::Verification
            | CanonicalStage::ReportClose
    )
}


fn validate_exact_plan_input(
    raw_plan: Vec<u8>,
    expected_sha256: &str,
    expected_byte_length: usize,
    revision: &str,
) -> CliResult<DelegatedPlanAuthority> {
    if raw_plan.len() != expected_byte_length {
        return Err("job cycle plan stdin byte length does not match --plan-byte-length".into());
    }
    if Sha256Digest::of_payload(&raw_plan).to_string() != expected_sha256 {
        return Err("job cycle plan stdin SHA-256 does not match --plan-sha256".into());
    }
    let plan_text = String::from_utf8(raw_plan)
        .map_err(|_| "job cycle plan stdin must be exact UTF-8 plan text")?;
    Ok(DelegatedPlanAuthority::new(plan_text, revision)?)
}

fn print_receipt(cycle_id: &str, receipt: CanonicalCommitReceipt) {
    println!(
        "{{\"cycle_id\":{},\"order\":{},\"disposition\":{},\"envelope_hash\":{}}}",
        json_string(cycle_id),
        receipt.order(),
        json_string(&format!("{:?}", receipt.disposition())),
        json_string(&receipt.envelope_hash().to_string())
    );
}

fn print_presentation_receipt(
    cycle_id: &str,
    receipt: CanonicalCommitReceipt,
    evidence: &ReportPresentationEvidence,
) {
    let server_url = evidence.server_url().map_or_else(|| "null".to_owned(), json_string);
    println!(
        "{{\"cycle_id\":{},\"order\":{},\"disposition\":{},\"envelope_hash\":{},\
         \"publication_id\":{},\"server_url\":{},\"server_outcome\":{},\
         \"server_detail\":{},\"browser_mode\":\"app_owned_private_chrome\",\
         \"browser_outcome\":{},\"browser_detail\":{}}}",
        json_string(cycle_id),
        receipt.order(),
        json_string(&format!("{:?}", receipt.disposition())),
        json_string(&receipt.envelope_hash().to_string()),
        json_string(evidence.publication_id()),
        server_url,
        json_string(presentation_outcome_text(evidence.server().outcome())),
        json_string(evidence.server().detail()),
        json_string(presentation_outcome_text(evidence.browser().outcome())),
        json_string(evidence.browser().detail()),
    );
}

const fn presentation_outcome_text(outcome: PresentationAttemptOutcome) -> &'static str {
    match outcome {
        PresentationAttemptOutcome::Succeeded => "succeeded",
        PresentationAttemptOutcome::Failed => "failed",
        PresentationAttemptOutcome::Blocked => "blocked",
    }
}

fn require_exact_cycle_database(
    bootstrap_root: &Path,
    cycle_id: &str,
    supplied_database: &Path,
) -> CliResult<()> {
    let mut components = Path::new(cycle_id).components();
    if !matches!(components.next(), Some(Component::Normal(value)) if value.to_str() == Some(cycle_id))
        || components.next().is_some()
    {
        return Err("logical job cycle identity is not one safe path component".into());
    }
    let expected_bootstrap_database =
        bootstrap_root.join(".xavi/cycles").join(cycle_id).join("canonical.sqlite3");
    for (label, path) in [
        ("supplied canonical database", supplied_database),
        ("repository job cycle database", expected_bootstrap_database.as_path()),
    ] {
        let metadata = std::fs::symlink_metadata(path)?;
        if metadata.file_type().is_symlink() || !metadata.file_type().is_file() {
            return Err(format!("{label} is not one regular non-symlink file").into());
        }
    }
    if std::fs::canonicalize(supplied_database)?
        != std::fs::canonicalize(&expected_bootstrap_database)?
    {
        return Err("supplied canonical database is not the repository cycle database".into());
    }
    Ok(())
}

fn captured_at() -> String {
    let nanos =
        SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |duration| duration.as_nanos());
    format!("unix-nanos:{nanos}")
}
