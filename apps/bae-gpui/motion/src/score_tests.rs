use std::process::ExitCode;

use crate::score::{score, Verdict};
use crate::trace::*;

fn pose(revision: u64, output: u64) -> Pose {
    Pose { revision, logical_width: 640, logical_height: 480, output: Some(output) }
}

fn trace_with_slots(rate: RefreshRate, slots: &[u32]) -> Trace {
    let period = rate.period_ns().round() as u64;
    let mut trace = Trace {
        version: VERSION,
        scene: "control".into(),
        lost_records: 0,
        completed: true,
        issues: Vec::new(),
        modes: vec![OutputMode { output: 1, rate, hardware: true, fixed: true }],
        actions: vec![Action {
            name: "move".into(),
            rate,
            baseline_draw: Some(0),
            changes: Vec::new(),
        }],
        draws: Vec::new(),
        attempts: Vec::new(),
    };
    for (i, slot) in [0].into_iter().chain(slots.iter().copied()).enumerate() {
        let id = i as u64;
        let signal = 100_000 + u64::from(slot) * period;
        trace.draws.push(Draw {
            id,
            request: Some(id),
            pose: Some(pose(id, 1)),
            start_ns: signal + 2_000,
            end_ns: signal + 3_000,
            dirty_ns: Some(signal + 1_500),
            phases: None,
        });
        trace.attempts.push(Attempt {
            id,
            draw: Some(id),
            request: Some(Request { id, signal_ns: Some(signal), callback_ns: signal + 1_000 }),
            start_ns: signal + 3_500,
            end_ns: signal + 4_000,
            generation: Some(1),
            outcome: Submission::Submitted(Feedback::Delivered(Delivery {
                output: 1,
                clock: 1,
                timestamp_ns: signal + 5_000,
                monotonic_ns: Some(signal + 5_000),
                uncertainty_ns: Some(200),
                counter: Some(RefreshCounter { epoch: 0, sequence: 10 + u64::from(slot) }),
            })),
        });
        if i != 0 {
            trace.actions[0].changes.push(Change {
                slot,
                due_ns: signal,
                dispatch: Some(Dispatch {
                    at_ns: signal + 1_250,
                    pose: pose(id, 1),
                    request: id,
                    draw: Some(id),
                }),
            });
        }
    }
    trace
}

fn receipt(attempt: &mut Attempt) -> &mut Delivery {
    match &mut attempt.outcome {
        Submission::Submitted(Feedback::Delivered(delivery)) => delivery,
        _ => panic!("Expected a receipt"),
    }
}

#[test]
fn score_motion_frames() {
    for rate in [RefreshRate::Hz60, RefreshRate::Hz120] {
        for (slots, expected) in [([1, 2, 3], [1, 1, 1]), ([2, 5, 9], [2, 3, 4])] {
            let summary = score(&trace_with_slots(rate, &slots));
            assert_eq!(summary.verdict, Verdict::Pass);
            assert_eq!(summary.verdict.exit_code(), ExitCode::SUCCESS);
            let action = &summary.actions[0];
            assert_eq!(action.missed_intervals, 0);
            assert_eq!(action.dropped_changes, 0);
            assert_eq!(action.draw.map(|times| times.p95_ns), Some(1_000.0));
            assert_eq!(action.response.map(|times| times.p95_ns), Some(4_000.0));
            for (frame, intervals) in action.changes.iter().zip(expected) {
                assert_eq!(frame.expected_intervals, intervals);
                assert_eq!(
                    frame.gap_ns,
                    Some(rate.period_ns().round() as u64 * u64::from(intervals))
                );
                assert_eq!(frame.submission_ns, Some(500));
                assert_eq!(frame.work_before_submission_ns, Some(2_000));
                assert_eq!(frame.callback_to_return_ns, Some(3_000));
                assert_eq!(frame.input_to_submission_ns, Some(2_250));
                assert_eq!(frame.input_to_delivery_ns, Some(3_750));
                assert_eq!(frame.delivery_uncertainty_ns, Some(200));
            }
        }
    }

    let rate = RefreshRate::Hz120;
    let period = rate.period_ns().round() as u64;
    let mut opening_gap = trace_with_slots(rate, &(1..=21).collect::<Vec<_>>());
    for attempt in &mut opening_gap.attempts[1..] {
        let delivery = receipt(attempt);
        delivery.timestamp_ns += period;
        delivery.counter.as_mut().unwrap().sequence += 1;
    }
    let summary = score(&opening_gap);
    let action = &summary.actions[0];
    assert_eq!(action.normalized_gap.map(|times| times.p95_ns), Some(period as f64));
    assert_eq!(action.first_intervals_ns[0], Some(2 * period));
    assert_eq!(action.worst_first_interval_ns, Some(2 * period));
    assert_eq!(action.missed_intervals, 1);
    assert_eq!(summary.verdict, Verdict::Fail);
    assert_eq!(summary.verdict.exit_code(), ExitCode::from(1));

    let mut first_drop = trace_with_slots(rate, &[1, 2]);
    first_drop.attempts[1].outcome = Submission::Submitted(Feedback::Discarded);
    let summary = score(&first_drop);
    assert_eq!(summary.verdict, Verdict::Fail);
    assert_eq!(summary.actions[0].dropped_changes, 1);
    assert_eq!(summary.actions[0].first_intervals_ns, [None, None]);

    let mut retry = trace_with_slots(rate, &[1, 2]);
    let mut second_attempt = retry.attempts.remove(1);
    retry.attempts.insert(1, Attempt { outcome: Submission::Skipped, ..second_attempt });
    second_attempt.id = 3;
    second_attempt.request = None;
    retry.attempts.insert(2, second_attempt);
    let summary = score(&retry);
    assert_eq!(summary.verdict, Verdict::Pass);
    assert_eq!(summary.actions[0].retries, 1);
    assert_eq!(summary.actions[0].skips, 1);
    assert_eq!(summary.unsignalled_attempts, [3]);

    let mut lost_tail = retry;
    lost_tail.attempts.last_mut().unwrap().outcome = Submission::Submitted(Feedback::Pending);
    let summary = score(&lost_tail);
    assert_eq!(summary.verdict, Verdict::Incomplete);
    assert_eq!(summary.verdict.exit_code(), ExitCode::from(2));
    assert_eq!(summary.actions[0].dropped_changes, 0);

    let mut pending_retry = trace_with_slots(rate, &[1, 2]);
    let final_attempt = *pending_retry.attempts.last().unwrap();
    pending_retry.attempts.push(Attempt {
        id: final_attempt.id + 1,
        outcome: Submission::Submitted(Feedback::Pending),
        ..final_attempt
    });
    assert_eq!(score(&pending_retry).verdict, Verdict::Incomplete);

    let mut unverified_baseline = trace_with_slots(rate, &[1, 2]);
    let baseline = receipt(&mut unverified_baseline.attempts[0]);
    baseline.output = 2;
    baseline.counter = None;
    assert_eq!(score(&unverified_baseline).verdict, Verdict::Incomplete);

    let mut crossing = trace_with_slots(rate, &[1, 2]);
    crossing.modes.push(OutputMode { output: 2, ..crossing.modes[0] });
    for index in [1, 2] {
        let delivery = receipt(&mut crossing.attempts[index]);
        delivery.output = 2;
        delivery.counter = Some(RefreshCounter { epoch: 0, sequence: index as u64 });
        crossing.draws[index].pose = Some(pose(index as u64, 2));
        crossing.actions[0].changes[index - 1].dispatch.as_mut().unwrap().pose =
            pose(index as u64, 2);
    }
    let summary = score(&crossing);
    assert_eq!(summary.verdict, Verdict::Pass);
    assert_eq!(summary.actions[0].first_intervals_ns, [Some(period), Some(period)]);

    let mut software = trace_with_slots(rate, &[1, 2]);
    software.modes[0].hardware = false;
    for attempt in &mut software.attempts {
        attempt.outcome = Submission::Submitted(Feedback::Unsupported);
    }
    let summary = score(&software);
    assert_eq!(summary.verdict, Verdict::Incomplete);
    assert_eq!(summary.verdict.exit_code(), ExitCode::from(2));
    assert_eq!(summary.actions[0].draw.map(|times| times.count), Some(2));
    assert_eq!(summary.actions[0].response.map(|times| times.count), Some(2));
    assert!(summary.actions[0].normalized_gap.is_none());

    let mut stale = trace_with_slots(rate, &[1, 2]);
    stale.draws[1].pose = stale.draws[0].pose;
    assert_eq!(score(&stale).verdict, Verdict::Fail);

    stale.lost_records = 1;
    let summary = score(&stale);
    assert_eq!(summary.verdict, Verdict::Incomplete);
    assert!(!summary.actions[0].failures.is_empty());
}
