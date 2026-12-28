use std::collections::{BTreeMap, BTreeSet};
use std::process::ExitCode;

use serde::Serialize;

use crate::trace::{
    Action, Attempt, Delivery, Draw, Feedback, Nanoseconds, OutputMode, Pose, RefreshRate,
    Submission, Trace, VERSION,
};

const TIMESTAMP_TOLERANCE_NS: f64 = 10_000.0;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Verdict {
    Pass,
    Fail,
    Incomplete,
}

impl Verdict {
    pub fn exit_code(self) -> ExitCode {
        ExitCode::from(match self {
            Self::Pass => 0,
            Self::Fail => 1,
            Self::Incomplete => 2,
        })
    }
}

#[derive(Debug, Serialize)]
pub struct Summary {
    pub version: u32,
    pub scene: String,
    pub verdict: Verdict,
    pub missing: Vec<String>,
    pub actions: Vec<ActionScore>,
    pub unpaired_attempts: Vec<u64>,
    pub unsignalled_attempts: Vec<u64>,
    pub unsubmitted_draws: Vec<u64>,
}

/// The spread of one or more times.
#[derive(Clone, Copy, Debug, Serialize)]
pub struct Distribution {
    pub count: usize,
    pub median_ns: f64,
    pub p95_ns: f64,
    pub worst_ns: f64,
}

impl Distribution {
    fn of(mut values: Vec<f64>) -> Option<Self> {
        values.sort_by(f64::total_cmp);
        let worst_ns = *values.last()?;
        let count = values.len();
        let rank = |numerator: usize| values[(count * numerator).div_ceil(100) - 1];
        Some(Self { count, median_ns: rank(50), p95_ns: rank(95), worst_ns })
    }
}

#[derive(Debug, Serialize)]
pub struct ActionScore {
    pub name: String,
    pub rate: RefreshRate,
    pub draw: Option<Distribution>,
    pub response: Option<Distribution>,
    pub normalized_gap: Option<Distribution>,
    pub first_intervals_ns: Vec<Option<Nanoseconds>>,
    pub worst_first_interval_ns: Option<Nanoseconds>,
    pub missed_intervals: u64,
    pub dropped_changes: u64,
    pub retries: u64,
    pub skips: u64,
    pub failed_submissions: u64,
    pub missing: Vec<String>,
    pub failures: Vec<String>,
    pub changes: Vec<ChangeScore>,
}

#[derive(Debug, Default, Serialize)]
pub struct ChangeScore {
    pub slot: u32,
    pub draw: Option<u64>,
    pub attempt: Option<u64>,
    pub draw_ns: Option<Nanoseconds>,
    pub submission_ns: Option<Nanoseconds>,
    pub response_ns: Option<Nanoseconds>,
    pub work_before_submission_ns: Option<Nanoseconds>,
    pub callback_to_return_ns: Option<Nanoseconds>,
    pub input_to_submission_ns: Option<Nanoseconds>,
    pub input_to_delivery_ns: Option<Nanoseconds>,
    pub delivery_uncertainty_ns: Option<Nanoseconds>,
    pub gap_ns: Option<Nanoseconds>,
    pub expected_intervals: u32,
    pub missed_intervals: u64,
    pub over_budget: bool,
}

pub fn score(trace: &Trace) -> Summary {
    let mut missing = trace.issues.clone();
    if trace.version != VERSION {
        missing.push(format!("Unsupported trace version {}", trace.version));
    }
    if trace.lost_records > 0 {
        missing.push(format!("The recorder lost {} records", trace.lost_records));
    }
    if !trace.completed || trace.actions.is_empty() {
        missing.push("The scene did not reach its end condition".into());
    }

    let draws: BTreeMap<_, _> = trace.draws.iter().map(|draw| (draw.id, draw)).collect();
    let mut attempts = BTreeMap::<_, Vec<_>>::new();
    let mut attempt_ids = BTreeSet::new();
    let mut unpaired_attempts = Vec::new();
    let mut unsignalled_attempts = Vec::new();
    for attempt in &trace.attempts {
        if !attempt_ids.insert(attempt.id) {
            missing.push(format!("Submission {} repeats an ID", attempt.id));
        }
        if attempt.request.and_then(|request| request.signal_ns).is_none() {
            unsignalled_attempts.push(attempt.id);
        }
        match attempt.draw {
            Some(draw) if draws.contains_key(&draw) => {
                attempts.entry(draw).or_default().push(attempt);
            }
            _ => unpaired_attempts.push(attempt.id),
        }
    }
    if draws.len() != trace.draws.len() {
        missing.push("Draw IDs repeat".into());
    }
    let unsubmitted_draws = draws.keys().filter(|id| !attempts.contains_key(id)).copied().collect();

    let actions: Vec<_> =
        trace.actions.iter().map(|action| score_action(trace, action, &draws, &attempts)).collect();
    let verdict = if !missing.is_empty() || actions.iter().any(|action| !action.missing.is_empty())
    {
        Verdict::Incomplete
    } else if actions.iter().any(|action| !action.failures.is_empty()) {
        Verdict::Fail
    } else {
        Verdict::Pass
    };

    Summary {
        version: VERSION,
        scene: trace.scene.clone(),
        verdict,
        missing,
        actions,
        unpaired_attempts,
        unsignalled_attempts,
        unsubmitted_draws,
    }
}

fn delivered(attempts: &[&Attempt]) -> Option<Delivery> {
    let mut delivery = None;
    for attempt in attempts {
        match attempt.outcome {
            Submission::Submitted(Feedback::Delivered(receipt)) if delivery.is_none() => {
                delivery = Some(receipt);
            }
            Submission::Skipped
            | Submission::Failed
            | Submission::Submitted(Feedback::Discarded) => {}
            Submission::Submitted(_) | Submission::Unknown => return None,
        }
    }
    delivery
}

fn verified_output(
    modes: &[OutputMode],
    rate: RefreshRate,
    pose: Option<Pose>,
    delivery: Delivery,
) -> bool {
    pose.and_then(|pose| pose.output) == Some(delivery.output)
        && modes.iter().any(|mode| {
            mode.output == delivery.output && mode.rate == rate && mode.hardware && mode.fixed
        })
}

fn score_action(
    trace: &Trace,
    action: &Action,
    draws: &BTreeMap<u64, &Draw>,
    attempts: &BTreeMap<u64, Vec<&Attempt>>,
) -> ActionScore {
    let period = action.rate.period_ns();
    let mut result = ActionScore {
        name: action.name.clone(),
        rate: action.rate,
        draw: None,
        response: None,
        normalized_gap: None,
        first_intervals_ns: Vec::new(),
        worst_first_interval_ns: None,
        missed_intervals: 0,
        dropped_changes: 0,
        retries: 0,
        skips: 0,
        failed_submissions: 0,
        missing: Vec::new(),
        failures: Vec::new(),
        changes: Vec::with_capacity(action.changes.len()),
    };
    let mut previous_pose = action.baseline_draw.and_then(|id| draws.get(&id)?.pose);
    let mut previous_delivery = action
        .baseline_draw
        .and_then(|id| attempts.get(&id))
        .and_then(|attempts| delivered(attempts))
        .filter(|delivery| verified_output(&trace.modes, action.rate, previous_pose, *delivery));
    if previous_delivery.is_none() {
        result.missing.push("The baseline lacks display feedback from a verified output".into());
    }
    if action.changes.is_empty() {
        result.missing.push("The action declares no visual changes".into());
    }

    let mut previous_slot = 0;
    let mut normalized_gaps = Vec::new();
    for change in &action.changes {
        let dispatched_ns = change.dispatch.map(|input| input.at_ns);
        let dispatched_pose = change.dispatch.map(|input| input.pose);
        let mut frame = ChangeScore {
            slot: change.slot,
            draw: change.dispatch.and_then(|input| input.draw),
            expected_intervals: change.slot.saturating_sub(previous_slot),
            ..ChangeScore::default()
        };
        previous_slot = change.slot;
        if frame.expected_intervals == 0 {
            result.missing.push(format!("Slot {} is out of order", change.slot));
        }

        if change.dispatch.is_none() {
            result.missing.push(format!("Slot {} has no stimulus", change.slot));
        }
        let draw = frame.draw.and_then(|id| draws.get(&id).copied());
        if let Some(draw) = draw {
            frame.draw_ns = draw.end_ns.checked_sub(draw.start_ns);
            match draw.pose {
                Some(pose) if Some(pose) != previous_pose && Some(pose) == dispatched_pose => {
                    previous_pose = Some(pose);
                }
                Some(_) => result
                    .failures
                    .push(format!("Slot {} drew a stale or incorrect pose", change.slot)),
                None => result.missing.push(format!("Slot {} has no painted pose", change.slot)),
            }
        }

        let submissions =
            frame.draw.and_then(|id| attempts.get(&id)).map_or(&[][..], Vec::as_slice);
        result.retries += submissions.len().saturating_sub(1) as u64;
        result.skips += submissions
            .iter()
            .filter(|attempt| matches!(attempt.outcome, Submission::Skipped))
            .count() as u64;
        result.failed_submissions += submissions
            .iter()
            .filter(|attempt| matches!(attempt.outcome, Submission::Failed))
            .count() as u64;

        // CPU budgets start with the initial attempt, even if a retry reaches the output.
        if let Some(attempt) = submissions.first() {
            frame.attempt = Some(attempt.id);
            frame.submission_ns = attempt.end_ns.checked_sub(attempt.start_ns);
            frame.input_to_submission_ns =
                dispatched_ns.and_then(|at| attempt.start_ns.checked_sub(at));
            if let Some(request) = attempt.request {
                frame.callback_to_return_ns = attempt.end_ns.checked_sub(request.callback_ns);
                if let Some(signal) = request.signal_ns {
                    frame.response_ns = attempt.end_ns.checked_sub(signal);
                    let start = draw
                        .and_then(|draw| draw.dirty_ns)
                        .map_or(signal, |dirty| dirty.max(signal));
                    frame.work_before_submission_ns = attempt.start_ns.checked_sub(start);
                }
            }
        }
        if frame.draw_ns.is_none() || frame.response_ns.is_none() || frame.submission_ns.is_none() {
            result.missing.push(format!("Slot {} lacks paired CPU timing", change.slot));
        }

        let receipt = delivered(submissions);
        let delivery = receipt.filter(|delivery| {
            verified_output(&trace.modes, action.rate, dispatched_pose, *delivery)
        });
        if let Some(delivery) = delivery {
            frame.input_to_delivery_ns = delivery
                .monotonic_ns
                .zip(dispatched_ns)
                .and_then(|(shown, input)| shown.checked_sub(input));
            frame.delivery_uncertainty_ns = delivery.uncertainty_ns;
            if let Some((gap, sequence_gap)) =
                previous_delivery.and_then(|previous| delivery_gap(previous, delivery))
            {
                let expected = frame.expected_intervals;
                let intervals = match sequence_gap {
                    Some(intervals) => intervals,
                    None => (gap as f64 / period).round() as u64,
                };
                frame.gap_ns = Some(gap);
                frame.missed_intervals = intervals.saturating_sub(u64::from(expected));
                result.missed_intervals += frame.missed_intervals;
                if expected > 0 {
                    normalized_gaps.push(gap as f64 - f64::from(expected - 1) * period);
                    frame.over_budget =
                        gap as f64 > f64::from(expected) * period + TIMESTAMP_TOLERANCE_NS;
                }
                if frame.over_budget || frame.missed_intervals > 0 {
                    result
                        .failures
                        .push(format!("Slot {} exceeded its delivery interval", change.slot));
                }
            } else if previous_delivery.is_some() {
                result
                    .missing
                    .push(format!("Slot {} lacks a comparable display timestamp", change.slot));
            }
        } else if receipt.is_some() {
            result.missing.push(format!("Slot {} lacks a verified output mode", change.slot));
        } else if submissions
            .iter()
            .any(|attempt| matches!(attempt.outcome, Submission::Submitted(Feedback::Discarded)))
            && submissions.iter().all(|attempt| {
                matches!(
                    attempt.outcome,
                    Submission::Submitted(Feedback::Discarded)
                        | Submission::Skipped
                        | Submission::Failed
                )
            })
        {
            result.dropped_changes += 1;
            result.failures.push(format!("Slot {} was discarded", change.slot));
        } else {
            result.missing.push(format!("Slot {} has no unique display feedback", change.slot));
        }
        previous_delivery = delivery;
        result.changes.push(frame);
    }

    result.draw = Distribution::of(
        result.changes.iter().filter_map(|frame| frame.draw_ns.map(|ns| ns as f64)).collect(),
    );
    result.response = Distribution::of(
        result.changes.iter().filter_map(|frame| frame.response_ns.map(|ns| ns as f64)).collect(),
    );
    result.normalized_gap = Distribution::of(normalized_gaps);
    for (name, distribution, limit) in [
        ("Draw", result.draw, period),
        ("Signal to return", result.response, period),
        ("Delivery gap", result.normalized_gap, period + TIMESTAMP_TOLERANCE_NS),
    ] {
        if distribution.is_some_and(|times| times.p95_ns > limit) {
            result.failures.push(format!("{name} p95 exceeds its budget"));
        }
    }
    result.first_intervals_ns = result.changes.iter().take(9).map(|frame| frame.gap_ns).collect();
    result.worst_first_interval_ns = result.first_intervals_ns.iter().flatten().copied().max();
    result
}

fn delivery_gap(previous: Delivery, current: Delivery) -> Option<(Nanoseconds, Option<u64>)> {
    let gap = if previous.clock == current.clock {
        current.timestamp_ns.checked_sub(previous.timestamp_ns)?
    } else {
        current.monotonic_ns?.checked_sub(previous.monotonic_ns?)?
    };
    let sequence = match (previous.counter, current.counter) {
        (Some(before), Some(after))
            if previous.output == current.output && before.epoch == after.epoch =>
        {
            Some(after.sequence.checked_sub(before.sequence)?)
        }
        _ => None,
    };
    (gap > 0 && sequence != Some(0)).then_some((gap, sequence))
}
