use std::num::NonZeroU64;

use super::*;
use crate::canonical_cycle::JudgmentKind;
use crate::canonical_evidence::Sha256Digest;
use crate::operational_token_usage::{
    OperationalTokenExecutionInterval, OperationalTokenExecutionIntervals,
    OperationalTokenUsageUnavailableReason,
};
use crate::project_history::{
    CANONICAL_EVIDENCE_APPLICATION_ID_V1, CANONICAL_EVIDENCE_USER_VERSION_V1, CanonicalAnchorV1,
    CanonicalDatabaseIdentityV1,
};

fn nonzero(value: u64) -> NonZeroU64 {
    NonZeroU64::new(value).expect("fixture sequence must be positive")
}

fn anchor(cycle: &str, order: u64) -> CanonicalAnchorV1 {
    CanonicalAnchorV1::new(
        format!("{cycle}-record-{order}"),
        order,
        Sha256Digest::of_payload(format!("{cycle}-envelope-{order}").as_bytes()),
        Sha256Digest::of_payload(format!("{cycle}-state-{order}").as_bytes()),
        1,
        Sha256Digest::of_payload(format!("{cycle}-prefix-{order}").as_bytes()),
    )
    .expect("fixture anchor must validate")
}

fn overview() -> DeveloperOverview {
    let value = || ReportEvidence::not_observed("not observed at cutoff").unwrap();
    DeveloperOverview::new(value(), value(), value(), value(), value(), value())
}

#[allow(clippy::too_many_arguments)]
fn first_class_segment(
    cycle_id: &str,
    project_cycle_sequence: u64,
    segment_id: &str,
    session_work_sequence: u64,
    cycle_segment_sequence: u64,
    entrance: SegmentEntrance,
    exit: SegmentExit,
    entry_order: u64,
    cutoff_order: u64,
) -> CycleSegmentReport {
    CycleSegmentReport::new(
        cycle_id,
        SequenceEvidence::Observed(nonzero(project_cycle_sequence)),
        ReportInputIdentity::first_class(segment_id).unwrap(),
        SequenceEvidence::Observed(nonzero(session_work_sequence)),
        SequenceEvidence::Observed(nonzero(cycle_segment_sequence)),
        entrance,
        exit,
        anchor(cycle_id, entry_order),
        anchor(cycle_id, cutoff_order),
        overview(),
        vec![],
        vec![],
    )
    .expect("first-class fixture segment must validate")
}

fn legacy_segment(
    cycle_id: &str,
    start_order: u64,
    end_order: u64,
    project_cycle_sequence: u64,
    session_work_sequence: u64,
    cycle_segment_sequence: u64,
) -> CycleSegmentReport {
    let derived = |value| {
        SequenceEvidence::legacy_derived(nonzero(value), "presentation-only test order").unwrap()
    };
    CycleSegmentReport::new(
        cycle_id,
        derived(project_cycle_sequence),
        ReportInputIdentity::legacy_range(
            cycle_id,
            nonzero(start_order),
            nonzero(end_order),
            "canonical runtime_session_ref=Known(session-1)",
            "maximal contiguous Stage 1-9 test range",
        )
        .unwrap(),
        derived(session_work_sequence),
        derived(cycle_segment_sequence),
        SegmentEntrance::UnsequencedLegacy,
        SegmentExit::Incomplete,
        anchor(cycle_id, start_order),
        anchor(cycle_id, end_order),
        overview(),
        vec![],
        vec![],
    )
    .expect("legacy fixture segment must validate")
}

fn history_cutoff() -> ProjectHistoryReportCutoff {
    ProjectHistoryReportCutoff::new(
        nonzero(9),
        Sha256Digest::of_payload(b"event"),
        Sha256Digest::of_payload(b"state"),
    )
}

fn database(cycle_id: &str) -> CanonicalDatabaseIdentityV1 {
    CanonicalDatabaseIdentityV1::new(
        CANONICAL_EVIDENCE_APPLICATION_ID_V1,
        CANONICAL_EVIDENCE_USER_VERSION_V1,
        cycle_id,
    )
    .expect("fixture database identity must validate")
}

fn adoption_boundary() -> Stage9ReportBoundary {
    Stage9ReportBoundary::new("cycle-a", anchor("cycle-a", 1), history_cutoff())
        .expect("fixture boundary must validate")
}

#[test]
fn adoption_snapshot_hash_is_stable_under_input_order_and_covers_exact_heads() {
    let cycle_a = AdoptedCycleHead::new(database("cycle-a"), anchor("cycle-a", 2));
    let cycle_b = AdoptedCycleHead::new(database("cycle-b"), anchor("cycle-b", 4));
    let forward =
        AdoptionSnapshot::new(adoption_boundary(), vec![cycle_a.clone(), cycle_b.clone()]).unwrap();
    let reversed = AdoptionSnapshot::new(adoption_boundary(), vec![cycle_b, cycle_a]).unwrap();

    assert_eq!(forward, reversed);
    assert_eq!(forward.logical_snapshot_hash(), reversed.logical_snapshot_hash());
    assert_eq!(
        forward.cycle_heads().iter().map(|cycle| cycle.database().cycle_id()).collect::<Vec<_>>(),
        vec!["cycle-a", "cycle-b"]
    );

    let changed_prefix = CanonicalAnchorV1::new(
        "cycle-a-record-2",
        2,
        Sha256Digest::of_payload(b"cycle-a-envelope-2"),
        Sha256Digest::of_payload(b"cycle-a-state-2"),
        1,
        Sha256Digest::of_payload(b"changed-prefix"),
    )
    .unwrap();
    let changed = AdoptionSnapshot::new(
        adoption_boundary(),
        vec![
            AdoptedCycleHead::new(database("cycle-a"), changed_prefix),
            AdoptedCycleHead::new(database("cycle-b"), anchor("cycle-b", 4)),
        ],
    )
    .unwrap();
    assert_ne!(forward.logical_snapshot_hash(), changed.logical_snapshot_hash());
}

#[test]
fn one_logical_cycle_continues_across_three_ordered_sessions() {
    let first = first_class_segment(
        "cycle-1",
        1,
        "segment-1",
        1,
        1,
        SegmentEntrance::Origin,
        SegmentExit::continues_to("segment-2").unwrap(),
        1,
        2,
    );
    let second = first_class_segment(
        "cycle-1",
        1,
        "segment-2",
        1,
        2,
        SegmentEntrance::continued_from("segment-1").unwrap(),
        SegmentExit::continues_to("segment-3").unwrap(),
        3,
        4,
    );
    let third = first_class_segment(
        "cycle-1",
        1,
        "segment-3",
        1,
        3,
        SegmentEntrance::continued_from("segment-2").unwrap(),
        SegmentExit::Stage9SnapshotCutoff,
        5,
        6,
    );
    let boundary =
        Stage9ReportBoundary::new("cycle-1", third.cutoff().clone(), history_cutoff()).unwrap();
    let sessions = vec![
        FormalSessionReport::new("session-3", SequenceEvidence::Observed(nonzero(3)), vec![third])
            .unwrap(),
        FormalSessionReport::new("session-1", SequenceEvidence::Observed(nonzero(1)), vec![first])
            .unwrap(),
        FormalSessionReport::new("session-2", SequenceEvidence::Observed(nonzero(2)), vec![second])
            .unwrap(),
    ];

    let report =
        ProjectDevelopmentReport::new("project-v2", boundary, history_cutoff(), sessions, vec![])
            .unwrap();

    assert_eq!(
        report.sessions().iter().map(FormalSessionReport::session_id).collect::<Vec<_>>(),
        vec!["session-1", "session-2", "session-3"]
    );
    assert_eq!(
        (
            report.formal_session_count(),
            report.logical_cycle_count(),
            report.first_class_segment_count(),
        ),
        (3, 1, 3)
    );
    let ordered =
        report.sessions().iter().flat_map(FormalSessionReport::segments).collect::<Vec<_>>();
    assert_eq!(ordered[0].cutoff().cycle_order() + 1, ordered[1].entry_anchor().cycle_order());
    assert_eq!(ordered[1].cutoff().cycle_order() + 1, ordered[2].entry_anchor().cycle_order());
    assert!(matches!(
        ordered[1].entrance(),
        SegmentEntrance::ContinuedFrom { segment_id } if segment_id == "segment-1"
    ));
    assert!(matches!(
        ordered[0].exit(),
        SegmentExit::ContinuesTo { segment_id } if segment_id == "segment-2"
    ));
    assert!(matches!(
        ordered[2].entrance(),
        SegmentEntrance::ContinuedFrom { segment_id } if segment_id == "segment-2"
    ));
}

#[test]
fn one_session_orders_three_logical_cycles_by_session_work_sequence() {
    let third = first_class_segment(
        "cycle-3",
        3,
        "cycle-3-segment",
        3,
        1,
        SegmentEntrance::Origin,
        SegmentExit::Stage9SnapshotCutoff,
        1,
        3,
    );
    let boundary =
        Stage9ReportBoundary::new("cycle-3", third.cutoff().clone(), history_cutoff()).unwrap();
    let session = FormalSessionReport::new(
        "session-1",
        SequenceEvidence::Observed(nonzero(1)),
        vec![
            third,
            first_class_segment(
                "cycle-1",
                1,
                "cycle-1-segment",
                1,
                1,
                SegmentEntrance::Origin,
                SegmentExit::Incomplete,
                1,
                2,
            ),
            first_class_segment(
                "cycle-2",
                2,
                "cycle-2-segment",
                2,
                1,
                SegmentEntrance::Origin,
                SegmentExit::Incomplete,
                1,
                4,
            ),
        ],
    )
    .unwrap();

    let report = ProjectDevelopmentReport::new(
        "project-v2",
        boundary,
        history_cutoff(),
        vec![session],
        vec![],
    )
    .unwrap();

    assert_eq!(
        report.sessions()[0]
            .segments()
            .iter()
            .map(CycleSegmentReport::logical_cycle_id)
            .collect::<Vec<_>>(),
        vec!["cycle-1", "cycle-2", "cycle-3"]
    );
    assert_eq!(
        (
            report.formal_session_count(),
            report.logical_cycle_count(),
            report.first_class_segment_count(),
        ),
        (1, 3, 3)
    );
}

#[test]
fn legacy_ranges_require_unsequenced_entrance_and_exact_endpoint_anchors() {
    let unavailable = || SequenceEvidence::unavailable("legacy order unavailable").unwrap();
    let identity = || {
        ReportInputIdentity::legacy_range(
            "legacy-cycle",
            nonzero(3),
            nonzero(5),
            "canonical legacy trace",
            "exact retained range",
        )
        .unwrap()
    };
    let build = |entrance, exit, entry_order| {
        CycleSegmentReport::new(
            "legacy-cycle",
            unavailable(),
            identity(),
            unavailable(),
            unavailable(),
            entrance,
            exit,
            anchor("legacy-cycle", entry_order),
            anchor("legacy-cycle", 5),
            overview(),
            vec![],
            vec![],
        )
    };

    let valid = build(SegmentEntrance::UnsequencedLegacy, SegmentExit::Incomplete, 3).unwrap();
    assert_eq!(valid.entry_anchor().cycle_order(), 3);
    assert_eq!(valid.cutoff().cycle_order(), 5);
    assert_eq!(
        build(SegmentEntrance::Origin, SegmentExit::Incomplete, 3).unwrap_err(),
        ProjectReportValidationError::InvalidHierarchy(
            "legacy ranges require an unsequenced entrance"
        )
    );
    assert_eq!(
        build(SegmentEntrance::UnsequencedLegacy, SegmentExit::Incomplete, 4).unwrap_err(),
        ProjectReportValidationError::InvalidHierarchy(
            "legacy identity and anchors must match its exact canonical range"
        )
    );
    assert_eq!(
        build(
            SegmentEntrance::UnsequencedLegacy,
            SegmentExit::continues_to("fabricated-successor").unwrap(),
            3,
        )
        .unwrap_err(),
        ProjectReportValidationError::InvalidHierarchy(
            "legacy ranges cannot claim a first-class successor"
        )
    );
}

#[test]
fn continuation_allows_an_explicit_nonoverlapping_gap_between_ranges() {
    let first = first_class_segment(
        "cycle-1",
        1,
        "segment-1",
        1,
        1,
        SegmentEntrance::Origin,
        SegmentExit::continues_to("segment-2").unwrap(),
        1,
        2,
    );
    let second = first_class_segment(
        "cycle-1",
        1,
        "segment-2",
        1,
        2,
        SegmentEntrance::continued_from("segment-1").unwrap(),
        SegmentExit::Stage9SnapshotCutoff,
        4,
        5,
    );
    let boundary =
        Stage9ReportBoundary::new("cycle-1", second.cutoff().clone(), history_cutoff()).unwrap();
    let sessions = vec![
        FormalSessionReport::new("session-1", SequenceEvidence::Observed(nonzero(1)), vec![first])
            .unwrap(),
        FormalSessionReport::new("session-2", SequenceEvidence::Observed(nonzero(2)), vec![second])
            .unwrap(),
    ];

    ProjectDevelopmentReport::new("project-v2", boundary, history_cutoff(), sessions, vec![])
        .unwrap();
}

#[test]
fn continuation_rejects_nonreciprocal_segment_identities() {
    let first = first_class_segment(
        "cycle-1",
        1,
        "segment-1",
        1,
        1,
        SegmentEntrance::Origin,
        SegmentExit::continues_to("different-segment").unwrap(),
        1,
        2,
    );
    let second = first_class_segment(
        "cycle-1",
        1,
        "segment-2",
        1,
        2,
        SegmentEntrance::continued_from("segment-1").unwrap(),
        SegmentExit::Stage9SnapshotCutoff,
        3,
        4,
    );
    let boundary =
        Stage9ReportBoundary::new("cycle-1", second.cutoff().clone(), history_cutoff()).unwrap();
    let sessions = vec![
        FormalSessionReport::new("session-1", SequenceEvidence::Observed(nonzero(1)), vec![first])
            .unwrap(),
        FormalSessionReport::new("session-2", SequenceEvidence::Observed(nonzero(2)), vec![second])
            .unwrap(),
    ];

    assert_eq!(
        ProjectDevelopmentReport::new("project-v2", boundary, history_cutoff(), sessions, vec![],)
            .unwrap_err(),
        ProjectReportValidationError::InvalidHierarchy(
            "continued segments require reciprocal immediate-predecessor identities"
        )
    );
}

#[test]
fn observed_session_accepts_legacy_ranges_beside_its_first_class_segment() {
    let first_class = first_class_segment(
        "cycle-first-class",
        1,
        "segment-first-class",
        1,
        1,
        SegmentEntrance::Origin,
        SegmentExit::Incomplete,
        1,
        2,
    );
    let legacy = legacy_segment("cycle-legacy", 1, 3, 2, 2, 1);

    let session = FormalSessionReport::new(
        "session-1",
        SequenceEvidence::Observed(nonzero(1)),
        vec![legacy, first_class],
    )
    .expect("an observed session may retain correlated legacy evidence");

    assert_eq!(session.project_sequence(), &SequenceEvidence::Observed(nonzero(1)));
    assert!(!session.segments()[0].input_identity().is_legacy());
    assert!(session.segments()[1].input_identity().is_legacy());
    assert!(matches!(session.segments()[1].entrance(), SegmentEntrance::UnsequencedLegacy));
    assert!(matches!(session.segments()[1].exit(), SegmentExit::Incomplete));
}

#[test]
fn legacy_derived_sessions_remain_legacy_only() {
    let first_class = first_class_segment(
        "cycle-first-class",
        1,
        "segment-first-class",
        1,
        1,
        SegmentEntrance::Origin,
        SegmentExit::Incomplete,
        1,
        2,
    );

    assert_eq!(
        FormalSessionReport::new(
            "session-legacy",
            SequenceEvidence::legacy_derived(nonzero(2), "presentation-only test order").unwrap(),
            vec![first_class],
        )
        .unwrap_err(),
        ProjectReportValidationError::InvalidHierarchy(
            "session and segment sequence provenance differ"
        )
    );
}

#[test]
fn formal_sessions_reject_unsequenced_legacy_ranges() {
    let unavailable = || SequenceEvidence::unavailable("legacy order unavailable").unwrap();
    let legacy = CycleSegmentReport::new(
        "legacy-cycle",
        unavailable(),
        ReportInputIdentity::legacy_range(
            "legacy-cycle",
            nonzero(1),
            nonzero(2),
            "canonical runtime_session_ref=Unavailable",
            "maximal contiguous Stage 1-9 test range",
        )
        .unwrap(),
        unavailable(),
        unavailable(),
        SegmentEntrance::UnsequencedLegacy,
        SegmentExit::Incomplete,
        anchor("legacy-cycle", 1),
        anchor("legacy-cycle", 2),
        overview(),
        vec![],
        vec![],
    )
    .unwrap();

    assert_eq!(
        FormalSessionReport::new(
            "session-observed",
            SequenceEvidence::Observed(nonzero(1)),
            vec![
                first_class_segment(
                    "cycle-first-class",
                    1,
                    "segment-first-class",
                    1,
                    1,
                    SegmentEntrance::Origin,
                    SegmentExit::Incomplete,
                    1,
                    2,
                ),
                legacy,
            ],
        )
        .unwrap_err(),
        ProjectReportValidationError::InvalidHierarchy(
            "formal sessions require sequenced legacy ranges"
        )
    );
}

#[test]
fn project_report_accepts_only_same_cycle_token_interval_before_stage9_boundary() {
    let build = |interval_cycle_id: &str, interval_cutoff_order: u64| {
        let stage9_order = 9;
        let segment = first_class_segment(
            "cycle-a",
            1,
            "segment-a",
            1,
            1,
            SegmentEntrance::Origin,
            SegmentExit::Stage9SnapshotCutoff,
            1,
            stage9_order,
        );
        let boundary = Stage9ReportBoundary::new(
            "cycle-a",
            anchor("cycle-a", stage9_order),
            history_cutoff(),
        )
        .expect("fixture Stage 9 boundary must validate");
        let interval = OperationalTokenExecutionInterval::unavailable(
            1,
            CanonicalStage::UserRequest,
            anchor(interval_cycle_id, 1),
            JudgmentKind::AcceptedForReport,
            anchor(interval_cycle_id, interval_cutoff_order),
            OperationalTokenUsageUnavailableReason::ExactCheckpointUnavailable,
        )
        .expect("fixture interval must validate");
        let intervals =
            OperationalTokenExecutionIntervals::new(interval_cycle_id, vec![interval])
                .expect("fixture intervals must validate");

        ProjectDevelopmentReport::new_with_stage1_through_stage8_token_intervals(
            "project-v2",
            boundary,
            history_cutoff(),
            vec![FormalSessionReport::new(
                "session-1",
                SequenceEvidence::Observed(nonzero(1)),
                vec![segment],
            )
            .expect("fixture session must validate")],
            vec![],
            Some(intervals),
        )
    };

    let accepted = build("cycle-a", 8)
        .expect("same-cycle Stage 8 cutoff before Stage 9 must be accepted");
    let retained = accepted
        .stage1_through_stage8_token_intervals()
        .expect("accepted report must retain immutable intervals");
    assert_eq!(retained.logical_cycle_id(), "cycle-a");
    assert_eq!(retained.intervals()[0].cutoff_anchor().cycle_order(), 8);

    let expected = ProjectReportValidationError::InvalidHierarchy(
        "report token intervals differ from the triggering cycle or do not precede the Stage 9 boundary",
    );
    assert_eq!(build("cycle-b", 8).unwrap_err(), expected);
    assert_eq!(build("cycle-a", 9).unwrap_err(), expected);
    assert_eq!(build("cycle-a", 10).unwrap_err(), expected);
}
