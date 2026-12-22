//! The design system component screenshot scenes.

#[cfg(target_os = "linux")]
mod gpui_window;

#[cfg(target_os = "linux")]
pub use scenes::{capture_component, registry, ComponentDraw};

#[cfg(target_os = "linux")]
mod scenes {
    use bae_gpui_shot_staging::ShotStaging;
    use bae_gpui_shots_harness::{
        component_settle, BaeShotLook, BoardSize, CapturedShot, Scene, ShotRenderer,
    };
    use gpui::{AnyElement, App, Window};

    pub type ComponentDraw = fn(&mut Window, &mut App) -> AnyElement;

    pub(super) const fn component(name: &'static str, draw: ComponentDraw) -> Scene<ComponentDraw> {
        Scene { name, draw }
    }

    pub fn registry() -> impl Iterator<Item = Scene<ComponentDraw>> {
        super::gpui_window::SCENES.into_iter()
    }

    pub fn capture_component(
        renderer: &ShotRenderer,
        scene: Scene<ComponentDraw>,
        board: BoardSize,
    ) -> gpui::Result<CapturedShot> {
        renderer.capture(
            scene.name,
            board,
            BaeShotLook::COMPONENT,
            |_, cx| ShotStaging::open_component(cx, scene.draw),
            component_settle,
        )
    }
}
