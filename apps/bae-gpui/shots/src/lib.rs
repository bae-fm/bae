//! The runner that writes GPUI shots for the selected shard.

#[cfg(all(debug_assertions, target_os = "linux"))]
mod activity;
mod album;
#[cfg(all(debug_assertions, target_os = "linux"))]
mod errors;
mod history;
#[cfg(all(debug_assertions, target_os = "linux"))]
mod import;
#[cfg(all(debug_assertions, target_os = "linux"))]
mod library;
#[cfg(all(debug_assertions, target_os = "linux"))]
mod playback;
mod playlists;
#[cfg(all(debug_assertions, target_os = "linux"))]
mod search;
#[cfg(all(debug_assertions, target_os = "linux"))]
mod settings;
#[cfg(all(debug_assertions, target_os = "linux"))]
mod storage;
#[cfg(all(debug_assertions, target_os = "linux"))]
mod updates;
#[cfg(all(debug_assertions, target_os = "linux"))]
mod welcome_opening;
#[cfg(all(debug_assertions, target_os = "linux"))]
mod welcome_screen;

#[cfg(all(debug_assertions, target_os = "linux"))]
type Draw = fn(
    &bae_gpui_shots_harness::ShotRenderer,
    &str,
    bae_gpui_shots_harness::BoardSize,
) -> gpui::Result<bae_gpui_shots_harness::CapturedShot>;

/// One screen's scene.
#[cfg(all(debug_assertions, target_os = "linux"))]
const fn shot(name: &'static str, draw: Draw) -> bae_gpui_shots_harness::Scene<Draw> {
    bae_gpui_shots_harness::Scene { name, draw }
}

#[cfg(all(debug_assertions, target_os = "linux"))]
pub fn take() -> gpui::Result<()> {
    use std::{env, io, path::PathBuf};

    use bae_gpui_component_shots::{capture_component, registry, ComponentDraw};
    use bae_gpui_shots_harness::{CapturePlan, Scene, Shard, ShotRenderer};

    let environment = env::var("BUILDS_SHOTS_ENVIRONMENT_GPUI")?;
    if environment != "linux-x86_64" {
        return Err(
            io::Error::other(format!("Unsupported GPUI shot environment {environment}")).into()
        );
    }
    let selection = env::var("BUILDS_SHOTS_SELECT_GPUI")?;
    let sizes = env::var("BUILDS_SHOTS_BOARD_SIZES_GPUI")?;
    let shard = match env::var("TEST_TOTAL_SHARDS") {
        Ok(total) => Shard::new(env::var("TEST_SHARD_INDEX")?.parse()?, total.parse()?)?,
        Err(env::VarError::NotPresent) => Shard::new(0, 1)?,
        Err(error) => return Err(error.into()),
    };
    let output = env::var_os("TEST_UNDECLARED_OUTPUTS_DIR")
        .map(PathBuf::from)
        .ok_or_else(|| io::Error::other("Bazel did not give the shot test an output directory"))?;

    #[derive(Clone, Copy)]
    enum SceneDraw {
        Component(ComponentDraw),
        Screen(Draw),
    }

    let scenes: Vec<_> = registry()
        .map(|scene| Scene { name: scene.name, draw: SceneDraw::Component(scene.draw) })
        .chain(
            welcome_opening::SCENES
                .into_iter()
                .chain(welcome_screen::SCENES)
                .chain(activity::SCENES)
                .chain(album::SCENES)
                .chain(album::details::SCENES)
                .chain(album::editor::SCENES)
                .chain(album::rating::SCENES)
                .chain(album::save_as::SCENES)
                .chain(errors::SCENES)
                .chain(history::SCENES)
                .chain(import::SCENES)
                .chain(library::SCENES.iter().copied().flatten().copied())
                .chain(playback::SCENES)
                .chain(playlists::SCENES)
                .chain(search::SCENES)
                .chain(settings::SCENES.iter().copied().flatten().copied())
                .chain(storage::SCENES)
                .chain(updates::SCENES)
                .map(|scene| Scene { name: scene.name, draw: SceneDraw::Screen(scene.draw) }),
        )
        .collect();
    let plan = CapturePlan::new(&scenes, &selection, &sizes, shard)?;
    if plan.is_empty() {
        return Ok(());
    }
    let renderer = ShotRenderer::new()?;
    plan.take_shots(&output, |scene, size| match scene.draw {
        SceneDraw::Component(draw) => {
            capture_component(&renderer, Scene { name: scene.name, draw }, size)
        }
        SceneDraw::Screen(draw) => draw(&renderer, scene.name, size),
    })
}
