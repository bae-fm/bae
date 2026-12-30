//! What the Import screen shows while bae watches no folder.

use bae_gpui_bae_kit::{strings::Strings, theme::GpuiWindowTheme, BridgeConfig};
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_fake_core::fake_config;
use bae_gpui_import_window::GpuiImportEmptyState;
use gpui::{AppContext, Context, Entity, IntoElement, Render, TestAppContext, Window};

use super::stage::{press_of, Log, Stage};

struct Empty {
    config: Entity<BridgeConfig>,
    theme: Entity<GpuiWindowTheme>,
    strings: Entity<Strings>,
    log: Log,
}

impl Render for Empty {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        GpuiImportEmptyState {
            config: self.config.clone(),
            theme: self.theme.read(cx).theme(),
            strings: self.strings.clone(),
            on_import_folder: press_of(&self.log, "import folder"),
            on_add_discogs_key: press_of(&self.log, "add key"),
        }
    }
}

async fn with_a_usable_discogs() -> Stage<Empty> {
    Stage::open(|parts, log, _, cx| {
        let (theme, strings) = (parts.theme.clone(), parts.strings.clone());
        let config =
            cx.new(|_| BridgeConfig { discogs_key_needed: false, ..fake_config("library-1") });
        cx.new(|_| Empty { config, theme, strings, log })
    })
    .await
}

#[gpui::test]
async fn a_usable_discogs_takes_the_key_button_away(_cx: &mut TestAppContext) {
    let mut stage = with_a_usable_discogs().await;
    assert_eq!(stage.words(), ["Add a folder to import music from", "Import folder…"]);
    stage.close();
}
