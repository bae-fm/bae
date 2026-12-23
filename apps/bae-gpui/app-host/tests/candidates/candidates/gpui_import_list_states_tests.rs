//! What stands where the list's rows go.

use bae_gpui_bae_kit::{bridge_words::DisplayError, strings::Strings, theme::GpuiWindowTheme};
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_import_window::{ImportCandidateListSwitch, ImportListContent};
use bae_gpui_work_budgets::WorkBudget;
use gpui::{AppContext, Context, Entity, IntoElement, Render, TestAppContext, Window};

use super::stage::{press_of, Log, Stage};

#[derive(Clone, Copy)]
enum Read {
    Reading,
    Empty,
    NoMatches,
    Failed,
}

struct States {
    read: Read,
    theme: Entity<GpuiWindowTheme>,
    strings: Entity<Strings>,
    log: Log,
}

impl Render for States {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.theme.read(cx).theme();
        let content = match self.read {
            Read::Reading => ImportListContent::Reading,
            Read::Empty => ImportListContent::Empty,
            Read::NoMatches => ImportListContent::NoMatches,
            Read::Failed => ImportListContent::Failed {
                failure: DisplayError::new("The disk is full.".into()),
                on_retry: press_of(&self.log, "retry"),
                on_details: press_of(&self.log, "details"),
            },
        };
        ImportCandidateListSwitch { content, theme, strings: self.strings.clone() }
    }
}

async fn states(read: Read) -> Stage<States> {
    Stage::open(move |parts, log, _, cx| {
        let (theme, strings) = (parts.theme.clone(), parts.strings.clone());
        cx.new(|_| States { read, theme, strings, log })
    })
    .await
}

#[gpui::test]
async fn an_unanswered_read_shows_nothing(_cx: &mut TestAppContext) {
    let mut stage = states(Read::Reading).await;
    assert!(stage.words().is_empty(), "{:?}", stage.words());
    stage.close();
}

#[gpui::test]
async fn an_empty_tab_says_so(_cx: &mut TestAppContext) {
    let mut stage = states(Read::Empty).await;
    assert_eq!(stage.words(), ["Nothing here yet"]);
    stage.close();
}

#[gpui::test]
async fn a_narrowed_list_with_no_rows_says_so(_cx: &mut TestAppContext) {
    let mut stage = states(Read::NoMatches).await;
    assert_eq!(stage.words(), ["No matches"]);
    stage.close();
}

#[gpui::test]
async fn retry_reads_a_failed_list_again(_cx: &mut TestAppContext) {
    let mut stage = states(Read::Failed).await;
    assert!(stage.words().contains(&"The import list could not be read".to_owned()));
    stage.press_named(WorkBudget::discrete("retry the list"), "Retry");
    assert_eq!(stage.log(), ["retry"]);
    stage.close();
}

#[gpui::test]
async fn details_shows_a_failed_reads_causes(_cx: &mut TestAppContext) {
    let mut stage = states(Read::Failed).await;
    stage.press_named(WorkBudget::discrete("open the causes"), "Details");
    assert_eq!(stage.log(), ["details"]);
    stage.close();
}
