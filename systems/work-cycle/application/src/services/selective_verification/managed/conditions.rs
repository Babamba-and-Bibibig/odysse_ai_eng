//! Compose existing execution guards over one prefix. This never reserves or reads the host.
use super::*;
use crate::services::delegated_lifecycle_service::DelegatedLifecycleService;


/// Current canonical conditions; positive results are not host permission or a future lease.
pub fn view(
    injection: &CompleteDelegatedInjection,
    records: &[StoredCanonicalSource],
) -> Result<Value> {
    let context = ValidationContext::new(records);
    let work = context.plan(injection)?.ok_or("managed instruction absent")?;
    let wait = input_review::worker_wait_state(injection, records)?;
    let owner = context.cached_instruction_owner(injection).ok_or("instruction owner absent")?;
    let actor = (|| -> Result<()> {
        require(injection.target_role() == CanonicalRole::Test, "current role is not Test")?;
        require(
            records.last().is_some_and(|head| head.after_state() == injection.state_fingerprint()),
            "assignment is not at the current stage attempt",
        )?;
        DelegatedLifecycleService::executing_code_binding(records, owner.source().record_id())
            .map_err(|error| error.to_string())?;
        Ok(())
    })();
    let open = (|| -> Result<()> {
        input_review::require_unchanged(injection, records)?;
        require(
            !matches!(wait, input_review::WorkerWaitState::Sealed),
            "result already sealed; execution is closed",
        )?;
        crate::services::delegated_restriction_service::active(records, injection)?
            .deny_program_start()?;
        Ok(())
    })();
    let prerequisite_view = prerequisites::view(injection, records)?;
    // Definition3 already identifies at most the next ordered runnable candidate. Do not
    // repeat full selection validation for every terminal or blocked check in a large plan.
    let candidates: Vec<&str> = if let Some(view) = &prerequisite_view {
        view["checks"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|c| c["runnable"] == true)
            .filter_map(|c| c["id"].as_str())
            .collect()
    } else {
        work.execution_order.iter().map(String::as_str).collect()
    };
    let mut starts = Vec::new();
    for id in candidates {
        let eligible = (|| -> Result<()> {
            open.clone()?;
            require(
                context.status(&execution::run_id(injection, id))?.is_none(),
                "check already has a start claim; inspect its existing state",
            )?;
            super::allow_start(injection, records, id)
        })();
        starts.push(json!({"id":id,"selection_conditions_satisfied":eligible.is_ok(),
            "can_reserve_under_current_evidence":eligible.is_ok() && actor.is_ok(),
            "reason":eligible.err().or_else(|| actor.clone().err())}));
    }
    let seal = (|| -> Result<()> {
        input_review::require_reviewed(injection, records)?;
        require(
            !matches!(
                wait,
                input_review::WorkerWaitState::Returned | input_review::WorkerWaitState::Sealed
            ),
            "assignment already returned or sealed; read its original result",
        )?;
        for check in &work.checks {
            require(context.unresolved(&check.id)?.is_none(), "cannot seal unresolved execution")?;
        }
        prerequisites::allow_seal(&work, injection, &context)
    })();
    let can_start = starts.iter().any(|check| check["can_reserve_under_current_evidence"] == true);
    let start_reason = (!can_start).then(|| open.clone().err().or_else(|| actor.clone().err())
        .unwrap_or_else(|| "No unreserved selected check currently satisfies the execution guards; use the listed prerequisites or original run result".into()));
    Ok(
        json!({"query_grants_execution":false,"observed_through_order":records.last().map(|r| r.order().get()),
        "assignment_state":format!("{wait:?}"),"role":format!("{:?}",injection.target_role()),
        "current_actor":{"confirmed":actor.is_ok(),"reason":actor.clone().err()},
        "assignment_start_condition":{"satisfied":open.is_ok(),"reason":open.err()},
        "start":{"can_reserve_under_current_evidence":can_start,"reason":start_reason},
        "checks":starts,"prerequisites":prerequisite_view,
        "seal":{"selection_conditions_satisfied":seal.is_ok(),
            "can_seal_under_current_evidence":seal.is_ok() && actor.is_ok(),
            "reason":seal.err().or_else(|| actor.err())},
        "host_permission":"unknown","fresh_input_integrity":"rechecked-at-execution",
        "instruction":"These are current canonical conditions, not new authority. The original worker uses its original run/result command; current actor, inputs, restrictions, reservations, host permission and stop guards are checked again at execution. A sealed or returned assignment cannot resume."}),
    )
}
