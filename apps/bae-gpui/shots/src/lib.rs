//! The runner that writes GPUI shots for the selected shard.

#[cfg(all(debug_assertions, target_os = "linux"))]
mod welcome_opening;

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
    enum Draw {
        Component(ComponentDraw),
        Screen(welcome_opening::Draw),
    }

    let scenes: Vec<_> = registry()
        .map(|scene| Scene { name: scene.name, draw: Draw::Component(scene.draw) })
        .chain(
            welcome_opening::SCENES
                .map(|scene| Scene { name: scene.name, draw: Draw::Screen(scene.draw) }),
        )
        .collect();
    let plan = CapturePlan::new(&scenes, &selection, &sizes, shard)?;
    let mut scenes = plan.scenes().peekable();
    if scenes.peek().is_none() {
        return Ok(());
    }
    let renderer = ShotRenderer::new()?;
    for (scene, size) in scenes {
        let shot = match scene.draw {
            Draw::Component(draw) => {
                capture_component(&renderer, Scene { name: scene.name, draw }, size)?
            }
            Draw::Screen(draw) => draw(&renderer, scene.name, size)?,
        };
        shot.write(&output, scene.name)?;
    }
    Ok(())
}
