use std::io;

use bae_gpui::updates::{update_notice_for_shot, ShotUpdateNotice};
use bae_gpui_fake_core::OwedAnswers;
use bae_gpui_shots_harness::{BaeShotLook, BoardSize, CapturedShot, Scene, ShotRenderer};
use bae_gpui_test_support::Settling;

use super::{shot, Draw};

pub(super) const SCENES: [Scene<Draw>; 7] = [
    shot("gpui.updates.checking", |renderer, name, board| {
        notice(renderer, name, board, ShotUpdateNotice::Checking)
    }),
    shot("gpui.updates.downloading", |renderer, name, board| {
        notice(renderer, name, board, ShotUpdateNotice::Downloading)
    }),
    shot("gpui.updates.current", |renderer, name, board| {
        notice(renderer, name, board, ShotUpdateNotice::Current)
    }),
    shot("gpui.updates.ready", |renderer, name, board| {
        notice(renderer, name, board, ShotUpdateNotice::Ready)
    }),
    shot("gpui.updates.failed", |renderer, name, board| {
        notice(renderer, name, board, ShotUpdateNotice::Failed)
    }),
    shot("gpui.updates.release-page", |renderer, name, board| {
        notice(renderer, name, board, ShotUpdateNotice::ReleasePage)
    }),
    shot("gpui.updates.release-page-check-failed", |renderer, name, board| {
        notice(renderer, name, board, ShotUpdateNotice::ReleasePageCheckFailed)
    }),
];

fn notice(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
    state: ShotUpdateNotice,
) -> gpui::Result<CapturedShot> {
    let mut cx = renderer.context();
    let settling = cx.update(|cx| Settling::install(cx, OwedAnswers::default()));
    let window = cx
        .open_window(board.viewport(), |window, cx| {
            update_notice_for_shot(
                state,
                BaeShotLook::preferences(),
                BaeShotLook::strings(),
                window,
                cx,
            )
        })?
        .into();
    cx.simulate_window_scale_factor_change(window, BaeShotLook::SCALE);
    settling.wait_for_shot(&mut cx, None, |_| 0).map_err(io::Error::other)?;
    ShotRenderer::capture_settled(&mut cx, window, name, board)
}
