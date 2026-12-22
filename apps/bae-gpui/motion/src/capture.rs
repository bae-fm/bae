use std::collections::BTreeMap;

use gpui::motion::{Capture, Event, Receipt, RendererEvent};

use crate::{
    scene::{Scene, SceneResult},
    trace::{
        Attempt, Delivery, Draw, DrawPhases, Feedback, OutputMode, Pose, RefreshCounter,
        RefreshRate, Request, Submission, Trace, VERSION,
    },
};

pub fn trace(scene: Scene, run: SceneResult, capture: &Capture) -> Trace {
    let mut requests = BTreeMap::new();
    let mut draws = BTreeMap::new();
    let mut attempts = BTreeMap::new();
    let mut receipts = BTreeMap::new();
    let mut modes = Vec::new();
    let mut lost = capture.lost + run.lost_events;
    for record in &capture.records {
        let at_ns = record.at_ns;
        match record.event {
            Event::Request { id, signal_ns, .. } => {
                requests.insert(id, Request { id, signal_ns, callback_ns: at_ns });
            }
            Event::Draw { id, request, dirty_ns, .. } => {
                draws.insert(
                    id,
                    (
                        Draw {
                            id,
                            request,
                            pose: None,
                            start_ns: at_ns,
                            end_ns: at_ns,
                            phases: None,
                            dirty_ns,
                        },
                        false,
                    ),
                );
            }
            Event::DrawEnd { draw } => {
                if let Some((row, ended)) = draws.get_mut(&draw) {
                    row.end_ns = at_ns;
                    *ended = true;
                } else {
                    lost += 1;
                }
            }
            Event::DrawPhases { draw, layout_ns, prepaint_ns, paint_ns } => {
                if let Some((row, _)) = draws.get_mut(&draw) {
                    row.phases = Some(DrawPhases { layout_ns, prepaint_ns, paint_ns });
                } else {
                    lost += 1;
                }
            }
            Event::Pose { draw, revision, width, height, output } => {
                if let Some((row, _)) = draws.get_mut(&draw) {
                    row.pose = Some(Pose {
                        revision,
                        logical_width: width,
                        logical_height: height,
                        output,
                    });
                } else {
                    lost += 1;
                }
            }
            Event::Present { id, draw, request, .. } => {
                attempts.insert(
                    id,
                    (
                        Attempt {
                            id,
                            draw,
                            request: request.and_then(|id| requests.get(&id).copied()),
                            start_ns: at_ns,
                            end_ns: at_ns,
                            generation: None,
                            outcome: Submission::Unknown,
                        },
                        false,
                    ),
                );
            }
            Event::PresentEnd { submission } => {
                if let Some((row, ended)) = attempts.get_mut(&submission) {
                    row.end_ns = at_ns;
                    *ended = true;
                } else {
                    lost += 1;
                }
            }
            Event::Renderer { submission, ref event } => {
                if let Some((row, _)) = attempts.get_mut(&submission) {
                    renderer(row, event);
                } else {
                    lost += 1;
                }
            }
            Event::OutputMode(mode) => {
                if let Some(rate) =
                    RefreshRate::from_ratio(mode.refresh_numerator, mode.refresh_denominator)
                {
                    modes.push(OutputMode {
                        output: mode.output,
                        rate,
                        hardware: mode.hardware,
                        fixed: mode.fixed,
                    });
                }
            }
            Event::FeedbackPending { submission } => {
                receipts.entry(submission).or_insert(Feedback::Pending);
            }
            Event::Feedback { submission, receipt } => {
                let receipt = match receipt {
                    Receipt::Discarded => Feedback::Discarded,
                    Receipt::Delivered {
                        output,
                        clock,
                        timestamp_ns,
                        monotonic_ns,
                        uncertainty_ns,
                        counter,
                    } => Feedback::Delivered(Delivery {
                        output,
                        clock,
                        timestamp_ns,
                        monotonic_ns,
                        uncertainty_ns,
                        counter: counter
                            .map(|(epoch, sequence)| RefreshCounter { epoch, sequence }),
                    }),
                };
                if matches!(
                    receipts.insert(submission, receipt),
                    Some(Feedback::Discarded | Feedback::Delivered(_))
                ) {
                    lost += 1;
                }
            }
            Event::PlatformSignal { .. }
            | Event::CoalescedSignal { .. }
            | Event::RequestSkipped { .. }
            | Event::Input { .. } => {}
        }
    }

    let mut actions = [run.action];
    let draws: Vec<_> = draws
        .into_values()
        .filter_map(|(row, ended)| {
            lost += u64::from(!ended);
            ended.then_some(row)
        })
        .collect();
    for (id, receipt) in receipts {
        match attempts.get_mut(&id) {
            Some((attempt, _)) if matches!(attempt.outcome, Submission::Submitted(_)) => {
                attempt.outcome = Submission::Submitted(receipt);
            }
            _ => lost += 1,
        }
    }
    let attempts: Vec<_> = attempts
        .into_values()
        .filter_map(|(row, ended)| {
            lost += u64::from(!ended);
            ended.then_some(row)
        })
        .collect();
    for action in &mut actions {
        let first_input = action.changes.first().and_then(|change| change.dispatched_ns);
        action.baseline_draw = first_input.and_then(|first| {
            draws
                .iter()
                .rev()
                .find(|draw| {
                    draw.end_ns <= first && draw.pose.is_some_and(|pose| pose.revision == 0)
                })
                .map(|draw| draw.id)
        });
        for change in &mut action.changes {
            let Some(dispatch) = change.dispatched_ns else { continue };
            let draw = match change.request {
                Some(request) => draws.iter().find(|draw| draw.request == Some(request)),
                None => draws.iter().find(|draw| {
                    draw.start_ns >= dispatch
                        && draw
                            .pose
                            .zip(change.pose)
                            .is_some_and(|(actual, expected)| actual.revision == expected.revision)
                }),
            };
            change.draw = draw.map(|draw| draw.id);
        }
    }
    let issues = run.fixture_failure.into_iter().collect();
    Trace {
        version: VERSION,
        scene: scene.name().to_owned(),
        lost_records: lost,
        completed: run.completed,
        issues,
        modes,
        actions: actions.into(),
        draws,
        attempts,
    }
}

fn renderer(attempt: &mut Attempt, event: &RendererEvent) {
    match event {
        RendererEvent::Surface { generation, .. } => attempt.generation = Some(*generation),
        RendererEvent::Skipped { .. } => attempt.outcome = Submission::Skipped,
        RendererEvent::Failed { .. } => attempt.outcome = Submission::Failed,
        RendererEvent::AcquireEnd { status } => match *status {
            "success" => {}
            "occluded" | "timeout" | "lost" | "outdated" | "suboptimal" => {
                attempt.outcome = Submission::Skipped;
            }
            _ => attempt.outcome = Submission::Failed,
        },
        RendererEvent::QueuePresentEnd | RendererEvent::DxgiPresent { hresult: 0, .. } => {
            attempt.outcome = Submission::Submitted(Feedback::Unsupported);
        }
        RendererEvent::DxgiPresent { hresult, .. } if *hresult < 0 => {
            attempt.outcome = Submission::Failed;
        }
        RendererEvent::DxgiPresent { .. } => attempt.outcome = Submission::Skipped,
        _ => {}
    }
}
