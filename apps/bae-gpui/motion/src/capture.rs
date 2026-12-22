use std::collections::BTreeMap;

use gpui::motion::{Event, Recording, RendererEvent};

use crate::{
    scene::{Scene, SceneResult},
    trace::{Attempt, Draw, DrawPhases, Feedback, Pose, Request, Submission, Trace, VERSION},
};

pub fn trace(scene: Scene, run: SceneResult, capture: &Recording) -> Trace {
    let mut requests = BTreeMap::new();
    let mut draws = BTreeMap::new();
    let mut attempts = BTreeMap::new();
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
            Event::PlatformSignal { .. }
            | Event::CoalescedSignal { .. }
            | Event::Callback { .. }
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
        modes: Vec::new(),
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
