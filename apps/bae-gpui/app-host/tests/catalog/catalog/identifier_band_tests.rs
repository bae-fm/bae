//! The identifier band's presses, fields and answers, and what a screen reader reads of it.

use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::Rc,
};

use bae_gpui_bae_kit::{
    strings::Strings,
    text,
    theme::{AccentChoice, GpuiWindowTheme, ThemeSpace},
    BridgeBarcodeStep, BridgeCatalogCandidate, BridgeCatalogStep, BridgeChipLook, BridgeChipState,
    BridgeChipTrailing, BridgeDiscIdRow, BridgeDiscIdStep, BridgeIdentifyRun, BridgeIsrcStep,
    BridgeLookupChoiceEdit, BridgeLookupFailure, BridgeLookupState, BridgeSearchStep,
    BridgeSignalValueRow,
};
use bae_gpui_bae_kit_views::{
    view_work_counter::{ViewWorkCounter, WindowWork},
    Presentations,
};
use bae_gpui_release_editing::{
    GpuiIdentifierBand, GpuiIdentifierChipView, GpuiIdentifierValuesPopover, IdentifierBandActions,
    IdentifierBandWindow,
};
use bae_gpui_work_budgets::run_answer;
use gpui::{
    div, px, AppContext, Bounds, Context, Entity, FocusHandle, InteractiveElement, IntoElement,
    ParentElement, Pixels, Render, Styled, TestAppContext, Window, WindowId,
};

use super::bare_run;
use crate::{
    component_window::{dark_theme, ComponentWindow},
    test_strings::strings_in,
};

type Edits = Rc<RefCell<Vec<BridgeLookupChoiceEdit>>>;

struct BandFixture {
    band: Entity<GpuiIdentifierBand>,
    strings: Entity<Strings>,
    stack: Entity<Presentations>,
    /// The window's root focus, which the stack finds its popovers' controls under.
    root: FocusHandle,
}

impl Render for BandFixture {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        ViewWorkCounter::root(
            div()
                .size_full()
                .track_focus(&self.root)
                .child(div().w(px(600.)).child(self.band.clone()))
                .child(self.stack.clone()),
            cx,
        )
    }
}

type Retries = Rc<Cell<usize>>;

async fn open(run: BridgeIdentifyRun) -> (ComponentWindow<BandFixture>, Edits, Retries) {
    open_in("en-US", run).await
}

async fn open_in(
    language: &'static str,
    run: BridgeIdentifyRun,
) -> (ComponentWindow<BandFixture>, Edits, Retries) {
    let edits = Edits::default();
    let sent = edits.clone();
    let retries = Retries::default();
    let asked = retries.clone();
    let window = ComponentWindow::open(move |window, cx| {
        let theme = GpuiWindowTheme::fixed(dark_theme(AccentChoice::STANDARD), cx);
        let strings = strings_in(language).into_entity(cx);
        let root = cx.focus_handle();
        let stack = cx.new(|cx| {
            Presentations::new(root.clone(), theme.clone(), strings.clone(), true, window, cx)
        });
        let actions = IdentifierBandActions {
            edit: Rc::new(move |edit, _, _| sent.borrow_mut().push(edit)),
            retry_failed: Rc::new(move |_, _| asked.set(asked.get() + 1)),
        };
        let parts = IdentifierBandWindow { theme, strings: strings.clone(), stack: stack.clone() };
        let band = cx.new(|cx| GpuiIdentifierBand::new(run, actions, parts, window, cx));
        BandFixture { band, strings, stack, root }
    })
    .await;
    (window, edits, retries)
}

fn chip(look: BridgeChipLook, trailing: BridgeChipTrailing) -> BridgeChipState {
    BridgeChipState { look, trailing }
}

fn isrcs(chip: BridgeChipState) -> BridgeIsrcStep {
    let codes: Vec<_> = (1..=11).map(|number| format!("XX00000000{number:02}")).collect();
    BridgeIsrcStep::Read {
        shown: codes[0].clone(),
        more_count: 10,
        isrcs: codes,
        lookup: BridgeLookupState::LookingUp,
        chip,
    }
}

/// A Disc ID, two barcodes, the ISRCs still asked about, and two catalog numbers that no
/// release confirms.
fn stated_run() -> BridgeIdentifyRun {
    let barcode = |value: &str| BridgeSignalValueRow {
        value: value.into(),
        excluded: false,
        chip: chip(BridgeChipLook::On, BridgeChipTrailing::Nothing),
    };
    BridgeIdentifyRun {
        disc_id: BridgeDiscIdStep::Read {
            discs: vec![BridgeDiscIdRow {
                disc_id: "v8n2Kq1Z".into(),
                lookup: BridgeLookupState::NoMatch,
                chip: chip(BridgeChipLook::On, BridgeChipTrailing::Nothing),
            }],
        },
        barcode: BridgeBarcodeStep::Rows {
            rows: vec![barcode("0412345678901"), barcode("0412345678902")],
        },
        catalog: BridgeCatalogStep::Numbers {
            rows: Vec::new(),
            candidates: ["HR-1042", "HR-1042-2"]
                .map(|value| BridgeCatalogCandidate { value: value.into() })
                .to_vec(),
            candidate_count: 2,
        },
        isrc: isrcs(chip(BridgeChipLook::On, BridgeChipTrailing::Searching)),
        ..bare_run()
    }
}

#[gpui::test]
async fn a_press_on_a_chip_sends_one_edit_with_that_identifier(_cx: &mut TestAppContext) {
    let (mut window, edits, _) = open(stated_run()).await;

    window.input("Press a barcode chip", |input| input.click("identifier-barcode-0412345678902"));

    let leave_out =
        BridgeLookupChoiceEdit::SetBarcodeExcluded { code: "0412345678902".into(), excluded: true };
    assert_eq!(edits.take(), [leave_out]);

    window.input("List the catalog numbers", |input| input.click("identifier-candidates"));
    window.input("Press a catalog number", |input| input.click("identifier-candidate-HR-1042"));

    let choose = BridgeLookupChoiceEdit::ChooseCatalog { number: "HR-1042".into() };
    assert_eq!(edits.take(), [choose]);
    window.finish();
}

#[gpui::test]
async fn a_press_on_the_isrc_count_lists_the_codes(_cx: &mut TestAppContext) {
    let (mut window, edits, _) = open(stated_run()).await;

    window.input("List the ISRCs", |input| input.click("identifier-isrc-more"));

    let painted = window.input.painted_texts();
    assert!(painted.iter().any(|(words, _)| words == "XX0000000011"), "{painted:#?}");
    assert_eq!(edits.take(), []);
    window.finish();
}

#[gpui::test]
async fn a_press_on_retry_asks_the_failed_lookups_again(_cx: &mut TestAppContext) {
    let failed = BridgeChipTrailing::Failed { failure: BridgeLookupFailure::Network };
    let run = BridgeIdentifyRun { isrc: isrcs(chip(BridgeChipLook::On, failed)), ..bare_run() };
    let (mut window, edits, retries) = open(run).await;

    // The warning beside Retry says why the lookup failed.
    window.input.activate_accessibility();
    window.app.settle().unwrap();
    let warning = window.input.accessible_node("Image", "Failed");
    assert_eq!(warning["aria"]["description"], "Could not reach the metadata provider");

    window.input("Press Retry", |input| input.click("identifier-isrc-retry"));

    assert_eq!(retries.get(), 1);
    assert_eq!(edits.take(), []);
    window.finish();
}

/// A run that searched by its title and found releases.
fn searched_run() -> BridgeIdentifyRun {
    BridgeIdentifyRun {
        search: BridgeSearchStep::Searched {
            album: "Low Tide Hours".into(),
            artist: "Mara Quill".into(),
            chip: chip(BridgeChipLook::Found, BridgeChipTrailing::Nothing),
        },
        ..bare_run()
    }
}

#[gpui::test]
async fn leaving_a_changed_title_field_searches_by_the_new_words(_cx: &mut TestAppContext) {
    let (mut window, edits, _) = open(searched_run()).await;
    window.input("Focus the artist", |input| input.click("identifier-title-artist"));
    window.input("Leave the artist unchanged", |input| input.click("identifier-title-album"));
    assert_eq!(edits.take(), []);

    window.input("Focus the artist again", |input| input.click("identifier-title-artist"));
    window.input("Select the artist", |input| input.shortcut("ctrl-a"));
    window.input("Type an artist", |input| input.type_text("J"));
    window.input("Leave the artist changed", |input| input.click("identifier-title-album"));

    let search =
        BridgeLookupChoiceEdit::SearchBy { album: "Low Tide Hours".into(), artist: "J".into() };
    assert_eq!(edits.take(), [search]);
    // The run's row still holds the old words, so the field keeps the typed ones.
    window.input.activate_accessibility();
    window.app.settle().unwrap();
    assert_eq!(field_value(&mut window, "Artist"), "J");
    window.finish();
}

#[gpui::test]
async fn return_commits_the_typed_words(_cx: &mut TestAppContext) {
    let (mut window, edits, _) = open(searched_run()).await;
    window.input("Focus the artist", |input| input.click("identifier-title-artist"));
    window.input("Select the artist", |input| input.shortcut("ctrl-a"));
    window.input("Type an artist", |input| input.type_text("J"));
    window.input("Press Return", |input| input.shortcut("enter"));

    let search =
        BridgeLookupChoiceEdit::SearchBy { album: "Low Tide Hours".into(), artist: "J".into() };
    assert_eq!(edits.take(), [search]);
    // The field gives the keys back to the window's root.
    let view = window.window;
    let root = window.app.cx.read(|cx| view.read(cx).unwrap().root.clone());
    window.input.visual.update(|window, _| assert!(root.is_focused(window)));
    window.input.activate_accessibility();
    window.app.settle().unwrap();
    assert_eq!(field_value(&mut window, "Artist"), "J");
    window.finish();
}

#[gpui::test]
async fn leaving_a_cleared_title_field_keeps_it_cleared(_cx: &mut TestAppContext) {
    let (mut window, edits, _) = open(searched_run()).await;
    window.input("Focus the title", |input| input.click("identifier-title-album"));
    window.input("Select the title", |input| input.shortcut("ctrl-a"));
    window.input("Clear the title", |input| input.shortcut("backspace"));
    window.input("Leave the title cleared", |input| input.click("identifier-title-artist"));

    let search =
        BridgeLookupChoiceEdit::SearchBy { album: String::new(), artist: "Mara Quill".into() };
    assert_eq!(edits.take(), [search]);

    // The run's row still holds the old title, and the next edit keeps the title cleared.
    window.input("Select the artist", |input| input.shortcut("ctrl-a"));
    window.input("Type an artist", |input| input.type_text("J"));
    window.input("Leave the artist changed", |input| input.click("identifier-title-album"));
    let search = BridgeLookupChoiceEdit::SearchBy { album: String::new(), artist: "J".into() };
    assert_eq!(edits.take(), [search]);

    // A run's new words replace what the fields hold.
    let run = BridgeIdentifyRun {
        search: BridgeSearchStep::Searched {
            album: "Harbour Notes".into(),
            artist: "J".into(),
            chip: chip(BridgeChipLook::Found, BridgeChipTrailing::Nothing),
        },
        ..bare_run()
    };
    answer(&mut window, run);
    window.input.activate_accessibility();
    window.app.settle().unwrap();
    assert_eq!(field_value(&mut window, "Title"), "Harbour Notes");
    window.finish();
}

#[gpui::test]
async fn a_screen_reader_reads_a_chip_in_the_readers_list(_cx: &mut TestAppContext) {
    let (mut window, _, _) = open_in("ja-JP", stated_run()).await;
    window.input.activate_accessibility();
    window.app.settle().unwrap();

    let chips = read(&mut window);
    assert!(
        chips.iter().any(|(_, label)| label.ends_with("、0412345678901")),
        "the barcode chip is not read with the Japanese separator: {chips:#?}"
    );
    window.finish();
}

/// Show `run` in the band, and return the work it causes.
fn answer(
    window: &mut ComponentWindow<BandFixture>,
    run: BridgeIdentifyRun,
) -> HashMap<WindowId, WindowWork> {
    let handle = window.window;
    window.app.counted(run_answer("Answer the ISRCs"), |app| {
        app.cx
            .update(|cx| {
                handle.update(cx, |fixture, window, cx| {
                    fixture.band.update(cx, |band, cx| band.show(run, window, cx));
                })
            })
            .unwrap();
    })
}

/// How often each view of `View` rendered in `work`.
fn renders_of<View>(work: &HashMap<WindowId, WindowWork>) -> Vec<usize> {
    let view = std::any::type_name::<View>();
    let instances = work.values().filter_map(|window| window.renders.get(view));
    instances.flat_map(|renders| renders.values().copied()).collect()
}

/// The run whose ISRC chip ends the band, so no chip moves as its width changes, and the run
/// that answers its ISRCs.
fn isrc_answer() -> (BridgeIdentifyRun, BridgeIdentifyRun) {
    let last = || BridgeIdentifyRun { catalog: BridgeCatalogStep::NoneFound, ..stated_run() };
    let answered = BridgeIdentifyRun {
        isrc: isrcs(chip(BridgeChipLook::Found, BridgeChipTrailing::Nothing)),
        ..last()
    };
    (last(), answered)
}

#[gpui::test]
async fn an_answer_for_one_chip_renders_that_chip_and_no_other(_cx: &mut TestAppContext) {
    let (run, answered) = isrc_answer();
    let (mut window, _, _) = open(run).await;
    let before = window.input.painted_texts();

    let work = answer(&mut window, answered);

    assert_eq!(renders_of::<GpuiIdentifierChipView>(&work), [1]);
    assert_eq!(renders_of::<GpuiIdentifierValuesPopover>(&work), [0; 0]);
    let mut expected = before;
    expected.retain(|(words, _)| words != "Searching…");
    assert_eq!(window.input.painted_texts(), expected);
    window.finish();
}

#[gpui::test]
async fn a_new_window_scale_measures_the_chips_again(_cx: &mut TestAppContext) {
    // "Reading artwork…" stands after the title search on its line, so either kind of chip moves
    // it when its width changes.
    let run = BridgeIdentifyRun {
        search: BridgeSearchStep::Searched {
            album: "Low Tide".into(),
            artist: "J".into(),
            chip: chip(BridgeChipLook::Found, BridgeChipTrailing::Nothing),
        },
        reading_artwork: true,
        artwork_image: None,
        ..bare_run()
    };
    let (mut window, _, _) = open(run).await;
    window.input.scale(1.25);
    window.app.settle().unwrap();
    let scaled = window.input.painted_elements();

    // New words measure each chip again.
    window.update("Read the words again", |fixture, _, cx| {
        fixture.strings.update(cx, |_, cx| cx.notify());
    });

    assert_eq!(scaled, window.input.painted_elements());
    window.finish();
}

/// What a screen reader reads in the field it names `label`.
fn field_value(window: &mut ComponentWindow<BandFixture>, label: &str) -> String {
    window
        .input
        .read_in_order()
        .into_iter()
        .find(|node| node["aria"]["role"] == "TextInput" && node["aria"]["label"] == label)
        .and_then(|node| node["aria"]["value"].as_str().map(str::to_owned))
        .expect("the field is read with its value")
}

/// The role and label of each node a screen reader reads, in order.
fn read(window: &mut ComponentWindow<BandFixture>) -> Vec<(String, String)> {
    window
        .input
        .read_in_order()
        .into_iter()
        .filter_map(|node| {
            let role = node["aria"]["role"].as_str()?.to_owned();
            // A reader hears a text's value and a control's name.
            let aria = &node["aria"];
            let words = aria["label"].as_str().or_else(|| aria["value"].as_str())?.to_owned();
            Some((role, words))
        })
        .collect()
}

#[gpui::test]
async fn a_screen_reader_still_reads_each_chip_after_an_answer(_cx: &mut TestAppContext) {
    let (run, answered) = isrc_answer();
    let (mut window, _, _) = open(run).await;
    window.input.activate_accessibility();
    window.app.settle().unwrap();
    let before = read(&mut window);
    let handle = window.window;

    window
        .app
        .cx
        .update(|cx| {
            handle.update(cx, |fixture, window, cx| {
                fixture.band.update(cx, |band, cx| band.show(answered, window, cx));
            })
        })
        .unwrap();
    window.app.settle().unwrap();

    let searching = ("Label".to_owned(), "Searching…".to_owned());
    let expected: Vec<_> = before.into_iter().filter(|node| *node != searching).collect();
    assert_eq!(read(&mut window), expected);
    window.finish();
}

#[gpui::test]
async fn a_screen_reader_reads_each_chip_and_each_code(_cx: &mut TestAppContext) {
    let (mut window, _, _) = open(stated_run()).await;
    window.input.activate_accessibility();
    window.app.settle().unwrap();
    let named = |role: &str, label: &str| (role.to_owned(), label.to_owned());

    let chips = read(&mut window);
    let expected = [
        named("Button", "Disc ID, v8n2Kq1Z"),
        named("Button", "Barcode, 0412345678901"),
        named("Button", "Barcode, 0412345678902"),
        named("Group", "ISRC"),
        named("Label", "ISRC"),
        named("Label", "XX0000000001"),
        named("Button", "+10"),
        named("Label", "Searching…"),
        named("Button", "+2 more"),
    ];
    let at = chips.iter().position(|node| *node == expected[0]).expect("the band is read");
    assert_eq!(&chips[at..at + expected.len()], expected, "{chips:#?}");

    window.input.click_accessible("Button", "+10", "identifier-isrc-more");
    window.app.settle().unwrap();

    let open = read(&mut window);
    for number in 1..=11 {
        let code = named("Label", &format!("XX00000000{number:02}"));
        assert!(open.contains(&code), "{code:?} is not read: {open:#?}");
    }
    window.input.shortcut("escape");
    window.app.settle().unwrap();
    assert_eq!(window.input.focused_aria()["label"], "+10");
    window.finish();
}

/// The barcode chip of `stated_run` and the value it shows, in `language`.
async fn barcode_chip(language: &'static str) -> (Bounds<Pixels>, Bounds<Pixels>) {
    let (mut window, _, _) = open_in(language, stated_run()).await;
    let chip = window.input.visual.debug_bounds("identifier-barcode-0412345678901");
    let chip = chip.expect("the band draws the barcode's chip");
    let texts = window.input.painted_texts();
    let value = texts.iter().find(|(words, _)| words == "0412345678901");
    let value = value.unwrap_or_else(|| panic!("the chip shows its value: {texts:?}")).1;
    window.finish();
    (chip, value)
}

#[gpui::test]
async fn a_chips_value_ends_by_the_chips_right_edge_in_english(_cx: &mut TestAppContext) {
    let (chip, value) = barcode_chip("en-US").await;
    assert_eq!(chip.right() - value.right(), ThemeSpace::LINE + ThemeSpace::COMPACT);
}

#[gpui::test]
async fn a_chips_value_ends_by_the_chips_left_edge_in_hebrew(_cx: &mut TestAppContext) {
    let (chip, value) = barcode_chip("he").await;
    assert_eq!(value.left() - chip.left(), ThemeSpace::LINE + ThemeSpace::COMPACT);
}

#[gpui::test]
async fn the_title_chips_name_and_fields_run_from_the_right_in_hebrew(_cx: &mut TestAppContext) {
    let (mut window, _, _) = open_in("he", searched_run()).await;
    let [artist, album] = ["identifier-title-artist", "identifier-title-album"].map(|id| {
        let bounds = window.input.visual.debug_bounds(id);
        bounds.unwrap_or_else(|| panic!("the chip draws no {id}"))
    });
    let name = text!(strings_in("he"), Localizable, "Title").into_owned();
    let texts = window.input.painted_texts();
    let title = texts.iter().find(|(words, _)| *words == name);
    let title = title.unwrap_or_else(|| panic!("the chip names its title: {texts:?}")).1;
    assert!(album.right() < title.left() && title.right() < artist.left(), "{album:?} {artist:?}");
    assert_eq!(title.left() - album.right(), ThemeSpace::COMPACT);
    window.finish();
}
