use bae_gpui_bae_kit::{BridgeDiscogsTokenStatus, BridgeScreen};
use bae_gpui_fake_core::{FakeLibrary, RecordedCall};
use bae_gpui_fixtures::settings::import as import_fixture;
use bae_gpui_work_budgets::WorkBudget;
use gpui::TestAppContext;

use super::Settings;

/// The budget of an input that opens the Library pane, whose reads answer after it.
fn opens_library(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(5, "the name, the rating systems and the admin changes each answer once")
}

mod clicking_a_pane_shows_its_contents {
    use super::*;

    #[gpui::test]
    async fn library(_cx: &mut TestAppContext) {
        let mut library = FakeLibrary::new("library-1");
        library.library.name = Some("Home music".into());
        let mut settings = Settings::open(library).await;
        assert!(settings.texts().contains(&"Theme".to_string()));

        let budget = opens_library("clicking_a_pane_shows_its_contents");
        settings.interaction(budget, |window| window.click("settings-pane-1"));
        let texts = settings.texts();
        assert!(!texts.contains(&"Theme".to_string()), "{texts:?}");
        assert_eq!(texts.iter().filter(|text| *text == "Library").count(), 2, "{texts:?}");
        assert_eq!(settings.node("Tab", "Library")["aria"]["selected"], true);
        // The window reports its screen as it opens, and a pane is no screen.
        assert_eq!(*settings.app.screens.borrow(), [BridgeScreen::Settings]);
        settings.finish();
    }

    #[gpui::test]
    async fn appearance(_cx: &mut TestAppContext) {
        let mut settings = Settings::open(FakeLibrary::new("library-1")).await;
        settings.show_page("settings-pane-9");

        let budget = WorkBudget::discrete("clicking_appearance_shows_its_contents");
        let calls = click_row(&mut settings, "settings-pane-0", "Appearance", "Detail", budget);

        assert_eq!(calls, []);
        settings.finish();
    }

    #[gpui::test]
    async fn playback(_cx: &mut TestAppContext) {
        let mut settings = Settings::open(FakeLibrary::new("library-1")).await;

        let budget = WorkBudget::discrete("clicking_playback_shows_its_contents");
        let calls = click_row(&mut settings, "settings-pane-2", "Playback", "Loudness", budget);

        assert_eq!(calls, [RecordedCall::new("start_discovery", "SettingsPage")]);
        settings.finish();
    }

    #[gpui::test]
    async fn transfers(_cx: &mut TestAppContext) {
        let mut settings = Settings::open(FakeLibrary::new("library-1")).await;

        let budget = WorkBudget::discrete("clicking_transfers_shows_its_contents");
        let calls =
            click_row(&mut settings, "settings-pane-3", "Transfers", "Uploads at once", budget);

        assert_eq!(calls, []);
        settings.finish();
    }

    #[gpui::test]
    async fn import(_cx: &mut TestAppContext) {
        // The pane reads the saved key and checks it, since Discogs has not checked this one.
        let library = import_fixture::saved_key(BridgeDiscogsTokenStatus::Unvalidated);
        let mut settings = Settings::open(library).await;

        let budget = WorkBudget::discrete("clicking_import_shows_its_contents")
            .allow_draws(4, "the press, the release, the stored key and its check");
        let calls =
            click_row(&mut settings, "settings-pane-5", "Import", "Identify automatically", budget);

        assert_eq!(
            calls,
            [
                RecordedCall::new("get_discogs_token", ""),
                RecordedCall::new("revalidate_discogs_token", ""),
            ]
        );
        settings.finish();
    }

    #[gpui::test]
    async fn save_as(_cx: &mut TestAppContext) {
        let mut settings = Settings::open(FakeLibrary::new("library-1")).await;

        let budget = WorkBudget::discrete("clicking_save_as_shows_its_contents");
        let calls = click_row(&mut settings, "settings-pane-6", "Save as", "Formats", budget);

        assert_eq!(calls, []);
        settings.finish();
    }

    #[gpui::test]
    async fn subsonic(_cx: &mut TestAppContext) {
        let mut settings = Settings::open(FakeLibrary::new("library-1")).await;

        let budget = WorkBudget::discrete("clicking_subsonic_shows_its_contents");
        let calls = click_row(&mut settings, "settings-pane-7", "Subsonic", "Sign-in", budget);

        assert_eq!(calls, []);
        settings.finish();
    }

    #[gpui::test]
    async fn automation(_cx: &mut TestAppContext) {
        let mut settings = Settings::open(FakeLibrary::new("library-1")).await;

        let budget = WorkBudget::discrete("clicking_automation_shows_its_contents")
            .allow_draws(3, "the press, the release and the server's status");
        let calls = click_row(&mut settings, "settings-pane-8", "Automation", "Status", budget);

        // The pane starts its read of the MCP server's status as it opens.
        assert_eq!(calls, [RecordedCall::new("subscribe_mcp_server_status", "")]);
        settings.finish();
    }

    #[gpui::test]
    async fn about(_cx: &mut TestAppContext) {
        let mut settings = Settings::open(FakeLibrary::new("library-1")).await;

        let budget = WorkBudget::discrete("clicking_about_shows_its_contents");
        let calls = click_row(&mut settings, "settings-pane-9", "About", "About", budget);

        assert_eq!(calls, []);
        settings.finish();
    }
}

/// Clicks the pane list's row `id`, which says `name`, within `budget`: the row becomes the
/// selected one and the window paints `words` of its pane. The calls of core that the click
/// made.
fn click_row(
    settings: &mut Settings,
    id: &'static str,
    name: &str,
    words: &str,
    budget: WorkBudget,
) -> Vec<RecordedCall> {
    let before = settings.painted_count(words);
    assert_eq!(settings.node("Tab", name)["aria"]["selected"], false);

    let calls = settings.calls_of(budget, |window| window.click(id));

    assert_eq!(settings.node("Tab", name)["aria"]["selected"], true);
    assert_eq!(settings.painted_count(words), before + 1, "{:?}", settings.texts());
    calls
}

/// The arrows choose the pane after and before, from the pane in focus.
#[gpui::test]
async fn an_arrow_key_chooses_the_next_pane(_cx: &mut TestAppContext) {
    let mut settings = Settings::open(FakeLibrary::new("library-1")).await;
    settings.read_aloud();
    settings.window.click("settings-pane-0");
    settings.app.settle().expect("the pane takes the keyboard");

    let budget = opens_library("an_arrow_key_chooses_the_next_pane");
    settings.interaction(budget, |window| window.shortcut("down"));
    assert_eq!(settings.node("Tab", "Library")["aria"]["selected"], true);
    assert!(!settings.texts().contains(&"Theme".to_string()));
    settings.finish();
}

/// The pane list comes before the caption buttons and the pane in the keyboard
/// order.
#[gpui::test]
async fn tab_first_reaches_the_pane_list(_cx: &mut TestAppContext) {
    let mut settings = Settings::open(FakeLibrary::new("library-1")).await;
    settings.read_aloud();

    let budget = WorkBudget::discrete("tab_first_reaches_the_pane_list");
    settings.interaction(budget, |window| window.shortcut("tab"));
    assert_eq!(settings.window.focused_aria()["label"], "Appearance");
    settings.finish();
}
